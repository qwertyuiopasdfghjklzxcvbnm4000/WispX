#!/usr/bin/env python3
import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FOLDER = ROOT / "licenses"
TARGETS = {
    "x86_64-unknown-linux-gnu": "Linux",
    "aarch64-unknown-linux-gnu": "Linux",
    "x86_64-pc-windows-gnu": "Windows",
}
COMPATIBLE = [
    "MIT",
    "MIT-0",
    "Apache-2.0",
    "Zlib",
    "ISC",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "0BSD",
    "BSL-1.0",
    "Unlicense",
    "CC0-1.0",
    "ZPL-2.1",
    "Unicode-3.0",
    "CDLA-Permissive-2.0",
    "OFL-1.1",
    "Apache-2.0 WITH LLVM-exception",
    "LGPL-2.1-or-later",
    "LGPL-3.0-or-later WITH GCC-exception-3.1",
    "GPL-3.0-or-later WITH GCC-exception-3.1",
    "GPL-3.0-or-later",
]
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
TEXT = re.compile(r"licen[cs]e|copying|copyright|notice", re.IGNORECASE)
CODE = {".rs", ".py", ".json", ".toml", ".yml", ".svg", ".png"}
SKIPPED = {"tests", "examples", "benches", "fuzz", "scripts", "fonts", "assets", "LICENSES"}
ALTERNATIVES = {
    "APACHE": "Apache-2.0",
    "MIT": "MIT",
    "ZLIB": "Zlib",
    "UNLICENSE": "Unlicense",
    "GPL": "GPL-2.0-only",
    "BSD": "BSD",
    "0BSD": "0BSD",
    "ISC": "ISC",
}


def choose(expression):
    tokens = re.findall(r"\(|\)|[^\s()]+", expression.replace("/", " OR "))

    def either():
        options = [both()]
        while tokens and tokens[0] == "OR":
            tokens.pop(0)
            options.append(both())
        known = [option for option in options if option is not None]
        return min(known, key=rank) if known else None

    def both():
        parts = [single()]
        while tokens and tokens[0] == "AND":
            tokens.pop(0)
            parts.append(single())
        return None if None in parts else sum(parts, [])

    def single():
        token = tokens.pop(0)
        if token == "(":
            inner = either()
            tokens.pop(0)
            return inner
        if tokens and tokens[0] == "WITH":
            tokens.pop(0)
            token = f"{token} WITH {tokens.pop(0)}"
        return [token] if token in COMPATIBLE else None

    def rank(option):
        return max(COMPATIBLE.index(name) for name in option)

    chosen = either()
    if chosen is None or tokens:
        sys.exit(f"not known to be compatible with the GPL: {expression}")
    return " AND ".join(dict.fromkeys(chosen))


def cargo(*arguments):
    command = ["cargo", *arguments]
    return subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def tree(target, edges):
    lines = cargo("tree", "--locked", "--target", target, "-e", edges, "--prefix", "none", "-f", "{p}")
    return {tuple(line.split()[:2]) for line in lines.splitlines() if line}


def read(path):
    data = path.read_bytes()
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        text = data.decode("latin-1")
    return text.replace("\r\n", "\n").strip("\n")


def crate_texts(folder, chosen):
    found = []
    for path in sorted(folder.rglob("*")):
        inside = path.relative_to(folder)
        if not path.is_file() or not TEXT.search(path.name) or path.suffix.lower() in CODE:
            continue
        if SKIPPED.intersection(inside.parts[:-1]):
            continue
        found.append((len(inside.parts) == 1, path))

    def wanted(top, path):
        words = re.split(r"[^A-Z0-9]+", path.name.upper())
        named = [ALTERNATIVES[word] for word in words if word in ALTERNATIVES]
        return not top or not named or any(name in chosen for name in named)

    kept = [path for top, path in found if wanted(top, path)]
    return [read(path) for path in (kept or [path for _, path in found])]


def crates(special):
    metadata = json.loads(cargo("metadata", "--locked", "--format-version", "1"))
    runs, builds = {}, set()
    for target, system in TARGETS.items():
        for crate in tree(target, "normal,no-proc-macro"):
            runs.setdefault(crate, set()).add(system)
        builds |= tree(target, "normal,build")
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package["source"] is None:
            continue
        name, version = package["name"], package["version"]
        if package["source"] != CRATES_IO:
            sys.exit(f"{name} {version} isn't from crates.io")
        extra = special.get(name, {})
        license = extra.get("license", package["license"])
        if not license:
            sys.exit(f"{name} {version} declares no license")
        chosen = extra.get("chosen", choose(license))
        if choose(chosen) != chosen or chosen not in choose_any(license):
            sys.exit(f"{name} {version} can't be used under {chosen}")
        key = (name, f"v{version}")
        if key in runs:
            use = " and ".join(sorted(runs[key]))
        elif key in builds:
            use = "Build only"
        else:
            use = "Not built"
        texts = []
        if key in builds or key in runs:
            folder = pathlib.Path(package["manifest_path"]).parent
            texts = [read(FOLDER / "texts" / text) for text in extra.get("texts", [])]
            texts += crate_texts(folder, chosen)
            if not texts:
                sys.exit(f"{name} {version} ships no license text; add one to components.json")
        yield {
            "name": name,
            "version": version,
            "license": license,
            "chosen": chosen,
            "use": use,
            "source": f"https://crates.io/crates/{name}/{version}",
            "texts": texts,
        }


def choose_any(expression):
    parts = re.split(r"\s+OR\s+|/", expression.strip("()"))
    return {choose(expression), *(part.strip() for part in parts)}


def check_pins(components, packages):
    ci = (ROOT / "scripts/ci-linux.sh").read_text()
    engine = (ROOT / "scripts/build-engine.sh").read_text()
    catalog = (ROOT / "src/local/catalog.rs").read_text()

    def pinned(name):
        return re.search(rf"^{name}=(.*)$", engine, re.M)[1]

    def locked(name):
        versions = [package["version"] for package in packages if package["name"] == name]
        return f"{name} {' and '.join(versions)}"

    whisper = f"whisper.cpp {pinned('version')}"
    sdk = f"Vulkan SDK {pinned('sdk_version')}"
    rust = re.findall(r"(?:toolchain install |RUSTUP_TOOLCHAIN=)(\S+)", ci)
    pins = {
        "Iced-Icons.ttf": locked("iced_graphics"),
        "Cantarell Regular": f"0.05, {locked('sctk-adwaita')}",
        "KDE blur protocol": locked("wayland-protocols-plasma"),
        "whisper.cpp and ggml": pinned("version"),
        "tinyBLAS": whisper,
        "YaRN": whisper,
        "Arm Optimized Routines": whisper,
        "stb_vorbis": f"1.22, {whisper}",
        "miniaudio": whisper,
        "Vulkan-Headers and Vulkan-Hpp": sdk,
        "SPIRV-Headers": sdk,
        "glslc and CMake": f"{sdk}, CMake {pinned('cmake_version')}",
        "Rust standard library": " and ".join(dict.fromkeys(rust)),
        "Whisper models in GGML format": re.search(r"/resolve/([0-9a-f]{40})/", catalog)[1],
    }
    recorded = {component["name"]: component["version"] for component in components}
    for name, used in pins.items():
        if recorded.get(name) != used:
            sys.exit(f"components.json has {name} at {recorded.get(name)}, but WispX uses {used}")


def inventory(components, host, packages):
    counts = {use: 0 for use in ("Linux and Windows", "Linux", "Windows", "Build only", "Not built")}
    for package in packages:
        counts[package["use"]] += 1
    lines = [
        "# License inventory",
        "",
        "WispX is licensed under GPL-3.0-or-later. Every part and crate it includes can be combined with it.",
        "`scripts/licenses.py` writes this file and `THIRD-PARTY.txt` from `Cargo.lock` and",
        "`components.json`, and stops if a license isn't on its list of compatible ones.",
        "",
        "Where a project offers a choice, **Used under** is the license WispX takes.",
        "",
        "## Fonts, speech engine, models and other parts",
        "",
        "| Part | Version | License | Used under | Where | Source |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for part in components:
        name = part["name"]
        lines.append(
            f"| {name} | {part['version']} | {part['license']} | {choose(part['license'])} "
            f"| {part['where']} | {part['source'].format(version=part['version'])} |"
        )
    lines += ["", *(f"- **{part['name']}:** {part['note']}" for part in components if "note" in part)]
    lines += [
        "",
        "## Supplied by your system",
        "",
        "WispX uses these when they're installed and doesn't include them. The Nix package adds",
        "PulseAudio's and PipeWire's tools from nixpkgs as separate packages.",
        "",
        "| Part | License | Used for | Source |",
        "| --- | --- | --- | --- |",
        *(f"| {part['name']} | {part['license']} | {part['use']} | {part['source']} |" for part in host),
        "",
        f"## Rust crates ({len(packages)})",
        "",
        "Every crate in `Cargo.lock`. Cargo locks crates for systems and options WispX doesn't",
        "build, and those are marked **Not built**.",
        "",
        *(f"- {use}: {count}" for use, count in counts.items()),
        "",
        "| Crate | Version | License | Used under | Built for |",
        "| --- | --- | --- | --- | --- |",
    ]
    for package in packages:
        lines.append(
            f"| [{package['name']}]({package['source']}) | {package['version']} "
            f"| {package['license']} | {package['chosen']} | {package['use']} |"
        )
    return "\n".join(lines) + "\n"


def notices(components, packages):
    rule = "=" * 80
    groups = {}
    for part in components:
        for text in part.get("texts", []):
            title = f"{part['name']} ({part['version']})"
            groups.setdefault(read(FOLDER / "texts" / text), []).append(title)
    for package in packages:
        for text in package["texts"]:
            title = f"{package['name']} {package['version']}"
            titles = groups.setdefault(text, [])
            if title not in titles:
                titles.append(title)
    lines = [
        "WispX includes the software and fonts listed here. Each notice is followed by its",
        "license, copied unchanged. WispX itself is under the GNU General Public License,",
        "version 3 or later: see LICENSE. The Rust standard library's notices are in",
        "RUST-STD.html. INVENTORY.md lists the license of every part.",
        "",
        *(f"{part['name']}: {part['note']}" for part in components if "note" in part),
    ]
    for text, titles in groups.items():
        lines += ["", rule, *titles, rule, "", text]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    data = json.loads((FOLDER / "components.json").read_text(encoding="utf-8"))
    packages = list(crates(data["crates"]))
    check_pins(data["components"], packages)
    stale = []
    for name, content in [
        ("INVENTORY.md", inventory(data["components"], data["host"], packages)),
        ("THIRD-PARTY.txt", notices(data["components"], packages)),
    ]:
        path = FOLDER / name
        if not check:
            path.write_text(content, encoding="utf-8")
        elif not path.exists() or path.read_text(encoding="utf-8") != content:
            stale.append(name)
    if stale:
        sys.exit(f"out of date: {', '.join(stale)}. Run scripts/licenses.py")
    print(f"{len(packages)} crates and {len(data['components'])} other parts are compatible")


if __name__ == "__main__":
    main()
