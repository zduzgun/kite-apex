"""Run the shipped 5V8O case on CPU and Metal. Requires a real Apple GPU."""

import argparse
from collections import Counter
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
SEED = 20261201
MODELS = ["dense_1_3", "dense_1_3_PT_KD_3", "crossdock_default2018_KD_4"]


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def inputs(folder):
    with ZipFile(ROOT / "examples/archives/KITE-Apex-example-5V8O.zip") as z:
        prefix = "examples/5v8o/"
        hashes = {file: digest for digest, file in (
            row.split() for row in z.read(prefix + "SHA256SUMS").decode().splitlines()
        )}
        for name in ["config.txt", "receptor.pdb", "ligand.sdf"]:
            data = z.read(prefix + name)
            require(hashlib.sha256(data).hexdigest() == hashes[name], name)
            (folder / name).write_bytes(data)


def dock(folder, exe, mode, device, launcher):
    dest = folder / (mode + "-" + device)
    args = [exe, "dock", "--mode", mode, "--device", device, "--resources", "100",
            "--output-poses", "all"]
    if mode == "apex+":
        args += ["--kite2", launcher]
    args += ["receptor.pdb", "ligand.sdf", "config.txt", dest]
    env = {k: v for k, v in os.environ.items() if not k.startswith("KITE3_")}
    env["KITE3_BENCH_SEED"] = str(SEED)
    proc = subprocess.run(args, cwd=folder, env=env, capture_output=True, text=True)
    require(proc.returncode == 0, proc.stderr + proc.stdout)
    meta = json.loads((dest / "run.json").read_text())
    require(meta["status"] == "complete" and meta["seed"] == SEED, "invalid run")
    require(meta["profile"] == meta["requested_profile"] == mode, "unexpected fallback")
    require(meta["models"] == MODELS, "ensemble changed")
    pre = meta["search_budget"]["gnina"]["cnn_preselection"]
    require(meta["cnn_device"] == pre["device"] == device, "wrong CNN backend")
    if mode == "apex+":
        k2 = json.loads((dest / "kite2_result.json").read_text())
        require(k2["status"] == "ok" and k2["scoring"] == "disabled" and
                k2["seed"] == SEED and "Metal" in k2["device"] and
                k2["exported_pose_count"] == meta["pool_pose_counts_by_engine"]["kite2"] > 0,
                "KITE2 Metal pose generation failed")
    ranked = meta["ranked_poses"]
    records = (dest / "poses.sdf").read_text().split("$$$$\n")
    require(not records.pop().strip(), "truncated SDF")
    require(len(records) == len(ranked) == meta["scored_pose_count"] ==
            meta["exported_pose_count"] > 0, "incomplete pool")
    require(Counter(x["source_engine"] for x in ranked) == meta["pool_pose_counts_by_engine"],
            "pool count mismatch")
    require(all("M  END" in x for x in records), "missing SDF terminator")
    geom = [x.split("M  END", 1)[0].splitlines()[3:] for x in records]
    return ranked, geom, (dest / "complex_top1.pdb").read_bytes()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kite", type=Path)
    parser.add_argument("--kite2", type=Path, help="also test the external Metal generator")
    opts = parser.parse_args()
    exe = opts.kite.resolve(strict=True)
    launcher = opts.kite2.resolve(strict=True) if opts.kite2 else None
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)
        inputs(folder)
        for mode in (["apex", "apex+"] if launcher else ["apex"]):
            cpu, geom, pdb = dock(folder, exe, mode, "cpu", launcher)
            gpu, other, top = dock(folder, exe, mode, "metal", launcher)
            require(geom == other and pdb == top, mode + " geometry or Top1 differs")
            keys = ("source_engine", "engine_rank", "pool_index")
            require(all(a[key] == b[key] for a, b in zip(cpu, gpu) for key in keys),
                    mode + " ranking changed")
            result = {"mode": mode, "seed": SEED, "poses": len(cpu)}
            for field, limit in [("model_scores", 1e-4), ("model_affinities_pk", 1e-3)]:
                diffs = [abs(a[field][k] - b[field][k]) for a, b in zip(cpu, gpu) for k in MODELS]
                require(all(math.isfinite(x) and x <= limit for x in diffs),
                        mode + " excess deviation in " + field)
                result["max_abs_" + field] = max(diffs)
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
