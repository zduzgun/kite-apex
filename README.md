# KITE Apex+ · V7 measured control

**Private research source · `1.0.0-rc.3.v6control.4` · Linux x86-64**

This is the control used for the V7 known-pocket evaluation. It retains the historical preparation path for accepted KITE2 poses. The tag contains the study code and a deterministic source restoration tool. Read the [license review](audit/REVIEW.md) before reuse. Some preparation routines require further review. Keep this source private.

[Standard Apex tag](https://github.com/zduzgun/kite-apex/tree/apex-v1.0.0-alpha.5.standalone.1) · [Measured digests](audit/versions.json) · [Protocol and outcomes](https://github.com/zduzgun/kite-apex-benchmark/blob/main/V7-protocol.md)

## What ran

[KITE2 handling](src/kite2_support.rs) checks the actual child status and report. [Docking control](src/dock.rs) combines accepted poses with the four built-in generators and ranks the pool by three CNNs. An empty valid sample (`E_NO_VALID_SAMPLE`, exit 3 with zero valid samples) or a residue-numbering failure (`E_RES_NUMBERING`, exit 2) invokes the pinned standard executable. The seed, structured status, exit codes and reported exported count must agree. Unrecognized failures propagate. The previously archived `replay/plus` code predates this decision.

The separate prepared-input `kite-apex` executable must be adjacent to `kite-control`. Its exact SHA-256 begins `139af44c` and the code verifies the entire digest. The standard source tag includes its [matrix recipe](https://github.com/zduzgun/kite-apex/blob/apex-v1.0.0-alpha.5.standalone.1/replay/README.md). A different binary reporting the same package version can fail that check. The measured run used an external KITE2 Linux launcher with SHA-256 `d851ae201903d69ac8ca7b849c20129dbd7d9873e17dfad04eef3e71ace944c2`.

## Restore the exact study sources

1. Obtain the three authorized GNINA v1.3.3 inputs and [prepare them locally](MODELS.md). Use the pinned RDKit source described in the [review](audit/REVIEW.md). If the four prepared inputs are already available, skip the conversion commands.
2. From the checkout root, use a new directory outside the checkout. `restore.py` requires the exact input digests. It generates the historical Rust table from the parameter JSON and reconstructs all 192 files, including the historical README, under `strict`. Follow this guide for V7. The historical README describes an earlier build.
3. Keep the restored tree and embedded-data binary local. [CONTROL.sha256](CONTROL.sha256) records the original files. The complete tarball and generated data are excluded from Git.

```bash
set -eu
mkdir -p models
python3 tools/export_onnx_logits.py input-models models
python3 tools/prepare_mmff94_data.py Params.cpp models/mmff94-rdkit-2025.09.4.json
```

```bash
set -eu
work=$(mktemp -d "$HOME/kite-control.XXXXXXXX")
python3 audit/verify.py --models models
python3 restore.py models "$work/strict"
(cd "$work/strict" && sha256sum -c "$OLDPWD/CONTROL.sha256")
```

## Historical build and use

The measured control used Rust 1.99.1, the Linux GNU glibc 2.35 target, a Zig C compiler wrapper and cached Cargo dependencies. Output digests can depend on the compiler, paths and linker. The primary code is in `src/` and `vendor/`. The restored tree supplies the local inputs required by the historical build. The preparation scripts are helpers from the standard tag. Keep this checkout outside the build directory.

```bash
export CC_x86_64_unknown_linux_gnu="$PWD/tools/build/zig-linux-cc.sh"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$CC_x86_64_unknown_linux_gnu"
export CARGO_TARGET_DIR="$work/target"
(cd "$work/strict" && cargo build --release --offline --locked --features cuda-cnn,benchmark-controls)
mkdir "$work/bin"
cp "$CARGO_TARGET_DIR/release/kite3" "$work/bin/kite-control"
```

Place the measured `kite-apex` and the verified `models/` directory next to `kite-control`. When checking the archived pair, run `python3 audit/verify.py --models models --bin-dir "$work/bin"`. The study used a GPU for KITE2 and CPU for the three CNNs. Supply `K2` as an absolute path to the external launcher. From one prepared case directory, choose an unused output path.

```bash
export KITE3_BENCH_SEED=20261202 RAYON_NUM_THREADS=20
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
unset KITE3_BENCH_ENGINES KITE3_BENCH_POOL_ONLY
"$work/bin/kite-control" dock --mode apex+ --kite2 "$K2" --device cpu --resources 100 \
  --output-poses all --vina-pdbqt receptor.pdbqt query.pdbqt \
  --ga-receptor-pdbqt receptor.pdbqt --reference-ligands gnina.sdf ga.sdf \
  receptor.pdb query.sdf config.txt control-output
```

The study used seeds 20261201, 20261202 and 20261203. The [data record](https://doi.org/10.5281/zenodo.25524837) contains the benchmark outcomes. Software, model data and prepared cases have separate distribution conditions.

## Notices

Read [NOTICE](NOTICE) and the [component review](audit/REVIEW.md). Original KITE code follows the [project license](LICENSE). Third-party code retains its own conditions. The archive preserves the old Cargo manifests, which are not a clearance of all components for public redistribution.
