//! 只读巡检。只输出操作名、页码、结果类别和数值错误码。回执和账号仅留在内存中。
use bpi_probe::{
    account::RawProbeConfig,
    audit::contract_files,
    contract::HttpMethod,
    endpoint_contract::{ApiRisk, EndpointContract},
};
use bpi_rs::{BpiClient, BpiError, BpiResult, api};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path, time::Duration};
mod verify;
use verify::{Scan, State};

fn plan_at(root: &Path) -> Result<Vec<EndpointContract>, Box<dyn std::error::Error>> {
    let mut all = vec![];
    for path in contract_files(root)? {
        let bytes = fs::read(path)?;
        if serde_json::from_slice::<Value>(&bytes)?
            .get("steps")
            .is_some()
        {
            continue;
        }
        let c = EndpointContract::from_slice(&bytes)?;
        if !matches!(
            c.risk,
            Some(ApiRisk::PublicRead | ApiRisk::PrivateRead | ApiRisk::AuthenticatedRead)
        ) {
            continue;
        }
        if !c
            .cases
            .iter()
            .any(|case| case.profile.as_deref() == Some("vip"))
        {
            continue;
        }
        let url = reqwest::Url::parse(c.request.url.as_str())?;
        if url.scheme() != "https"
            || !url.host_str().is_some_and(|h| h.ends_with(".bilibili.com"))
            || matches!(
                c.name.as_str(),
                "live.web_heart_beat" | "misc.b23tv.short_link" | "message.private.send"
            )
        {
            return Err("非法的只读目标".into());
        }
        all.push(c)
    }
    all.sort_by_key(|c| verify::stage(&c.name));
    if !matches!(all.first(),Some(c) if c.name=="login.nav")
        || !matches!(all.get(1),Some(c) if c.name=="login.vip_info")
    {
        return Err("缺少身份预检".into());
    }
    Ok(all)
}
fn requests(all: &[EndpointContract]) -> BTreeSet<(&'static str, &str)> {
    all.iter()
        .map(|c| {
            (
                match c.request.method {
                    HttpMethod::Get => "GET",
                    HttpMethod::Post => "POST",
                },
                c.request.url.as_str(),
            )
        })
        .collect()
}
#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        if error
            .downcast_ref::<BpiError>()
            .is_some_and(BpiError::is_request_limited)
        {
            eprintln!("STOP 平台限制了本轮查询，已停止。请稍后再查，未自动重试。");
        } else {
            eprintln!("STOP 检查参数、工作目录、账号配置和登录状态。已停止，未保存响应。");
        }
        std::process::exit(2)
    }
}
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let all = plan_at(Path::new("tests/contracts"))?;
    let known = requests(&all);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (args, filter) = match args.as_slice() {
        [base @ .., flag, spec] if matches!(flag.as_str(), "--after" | "--only") => {
            (base, Some((flag.as_str(), spec.as_str())))
        }
        other => (other, None),
    };
    let (file, pages, scope) = match args {
        [] => {
            println!(
                "离线计划，{} 个 VIP 契约用例，{} 个协议只读入口。运行需设置 BPI_PROBE=1，并传 --vip <账号文件> <1-10页> <all|contracts|extended|creator|current>。",
                all.len(),
                api::ALL.iter().filter(|ep| ep.is_read()).count()
            );
            return Ok(());
        }
        [flag, file, pages, scope]
            if flag == "--vip"
                && matches!(
                    scope.as_str(),
                    "all" | "contracts" | "extended" | "creator" | "current"
                )
                && std::env::var("BPI_PROBE").as_deref() == Ok("1") =>
        {
            (file, pages.parse::<usize>()?, scope.as_str())
        }
        _ => return Err("无效参数".into()),
    };
    if !(1..=10).contains(&pages) {
        return Err("无效页数".into());
    }
    let mut contracts = BTreeSet::new();
    let mut current_filter = None;
    let ext_filter = match (scope, filter) {
        ("contracts", Some(("--only", names))) => {
            for name in names.split(',') {
                if !all.iter().any(|c| c.name == name) || !contracts.insert(name) {
                    return Err("未知或重复的只读契约".into());
                }
            }
            contracts.extend(names.split(',').filter_map(verify::prerequisite));
            None
        }
        ("current", Some(("--only", spec))) => {
            current_filter = Some(spec);
            None
        }
        ("extended", f) => f,
        (_, None) => None,
        _ => return Err("筛选参数与范围不匹配".into()),
    };
    let extra = verify::extra_plan(&known, ext_filter)?;
    let samples = verify::Samples::selected(ext_filter, |key| std::env::var_os(key))?;
    let current = verify::Current::plan(current_filter)?;
    let accounts = RawProbeConfig::load(file)?;
    let client = BpiClient::from_config(
        &accounts
            .account("vip")?
            .ok_or_else(BpiError::auth_required)?,
    )?;
    let mut session = bpi_probe::run::ContractSession::new(&accounts);
    let mut scan = Scan::default();
    let mut state = State::default();
    for c in &all {
        let name = c.name.as_str();
        let stage = verify::stage(name);
        if !contracts.is_empty() && !stage.preflight() && !contracts.contains(name) {
            continue;
        }
        if scope == "extended" && !verify::needs(name, &extra) {
            continue;
        }
        if scope == "current" && !stage.preflight() {
            continue;
        }
        if scope == "creator" && !stage.for_creator() {
            continue;
        }
        if name != "login.nav" && state.mid.is_none() || !stage.preflight() && !state.vip {
            return Err("登录检查失败".into());
        }
        scan.contract(c, &mut session, &mut state, pages).await?;
    }
    if !state.vip {
        return Err("无效 VIP".into());
    }
    if matches!(scope, "creator" | "all") {
        scan.creator(&client, &state).await?;
    }
    if matches!(scope, "current" | "all") {
        scan.current(&client, &current).await?;
    }
    if matches!(scope, "extended" | "all") {
        scan.extended(&client, &state, &extra, samples).await?;
    }
    scan.summary("DONE");
    if scan.failed > 0 {
        std::process::exit(1)
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_plan_excludes_operations_with_side_effects() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

        let all = plan_at(&root.join("tests/contracts")).unwrap();
        assert_eq!(all[2].name, "login.daily_reward");
        assert!(!verify::stage("login.daily_reward").for_creator());
        assert!(!verify::stage("login.daily_reward").preflight());
        let known = requests(&all);
        let extra = verify::extra_plan(&known, None).unwrap();
        assert!(
            extra
                .iter()
                .all(|ep| ep.is_read() && !known.contains(&(ep.method(), ep.url())))
        );
        let tail = verify::extra_plan(&known, Some(("--after", extra[0].name()))).unwrap();
        assert_eq!(tail, &extra[1..]);
        assert!(verify::extra_plan(&known, Some(("--only", "vote.CREATE"))).is_err());
        assert!(verify::extra_plan(&known, Some(("--after", "not_an_endpoint"))).is_err());
        assert!(verify::extra_plan(&known, Some(("--only", "game.INFO,game.INFO"))).is_err());
        let game = verify::extra_plan(&known, Some(("--only", "game.INFO"))).unwrap();
        assert!(verify::needs("login.nav", &game));
        assert!(!verify::needs("message.sessions", &game));
        assert!(!all.iter().any(|c| matches!(
            c.name.as_str(),
            "live.web_heart_beat" | "misc.b23tv.short_link" | "message.private.send"
        )));
        assert!(
            all.iter()
                .any(|c| c.name == "creativecenter.videos.archives_list")
        );
    }
}
