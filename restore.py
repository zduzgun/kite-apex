"""Restore the measured Apex+ source out of tree from four user-supplied files."""
from pathlib import Path
import argparse
import hashlib
import json
import struct

ROOT = Path(__file__).resolve().parent
TABLE = "vendor/apex_ga/src/mmff_params_tables.rs"
PARAMS = "mmff94-rdkit-2025.09.4.json"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def entries(filename):
    files = {}
    for line in (ROOT / filename).read_text(encoding="utf-8").splitlines():
        value, path = line.split("  ", 1)
        if Path(path).is_absolute() or Path(path).drive or ".." in Path(path).parts or path in files:
            raise ValueError("Invalid manifest path " + path)
        files[path] = value
    return files


def checked(path, expected):
    data = path.read_bytes()
    if digest(data) != expected:
        raise ValueError("SHA-256 mismatch for " + path.name)
    return data


def tables(data):
    """Use the original source formatting, including exact round-trip f64 values."""
    obj = json.loads(data)
    def prop(p):
        fields = ("atno", "crd", "val", "pilp", "mltb", "arom", "linh", "sbmb")
        return "MmffProp { " + ", ".join(f"{k}: {p[k]}" for k in fields) + " }"
    def indexed(items, render):
        def some(v):
            return "None" if v is None else "Some(" + render(v) + ")"
        return "\n".join(f"    {some(v)}, // {i}" for i, v in enumerate(items))
    def triple(nums):
        return [struct.unpack("<d", struct.pack("<Q", n))[0] for n in nums]
    slots = {
        "AROM": "    " + ", ".join(map(str, obj["aromatic"])) + ",",
        "DEF": indexed(obj["definitions"], str),
        "PROP": indexed(obj["properties"], prop),
        "TOR": "\n".join(f"    ({key}, {triple(values)})," for key, values in obj["torsions"]),
    }
    text = (ROOT / (TABLE + ".in")).read_text(encoding="utf-8")
    for name, content in slots.items():
        text = text.replace("@@" + name + "@@", content)
    return text.encode("utf-8")


def restore(models, destination):
    destination = destination.resolve()
    if ROOT in (destination, *destination.parents) or destination.exists():
        raise ValueError("Use a new directory outside this checkout")
    supplied = {key: checked(models / key, expected)
                for key, expected in entries("BUILD-DATA.sha256").items()}
    files = {}
    for key, expected in entries("CONTROL.sha256").items():
        if key == TABLE:
            data = tables(supplied[PARAMS])
        elif key.endswith(".onnx"):
            data = supplied[Path(key).name]
        else:
            src = "history/original-readme.md" if key == "README.md" else key
            data = checked(ROOT / src, expected)
        if digest(data) != expected:
            raise ValueError("Reference mismatch for " + key)
        files[key] = data
    if len(files) != 192:
        raise ValueError("Incomplete reference manifest")
    destination.mkdir(parents=True, exist_ok=False)
    for key, data in files.items():
        target = destination / key
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    print(f"{len(files)} files verified and restored to {destination}")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("models", type=Path)
    cli.add_argument("destination", type=Path)
    args = cli.parse_args()
    try:
        restore(args.models, args.destination)
    except (OSError, KeyError, ValueError) as exc:
        cli.error(str(exc))
