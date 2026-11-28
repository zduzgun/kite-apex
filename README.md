![KITE Apex terminal artwork of a child flying a kite, composed of drug names.](kite-apex-cover.png)

# KITE Apex

**Known-pocket protein–ligand docking with pooled pose search and three-model CNN ranking.**

[Run the 5V8O example](QUICKSTART.md#2-run-the-example) · [Prepare the four local files](QUICKSTART.md#1-prepare-the-four-local-data-files-once) · [User guide](USER-GUIDE.md) · [Licensing](LICENSING.md)

> [!IMPORTANT]
> This is the documentation review for **1.0.0-alpha.3**. To try it, use your local Windows or Linux candidate package. Before the first docking run, prepare **one MMFF94 parameter file and three GNINA ONNX models**. Each subsequent run uses a receptor PDB, a single 3D heavy-atom ligand SDF and a pocket JSON.

## Example output

![Two dot plots of nine docked poses. The mean CNN pose score sets the pose rank. Pose 2 has the highest predicted affinity.](5v8o-hop-cpu-figure.svg)

The 5V8O / 8ZM example exported nine poses in the Alpha.3 Hop CPU run. Pose 1 had the highest mean CNN pose score (0.926) and became `complex_top1.pdb`. Pose 2 had the highest predicted CNN affinity (5.10 pK). Both columns contain model outputs from this single example.

[Example results CSV](5v8o-hop-cpu-results.csv) · [Figure comparison](FIGURE-REVIEW.md)

## First run

After [preparing the local files](QUICKSTART.md#1-prepare-the-four-local-data-files-once), extract the [5V8O example](KITE-Apex-example-5V8O.zip) alongside the executable. Run the commands from that directory. This smoke test selects Hop for a short CPU run. Omit `--mode` to use Cruise, the default.

<details open>
<summary><strong>Windows PowerShell</strong></summary>

```powershell
.\kite.exe doctor --device cpu
.\kite.exe dock --mode hop --device cpu examples\5v8o\receptor.pdb examples\5v8o\ligand.sdf examples\5v8o\box.json example-results
```

</details>

<details>
<summary><strong>Linux</strong></summary>

```bash
./kite doctor --device cpu
./kite dock --mode hop --device cpu examples/5v8o/receptor.pdb examples/5v8o/ligand.sdf examples/5v8o/box.json example-results
```

</details>

The CPU check verifies the three ONNX hashes and runs CNN inference. The docking command checks the MMFF94 JSON when it starts.

Open `example-results/results.csv` for the ranking and `example-results/complex_top1.pdb` to inspect the highest-ranked pose in its receptor. Windows x86-64 and Ubuntu 24.04 WSL x86-64 produced byte-identical results CSV, pose SDF and Top1 PDB in this example.

## Choose a profile

| Profile | Pose generators |
| --- | --- |
| **Hop** | KITE-GA |
| **Cruise** (default) | QVina2 and KITE-GA |
| **Soar** | QVina2, GNINA and KITE-GA |
| **Apex** | KITE3, QVina2, GNINA and KITE-GA |

All profiles rank the candidate poses by the mean CNN pose score. Use the [user guide](USER-GUIDE.md) for your own pocket, output interpretation, CPU batch runs and troubleshooting.

## Version and validation

| Build | Scope | Recorded local CPU check |
| --- | --- | --- |
| **1.0.0-alpha.3** | Distribution candidate documented here. Pocket JSON with locally prepared MMFF94 and ONNX files. | DEV20 Apex reproduced Alpha.2 exactly in 20/20 cases, with 2,782 scored poses per platform. |
| **RC24-based 1.0.0-rc.2** | Internal single-executable reference. Pocket TXT or JSON with embedded data. | DEV20 Apex reproduced RC24 exactly in 20/20 cases, with 2,774 scored poses per platform. |
| **Apex+** | Separate experimental Linux pilot using a KITE2 pose provider. | Outside the standard Apex guide. |

Windows x86-64 and Ubuntu 24.04 WSL x86-64 were used for the reported CPU comparisons. These are regression checks against the named references. See the [draft release notes](GITHUB-RELEASE.md) for the checked outputs.

## Licensing and attribution

Original KITE software is Apache-2.0 where the contributors hold the licensing rights. Third-party code, models and data follow their applicable terms. See [Licensing](LICENSING.md), [source provenance](PROVENANCE.md) and [LGPL rebuild instructions](RELINKING.md).
