# Private native.3 build and regression scope

The optional `native-h-relax` feature is the configuration evaluated for raw PDB and heavy-atom ligand input. Check the recorded policy `native-chem-3-mmff` in the run metadata. An `embedded-cnn` build on its own uses `native-chem-3-geometry`. That configuration retains the earlier approximate hydrogen completion. The policy records the build path. The per-run GNINA diagnostics identify whether fitting was needed.

## Build in a separate work directory

Use a current Rust toolchain and Cargo in the source root. Set CARGO_HOME and CARGO_TARGET_DIR to private scratch paths. The version lock pins chematic-core and chematic-ff to 1.3.12. [Chematic FF API](https://docs.rs/chematic-ff/1.3.12/chematic_ff/rdkit_mmff/struct.RdkitMmffField.html). Cargo.lock records the crate archive SHA-256 as `3dd82e709e3a1d6e497738aeb94f670655e4e41f97b0cdbad7c9a165346f424e`. In this build, the original `src/mmff94_numeric/elements.rs` had SHA-256 `fa6844b1839963141cf4ad06ecd05155a851a1c98a99bd593b9c2eb058fdf0f8`.

Example for a Linux shell with one registry and a fresh absolute scratch directory. Set SCRATCH and CARGO_HOME before running. The first commands create a private copy of the crate. The Cargo path override must be present on each build or check.

```sh
set -eu
: "${SCRATCH:?set an absolute private scratch location}"
: "${CARGO_HOME:?set an absolute Cargo directory}"
export CARGO_TARGET_DIR="$SCRATCH/target"
mkdir -p "$SCRATCH"
cargo fetch --locked
set -- "$CARGO_HOME"/registry/src/*/chematic-ff-1.3.12
test "$#" -eq 1
printf '%s  %s\n' fa6844b1839963141cf4ad06ecd05155a851a1c98a99bd593b9c2eb058fdf0f8 "$1/src/mmff94_numeric/elements.rs" | sha256sum -c -
rustc --edition 2021 tools/prepare_mmff.rs -o "$SCRATCH/prepare_mmff"
"$SCRATCH/prepare_mmff" "$1" "$SCRATCH/ff48"
override="paths=[\"$SCRATCH/ff48\"]"
cargo check --locked --offline --config "$override" --features benchmark-controls,native-h-relax
cargo build --release --locked --offline --config "$override" --features benchmark-controls,native-h-relax
```

The helper accepts a new destination and leaves the Cargo registry untouched. It assigns hydrogen type 28 to hydrogens on MMFF nitrogen type 48 in S=NH groups. Uncorrected type assignments for this motif trigger an explicit error in the preparation path. The local checks targeted x86_64-unknown-linux-gnu from Windows. The Linux release command above is a reproduction instruction. A complete linked Linux execution remains open. Follow [model setup](MODELS.md) for the three ONNX files and provide KITE_MMFF94_DATA separately for KITE-GA. Use the executable under CARGO_TARGET_DIR/release. Apex+ requires the external Linux KITE2 launcher.

## What the test establishes

The new preparation starts from a 3D ligand and its bond graph. All supplied atoms are fixed. Newly added hydrogen atoms are relaxed using MMFF94. Deterministic trials explore terminal orientations, neighbouring hydroxyl pairs and alternative nitrogen orientations. The residual is the Euclidean norm of the field gradient on the supplied coordinates. The development stopping criterion is 0.05. It is meaningful for the pre-minimized conformer series used here. It cannot establish a unique hydrogen orientation for arbitrary coordinates. The best finite fit is kept when this threshold is missed and the diagnostics flag it. An already completed ligand bypasses the fit. Only new polar sites are passed to GNINA. The receptor uses PDB atom names, geometry and residue conventions including donor contacts. These rules require independent validation for new cofactors.

Product preparation does not read archived atom types, pose scores or hydrogen positions. Comparison scripts outside the source tree use development data, Python, RDKit and ONNX Runtime for verification. The archived shortlist replay is a conditional ranking check. Only the single-complex GNINA arm was docked afresh. The full F_Bench panel and the integrated external launcher were not re-run.

## Distribution boundary

Chematic FF declares MIT OR Apache-2.0 in its crate metadata. Its parameter data can be compiled into the output. Licensing and data provenance must be reviewed separately before distributing that output. Neither the crate source nor its parameter set is in this private source snapshot. No third-party redistribution determination is made here.
