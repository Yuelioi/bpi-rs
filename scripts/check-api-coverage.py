"""核对 SDK 协议表。只读取本地文件，永不导入或执行 wheel 里的代码。"""
import argparse
from collections import Counter, defaultdict
from datetime import date
import hashlib
import json
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parent.parent
TABLE = ROOT / "src/api/endpoints.rs"
DOC = ROOT / "docs/api-routes.md"
BINDINGS = ROOT / "src/api/typed/bindings.rs"
PIN = "8b056ff336b79767f91573fe6fa809cfaaa4444bbbbb3a811e64c130936c73ef"
ENTRY = re.compile(r'        (\w+): ([A-Z]+) "([^"]+)", (\w+) (\w+) (\w+) (\w+) (\w+) (true|false) "([^|]*)\|([^"]*)" => (.+);')


def rust():
    group = None
    routes = {}
    for number, line in enumerate(TABLE.read_text(encoding="utf-8").splitlines(), 1):
        if m := re.fullmatch(r"    (\w+) \{", line):
            group = m[1]
        elif m := ENTRY.fullmatch(line):
            name, method, url, *meta = m.groups()
            key = f"{method} {url}"
            if not group or key in routes:
                raise SystemExit(f"无效分组或重复接口，行 {number}")
            origins = json.loads("[" + meta.pop() + "]")
            routes[key] = (group, name, number, *meta, origins)
    return routes


def bindings(routes):
    """检查默认构建的类型、访问方式与协议表逐项对应。"""
    models = {}
    group = feature = None
    for number, line in enumerate(BINDINGS.read_text(encoding="utf-8").splitlines(), 1):
        if m := re.fullmatch(r"    (\w+) \{", line):
            group = m[1]
        elif m := re.fullmatch(r'        #\[cfg\(feature = "(\w+)"\)\]', line):
            feature = m[1]
        elif m := re.fullmatch(r"        (\w+): (Read|Operation) (.+) => ([\w:]+);", line):
            name, access, model, decoder = m.groups()
            key = (group, name)
            if key in models or not group or re.search(r"\b(?:Value|IgnoredAny)\b", model):
                raise SystemExit(f"响应声明缺少具体类型或有重复，行 {number}")
            models[key] = (number, access, model, decoder, feature)
            feature = None
    expected = {(g, n) for g, n, *_ in routes.values()}
    if diff := expected ^ models.keys():
        raise SystemExit(f"协议和响应声明不匹配 {sorted(diff)}")
    for g, n, _, risk, _, _, _, reply, *_ in routes.values():
        line, access, model, decoder, feature = models[g, n]
        if (access == "Read") != (risk in ("Public", "Private")):
            raise SystemExit(f"访问类型错误 {g}.{n}，行 {line}")
        if reply in ("Bytes", "Document") and decoder in ("required", "optional", "acknowledge"):
            raise SystemExit(f"非标准响应需要专用解码器 {g}.{n}")
        if (model == "Acknowledged") != (decoder == "acknowledge"):
            raise SystemExit(f"确认回执与解码器不匹配 {g}.{n}")
    return models


def walk(value, name):
    if isinstance(value, dict):
        if "url" in value and "method" in value:
            yield name, f"{value['method'].upper()} {value['url']}"
        else:
            for key, child in value.items():
                yield from walk(child, f"{name}.{key}")
    elif isinstance(value, list):
        for i, child in enumerate(value):
            yield from walk(child, f"{name}.{i}")


def compare(path, routes):
    reference = Counter()
    expected = {}
    with zipfile.ZipFile(path) as package:
        for entry in package.infolist():
            if re.fullmatch(r"bilibili_api/data/api/[^/]+\.json", entry.filename):
                if entry.file_size > 2_000_000:
                    raise SystemExit("协议文件超出检查上限")
                for name, key in walk(json.loads(package.read(entry)), Path(entry.filename).stem):
                    reference[key] += 1
                    expected[name] = key
    if not reference:
        raise SystemExit("未找到协议 JSON")
    added = reference.keys() - routes.keys()
    removed = routes.keys() - reference.keys()
    print(f"参考包定义 {sum(reference.values())}，去重 {len(reference)}，SDK 缺少 {len(added)}，仅 SDK 有 {len(removed)}")
    for key in sorted(added):
        print("+", ascii(key))
    for key in sorted(removed):
        print("-", ascii(key))
    current = {origin: key for key, value in routes.items() for origin in value[-1]}
    unmatched = current.items() ^ expected.items()
    if unmatched:
        print("定义名和地址不匹配", len(unmatched))
        for name, key in sorted(unmatched)[:10]:
            print(ascii(name), ascii(key))
    if added or removed or unmatched:
        raise SystemExit(1)


def observations(routes):
    """从 SDK 静态记录生成两份索引，保留层次、日期和缺前提的区别。"""
    source = (ROOT / "src/verification.rs").read_text(encoding="utf-8")
    start = source.index("observations! {") + len("observations! {")
    block = source[start:source.index("\n}", start)].strip()
    known = {f"{row[0]}.{row[1]}" for row in routes.values()}
    for path in (ROOT / "tests/contracts").rglob("contract.json"):
        known.add(json.loads(path.read_bytes()).get("name"))
    checks = {}
    for line in block.splitlines():
        m = re.fullmatch(r'"([\w.]+)", "([\d-]+)", (\w+)(?:\((-?\d+)\))?, "([^"|]+)";', line.strip())
        if not m:
            raise SystemExit("无法解析复查记录，请核对 src/verification.rs")
        name, day, status, code, note = m.groups()
        date.fromisoformat(day)
        if name not in known or name in checks:
            raise SystemExit(f"未知或重复的只读复查入口 {name}")
        if status in ("HttpError", "ApiError") and code:
            layer = "HTTP" if status == "HttpError" else "API"
            label = f"未通过 · {layer} {code}"
        elif status in ("MissingPrerequisite", "PassedOnRecheck") and code is None:
            label = "缺前提" if status == "MissingPrerequisite" else "复测通过"
        else:
            raise SystemExit(f"无效的复查状态 {name}")
        checks[name] = label, day, note
    return checks


def verification_doc(checks):
    counts = Counter(label.split(" ·")[0] for label, _, _ in checks.values())
    lines = [
        "# 只读接口复查清单", "",
        "记录曾经失败或缺少前提的查询。日期为北京时间。每行保留该操作最近一次核对结果，"
        "没有列出的操作不能据此判定已通过。业务方法和旧地址可能使用不同的请求。",
        "",
        f"清单内 {counts['未通过']} 项最近一次未通过，{counts['缺前提']} 项缺少验证前提，"
        f"{counts['复测通过']} 项复测通过。各行并非来自同一轮测试。",
        "",
        "`HTTP` 为响应状态，`API` 为响应正文里的业务码。平台限制时请停止连续调用。"
        "查看[现用方法和限制](api-coverage.md#已知限制)或[协议索引](api-routes.md)。",
        "",
        "```rust", 'if let Some(check) = bpi_rs::verification::find("login.daily_reward") {',
        '    println!("{} {:?} {}", check.checked_on, check.outcome, check.note);', "}", "```", "",
        "启用 `api` 时也可调用 `bpi_rs::api::video::STAT.verification()`。记录不会改变调用权限、选择其他接口或发出请求。",
        "",
        "<!-- 由 scripts/check-api-coverage.py --write 生成 -->",
        "", "| 操作 | 验证结果 | 检查日期 | 影响与建议 |", "| --- | --- | --- | --- |",
    ]
    for name, (label, day, note) in sorted(checks.items()):
        lines.append(f"| `{name}` | {label} | {day} | {note} |")
    return "\n".join(lines) + "\n"


def index(routes, models, checks):
    contracts = defaultdict(list)
    for path in sorted((ROOT / "tests/contracts").rglob("contract.json")):
        data = json.loads(path.read_bytes())
        if request := data.get("request"):
            key = f"{request['method'].upper()} {request['url']}"
            contracts[key].append(f"[{data['name']}](../{path.relative_to(ROOT).as_posix()})")
    matched = len(routes.keys() & contracts.keys())
    groups = Counter(value[0] for value in routes.values())
    lines = [
        "# 协议入口速查",
        "",
        f"共 {len(groups)} 组，{len(routes)} 个不同的方法和完整地址，其中 {matched} 个有同方法、同地址的独立契约。"
        "契约只代表所列场景，空白表示没有精确匹配。详见[调用与验证](api-coverage.md)。",
        "",
        "从 `bpi_rs::api::typed` 下的同名常量调用，返回类型由 SDK 推断。点击返回类型可查看绑定声明。"
        "`Acknowledged` 只确认业务成功，`Option<T>` 区分没有数据。表中的功能名是关闭默认功能时除 `api` 外需要启用的模块。"
        "带标记的入口见[只读复查清单](verification.md)。未标记不代表通过。参阅[实测限制和可用路径](api-coverage.md#已知限制)。",
        "",
        " · ".join(f"[{g} ({n})](#{g})" for g, n in groups.items()),
        "",
        "<!-- 由 scripts/check-api-coverage.py --write 生成 -->",
    ]
    last = None
    for key, (group, name, line, risk, encoding, csrf, signing, reply, login, query, body, origins) in routes.items():
        if group != last:
            last = group
            lines += ["", f"## {group}", "", "| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 返回类型及功能 | 独立契约 | Python 定义名 |",
                      "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
        auth = [risk]
        if login == "true":
            auth.append("登录")
        if signing != "Plain":
            auth.append(signing)
        if csrf != "None":
            auth.append(f"CSRF({csrf})")
        model_line, _, model, _, feature = models[group, name]
        name_in_code = model.replace("crate::api::models::", "").replace("crate::", "").replace("std::collections::", "")
        shown = f"[`{name_in_code}`](../src/api/typed/bindings.rs#L{model_line})"
        if feature:
            shown += f" · `{feature}`"
        heading = f"[`{group}::{name}`](../src/api/endpoints.rs#L{line})"
        if check := checks.get(f"{group}.{name}"):
            heading += f" · [{check[0]}](verification.md)"
        cells = [heading,
                 f"{key.split()[0]} {encoding}", " · ".join(auth),
                 query.replace(",", ", "), body.replace(",", ", "), reply, shown, "、".join(contracts[key]), "、".join(origins)]
        lines.append("| " + " | ".join(cells) + " |")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wheel", type=Path, help="可选的 bilibili-api-python wheel，无需安装")
    parser.add_argument("--write", action="store_true", help="重建索引")
    args = parser.parse_args()
    routes = rust()
    if args.wheel:
        compare(args.wheel, routes)
    if hashlib.sha256("\n".join(sorted(routes)).encode()).hexdigest() != PIN:
        raise SystemExit("方法与完整 URL 集合变化，请先用 --wheel 复核差异并同步 Rust 测试")
    models = bindings(routes)
    checks = observations(routes)
    for path, doc in ((DOC, index(routes, models, checks)),
                      (DOC.with_name("verification.md"), verification_doc(checks))):
        if args.write:
            path.write_text(doc, encoding="utf-8")
        elif not path.is_file() or path.read_text(encoding="utf-8") != doc:
            raise SystemExit(f"{path.name} 需更新，请运行 python3 scripts/check-api-coverage.py --write 并检查变动")
    print("协议入口", len(routes), "类型绑定", len(models), dict(Counter(value[3] for value in routes.values())))


if __name__ == "__main__":
    main()
