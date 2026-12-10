"""Build a local test executable with an embedded, weights-only inference bundle."""
import argparse
import hashlib
import inspect
import json
import os
from pathlib import Path
import shutil
import struct
import tempfile

import torch
from boltzina.affinity.predict_affinity import load_boltz2_model


def encode_options(obj):
    if isinstance(obj, dict) or hasattr(obj, "items"):
        return {str(k): encode_options(v) for k, v in obj.items()}
    if isinstance(obj, (list, tuple)):
        return [encode_options(v) for v in obj]
    if obj is None or isinstance(obj, (int, float, str, bool)):
        return obj
    raise TypeError(f"unsupported configuration type {type(obj)}")


def bundle(path):
    m = load_boltz2_model(skip_run_structure=True, confidence_prediction=False,
                          subsample_msa=False, use_kernels=False).eval()
    excluded = ("confidence_module", "diffusion_conditioning", "structure_module")
    options = {k: m.hparams.get(k) for k in inspect.signature(type(m).__init__).parameters
               if k in m.hparams and k != "validators"}
    options = encode_options(options)
    for attr in excluded:
        delattr(m, attr)
    state = {k: (v.half() if v.is_floating_point() else v) for k,v in m.state_dict().items()}
    torch.save({"format": 1, "config": json.dumps(options, allow_nan=False), "state": state}, path)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("core", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("weights", type=Path)
    args = p.parse_args()
    if not args.weights.is_file():
        bundle(args.weights)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    tmp = None
    try:
        with tempfile.NamedTemporaryFile(dir=args.output.parent, delete=False) as out:
            tmp = Path(out.name)
            with args.core.open("rb") as core, args.weights.open("rb") as payload:
                shutil.copyfileobj(core, out)
                digest = hashlib.file_digest(payload, "sha256").digest()
                payload.seek(0)
                shutil.copyfileobj(payload, out)
                out.write(struct.pack("<Q", args.weights.stat().st_size) + digest + b"KITEAFF1")
            out.flush()
            os.fsync(out.fileno())
        tmp.chmod(0o755)
        tmp.replace(args.output)
    finally:
        if tmp is not None:
            tmp.unlink(missing_ok=True)
    print(json.dumps({"file": str(args.output), "bytes": args.output.stat().st_size,
                      "model_sha256": digest.hex(), "weights_bytes": args.weights.stat().st_size}))


if __name__ == "__main__":
    main()
