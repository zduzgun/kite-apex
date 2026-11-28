![A child flying a kite against a dark background.](kite-apex-cover.png)

# KITE Apex

**Known-pocket protein–ligand docking with pooled pose search and three-model CNN ranking.**

[Run the 5V8O example](QUICKSTART.md#2-run-the-example) · [Prepare the four local files](QUICKSTART.md#1-prepare-the-four-local-data-files-once) · [User guide](USER-GUIDE.md) · [Licensing](LICENSING.md)

> [!IMPORTANT]
> This is the documentation review for **1.0.0-alpha.3**. To try it, use your local Windows or Linux candidate package. Before the first docking run, prepare **one MMFF94 parameter file and three GNINA ONNX models**. Each subsequent run uses a receptor PDB, a single 3D heavy-atom ligand SDF and a pocket file.

**Pocket format by build.** Alpha.3 uses `box.json` in this guide. The local RC24-based `1.0.0-rc.2` accepts both `config.txt` and JSON. [Pocket file formats](USER-GUIDE.md#input-files)

## First run

[![KITE Apex first-run guide. Prepare one MMFF94 JSON and three GNINA ONNX files once. Provide receptor PDB, 3D heavy-atom ligand SDF and pocket JSON. Check the CNNs on CPU, then run Hop docking. Open the output folder for the ranking, poses and top complex.](first-run.svg)](QUICKSTART.md)

After [preparing the local files](QUICKSTART.md#1-prepare-the-four-local-data-files-once), extract the [5V8O example](KITE-Apex-example-5V8O.zip) alongside the executable. Run the commands from that directory and use a new output folder. The example uses Hop on CPU. Omit `--mode` to use Cruise, the default.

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

### Read the output

| File in `example-results/` | Contents |
| --- | --- |
| `results.csv` | Ranked poses and their scores |
| `poses.sdf` | Structures of the exported ligand poses |
| `complex_top1.pdb` | Highest-ranked pose with its receptor |

The recorded 5V8O example exported nine poses. [Pocket JSON format and troubleshooting](QUICKSTART.md#3-dock-into-your-own-known-pocket)

## Choose a profile

| Profile | Pose generators |
| --- | --- |
| **Hop** | KITE-GA |
| **Cruise** (default) | QVina2 and KITE-GA |
| **Soar** | QVina2, GNINA and KITE-GA |
| **Apex** | KITE3, QVina2, GNINA and KITE-GA |

All profiles rank the candidate poses by the mean CNN pose score. Use the [user guide](USER-GUIDE.md) for your own pocket, output interpretation, CPU batch runs and troubleshooting.

## Release notes

The [draft release notes](GITHUB-RELEASE.md) document the Alpha.3 package scope and local CPU regression checks.

## Licensing and attribution

Original KITE software is Apache-2.0 where the contributors hold the licensing rights. Third-party code, models and data follow their applicable terms. See [Licensing](LICENSING.md), [source provenance](PROVENANCE.md) and [LGPL rebuild instructions](RELINKING.md).
