# KITE Apex user guide

This guide covers **1.0.0-alpha.4** on Windows x86-64 and Linux x86-64. The recorded Linux runs used Ubuntu 24.04 under WSL. Keep the executable, setup tools and prepared data from the same version.

[First run](#first-run) · [Input files](#input-files) · [Options](#docking-options) · [Results](#read-the-results) · [Batch](#run-a-cpu-batch) · [Troubleshooting](#troubleshooting)

## First run

1. Obtain the local Alpha.3 package for your platform and compare its SHA-256 with the package manifest. Extract it into its own folder. On Linux, run `chmod +x ./kite` if your extraction tool removes the executable bit.
2. Follow the [one-time preparation](QUICKSTART.md#1-prepare-the-four-local-data-files-once). Prepare one MMFF94 JSON and three ONNX files in the executable's adjacent `models/` folder. Use the exact filenames and hashes from [MODELS.md](../../MODELS.md) and the quickstart. The reference conversion used PyTorch 2.14.1+cu130 on CPU.
3. Run the [8A9O Apex example](../../README.md#first-run) or the short [5V8O Hop check](QUICKSTART.md#2-run-the-example). Use a new output path for each run.

`doctor --device cpu` runs inference with the three CNNs on a synthetic grid. The docking command checks the MMFF94 file when it starts. After preparation, the CPU workflow uses the local executable and data files.

### Where the executable looks

| Item | Default and override |
| --- | --- |
| Three ONNX model files | Beside the executable in `models/`. Set `KITE_CNN_MODEL_DIR` to an absolute **directory** path to use a different location. |
| MMFF94 parameters | `models/mmff94-rdkit-2025.09.4.json` beside the executable. Set `KITE_MMFF94_DATA` to the absolute path of the **JSON file** to override it. |
| Docking inputs | Paths are given on the command line. Quote paths that contain spaces. |

The [example provenance](../../examples/README.md) identifies the RCSB inputs and preparation steps.

## Input files

| Argument | What to supply |
| --- | --- |
| `receptor.pdb` | The receptor structure in PDB format, in the coordinate frame of the intended binding pocket. |
| `ligand.sdf` | One 3D ligand record containing heavy atoms. Remove explicit hydrogens before passing it to `dock`. |
| `config.txt` or `box.json` | The center and full side lengths of the known pocket box, in Å. |
| `results/new-run` | A new output directory. Choose a different directory on each run. |

Example pocket used with 5V8O:

```json
{
  "center_A": [44.204, 3.964, -19.684],
  "size_A": [20, 20, 20]
}
```

Alpha.4 accepts both formats. In a UTF-8 `config.txt`, use one `name = value` per line with `center_x`, `center_y`, `center_z`, `size_x`, `size_y` and `size_z`. All values use Å. Side lengths must be positive. Blank lines and `#` comments are allowed.

Equivalent TXT pocket for 5V8O:

```text
center_x = 44.204
center_y = 3.964
center_z = -19.684
size_x = 20
size_y = 20
size_z = 20
```



## Docking options

**Windows PowerShell**

```powershell
.\kite.exe dock --mode cruise --device cpu receptor.pdb ligand.sdf config.txt results-cruise
```

**Linux**

```bash
./kite dock --mode cruise --device cpu receptor.pdb ligand.sdf config.txt results-cruise
```

| Option | Behavior |
| --- | --- |
| `--mode hop\|cruise\|soar\|apex` | Selects the pose generators. Cruise is the default. See the [profile table](../../README.md#choose-a-profile). |
| `--output-poses N\|all` | Exports up to ten ranked poses by default. Set a number or `all` to inspect the full ranked pool. |
| `--device cpu\|auto\|cuda` | Sets the final CNN backend. Use `cpu` for the reference workflow. `auto` can fall back to CPU. CUDA needs a compatible driver and user-supplied ONNX Runtime. |
| `--resources 60\|80\|100` | Sets the CPU worker budget as a percentage of the available CPUs. The default is 80. |

Use `profiles` to list the engines and `dock --help` to see the options for your executable. The optional calibration and prepared PDBQT flags are described by `calibrate --help` and `dock --help`.

## Read the results

| File | How to use it |
| --- | --- |
| `results.csv` | Inspect ranks, source engine, CNN pose scores and predicted affinity estimates. |
| `poses.sdf` | Open the exported ligand poses in a molecule viewer. |
| `complex_top1.pdb` | Visualize the highest-ranked pose in its receptor. |
| `run.json` | Record the settings, pose counts and ranked results for reproducibility. |
| `results.txt` and `CITATIONS.txt` | Read the terminal-style summary and the software and methods citations. |

Ranking uses the **mean pose score across the three CNNs**. Predicted CNN affinity is reported separately in pK units. Keep the version, input files, profile and backend with the run record. Use `--output-poses all` when you need to inspect every pose in the ranked pool.

## Run a CPU batch

Save a UTF-8 JSON manifest with one entry per ligand. Paths are resolved relative to the manifest. Give each job a unique ID.

```json
[
  {"id": "ligand-a", "receptor": "receptor.pdb", "ligand": "ligands/a.sdf", "box_json": "config.txt"},
  {"id": "ligand-b", "receptor": "receptor.pdb", "ligand": "ligands/b.sdf", "box_json": "config.txt"}
]
```

**Windows PowerShell**

```powershell
.\kite.exe batch --mode apex jobs.json batch-results
```

**Linux**

```bash
./kite batch --mode apex jobs.json batch-results
```

The native batch command uses CPU and schedules up to four concurrent jobs with up to four CPU workers each, subject to available CPUs. Leave `--jobs` unset to use the detected budget. Each case writes its own directory. Check `batch_summary.json` and `logs/` for unsuccessful cases. The manifest key remains `box_json` for compatibility and accepts either format.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| `Cannot read CNN model` | Verify the three exact filenames and `models/` or `KITE_CNN_MODEL_DIR`. |
| `CNN model SHA-256 mismatch` | Compare all three hashes with [MODELS.md](../../MODELS.md). Recreate the files in the reference conversion environment if needed. |
| `Cannot read MMFF94 data` | Check the parameter JSON path. `doctor` can pass while this file is missing. |
| `MMFF94 data SHA-256 mismatch` | Regenerate the parameter JSON from the pinned `Params.cpp`. |
| Heavy-atom SDF error | Export one 3D ligand record with explicit hydrogens removed. |
| Box parse error | Use six numeric TXT fields or JSON arrays `center_A` and `size_A` with three values each. Side lengths must be positive. |
| Output directory already exists | Choose a fresh directory and keep the existing run for comparison. |
| Windows blocks a PowerShell script | The documented single-run command invokes `kite.exe` directly from PowerShell. The internal rc.2 one-click example uses its `BASLAT.cmd` entry point. |
| CUDA or runtime load error | Retry with `--device cpu` to confirm the candidate works. [ONNX Runtime CUDA requirements](https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html) |

[Back to the repository overview](../../README.md) · [Licensing and distribution](../../LICENSING.md)
