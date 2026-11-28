# KITE Apex 1.0.0-alpha.3 release notes

KITE Apex docks a ligand into a known receptor pocket and ranks the resulting poses with three GNINA CNNs. It accepts a receptor PDB, a single heavy-atom ligand SDF and a pocket-box JSON. Hop, Cruise, Soar and Apex use progressively broader combinations of search engines. Cruise is the default.

## Proposed release assets

These names describe the planned release layout. The documentation review repository carries the guide and example. Use a separately supplied local Alpha.3 package for the executable and matching build materials.

| Asset | Use |
| --- | --- |
| `KITE-Apex-1.0.0-alpha.3-windows-x86_64.zip` | Windows x86-64 |
| `KITE-Apex-1.0.0-alpha.3-linux-x86_64.zip` | Linux x86-64 |
| `KITE-Apex-1.0.0-alpha.3-source.tar.gz` | Matching source, build instructions and third-party notices |
| `SHA256SUMS` | Checksums for the three release archives |
| `QUICKSTART.md` | Installation, first run and input formats |
| `KITE-Apex-example-5V8O.zip` | 5V8O receptor, 8ZM ligand and pocket box for a short CPU run |
| `EXAMPLE-SHA256SUMS` | Checksum for the example archive |

All four profiles require a one-time local preparation of MMFF94 parameter data and three GNINA ONNX models. Follow the `QUICKSTART.md` release asset and the `MODELS.md` included with your package. The distributions load these files from disk and validate their SHA-256 values. The archives contain the preparation scripts. CPU scoring is included. CUDA scoring requires a compatible driver and user-provided ONNX Runtime.

## Reference checks

In the local DEV20 Apex CPU comparison with alpha.2, both Windows x86-64 and Linux x86-64 under WSL matched all 20 cases and all 2,782 ranked poses per platform. The three per-model pose and affinity scores, pose SDF, results CSV and top-ranked complex matched. Rebuilds from the source archive exercised the modified Meeko code on both platforms and modified GNU libc-derived math on Windows. Both rebuilds reproduced the 105-pose 5V8O reference case.

The separate quickstart example uses RCSB 5V8O/8ZM inputs prepared for this release. The Hop CPU run yielded nine poses on each of the two local platforms, with identical pose SDF, results CSV and top-ranked complex.

## Licensing

Original KITE Apex software is licensed under Apache-2.0. Third-party components retain their applicable terms and notices. The Alpha.3 candidate requires separately obtained GNINA model weights and MMFF94 parameter data. See the [component licensing and distribution statement](LICENSING.md) for upstream terms, LGPL rebuild materials and example-data attribution.
