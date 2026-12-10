# KITE Apex Affinity experimental edition

The `kite-affinity` executable extends the standalone.4 command with `score`. Ordinary docking uses the original four profiles and three GNINA networks. This test build stores the Boltz weights inside the executable. **Fixed-pose inference currently requires a separate Python environment** with Boltz 2.2.1, Boltzina commit `227f2e534a23c8bdecf50f5f37af6d81069e84ec`, PyTorch and the local chemical-component dictionary. Native inference and clean-host distribution are under development. This edition has its own filename and can coexist with `kite`.

## Score a prepared pose

Set `KITE_AFFINITY_PYTHON` to the configured Python executable and `BOLTZ_CACHE` to a directory containing `mols/`. Use the saved coordinates, matching MSA and Boltz-prepared record for the ligand. The prepared dataset has `apex/ID/pre_affinity_ID.npz`, `records/ID.json`, `msa/`, `constraints/` and `mols/`. Add the pinned Boltzina checkout to the interpreter's Python path if it is installed from source.

```sh
kite-affinity score ./prepared --case P000422 --device cuda --warmup --output-dir ./scores
kite-affinity score ./prepared --case-list ids.txt --device cpu --output-dir ./scores
```

The output records the two raw heads, their mean, `ranking_score` (negative mean, higher ranks stronger), prepared geometry and embedded model digests, device and timings. The raw outputs estimate log10(IC50 / µM). Ki and Kd rank correlations are evaluated separately against experimental pK. GPU memory is reported both as peak allocated and peak reserved by PyTorch. The warm measurement includes tensor preparation and the two heads. No pose search or diffusion is called. The single-case and batch commands use the same pipeline. Existing output files for the specified case IDs are replaced on successful scoring.

## Reproduce the experimental build

Run `python prepare_core.py /path/to/verified-standalone.4-source /path/to/new-build-tree`, then build the new tree with the standalone.4 release's Cargo toolchain, embedded CNN assets and `standalone-cpu,cuda-cnn` features. The preparation script checks the hashes of all 500 core files. It changes the CLI entry point and adds the fixed-pose command. Run `python pack.py /path/to/new/kite3 /path/to/kite-affinity /path/to/local/weights.pt` in the pinned Boltzina environment. The packer creates the FP16 bundle from the known local checkpoint when the weights file does not exist. Keep generated weights and test binaries outside version control.
