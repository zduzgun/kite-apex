"""Pack a trusted plain PyTorch state dict for the developer parity probe."""
import argparse
from pathlib import Path

import torch


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("state_dict", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    state = torch.load(args.state_dict, weights_only=True, map_location="cpu")
    data = bytearray(b"KITEH01\x00")
    for head in (1, 2):
        prefix = f"affinity_module{head}.affinity_heads."
        for name, sizes in [
            ("affinity_out_mlp.0", (128, 128)), ("affinity_out_mlp.2", (384, 128)),
            ("to_affinity_pred_value.0", (384, 384)), ("to_affinity_pred_value.2", (384, 384)),
            ("to_affinity_pred_value.4", (1, 384)),
        ]:
            for suffix, shape in [("weight", sizes), ("bias", (sizes[0],))]:
                tensor = state[prefix + name + "." + suffix]
                if tuple(tensor.shape) != shape or not torch.isfinite(tensor).all():
                    raise ValueError(f"invalid tensor {prefix}{name}.{suffix}")
                data.extend(tensor.detach().half().numpy().astype("<f2", copy=False).tobytes())
    with args.output.open("xb") as output:
        output.write(data)


if __name__ == "__main__":
    main()
