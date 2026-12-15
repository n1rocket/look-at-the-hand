"""Bundle the license notices shipped with the active native dependency graph."""
import json
from pathlib import Path
import subprocess
import sys


def cargo(*args):
    return subprocess.check_output(["cargo", *args], text=True, encoding="utf-8")


def notices(targets):
    crates = {}
    for target in targets or [None]:
        arg = ["--target", target] if target else []
        packages = cargo("tree", "--locked", "--edges", "normal", "--prefix", "none",
                         "--format", "{p}", *arg).splitlines()
        active = {tuple(p.split()[:2]) for p in packages}
        meta = cargo("metadata", "--locked", "--format-version", "1",
                     *(["--filter-platform", target] if target else []))
        for package in json.loads(meta)["packages"]:
            key = (package["name"], "v" + package["version"])
            if package["source"] and key in active:
                crates[key] = package

    print("Look at the Hand | Third-party Rust dependencies")
    print("Slint is used under the Slint Royalty-free License 2.0.")
    print("See Slint-LICENSE.md and Inter-LICENSE.txt in this distribution.\n")
    for key, package in sorted(crates.items()):
        print("=" * 72)
        print(*key, package["license"] or "See license file")
        print("https://crates.io/crates/" + package["name"] + "/" + package["version"])
        path = Path(package["manifest_path"]).parent
        files = [f for f in path.iterdir()
                 if f.name.lower().startswith(("licence", "license", "copying", "notice", "copyright"))]
        if package["license_file"]:
            files.append(path / package["license_file"])
        for f in sorted(set(files)):
            if f.is_file() and f.suffix not in (".rs", ".toml"):
                print(f.read_text(encoding="utf-8", errors="replace"))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    notices(sys.argv[1:])
