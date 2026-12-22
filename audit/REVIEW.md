# V7 source and license review

22 December 2026 · Private research archive · Apex 1.0.0-alpha.5.standalone.1

**Standard Apex.** The standard tag reproduces the study source in the [17 December snapshot](https://github.com/zduzgun/kite-suite/tree/9ddb76478dd7c81aa4b8b3696f5965f2bc52c08e/benchmarks/apex-1.0.0-alpha.5.standalone.1). All 478 upstream manifest entries remain identical. The [prepared-input matrix](../replay/README.md) reconstructs 451 files for the fallback executable. This build uses pre-supplied ligand branches and system math. The earlier plus recipe remains for provenance only. The [V7 control](https://github.com/zduzgun/kite-apex/tree/apex-plus-v1.0.0-rc.3.v6control.4) is a separate tag.

No literal Open Babel reference was found in the Rust scan. The standard input path differs from the historical control path. [Original provenance](../PROVENANCE.md), [legacy license notes](../LICENSING.md) and [relinking guidance](../RELINKING.md) are retained. Historical scope and counts in those notes may refer to earlier builds.

The review concerns the files in this tag. It does not certify ownership or grant permission to distribute the complete executable. The [Apache 2.0 license](https://www.apache.org/licenses/LICENSE-2.0) covers original KITE code where identified. Third-party terms apply separately. Preserve the existing legal notices, attribution and change descriptions. Reassess the whole repository history before changing visibility.

## What the audit checked

* [Cargo inventory](cargo.csv) records all 140 distinct registry packages in the root lockfile, including packages that may be inactive for a particular target. All nested locks were compared by name, version and checksum. This inventory does not claim that every crate is linked. No new compilation took place.
* The original notice collection lacked five entries in the lockfile. The additional files for `crunchy`, `portable-atomic`, `portable-atomic-util`, `r-efi` and `redox_syscall` come from their specific crates.io archives after checking the package hashes. For `r-efi` the authors offer a choice including Apache 2.0. Its AUTHORS and README accompany the Apache text. [Inventory](cargo.csv) takes precedence over historic package counts.
* [Open Babel review](openbabel.csv) lists literal references in Rust sources. The review also covered PDB/SDF perception, the GNINA CPU and QVina ports, MMFF94 loading and generation, CNN inputs, Meeko preparation, Windows math, local path dependencies and the archived build manifests. A textual match alone does not establish copying, and absence of matches does not prove independent origin.
* [Program and source hashes](versions.json) distinguish the two standalone builds from the prepared-input fallback and V7 control. [File hashes](files.sha256) cover the tag except the hash list itself. The control and fallback executable hashes were checked against the recovered Linux binaries. The other two executable hashes are from the 17 December rebuild record.

## Component treatment

| Material | Evidence and treatment |
| --- | --- |
| GNINA search, Vina and QVina | Retain the [GNINA search notices](../vendor/gnina_cpu/LICENSE-GNINA-APACHE.txt), [QVina attribution](../vendor/apex_vina/PROVENANCE.md), Boost and Arm texts. The GNINA team describes the [Open Babel boundary](https://github.com/gnina/gnina/blob/v1.3.3/README.md#license). An Apache option for search code does not resolve the origin of the old preparation code. |
| Grid and GA | Retain the [libmolgrid reference license](../vendor/kite3_voxel/LICENSE-LIBMOLGRID-APACHE.txt), [GA notice](../vendor/apex_ga/NOTICE.md), RDKit BSD, LAPACK, OpenBLAS and Boost terms, and [O’Neill and NumPy SeedSequence attribution](../vendor/apex_ga/LICENSE-NUMPY-SEEDSEQUENCE.txt). The QVina lookup file is a separate input to that search engine. |
| Meeko and Windows math | [Meeko 0.8.0 LGPL 2.1](https://github.com/forlilab/Meeko/blob/v0.8.0/LICENSE) applies to the torsion-tree adaptation. [GNU libc-derived math](../vendor/apex_math/COPYING.LESSER) retains LGPL 2.1 or later and the Sun statements remain in force. Track actual target and features. Before sharing linked objects, supply the applicable notices, corresponding modifiable source and a tested rebuild or relink route under section 6, preserving modification and debugging rights. |
| MMFF94 | The [pinned RDKit parameter file](https://github.com/rdkit/rdkit/blob/Release_2025_09_4/Code/ForceField/MMFF/Params.cpp) includes Merck notices. Redistribution of numeric data needs separate review. No MMFF94 numeric parameter payload is included. Only use local data to which you have rights. |
| CNN models and runtimes | No ONNX or TorchScript weights, external KITE2 runtime, model checkpoint, CUDA library, or executable is included. The [four inputs](../BUILD-DATA.sha256) are verified locally. The [model notes](../MODELS.md) give the version and conversion details. Retain written evidence for any future distribution of converted weights and check third-party runtime conditions separately. |
| Other files | Test fixtures, prepared lookup arrays and splash graphics retain their original provenance. This audit does not establish new rights to these assets. Review them before public release. |

## Recheck

Run `python3 audit/verify.py` with Python 3.11 or newer on an unmodified checkout. Add `--models /path/to/models` for the four build inputs and `--bin-dir /path/to/linux-x86_64` for the two historical executable digests. The restore process uses a new directory outside the repository. These checks verify bytes and metadata. They make no new performance or prediction claim.
