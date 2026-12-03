# pylint: disable=missing-function-docstring
"""Project tasks called from the Makefile: bundled assets, licenses, versioning and local install."""

import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SUBMODULE_DIR = ROOT / "submodules"
RCCDC_DIR = SUBMODULE_DIR / "RccDeckyCompanion"
ASSETS_DIR = ROOT / "build" / "assets"
LICENSES_FILE = ROOT / "build" / "THIRD-PARTY-LICENSES"

os.chdir(ROOT)


def run(cmd, cwd=None):
    subprocess.run(cmd, cwd=cwd, check=True, env=os.environ.copy())


def banner(text):
    print("#" * 71)
    print(f" {text} ".center(71, "#"))
    print("#" * 71)


# ---------------- assets ----------------


def build_rccdc():
    target = ASSETS_DIR / "RccDeckyCompanion"
    if target.exists():
        return
    banner("Compiling RccDeckyCompanion")
    # The plugin pins pnpm 9, which walks up to the repository's pnpm-workspace.yaml and fails with
    # "packages field missing or empty". A workspace file of its own keeps it standalone while building.
    workspace = RCCDC_DIR / "pnpm-workspace.yaml"
    created = not workspace.exists()
    if created:
        workspace.write_text("packages:\n  - .\n", encoding="utf-8")
    try:
        run(["./cli/decky.py", "build"], cwd=RCCDC_DIR)
    finally:
        if created:
            workspace.unlink(missing_ok=True)
    shutil.copytree(RCCDC_DIR / "out/RccDeckyCompanion", target, dirs_exist_ok=True)


def assets():
    """Everything the app loads from build/assets (/usr/share/rog-perf-tuner once installed)."""
    build_rccdc()
    shutil.copytree(ROOT / "resources/icons", ASSETS_DIR / "icons", dirs_exist_ok=True)
    shutil.copy(ROOT / "resources/suggestions.yaml", ASSETS_DIR / "suggestions.yaml")
    shutil.copy(ROOT / "resources/dev-mode.sh", ASSETS_DIR / "dev-mode.sh")
    (ASSETS_DIR / "dev-mode.sh").chmod(0o755)
    # Left by the versions that bundled OpenRGB
    shutil.rmtree(ASSETS_DIR / "OpenRGB", ignore_errors=True)


# ---------------- licenses ----------------


def output(cmd, cwd=None):
    return json.loads(subprocess.check_output(cmd, cwd=cwd, text=True))


def rust_packages():
    """Crates linked into the binary: (name, version, license, url, folder)."""
    target = "x86_64-unknown-linux-gnu"
    meta = output(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", target], cwd=ROOT / "src-tauri"
    )
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    pending, seen = [meta["resolve"]["root"]], set()
    while pending:
        node = pending.pop()
        if node not in seen:
            seen.add(node)
            # Neither the build nor the dev dependencies
            pending += [d["pkg"] for d in nodes[node]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    for p in meta["packages"]:
        # The ones without source are ours
        if p["id"] in seen and p["source"]:
            yield p["name"], p["version"], p["license"], p["repository"], Path(p["manifest_path"]).parent


def npm_package(folder):
    data = json.loads((folder / "package.json").read_text(encoding="utf-8"))
    repo = data.get("repository") or ""
    url = repo.get("url") if isinstance(repo, dict) else repo
    return data["name"], data["version"], data.get("license"), url or data.get("homepage"), folder


def frontend_packages():
    for packages in output(["pnpm", "licenses", "list", "--prod", "--json"]).values():
        for p in packages:
            yield from (npm_package(Path(folder)) for folder in p["paths"])


def decky_packages():
    """Packages bundled in the Decky plugin, taken from its source map."""
    sources = json.loads((ASSETS_DIR / "RccDeckyCompanion/dist/index.js.map").read_text(encoding="utf-8"))["sources"]
    names = {m[1] for s in sources if (m := re.search(r".*node_modules/((?:@[^/]+/)?[^/]+)/", s))}
    for name in names:
        yield npm_package(RCCDC_DIR / "node_modules" / name)


def licenses():
    """Notices of everything distributed in the package, as their licenses require."""
    packages = {}
    for p in [*rust_packages(), *frontend_packages(), *decky_packages()]:
        packages[p[:2]] = p

    # Most of them share the same text
    summary, texts = [], {}
    for (name, version), (_, _, spdx, url, folder) in sorted(packages.items()):
        if not spdx:
            sys.exit(f"{name} {version} has no license")
        summary.append(f"{name} {version}: {spdx} ({url or 'no repository'})")
        for file in sorted(folder.iterdir()):
            if file.is_file() and re.match(r"(un)?licen[sc]e|copying|notice|copyright", file.name, re.I):
                text = file.read_text(encoding="utf-8", errors="replace").strip()
                texts.setdefault(text, []).append(f"{name} {version}")

    line = "=" * 80
    out = ["Third-party software distributed with RogPerfTuner", "", *summary]
    for text, users in texts.items():
        out += ["", line, ", ".join(dict.fromkeys(users)), line, "", text]
    LICENSES_FILE.parent.mkdir(exist_ok=True)
    LICENSES_FILE.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"Licenses of {len(summary)} packages written to {LICENSES_FILE.relative_to(ROOT)}")


# ---------------- clean ----------------


def clean():
    banner("Cleaning workspace")
    for d in ["build", "dist", "node_modules", "src-tauri/target", "rog-rgb/target"]:
        shutil.rmtree(ROOT / d, ignore_errors=True)
    # Only if the submodule is initialized: otherwise git would act on the main repository
    if (RCCDC_DIR / ".git").exists():
        run(["git", "reset", "--hard"], cwd=RCCDC_DIR)


# ---------------- versioning ----------------


def get_version():
    content = (ROOT / "src-tauri/Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^version\s*=\s*"([^"]+)"', content, re.M).group(1)


def increase_version():
    major, minor, patch_v = map(int, get_version().split("."))
    new = f"{major}.{minor}.{patch_v + 1}"

    cargo = ROOT / "src-tauri/Cargo.toml"
    content = cargo.read_text(encoding="utf-8")
    content = re.sub(r'^version\s*=\s*"[^"]+"', f'version = "{new}"', content, count=1, flags=re.M)
    cargo.write_text(content, encoding="utf-8")
    for file in [ROOT / "package.json", ROOT / "src-tauri/tauri.conf.json"]:
        data = json.loads(file.read_text(encoding="utf-8"))
        data["version"] = new
        file.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(f"Version {new}")


# ---------------- install ----------------


def install():
    """Builds and installs a git package from the local working copy."""
    clean()
    os.environ["GIT_RELEASE"] = "1"
    run(["make", "release"])

    pkgbuild = ROOT / "dist/PKGBUILD"
    with pkgbuild.open("a", encoding="utf-8") as f:
        f.write("\nprepare() {\n")
        f.write('    rm -Rf "$srcdir/RogPerfTuner/*"\n')
        excludes = "--exclude='dist' --exclude='node_modules' --exclude='target'"
        f.write(f'    rsync -a {excludes} {ROOT}/ "$srcdir/RogPerfTuner/"\n')
        f.write("}\n")

    run(["makepkg", "-si"], cwd=ROOT / "dist")


COMMANDS = {
    "assets": assets,
    "clean": clean,
    "increase_version": increase_version,
    "install": install,
    "licenses": licenses,
    "version": lambda: print(get_version()),
}

if __name__ == "__main__":
    for name in sys.argv[1:] or ["assets"]:
        if name not in COMMANDS:
            print(f"Unknown command: {name}. Available: {' '.join(COMMANDS)}", file=sys.stderr)
            sys.exit(1)
        try:
            COMMANDS[name]()
        except subprocess.CalledProcessError as e:
            print(e, file=sys.stderr)
            sys.exit(e.returncode)
