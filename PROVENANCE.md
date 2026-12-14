# Source provenance

| Code | Upstream sources and notices |
| --- | --- |
| KITE3 and KITE-GA core | Original KITE code under Apache-2.0. See LICENSE and vendor/apex_ga/NOTICE.md. |
| QVina2.1 and Vina | QVina/qvina commit 0d064d4760f231ca8acec22e3cea63daa25879de. Rust adaptation of search, optimization and grid scoring. See vendor/apex_vina/PROVENANCE.md and LICENSE. |
| GNINA CPU | gnina/gnina v1.3.3, commit 6fe1ce2bb9c35c8067de9f49bb9169857dfbad70. Rust physical search, minimization and coordinates. See vendor/gnina_cpu/src/gnina_cpu.rs and its Apache, Arm MIT and Boost terms. |
| Grid and input typing | libmolgrid v0.5.5, commit 4674cfa0835ae777c0eb9a75562bfb16e28d1bbe, supplies the mathematical grid reference. GNINA v1.3.3 supplies settings and comparison behavior. The PDB/SDF paths use independent Rust preparation and RDKit-based ligand perception. The historical comparison comments from the frozen Alpha.3 baseline were reworded for the repository review. See [source scope](docs/review/SOURCE-SCOPE.md). The inspected source and binaries have no Open Babel dependency or known embedded Open Babel tables. |
| GA preparation and fitting | Meeko 0.8.0, RDKit Release_2025_09_4, Reference LAPACK, OpenBLAS and Boost. SeedSequence portions adapt the MIT-licensed O’Neill/NumPy implementation in numpy/random/bit_generator.pyx. See vendor/apex_ga/NOTICE.md and full license texts. |
| Math on Windows | GNU libc 2.39 and Sun fdlibm routines in vendor/apex_math. The LGPL-derived portions compile on Windows. Linux uses system math. |
| MMFF94 parameter data | The custom loader accepts a data file prepared locally from the user's copy of RDKit Release_2025_09_4 Params.cpp. The original database retains its Merck notices. |
| GNINA model weights | MODELS.md records the sources and hashes. Weights are external dependencies. |

The Rust ports and external MMFF94 loader are modifications to the referenced implementations. Preserve their individual attribution and license files.

## Additional Audit Notes (14 December 2026)

- **Precomputed QVina 2.1 Pair Energy Table (`vendor/apex_vina/src/qvina21_pair_energies.f64`):** 2,510,424-byte IEEE-754 `f64` lookup table (`SHA-256: 052366cf12201664...` — verify exact file digest via `sha256sum vendor/apex_vina/src/qvina21_pair_energies.f64`) deterministically tabulated from the Apache-2.0 QuickVina 2.1 scoring function (`QVina/qvina` commit `0d064d4760f231ca8acec22e3cea63daa25879de`) across atom-type pairs to eliminate redundant runtime spline re-initialization.
- **Cargo Dependency Inventory Target Scope:** Target-specific crates inactive on `x86_64` Windows and Linux builds (`crunchy`, `portable-atomic`, `portable-atomic-util`, `r-efi`, `redox_syscall`) appear in `Cargo.lock` for non-x86/RedOS/UEFI targets only and are not compiled into `x86_64-pc-windows-msvc` or `x86_64-unknown-linux-gnu` deliverables (all five carry permissive `MIT` / `Apache-2.0` licenses).
