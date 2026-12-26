# Metal validation on Apple M5 Max

Local development check, 26 December 2026. The test compares the CPU and Metal CNN paths of the same native.5 derivative. It does not measure prediction success against a crystal structure or reproduce the full V7 benchmark.

## Paired runs

Each pair used the same input, seed and four CPU search engines. GNINA preselection and final pooled scoring used the requested CNN backend. In Apex+, KITE2 generated poses on Metal in both arms with its own scoring disabled. Its Q8 weights are separate from the three FP32 GNINA models. A CPU-labelled Apex+ run therefore still used a GPU for KITE2.

| Complex | Seed | Apex matching poses | Apex+ matching poses | First generator in Apex | First generator in Apex+ |
| --- | ---: | ---: | ---: | --- | --- |
| 5V8O | 20261201 | 99/99 | 109/109 | KITE3 | KITE3 |
| 8A9O | 20261201 | 168/168 | 178/178 | QVina2 | QVina2 |
| 9MJW | 20261202 | 69/69 | 77/77 | GNINA | GNINA |
| 10QH | 20261201 | 122/122 | 132/132 | GNINA | KITE2 |

The 954 comparisons include repeated use of the same four complexes across modes. All ranks and atom and bond records matched at exported SDF precision. All eight Top1 complex PDB files matched byte for byte. The largest per-network absolute differences were 3.07 × 10⁻⁶ for pose probability and 2.67 × 10⁻⁵ pK for affinity. The respective acceptance limits were 10⁻⁴ and 10⁻³ pK.

The 5V8O and 8A9O inputs came from the example archives. The 9MJW and 10QH runs used local F_Bench inputs with hydrogens removed and ligands rewritten in V2000 format using RDKit. Those inputs are outside this repository. The first paired runs used a development binary before additional batch and saved-pose CLI changes. Elapsed times from those runs are omitted because of concurrent builds.

## Repeated timing on 5V8O

The final local executable used all available CPU workers and exported all poses. Each run started a new process. Times come from the application's elapsed-time fields. The final CNN time includes scoring the shared pool, while GNINA preselection belongs to the search stage.

| Mode | Paired repeats | Total with CPU CNNs | Total with Metal CNNs | Final CPU CNN | Final Metal CNN |
| --- | ---: | ---: | ---: | ---: | ---: |
| Apex | 3, median | 4.64 s | 2.33 s | 2.15 s | 0.64 s |
| Apex+ | 1 | 11.15 s | 9.43 s | 2.40 s | 0.74 s |

Timing on one example does not predict speed on other complexes or devices. CPU and Metal results can differ near ties. No other Apple Silicon generation was tested.

## Reproduction checks

- [The 5V8O integration test](../tools/test_metal.py) ran against a separate source build with local, external model files. All 99 Apex and 109 Apex+ pose records passed again.
- All 14 Rust tests passed with the ignored hardware test enabled, including first and last depth slices, interior voxels and a zero grid. See [build and test commands](../METAL.md#checks).
- In local simulated error checks the two recognized KITE2 failure codes reproduced the standard Apex ranking. A report containing the wrong seed was rejected.
- A Mac build without the Metal feature passed a compile check. A physically GPU-less fallback machine was not tested.
