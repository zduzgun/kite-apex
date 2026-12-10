"""Fixed-pose evaluation backend for the experimental Apex Affinity build."""
import argparse
import csv
import hashlib
import io
import json
import math
import os
from pathlib import Path
import struct
import sys
import time

started = time.perf_counter()
import torch
from pytorch_lightning import seed_everything
from boltz.data.types import Manifest, Record
from boltzina.data.module.inferencev2 import Boltz2InferenceDataModule, collate
from boltzina.model.models.boltz2 import Boltz2


def embedded(executable, gpu):
    with executable.open("rb") as f:
        f.seek(-48, os.SEEK_END)
        size, digest, tag = struct.unpack("<Q32s8s", f.read(48))
        if tag != b"KITEAFF1" or size <= 0 or size > f.tell() - 48:
            raise ValueError("invalid Apex Affinity model section")
        f.seek(-48 - size, os.SEEK_END)
        raw = f.read(size)
    if hashlib.sha256(raw).digest() != digest:
        raise ValueError("embedded model SHA-256 mismatch")
    payload = torch.load(io.BytesIO(raw), weights_only=True, map_location="cpu")
    del raw
    if payload["format"] != 1:
        raise ValueError("unsupported embedded model version")
    conf = json.loads(payload["config"])
    conf["use_kernels"] = gpu
    m = Boltz2(**conf).eval()
    m.confidence_prediction = False
    m.setup("predict")
    for name in ("confidence_module", "diffusion_conditioning", "structure_module"):
        delattr(m, name)
    m.load_state_dict(payload["state"], strict=True)
    if not m.skip_run_structure or m.affinity_mw_correction or not m.affinity_ensemble or m.predict_args["recycling_steps"] != 5:
        raise ValueError("incompatible fixed-pose model settings")
    return m, digest.hex()


def main():
    ap = argparse.ArgumentParser(prog="kite-affinity score")
    ap.add_argument("dataset", type=Path, help="prepared fixed-pose dataset with apex/, records/ and msa/")
    group = ap.add_mutually_exclusive_group(required=True)
    group.add_argument("--case", action="append", help="registered pose ID; repeat for a batch")
    group.add_argument("--case-list", type=Path, help="one registered pose ID per line")
    ap.add_argument("--device", choices=["auto", "cpu", "cuda"], default="auto")
    ap.add_argument("--output-dir", type=Path, help="save one JSON result per case")
    ap.add_argument("--warmup", action="store_true", help="run one untimed pose before measurement")
    args = ap.parse_args()
    cases = args.case or args.case_list.read_text().splitlines()
    if not cases or len(set(cases)) != len(cases) or not all(x and x.isascii() and x.replace("-","").replace("_","").isalnum() for x in cases):
        ap.error("expected unique valid case IDs")
    base = args.dataset
    device = torch.device("cuda" if args.device == "auto" and torch.cuda.is_available() else
                          "cpu" if args.device == "auto" else args.device)
    gpu = device.type == "cuda"
    if gpu and not torch.cuda.is_available():
        ap.error("CUDA was requested but is unavailable")
    sync = torch.cuda.synchronize if gpu else lambda: None
    seed_everything(20261201, verbose=False)
    load_start = time.perf_counter()
    model, weights_hash = embedded(Path(os.environ["KITE_AFFINITY_EXECUTABLE"]), gpu)
    model.to(device)
    sync()
    load_seconds = time.perf_counter() - load_start
    cache = Path(os.environ["BOLTZ_CACHE"]) / "mols"
    if not cache.is_dir():
        ap.error("BOLTZ_CACHE must contain the chemical-component dictionary mols/")
    records = [Record.load(base/"records"/(c+".json")) for c in cases]
    dm = Boltz2InferenceDataModule(manifest=Manifest(records=records), target_dir=base/"apex", msa_dir=base/"msa",
        mol_dir=cache, num_workers=0, constraints_dir=base/"constraints", extra_mols_dir=base/"mols",
        override_method="other", affinity=True)
    ds = dm.predict_dataset()
    indices = {records[i].id: pos for pos,i in enumerate(ds.valid_indices)}
    if set(indices) != set(cases):
        raise ValueError("prepared cases failed the Boltz input checks")
    start_ready = time.perf_counter() - started

    def score(case):
        seed_everything(20261201, verbose=False)
        if gpu:
            torch.cuda.reset_peak_memory_stats()
        sync()
        begin = time.perf_counter()
        b = dm.transfer_batch_to_device(collate([ds[indices[case]]]), device, 0)
        if b["record"][0].id != case:
            raise ValueError("case identity mismatch")
        sync()
        forward = time.perf_counter()
        with torch.inference_mode(), torch.autocast("cuda", dtype=torch.bfloat16, enabled=gpu):
            prediction = model.predict_step(b, 0)
        h1, h2, mean = (float(prediction[k].item()) for k in
                        ("affinity_pred_value1", "affinity_pred_value2", "affinity_pred_value"))
        sync()
        end = time.perf_counter()
        if not all(math.isfinite(v) for v in (h1,h2,mean)) or not math.isclose(mean,(h1+h2)/2,abs_tol=1e-5):
            raise ValueError("invalid regression heads")
        geom = base/"apex"/case/("pre_affinity_"+case+".npz")
        rss_mib = None
        if sys.platform.startswith("linux"):
            import resource
            rss_mib = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024
        return dict(edition="KITE Apex Affinity",backend="Boltzina/PyTorch experimental",case=case,
            prepared_pose_sha256=hashlib.sha256(geom.read_bytes()).hexdigest(),model_sha256=weights_hash,
            device=torch.cuda.get_device_name() if gpu else "CPU",torch=str(torch.__version__),
            head1=h1,head2=h2,affinity_pred_value=mean,ranking_score=-mean,
            warmup_requested=args.warmup,prepare_plus_forward_s=end-begin,forward_s=end-forward,
            model_load_s=load_seconds,startup_to_ready_s=start_ready,
            peak_allocated_gpu_mib=torch.cuda.max_memory_allocated()/2**20 if gpu else None,
            peak_reserved_gpu_mib=torch.cuda.max_memory_reserved()/2**20 if gpu else None,
            process_peak_rss_mib=rss_mib)

    if args.warmup:
        score(cases[0])
    if args.output_dir:
        args.output_dir.mkdir(parents=True, exist_ok=True)
    for case in cases:
        result = score(case)
        line = json.dumps(result, allow_nan=False)
        if args.output_dir:
            target = args.output_dir/(case+".json")
            tmp = target.with_suffix(f".{os.getpid()}.tmp")
            tmp.write_text(line+"\n")
            tmp.replace(target)
        print(line, flush=True)


if __name__ == "__main__":
    main()
