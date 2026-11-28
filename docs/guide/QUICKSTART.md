# KITE Apex 1.0.0-alpha.4 quickstart

Use the Windows x86-64 ZIP in PowerShell or the Linux x86-64 ZIP in a Linux shell. Verify the archive against the release's `SHA256SUMS`, extract it into its own folder and open a terminal there. On Linux, run `chmod +x ./kite` if the extraction tool drops the executable bit.

| PowerShell | Linux |
| --- | --- |
| `Get-FileHash -Algorithm SHA256 .\KITE-Apex-1.0.0-alpha.4-windows-x86_64.zip` | `sha256sum -c --ignore-missing SHA256SUMS` |
| `.\kite.exe profiles` | `./kite profiles` |

Keep the executable and its `tools` folder together. The executable looks for `models` beside itself. Use absolute paths in `KITE_CNN_MODEL_DIR` and `KITE_MMFF94_DATA` if you keep the prepared files elsewhere. The first variable names a directory and the second names the MMFF94 JSON file itself.

## 1. Prepare the four local data files once

Every profile uses KITE-GA and the three-model CNN ensemble. Prepare the files for Hop, Cruise, Soar or Apex before your first docking run.

1. Obtain the pinned RDKit parameter source and the three GNINA TorchScript files under the terms applicable to your use. Save the RDKit input as `Params.cpp`. Save the GNINA inputs in `input-models` using the local filenames in your package's `MODELS.md`. [RDKit Release_2025_09_4 Params.cpp](https://raw.githubusercontent.com/rdkit/rdkit/Release_2025_09_4/Code/ForceField/MMFF/Params.cpp)
2. Create the `models` folder beside the executable and run the MMFF94 converter with Python 3. The pinned input SHA-256 is `91af3ffd45515712bb787d2c14c4a1c890367fc15e1a71b1d1782a60a0e34b7f`. The generated JSON SHA-256 is `f549dac8d5b20d2358beee200139b074f669bc24c494c3ecdd86996b6b48d29f`.
3. Run the model converter in a Python environment with NumPy and PyTorch. The reference conversion used PyTorch `2.14.1+cu130` on CPU. You can convert on the reference Linux environment and use the same output bytes on Windows. Check all three ONNX hashes against `MODELS.md` before moving the files into the runtime's `models` folder. The converters check their source hashes. KITE rejects generated files whose hashes differ from the reference. [Official PyTorch cu130 wheel index](https://download.pytorch.org/whl/cu130/torch/)

**PowerShell**

```powershell
New-Item -ItemType Directory -Path .\models -Force
python .\tools\prepare_mmff94_data.py .\Params.cpp .\models\mmff94-rdkit-2025.09.4.json
python .\tools\export_onnx_logits.py .\input-models .\models
Get-FileHash -Algorithm SHA256 -Path .\models\*.onnx
.\kite.exe doctor --device cpu
```

**Linux**

```bash
mkdir -p models
python3 tools/prepare_mmff94_data.py Params.cpp models/mmff94-rdkit-2025.09.4.json
python3 tools/export_onnx_logits.py input-models models
sha256sum models/*.onnx
./kite doctor --device cpu
```

`doctor` runs inference with all three CNNs on a synthetic grid. Its success confirms CPU CNN availability. The MMFF94 file is checked before docking starts. The runtime needs the prepared files for subsequent docking runs. Python is used during preparation.

## 2. Run the example

Extract [KITE-Apex-example-5V8O.zip](../../examples/archives/KITE-Apex-example-5V8O.zip) into the folder with the executable. The archive creates `examples/5v8o`. Use a new output directory for every run.

**PowerShell**

```powershell
.\kite.exe dock --mode hop --device cpu .\examples\5v8o\receptor.pdb .\examples\5v8o\ligand.sdf .\examples\5v8o\config.txt .\example-results
```

**Linux**

```bash
./kite dock --mode hop --device cpu examples/5v8o/receptor.pdb examples/5v8o/ligand.sdf examples/5v8o/config.txt example-results
```

The local Windows and Linux CPU runs each scored and exported nine poses. Look for `results.csv`, `poses.sdf`, `complex_top1.pdb`, `run.json`, `results.txt` and `CITATIONS.txt` in `example-results`. The example exercises the workflow with deposited structure data.

## 3. Dock into your own known pocket

Supply a receptor PDB, an SDF with one 3D ligand record and no explicit hydrogen atoms, and a JSON with the box center and full side lengths in Å. Keep the box center in the receptor's coordinate frame. For example, the 5V8O box is:

```json
{"center_A": [44.204, 3.964, -19.684], "size_A": [20, 20, 20]}
```

Set the center and dimensions for your own pocket. Choose a profile and use a new output folder.

| Profile | Search engines |
| --- | --- |
| Hop | KITE-GA |
| Cruise (default) | QVina2 and KITE-GA |
| Soar | QVina2, GNINA and KITE-GA |
| Apex | KITE3, QVina2, GNINA and KITE-GA |

```powershell
.\kite.exe dock --mode cruise --device cpu receptor.pdb ligand.sdf box.json results
```

```bash
./kite dock --mode cruise --device cpu receptor.pdb ligand.sdf box.json results
```

The default export is up to ten ranked poses. Use `--output-poses all` to export the full ranked pool. Use `--device auto` to let KITE select the CNN backend. CUDA requires a compatible driver and ONNX Runtime. Keep `--device cpu` for the CPU workflow shown here.

| Diagnostic | Check |
| --- | --- |
| `Cannot read CNN model` | Check the ONNX filenames and directory. |
| `CNN model SHA-256 mismatch` | Compare the three ONNX hashes to `MODELS.md` and check the conversion environment. |
| `Cannot read MMFF94 data` | Check the parameter JSON path and filename. |
| `MMFF94 data SHA-256 mismatch` | Regenerate the JSON from the pinned `Params.cpp`. |
| `dock currently requires a heavy-atom SDF ligand` | Export a single 3D ligand record with explicit H atoms removed. |
