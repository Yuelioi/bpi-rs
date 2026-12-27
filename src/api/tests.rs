use super::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

fn client() -> BpiClient {
    BpiClient::builder()
        .cookie("SESSDATA=mock; bili_jct=fake-csrf; DedeUserID=42; buvid3=fake")
        .build()
        .unwrap()
}

#[test]
fn all_routes_have_independent_wire_encodings() -> BpiResult<()> {
    let client = client();
    let mut names = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut origins = BTreeSet::new();
    for &e in ALL {
        assert!(names.insert(e.name()), "{}", e.name());
        assert!(
            keys.insert(format!("{} {}", e.method(), e.url())),
            "{}",
            e.name()
        );
        assert_eq!(Endpoint::find(&e.name().to_lowercase()), Some(e));
        for &origin in e.reference_names() {
            assert!(origins.insert(origin));
            assert_eq!(Endpoint::from_reference(origin), Some(e));
        }
        let (qs, ds) = e.fields();
        let mut fields = Map::new();
        for key in qs.split(',').chain(ds.split(',')).filter(|k| !k.is_empty()) {
            if e.encoding == Encoding::Multipart && Some(key) == ds.rsplit(',').next() {
                continue;
            }
            assert!(
                fields.insert(key.to_string(), json!(1)).is_none(),
                "重复字段 {} {}",
                e.name(),
                key
            );
        }
        let mut call = client.api(e).params(&fields)?;
        for k in fields.keys() {
            assert_eq!(call.query.contains_key(k), qs.split(',').any(|v| v == k));
            assert_eq!(call.body.contains_key(k), ds.split(',').any(|v| v == k));
        }
        call.guard(e.risk())?;
        if e.signing == Signing::App {
            call = call.query(&json!({"appkey":"fixture","sign":"mock"}))?;
        }
        if e.encoding == Encoding::Path {
            call = call.query(&json!({"correspondPath":"feed"}))?;
        }
        if e.encoding == Encoding::Multipart {
            call = call.file(Part::bytes(vec![1u8, 2, 3]))?;
        }
        if !matches!(e.encoding, Encoding::Query | Encoding::Path) {
            call = call.body(&json!({"probe_key":123}))?;
        }
        let url = call.prepare()?;
        // 签名由 sign::wbi 的确定性测试覆盖。此处不访问导航接口。
        let request = call.encode(url)?.build()?;
        let url = request.url();
        assert_eq!(url.scheme(), "https");
        assert_eq!(request.method().as_str(), e.method());
        assert_eq!(url.host_str(), Url::parse(e.url()).unwrap().host_str());
        assert!(!url.path().contains("correspondPath"));
        let external = !url.host_str().unwrap().ends_with(".bilibili.com");
        if external {
            assert!(!request.headers().contains_key("cookie"));
            assert!(!url.as_str().contains("fake-csrf"));
        }
        if e.csrf == Csrf::Query {
            assert!(
                url.query_pairs()
                    .any(|(k, v)| k == "csrf" && v == "fake-csrf"),
                "{}",
                e.name()
            )
        }
        match e.encoding {
            Encoding::Json => {
                let body: Value =
                    serde_json::from_slice(request.body().unwrap().as_bytes().unwrap())?;
                assert_eq!(body["probe_key"], 123);
                if e.csrf == Csrf::Body {
                    assert_eq!(body["csrf"], "fake-csrf");
                }
            }
            Encoding::Multipart => assert!(
                request.headers()["content-type"]
                    .to_str()
                    .unwrap()
                    .starts_with("multipart/form-data; boundary=")
            ),
            Encoding::Form => {
                let body =
                    std::str::from_utf8(request.body().unwrap().as_bytes().unwrap()).unwrap();
                assert!(body.contains("probe_key=123"));
                if e.csrf == Csrf::Body {
                    assert!(body.contains("csrf=fake-csrf"));
                }
            }
            Encoding::Query | Encoding::Path => assert!(request.body().is_none()),
        }
    }
    // 从 17.4.2 发布包的 43 份定义独立提取，按 HTTP 方法、空格、完整 URL 排序后用 LF 连接。
    assert_eq!(origins.len(), 468);
    let joined = keys.into_iter().collect::<Vec<_>>().join("\n");
    assert_eq!(
        hex::encode(Sha256::digest(joined)),
        "8b056ff336b79767f91573fe6fa809cfaaa4444bbbbb3a811e64c130936c73ef"
    );
    Ok(())
}
#[test]
fn explicit_risk_and_identity_are_required_before_transport() -> BpiResult<()> {
    let c = client();
    let anon = BpiClient::new()?;
    for &ep in ALL {
        if ep.requires_login() {
            assert!(anon.api(ep).guard(ep.risk()).is_err());
        }
        if !ep.is_read() {
            assert!(c.api(ep).guard(Risk::Public).is_err());
            assert!(c.api(ep).guard(Risk::Private).is_err());
        }
    }
    assert_eq!(video::DANMAKU_RECALL.risk(), Risk::Action);
    assert_eq!(live::HEARTBEAT_WEB.risk(), Risk::Action);
    assert_eq!(show::ORDER.risk(), Risk::Spending);
    assert!(!black_room::JURY_NEXT_CASE.is_read());
    let old = c.api(vote::CREATE);
    c.clear_account();
    assert!(old.guard(Risk::Action).is_err());
    Ok(())
}
#[test]
fn query_overrides_seed_without_duplicating_and_files_are_explicit() -> BpiResult<()> {
    let c = client();
    let mut call = c
        .api(search::APP_HOT_SEARCH_KEYWORDS)
        .query(&[("limit", 5)])?;
    let url = call.prepare()?;
    let r = call.encode(url)?.build()?;
    assert_eq!(r.url().query(), Some("limit=5"));
    assert!(
        c.api(game::INFO)
            .params(&json!({"game_bsae_id":1}))
            .is_err()
    );
    assert!(
        c.api(note::UPLOAD_IMG)
            .params(&json!({"file":"text"}))
            .is_err()
    );
    let anon = BpiClient::new()?;
    let mut public = anon
        .api(garb::COMMON_LIST)
        .query(&json!({"csrf":"not-the-session"}))?;
    public.prepare()?;
    assert!(!public.query.contains_key("csrf"));
    assert!(c.api(game::INFO).body(&json!({"id":1})).is_err());
    assert!(c.api(game::INFO).query(&json!({"id":[1]})).is_err());
    assert!(c.api(app::SPLASH_BRAND).prepare().is_err());
    let mut upload = c.api(note::UPLOAD_IMG);
    let url = upload.prepare()?;
    assert!(upload.encode(url).is_err());
    Ok(())
}
