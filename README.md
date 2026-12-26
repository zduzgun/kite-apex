![A child flying a kite](assets/readme/kite-apex-cover.png)

# KITE Apex and Apex+ on Apple Silicon

**Private development branch · 1.0.0-rc.3.native.5.metal.1**

This branch adds a Metal backend to the native.5 code. Apex uses the CPU for KITE3, QVina2.1, GNINA and KITE-GA search. On a supported Mac the GPU runs GNINA preselection and ranks the combined pool with the same three networks. Apex+ can also sample candidates with a separate KITE2 Metal process.

The [V7 sources and study versions](https://github.com/zduzgun/kite-apex/tree/main#f_bench-v7-study-versions) remain frozen. The Mac checks measure agreement between two CNN backends within this build. They do not establish F_Bench accuracy or equivalence to the V7 study builds.

[Build and runtime details](METAL.md) · [Model preparation](MODELS.md) · [Paired validation](docs/METAL-VALIDATION.md) · [Historical guide](https://github.com/zduzgun/kite-apex/tree/main)

## Quick start

Use a native arm64 shell with Rust, Cargo and Xcode Command Line Tools. The deployment target is macOS 13.2. Testing used an Apple M5 Max. The default build reads four local files. No model weights or MMFF94 parameter files are distributed on this branch.

1. Prepare the three pinned `.logits.opset17.onnx` files and the MMFF94 JSON using [MODELS.md](MODELS.md). Place all four files in the ignored `models/` directory at the repository root.
2. From this checkout, run the following commands. The build helper expects a new destination. The example archive is already in the repository.

```bash
export KITE_CNN_MODEL_DIR="$PWD/models"
export KITE_MMFF94_DATA="$KITE_CNN_MODEL_DIR/mmff94-rdkit-2025.09.4.json"
work="$(mktemp -d)"
tools/build-metal.sh "$work/bin"
"$work/bin/kite" doctor --device metal --json
unzip -q examples/archives/KITE-Apex-example-5V8O.zip -d "$work"
case_dir="$work/examples/5v8o"
"$work/bin/kite" dock --mode apex --device auto \
  "$case_dir/receptor.pdb" "$case_dir/ligand.sdf" "$case_dir/config.txt" "$work/apex"
cat "$work/apex/results.txt"
```

The default export contains up to ten poses. Use `--output-poses all` for a full ranking. The highest-ranked complex is saved in `complex_top1.pdb`. The `cnn_device` and `search_budget.gnina.cnn_preselection.device` fields in `run.json` identify the CNN backends actually used. The `device` field refers to CPU search.

| CNN selection | Behavior |
| --- | --- |
| `--device auto` | Default for docking. Try Metal on a Metal-enabled Mac, with CPU retry on a reported failure. |
| `--device metal` | Require Metal. Report an error if it is unavailable. |
| `--device cpu` | Use the CPU Tract reference for both CNN stages. |

## Run Apex+

Set `KITE2_BIN` to a compatible `apex-support` executable. The [tested launcher revision](https://github.com/zduzgun/kite-affinity-fast/tree/11f9b4f69bcf7f0f76f6533e89cfa13cd459dd2a) uses the unified Q8 weights. See the [optional build instructions](METAL.md#local-build). Keep the launcher's `boltz2_unified_q8_g32.kaff` file beside it. Use the TXT pocket format.

```bash
export KITE2_BIN="/absolute/path/to/kite2-metal"
"$work/bin/kite" dock --mode apex+ --device auto --kite2 "$KITE2_BIN" \
  "$case_dir/receptor.pdb" "$case_dir/ligand.sdf" "$case_dir/config.txt" "$work/plus"
```

KITE2 supplies unscored candidates before the four CPU engines run. A verified `E_NO_VALID_SAMPLE` or `E_RES_NUMBERING` response continues with standard Apex at the same seed. Unrecognized errors stop the run. The Mac KITE2 generator uses Metal independently of the parent CNN option. Check `kite2_result.json` after a successful five-generator run.

## Check the build

Run the [paired smoke test](tools/test_metal.py) with Python 3. It unpacks the existing 5V8O example in a temporary directory. It checks both CNN stages, all exported coordinates, ranks, the three predictions per head and the Top1 complex. The second invocation also exercises the external sampler.

```bash
python3 tools/test_metal.py "$work/bin/kite"
python3 tools/test_metal.py "$work/bin/kite" --kite2 "$KITE2_BIN"
```

For the hardware boundary test, follow [the test instructions](METAL.md#checks). See [the measured pilot](docs/METAL-VALIDATION.md) for numerical tolerances, timing conditions and scope.

## Source and distribution

Keep the repository private. See [licensing](LICENSING.md), [notices](NOTICE), [provenance](PROVENANCE.md) and [relinking](RELINKING.md). The older [native.3](NATIVE3.md) and [native.4](NATIVE4.md) notes preserve earlier experiments. The Metal build helper uses the locked Cargo dependencies, without the optional local type-48 crate override described there. Public redistribution of a self-contained binary needs a separate rights review.
