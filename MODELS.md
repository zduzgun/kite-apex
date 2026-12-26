# External GNINA model preparation

KITE uses the three fixed GNINA v1.3.3 models below. Obtain the upstream
TorchScript files under the terms applicable to your use. The matching source and patch contain no trained weights.
The private standalone-cpu executable embeds the three converted files. The listed source files
were checked against the original GNINA model bytes.

| Upstream TorchScript | Local input name | TorchScript SHA-256 | Required ONNX SHA-256 |
| --- | --- | --- | --- |
| [dense_1.3.pt](https://github.com/gnina/gnina/blob/6fe1ce2bb9c35c8067de9f49bb9169857dfbad70/gninasrc/lib/models/dense_1.3.pt) | dense_1_3.pt | 2fc61b1f75d5d79b0874d3f3fdb15c7eb2806e09e22f22d83b4f38ec6787d7b3 | ab730f132c61cf762945305af797b019eaa7af073202f3ea6c329ad0a6f1e6b1 |
| [dense_1.3_PT_KD_3.pt](https://github.com/gnina/gnina/blob/6fe1ce2bb9c35c8067de9f49bb9169857dfbad70/gninasrc/lib/models/dense_1.3_PT_KD_3.pt) | dense_1_3_PT_KD_3.pt | 87480e37828480b4c0a3eda41d5ca82e9a8f9e3ad48cbbfe83807f67a6046bc7 | eec7cc4ae2c9634b7e84fd79d80f8f539e8cff4ddb1f5980009a26407a380209 |
| [crossdock_default2018_KD_4.pt](https://github.com/gnina/gnina/blob/6fe1ce2bb9c35c8067de9f49bb9169857dfbad70/gninasrc/lib/models/crossdock_default2018_KD_4.pt) | crossdock_default2018_KD_4.pt | 9f125b93875c78540558d9909e961e0dce1a38ff35feda5cdf3bb4e09686f68e | 0fe69f43804d915df36d705808ee5960f92d12d7d147e5d421ed7599063a77c0 |

1. Store the three files in a local input directory and use the local
   input names from the table. Use the raw copies from the pinned GNINA commit.
2. In the conversion environment, run
   `python tools/export_onnx_logits.py input-directory models`. The reference
   conversion used PyTorch 2.14.1+cu130 and CPU inference. Model input hashes
   are checked before conversion.
3. Check the output SHA-256 values. The required filenames are the local
   input names without `.pt`, followed by `.logits.opset17.onnx`. Place
   them in the executable's adjacent `models` directory or point
   `KITE_CNN_MODEL_DIR` at the directory.
4. Run `kite doctor --device cpu` to verify loading and CPU inference.

Conversion uses ONNX opset 17 and retains the pose logits before
LogSoftmax and the affinity output. The Rust loader requires the exact
output hashes in the table. Other conversion environments can
produce different bytes even when their predictions agree.

## Local MMFF94 input for the Metal branch

Place a local copy of [RDKit Release_2025_09_4 Params.cpp](https://raw.githubusercontent.com/rdkit/rdkit/Release_2025_09_4/Code/ForceField/MMFF/Params.cpp) in the repository root. The preparation tool checks the source hash. It only creates a new output file.

```bash
mkdir -p models
python3 tools/prepare_mmff94_data.py Params.cpp models/mmff94-rdkit-2025.09.4.json
shasum -a 256 models/mmff94-rdkit-2025.09.4.json
```

Expected JSON SHA-256 is `f549dac8d5b20d2358beee200139b074f669bc24c494c3ecdd86996b6b48d29f`. The GNINA files and this JSON can remain external. The additional KITE2 weights belong to the separate generator described in [METAL.md](METAL.md).
