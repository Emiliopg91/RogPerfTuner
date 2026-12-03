# pylint: disable=missing-function-docstring
"""Project tasks called from the Makefile: bundled assets, versioning and local install."""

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
