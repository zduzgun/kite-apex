# macOS Metal branch

This local candidate starts from native.5 and adds the Cargo feature `metal-cnn`. It shares the native.5 search code, input preparation, ONNX hashes, CPU reference, score averaging and tie rule. The optional KITE2 generator remains a separate process. This is a development build for private testing. Public distribution and license clearance are separate decisions.

## Local build

Use a native Apple Silicon shell with Xcode Command Line Tools, Rust and the locked Cargo dependency set. Run `tools/build-metal.sh /absolute/new/output`. By default, place the three pinned models in `models/` beside the binary or set `KITE_CNN_MODEL_DIR`. Provide the MMFF94 parameters as described in the native.5 source. To embed all four files for private use, set `KITE_EMBEDDED_DATA_DIR` to a folder containing the three ONNX files and `mmff94-rdkit-2025.09.4.json` before building. The names and digests are in `MODELS.md` and `vendor/apex_ga/src/mmff_params_tables.rs`.

The optional external generator is the `kite-apex-plus-aff` target from [kite-affinity-fast at 11f9b4f](https://github.com/zduzgun/kite-affinity-fast/tree/11f9b4f69bcf7f0f76f6533e89cfa13cd459dd2a). To build the extra process, set `KITE2_SOURCE` to that checkout and `KITE2_Q8` to the **unified** Q8 bundle. The standalone affinity-only weights do not include the pose generator. Keep the launcher and its sidecar file together. Set `KITE2_BIN` to the launcher's absolute path or pass `--kite2 PATH` to `dock`. An existing `KITE_AFFINITY_WEIGHTS` environment variable can override the launcher's sidecar lookup.

For a local build that includes the additional launcher, set both variables before calling the same helper. The destination must be new. The helper checks the unified Q8 bundle against SHA-256 `917ac5ca22de1bd6b760e0d31a71b10b14eeb4ebf26d18a0776806dc49775c96`.

```bash
export KITE2_SOURCE=/absolute/path/to/kite-affinity-fast
export KITE2_Q8=/absolute/path/to/boltz2_unified_q8_g32.kaff
tools/build-metal.sh /absolute/new/output
export KITE2_BIN=/absolute/new/output/kite2-metal
```

## Scope

- The four classical pose generators and voxel construction use CPU code. On supported Macs the default `dock --device auto` uses the GPU for GNINA preselection and the final three-network pass. Explicit `metal` fails if unavailable. Auto can retry a failed pass on CPU. `--device cpu` selects the original Tract path for both CNN stages.
- The Mac KITE2 process uses its own Metal kernels with scoring disabled. The `--device` option of the parent controls its CNNs only. KITE2 accepts the seed and TXT box. The existing `E_RES_NUMBERING` and `E_NO_VALID_SAMPLE` policy still validates seed, exit code and report before falling back. Missing files, missing executables and inconsistent reports are fatal.
- `kite doctor --device metal --json` probes all three networks and reports the device. `kite score --device metal RECEPTOR.pdb POSES.sdf` supports saved poses. The unflagged score command keeps its CPU reference behavior. `kite batch --device metal` uses one job by default. Each child records its actual backend. Apex+ batch needs KITE2_BIN and a TXT pocket in the manifest's box_json field. The original separate calibrate command excludes Apex+.
- Search and scoring devices are distinct. Use `cnn_device`, `metal_gpu`, `search_budget.gnina.cnn_preselection.device` and `kite2_result.json` to audit execution. The legacy `device` field describes the CPU search.
- `src/metal.rs` reads the validated ONNX protobufs and passes constants to the ARC bridge in `metal/ensemble.m`. One retained MPSGraph contains all three networks. It uses batch-one FP32 and the same 28 × 48 × 48 × 48 grids as Tract. A 3D kernel is evaluated as 2D convolutions with adjacent depth slices packed into input channels. Weights use the matching depth ordering. Padded slices at either end are zero. Pooling skips the channel axis. Readback contains two logits and one affinity per network. The existing Rust softmax and ranking code handles them.
- Neural inference is expected to agree to a tolerance. CPU and Metal need not be bit-identical. Verify ranking and pose geometry separately, especially near ties. The tested hardware is an Apple M5 Max. Deployment targets are build settings, not validation of older devices.

## Checks

With the four external data files configured as in the [quick start](README.md#quick-start), run the GPU test on a real Mac. For the private embedded build also set KITE_EMBEDDED_DATA_DIR and add `standalone-cpu` to the feature list.

```bash
MACOSX_DEPLOYMENT_TARGET=13.2 cargo test --release --locked \
  --features benchmark-controls,native-h-relax,metal-cnn \
  -- --include-ignored --nocapture
```

The boundary test probes both depth edges, the interior and a zero grid, and repeats each input. The numerical gates match calibration (absolute per-network probability error at most 0.0001 and affinity error at most 0.001 pK). End-to-end tests additionally compare the rank order, engine identities and exported SDF atom and bond records.
