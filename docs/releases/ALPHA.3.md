# KITE Apex 1.0.0-alpha.3 review

Alpha.3 is the frozen local Windows and Linux x86-64 baseline. The [source build](../BUILD.md), [quickstart](../guide/QUICKSTART.md), [examples](../../examples/README.md) and [licensing statement](../../LICENSING.md) accompany the private repository review.

Every docking profile uses KITE-GA and the three-model GNINA CNN ensemble. Prepare four external data files once. Run a known-pocket job with one receptor PDB, one heavy-atom ligand SDF and a box JSON. CPU inference is built in. CUDA scoring uses a separately supplied ONNX Runtime and a compatible driver.

## Local verification

On Windows x86-64 and Ubuntu 24.04 WSL x86-64, Alpha.3 matched Alpha.2 on 20/20 DEV20 CPU cases and 2,782 ranked poses per platform. The three models' pose and affinity scores, SDF, results CSV and Top1 complex matched. Rebuild tests with modified Meeko on both platforms and GNU libc-derived math on Windows reproduced the 105-pose 5V8O reference.

## Release files

The frozen binary ZIPs include their original matching source tar. That source includes development data whose redistribution provenance remains open. Use the [source review scope](../review/SOURCE-SCOPE.md) and [rebuild instructions](../../RELINKING.md) to review the next packages. The examples available in this branch have their own checksums and attribution. The source review also reproduced an existing Kabsch bit-exact test mismatch. See the [test details](../review/SOURCE-SCOPE.md).

A prerelease needs Windows and Linux binary archives, the matching source, license and notice files, checksums and the documented examples. Verify the new archives and rerun DEV20 and the applicable LGPL rebuild checks on the packaged sources before attaching binary assets. Resolve the Kabsch test expectation for the supported release toolchains while keeping the strict parity check available.
