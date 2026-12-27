"""逐个构建 SDK 功能，避免 Probe 的全功能依赖掩盖单模块缺失依赖。"""
import json
import subprocess


def cargo(*args):
    subprocess.run(["cargo", *args], check=True)


def main():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"]
    ))
    sdk = next(package for package in metadata["packages"] if package["name"] == "bpi-rs")
    features = sdk["features"]
    modules = set(features) - {"default", "full"}
    if modules != set(features["full"]):
        raise SystemExit("请同步 full 与各独立模块的功能声明")
    options = ["--locked", "-p", "bpi-rs", "--lib", "--no-default-features"]
    cargo("check", *options)
    for module in sorted(modules):
        print(f"验证 {module}", flush=True)
        cargo("check", *options, "--features", module)
    print(f"验证通过，最小构建以及 {len(modules)} 个独立模块")


if __name__ == "__main__":
    main()
