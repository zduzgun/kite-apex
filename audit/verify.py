"""Check a clean study tag or source export without network access. Python 3.11+."""
from pathlib import Path
import argparse
import csv
import hashlib
import json
import subprocess
import sys
import tempfile
import tomllib

root = Path(__file__).resolve().parents[1]


def check(condition, message):
    if not condition:
        raise ValueError(str(message))


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def manifest(name, base):
    entries = {}
    for line in (root / name).read_text(encoding="utf-8").splitlines():
        sha, path = line.split("  ", 1)
        check(not Path(path).is_absolute() and not Path(path).drive and
              ".." not in Path(path).parts and path not in entries, path)
        entries[path] = sha
        if base is not None:
            check(digest(base / path) == sha, "Bad digest for " + path)
    print(name, len(entries), "verified" if base else "listed")
    return entries


def registry():
    with (root / "audit/cargo.csv").open(encoding="utf-8", newline="") as fh:
        rows = list(csv.DictReader(fh))
    catalog = {(row["package"], row["version"]): row for row in rows}
    locked = {(p["name"], p["version"]): p["checksum"]
              for p in tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
              if "source" in p}
    check(len(rows) == len(catalog) and locked.keys() == catalog.keys(), "Cargo inventory differs")
    for key, row in catalog.items():
        check(locked[key] == row["crate_sha256"] and row["license_expression"], key)
        check(any(f.is_file() and f.stat().st_size for f in (root / row["notices"]).iterdir()), key)
    print(len(rows), "locked registry entries with license records")


def run():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--models", type=Path, help="directory with the three ONNXs and MMFF94 JSON")
    cli.add_argument("--bin-dir", type=Path, help="directory containing measured kite-apex and kite-control")
    args = cli.parse_args()
    ver = json.loads((root / "audit/versions.json").read_bytes())
    pkg = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    is_plus = (root / "CONTROL.sha256").exists()
    check(pkg["version"] == ver["plus_version" if is_plus else "standard_version"], "version mismatch")
    print(pkg["version"])
    manifest("audit/files.sha256", root)
    registry()
    manifest("BUILD-DATA.sha256", args.models)
    if args.bin_dir:
        for name, sha in ver["mn5"].items():
            check(digest(args.bin_dir / name) == sha, "Wrong executable " + name)
        print("Both MN5 executable digests verified")
    with tempfile.TemporaryDirectory(prefix="kite-v7-") as tmp:
        out = Path(tmp) / "tree"
        if is_plus:
            expected = manifest("CONTROL.sha256", None)
            check(len(expected) == 192, "control source inventory")
            for path, sha in expected.items():
                if path.endswith((".onnx", "/mmff_params_tables.rs")):
                    continue
                f = root / ("history/original-readme.md" if path == "README.md" else path)
                check(digest(f) == sha, path)
            if args.models:
                subprocess.run([sys.executable, str(root / "restore.py"), str(args.models), str(out)], check=True)
                manifest("CONTROL.sha256", out)
            else:
                print("Local data absent. Generated table and weight reconstruction skipped.")
        else:
            manifest("SOURCE.sha256", root)
            subprocess.run([sys.executable, str(root / "replay/materialize.py"), "matrix", str(out)], check=True)
            manifest("replay/matrix.sha256", out)
    print("Source checks passed. No compilation or docking performed.")


if __name__ == "__main__":
    try:
        run()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as exc:
        raise SystemExit(f"Verification failed: {exc}")
