"""Create an isolated edition build tree from the verified standalone.4 source."""
import argparse
import hashlib
from pathlib import Path
import shutil

HERE = Path(__file__).resolve().parent
STANDALONE_TREE = "1ac70a0de2b07e9573d41e0b924839ba15e9208758a855f4a8d7c2779da7745a"


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path)
    p.add_argument("new_build_tree", type=Path)
    args = p.parse_args()
    root = args.source
    files = sorted((item.relative_to(root).as_posix(), item) for item in root.rglob("*") if item.is_file())
    h = hashlib.sha256()
    for name, item in files:
        with item.open("rb") as fp:
            digest = hashlib.file_digest(fp, "sha256").hexdigest()
        h.update(f"{digest}  ./{name}\n".encode())
    if h.hexdigest() != STANDALONE_TREE:
        raise ValueError("unexpected standalone.4 source fingerprint")
    dest = args.new_build_tree
    shutil.copytree(root, dest)
    src = dest/"src"/"main.rs"
    data = src.read_text()
    marker = "fn main() -> ExitCode {\n    let args: Vec<_> = env::args_os().skip(1).collect();"
    if data.count(marker) != 1:
        raise ValueError("unexpected CLI entry point")
    entry = '''
    if args.first().and_then(|v| v.to_str()) == Some("score") {
        return affinity_score(&args[1..]);
    }
    if args.is_empty() || matches!(args[0].to_str(), Some("-h" | "--help" | "-V" | "--version" | "version")) {
        println!("KITE Apex Affinity (experimental) | kite-affinity score --help");
    }
'''
    src.write_text(data.replace(marker, 'include!("affinity_entry.rs");\n\n' + marker + entry))
    for file in ("affinity_entry.rs", "score_fixed.py"):
        shutil.copyfile(HERE/file, dest/"src"/file)


if __name__ == "__main__":
    main()
