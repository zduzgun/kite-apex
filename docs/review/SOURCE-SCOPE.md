# Alpha.3 source review scope

The frozen Alpha.3 local outputs and archives are the reference for this review. The matching source archive SHA-256 is `5ccc64518f949411015cf43c71e2c486a559f968488a8970d5e55c8ba8e2a5ef`.

- The review source rewords eight historical Open Babel comments in six Rust files. The port attribution and third-party terms remain in [PROVENANCE.md](../../PROVENANCE.md), [LICENSING.md](../../LICENSING.md), [NOTICE](../../NOTICE) and the component license files.
- The review source omits 12 development ligand SDFs, their expected results and the tests that directly embed those fixtures. The fixture-free assertions, Kabsch tests, MMFF94 API tests and optional local MMFF94 sweep remain. The original fixtures and regression tests are preserved with the local baseline. The separate [PDB examples](../../examples/README.md) have their own provenance.
- The MMFF94 parameter data and three GNINA model payloads are obtained and prepared locally under their applicable terms. See [MODELS.md](../../MODELS.md) and the [quickstart](../guide/QUICKSTART.md).

The Linux and Windows GNU targets passed locked Cargo checks and development builds with `cuda-cnn`. Both resulting executables listed all four profiles. On Linux, 43 `apex_ga` unit tests and the separate MMFF94 API integration test passed. The optional local sweep was ignored. The two-pass Kabsch bit-exact integration assertion failed at case 0, R[0][0]. The unmodified Alpha.3 archive reproduced the same result in the same environment. The actual bits were `13824371200110305285` and the fixture expected `13824371200110305276`. The assertion remains active. The frozen binaries embedded the previous source archive, so the next binary package needs its own build and matching source checks.

[Earlier documentation figures](figures/FIGURE-REVIEW.md)
