![A child flying a kite against a dark background.](assets/readme/kite-apex-cover.png)

# KITE Apex

Known-pocket protein–ligand docking with pooled pose search and three-model CNN ranking.

[Explore KITE Apex and related molecular modeling tools at Düzgün Lab](https://duzgunlab.com/software/#apex).

## F_Bench V8 · Apex+ native.5

[Zenodo dataset](https://doi.org/10.5281/zenodo.25675185) · [Versioned analysis](https://github.com/zduzgun/kite-apex-benchmark/tree/v2026.12.27-r8) · [Study builds and digests](https://github.com/zduzgun/kite-apex-benchmark/blob/v2026.12.27-r8/V8-versions.json)

The F_Bench V8 known-pocket panel covered **1,396 complexes** with three seeds per complex. Across 4,188 runs on MareNostrum 5, Apex+ 1.0.0-rc.3.native.5 achieved the following results.

| Outcome | Runs | Rate |
| --- | ---: | ---: |
| At least one candidate within 2 Å of the reference | 3,931 | 93.86% |
| First-ranked pose within 2 Å | 2,892 | 69.05% |
| First-ranked pose within 2 Å and passing all 22 PoseBusters checks | 2,781 | 66.40% |

The threshold was symmetry-corrected ligand heavy-atom RMSD ≤ 2 Å. The denominator for every rate is 4,188 runs. First-pose recovery was 64.57% for standard Apex and 61.94% for GNINA 1.3.3 (32/132). The methods used different compute budgets. See the [V8 summary](https://github.com/zduzgun/kite-apex-benchmark/blob/v2026.12.27-r8/V8-summary.csv).

In 95 runs, KITE2 returned no accepted sample or encountered a residue-numbering error. Apex+ then used the four built-in searches with the same pocket and seed. These runs contributed 58 first-pose successes.

V8 provides recorded measurements and scripts for numerical verification. The V7 control below and the macOS pilot are separate builds. This repository has no release tag for the exact Linux native.5 build used in V8. The dataset excludes that executable, its source, raw native.5 poses, the external KITE2 runtime and model weights.

### Acknowledgments

We thank the developers of AutoDock Vina, QuickVina 2, GNINA, libmolgrid, Boltz-2, RDKit, Chematic, tract and PoseBusters, the structural and sequence data providers, and the maintainers of the supporting libraries. The [project credits](https://github.com/zduzgun/kite-apex-benchmark/blob/v2026.12.27-r8/V8-ACKNOWLEDGMENTS.md) describe the contributions to search, preparation, scoring, validation and analysis. The [Linux dependency inventory](https://github.com/zduzgun/kite-apex-benchmark/blob/v2026.12.27-r8/V8-Rust-dependencies.csv) lists individual package versions. See the notices for the specific build you use.

## Apple Silicon development build

[Mac source and quick start](https://github.com/zduzgun/kite-apex/tree/feature/macos-metal) · [Pinned implementation](https://github.com/zduzgun/kite-apex/tree/0e75810bf79c93d4556db0dd28361cb820b28fbb) · [CPU and Metal checks](https://github.com/zduzgun/kite-apex/blob/0e75810bf79c93d4556db0dd28361cb820b28fbb/docs/METAL-VALIDATION.md)

The `1.0.0-rc.3.native.5.metal.1` development build runs GNINA preselection and final three-network scoring with Metal on supported Macs. The four search engines use CPU workers. Apex+ can also use a separate KITE2 Metal launcher. The branch includes source and tests. Prepare the model files locally. The V7 benchmark used the study builds below.

```sh
git fetch origin
git switch feature/macos-metal
```

## Historical F_Bench V7 study versions

The default branch preserves the earlier alpha.4 source and guide. Check out a study tag for its matching root `Cargo.toml`. Both source snapshots require local build inputs.

| Study component | Source at tag | How to reproduce the intended path |
| --- | --- | --- |
| Standard Apex | [apex-v1.0.0-alpha.5.standalone.1](https://github.com/zduzgun/kite-apex/tree/apex-v1.0.0-alpha.5.standalone.1) | See the [build guide](https://github.com/zduzgun/kite-apex/blob/apex-v1.0.0-alpha.5.standalone.1/README.md) for the default and additional seeds. Use the [matrix variant](https://github.com/zduzgun/kite-apex/blob/apex-v1.0.0-alpha.5.standalone.1/replay/README.md) for the prepared-input executable used in fallback. |
| Apex+ V7 | [apex-plus-v1.0.0-rc.3.v6control.4](https://github.com/zduzgun/kite-apex/tree/apex-plus-v1.0.0-rc.3.v6control.4) | [Restore the source](https://github.com/zduzgun/kite-apex/blob/apex-plus-v1.0.0-rc.3.v6control.4/README.md) with the four verified inputs. The control calls external KITE2 and uses a specific standard executable on two validated failure paths. |

Both tags include `audit/verify.py` and a license review. [Standard terms](https://github.com/zduzgun/kite-apex/blob/apex-v1.0.0-alpha.5.standalone.1/audit/REVIEW.md) and [control terms](https://github.com/zduzgun/kite-apex/blob/apex-plus-v1.0.0-rc.3.v6control.4/audit/REVIEW.md) differ. Review of the legacy control preparation code and third-party redistribution rights remains pending. Check the corresponding notices before redistribution.

[Study data and analysis](https://github.com/zduzgun/kite-apex-benchmark) · [V7 measurements](https://doi.org/10.5281/zenodo.25524837) · [V7 executable digests](https://github.com/zduzgun/kite-apex-benchmark/blob/main/V7-versions.json)

First-party KITE Apex software in this repository is licensed under the [Apache License, Version 2.0](LICENSE) (`Apache-2.0`), permitting academic and commercial use without a separate commercial agreement. Adapted third-party components (`Meeko` and Windows `glibc`/`fdlibm` math under `LGPL-2.1`; see [`RELINKING.md`](RELINKING.md)), external `GNINA` ONNX models and `RDKit` `MMFF94` data ([`MODELS.md`](MODELS.md)), and `KITE` trademarks ([`TRADEMARK_POLICY.md`](TRADEMARK_POLICY.md)) follow their respective terms.

## Historical installation guide

This guide covers **1.0.0-alpha.4** for Windows and Linux x86-64. The Linux verification used Ubuntu 24.04 WSL. Keep the executable and preparation tools from the same release. Use `config.txt` or JSON for the pocket.

[Setup](#prepare-the-local-files-once) · [First run](#first-run) · [Inputs](#input-files) · [Batch](#run-a-cpu-batch) · [Licensing](#licensing-and-attribution) · [Build from source](docs/BUILD.md) · [Release status](docs/releases/ALPHA.4.md)

Verify the package archive against its `SHA256SUMS`, then extract it. Keep the executable and `tools/` together. On Linux run `chmod +x ./kite` if extraction drops the executable bit.

## Prepare the local files once

Every profile uses KITE-GA and the three-model CNN ensemble. Prepare the files for Hop, Cruise, Soar or Apex before your first docking run.

1. Obtain the pinned RDKit parameter source and the three GNINA TorchScript files under the terms applicable to your use. Save the RDKit input as `Params.cpp`. Save the GNINA inputs in `input-models` using the local names in the table below. [RDKit Release_2025_09_4 Params.cpp](https://raw.githubusercontent.com/rdkit/rdkit/Release_2025_09_4/Code/ForceField/MMFF/Params.cpp)
2. Create the `models` folder beside the executable and run the MMFF94 converter with Python 3. The pinned input SHA-256 is `91af3ffd45515712bb787d2c14c4a1c890367fc15e1a71b1d1782a60a0e34b7f`. The generated JSON SHA-256 is `f549dac8d5b20d2358beee200139b074f669bc24c494c3ecdd86996b6b48d29f`.
3. Run the model converter in a Python environment with NumPy and PyTorch. The reference conversion used PyTorch `2.14.1+cu130` on CPU. You can convert on the reference Linux environment and use the same output bytes on Windows. Check all three ONNX hashes against the table below before moving the files into the runtime's `models` folder. The converters check their source hashes. KITE rejects generated files whose hashes differ from the reference. [Official PyTorch cu130 wheel index](https://download.pytorch.org/whl/cu130/torch/)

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

| Upstream TorchScript | Local input name | TorchScript SHA-256 | Required ONNX SHA-256 |
| --- | --- | --- | --- |
| [dense_1.3.pt](https://github.com/gnina/gnina/blob/6fe1ce2bb9c35c8067de9f49bb9169857dfbad70/gninasrc/lib/models/dense_1.3.pt) | dense_1_3.pt | 2fc61b1f75d5d79b0874d3f3fdb15c7eb2806e09e22f22d83b4f38ec6787d7b3 | ab730f132c61cf762945305af797b019eaa7af073202f3ea6c329ad0a6f1e6b1 |
| [dense_1.3_PT_KD_3.pt](https://github.com/gnina/gnina/blob/6fe1ce2bb9c35c8067de9f49bb9169857dfbad70/gninasrc/lib/models/dense_1.3_PT_KD_3.pt) | dense_1_3_PT_KD_3.pt | 87480e37828480b4c0a3eda41d5ca82e9a8f9e3ad48cbbfe83807f67a6046bc7 | eec7cc4ae2c9634b7e84fd79d80f8f539e8cff4ddb1f5980009a26407a380209 |
| [crossdock_default2018_KD_4.pt](https://github.com/gnina/gnina/blob/6fe1ce2bb9c35c8067de9f49bb9169857dfbad70/gninasrc/lib/models/crossdock_default2018_KD_4.pt) | crossdock_default2018_KD_4.pt | 9f125b93875c78540558d9909e961e0dce1a38ff35feda5cdf3bb4e09686f68e | 0fe69f43804d915df36d705808ee5960f92d12d7d147e5d421ed7599063a77c0 |

Use `KITE_CNN_MODEL_DIR` to point to an alternate absolute models directory and `KITE_MMFF94_DATA` for an alternate absolute MMFF94 JSON path. The default directory for both is `models/` beside the executable.

## First run

### 8A9O / coenzyme A

[Open the 20-example 3D gallery](https://zduzgun.github.io/kite-apex/) · [ChimeraX session](examples/viewers/8a9o-apex-interactive.cxs?raw=true)

The gallery opens on 8A9O (coenzyme A). The 20 selected Alpha.3 Apex runs cover distinct ligand families, each with a Top1 RMSD below 2 Å. The list identifies each ligand by name and PDB entry. Drag to rotate, then scroll or pinch to zoom. **Binding pocket** shows both ligand poses and the residues within 4 Å of either pose. Select a residue to see its minimum heavy-atom distance. Use the layer controls to toggle the crystal ligand (blue) and the Apex Top1 pose (orange).

This selected known-pocket example has **18 rotatable bonds** and 48 heavy atoms in the ligand. Alpha.3 Apex CPU ranked **169 poses**. The first-ranked pose and the best pose in the full pool both had **0.807 Å** heavy-atom RMSD to deposited COA A201 and the Top1 pose passed **22/22 PoseBusters checks**. The SDF, score CSV and Top1 PDB were byte-identical on Windows x86-64 and Ubuntu 24.04 WSL x86-64. [Experimental structure PDB 8A9O](https://www.rcsb.org/structure/8A9O) · [RMSD method](https://www.rdkit.org/docs/source/rdkit.Chem.rdMolAlign.html#rdkit.Chem.rdMolAlign.CalcRMS)

After [preparing the local files](#prepare-the-local-files-once), extract the [8A9O example ZIP](examples/archives/KITE-Apex-example-8A9O.zip) alongside the executable. The ZIP includes the receptor, ligand, both pocket formats and their checksums under `examples/8a9o/`. Run from the executable directory and use a new output path for each run.

<details open>
<summary><strong>Windows PowerShell</strong></summary>

```powershell
.\kite.exe doctor --device cpu
$env:RAYON_NUM_THREADS = "4"
.\kite.exe dock --mode apex --device cpu --resources 100 --output-poses all examples\8a9o\receptor.pdb examples\8a9o\ligand.sdf examples\8a9o\config.txt 8a9o-results
```

</details>

<details>
<summary><strong>Linux</strong></summary>

```bash
./kite doctor --device cpu
RAYON_NUM_THREADS=4 ./kite dock --mode apex --device cpu --resources 100 --output-poses all examples/8a9o/receptor.pdb examples/8a9o/ligand.sdf examples/8a9o/config.txt 8a9o-results
```

</details>

Open `8a9o-results/results.csv` for the ranked scores and `8a9o-results/complex_top1.pdb` for the binding pose in its receptor. The [5V8O Hop example](docs/guide/QUICKSTART.md#2-run-the-example) is available for a shorter installation check.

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

**Equivalent 5V8O pocket in TXT**

```text
center_x = 44.204
center_y = 3.964
center_z = -19.684
size_x = 20
size_y = 20
size_z = 20
```

## Choose a profile

| Profile | Pose generators |
| --- | --- |
| **Hop** | KITE-GA |
| **Cruise** (default) | QVina2 and KITE-GA |
| **Soar** | QVina2, GNINA and KITE-GA |
| **Apex** | KITE3, QVina2, GNINA and KITE-GA |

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
| `--mode hop\|cruise\|soar\|apex` | Selects the pose generators. Cruise is the default. See the [profile table](#choose-a-profile). |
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
| `pocket.json` | Records the numeric pocket when the input was TXT. |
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
| `CNN model SHA-256 mismatch` | Compare all three hashes with the expected hashes above. Recreate the files in the reference conversion environment if needed. |
| `Cannot read MMFF94 data` | Check the parameter JSON path. `doctor` can pass while this file is missing. |
| `MMFF94 data SHA-256 mismatch` | Regenerate the parameter JSON from the pinned `Params.cpp`. |
| Heavy-atom SDF error | Export one 3D ligand record with explicit hydrogens removed. |
| Box parse error | Use six numeric TXT fields or JSON arrays `center_A` and `size_A` with three values each. Side lengths must be positive. |
| Output directory already exists | Choose a fresh directory and keep the existing run for comparison. |
| Windows blocks a PowerShell script | The documented single-run command invokes `kite.exe` directly from PowerShell. The internal rc.2 one-click example uses its `BASLAT.cmd` entry point. |
| CUDA or runtime load error | Retry with `--device cpu` to confirm the candidate works. [ONNX Runtime CUDA requirements](https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html) |

## Release notes

Alpha.3 reproduced Alpha.2 on all 20 DEV20 cases, with 2,782 ranked poses per platform. The local RC24-based rc.2 reproduced RC24 with 2,774 ranked poses per platform and accepts `config.txt`. Apex+ is a separate experimental Linux configuration using KITE2 as a pose provider.

## Licensing and attribution

Original KITE code is Apache-2.0 where contributors hold the rights. Third-party terms apply to the adapted code, models and data. The Alpha.3 Rust GNINA search port runs without Open Babel. GNINA documents an Apache option with source conditions and a GPL route for its Open Babel build. Meeko adaptations on both platforms and GNU libc-derived math on Windows retain the applicable LGPL notices and rebuild terms. Alpha.3 requires locally prepared MMFF94 data and GNINA weights. The wwPDB provides the original experimental structures under CC0 1.0. Credit the PDB depositors when using them. [License and third-party terms](LICENSING.md) · [Notices](NOTICE) · [Source provenance](PROVENANCE.md) · [LGPL rebuild instructions](RELINKING.md) · [wwPDB usage policy](https://www.wwpdb.org/about/usage-policies)

## Acknowledgments

We thank the [AutoDock Vina](https://github.com/ccsb-scripps/AutoDock-Vina), [QuickVina 2](https://github.com/QVina/qvina), [GNINA](https://github.com/gnina/gnina), [Meeko](https://github.com/forlilab/Meeko), [RDKit](https://github.com/rdkit/rdkit), [tract](https://github.com/sonos/tract), [PoseBusters](https://github.com/maabuu/posebusters), and [Boltz-2](https://github.com/jwohlwend/boltz) teams for making their open-source docking engines, neural scoring models, and chemical perception tools available to the community. We also thank the [wwPDB](https://www.wwpdb.org) and [ChEMBL](https://www.ebi.ac.uk/chembl/) teams for maintaining open structural and bioactivity archives, and the Barcelona Supercomputing Center (BSC-CNS, MareNostrum 5) and TÜBİTAK ULAKBİM (TRUBA) for high-performance computing resources.
