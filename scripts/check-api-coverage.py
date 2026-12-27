"""核对 SDK 协议表。只读取本地文件，永不导入或执行 wheel 里的代码。"""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).resolve().parent.parent
TABLE = ROOT / "src/api/endpoints.rs"
DOC = ROOT / "docs/api-routes.md"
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


def index(routes):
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
        " · ".join(f"[{g} ({n})](#{g})" for g, n in groups.items()),
        "",
        "<!-- 由 scripts/check-api-coverage.py --write 生成 -->",
    ]
    last = None
    for key, (group, name, line, risk, encoding, csrf, signing, reply, login, query, body, origins) in routes.items():
        if group != last:
            last = group
            lines += ["", f"## {group}", "", "| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |",
                      "| --- | --- | --- | --- | --- | --- | --- | --- |"]
        auth = [risk]
        if login == "true":
            auth.append("登录")
        if signing != "Plain":
            auth.append(signing)
        if csrf != "None":
            auth.append(f"CSRF({csrf})")
        cells = [f"[`{group}::{name}`](../src/api/endpoints.rs#L{line})",
                 f"{key.split()[0]} {encoding}", " · ".join(auth),
                 query.replace(",", ", "), body.replace(",", ", "), reply, "、".join(contracts[key]), "、".join(origins)]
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
    doc = index(routes)
    if args.write:
        DOC.write_text(doc, encoding="utf-8")
    elif not DOC.is_file() or DOC.read_text(encoding="utf-8") != doc:
        raise SystemExit("请运行 python3 scripts/check-api-coverage.py --write 并检查变动")
    print("协议入口", len(routes), dict(Counter(value[3] for value in routes.values())))


if __name__ == "__main__":
    main()
