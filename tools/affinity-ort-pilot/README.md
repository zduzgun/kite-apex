# Fixed-pose Rust inference pilot

This development tool evaluates the Boltz affinity trunk and both regression heads on unscored, featurized inputs. It uses the ONNX Runtime C API through the Rust `ort` crate. Build from this directory with `cargo build --release --locked`. Set `ORT_DYLIB_PATH` to the installed ONNX Runtime shared library. The CUDA provider additionally requires its matching CUDA libraries.

```sh
kite-affinity-ort-pilot ./graphs ./case-features cuda
kite-affinity-ort-pilot ./graphs ./case-features cpu
```

The graphs directory contains `init.onnx`, `cycle.onnx`, `stack.onnx`, `end.onnx` and sixteen parameter sets named `weights00`, `weights04`, through `weights60`. All sets use the same four-layer session. Six passes run the input and five recycling steps. Each parameter set and each case uses an `inputs.json` tensor inventory and one little-endian binary file per tensor. Prepared inputs include the ligand and receptor geometry, masks and MSA features. The pilot currently accepts tensors prepared for linear receptor chains. No learned receptor embeddings or prediction scores are supplied as inputs.

Each run emits the two raw regression outputs, their mean and elapsed forward time. The timing starts after loading graphs, tensors and parameters. It excludes structure preparation, MSA feature generation and model initialization. The edition command `kite-affinity score` uses the separately tested Boltzina/PyTorch backend.
