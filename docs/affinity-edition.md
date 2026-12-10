# KITE Apex and KITE Apex Affinity

The proposed distribution offers two executables per platform. Both use the same versioned KITE docking core and three-model GNINA pose ranking. Choose **KITE Apex** for pose generation and CNN scoring. Choose **KITE Apex Affinity** to also score a saved pose with the two Boltz-2 affinity regression heads.

| Edition | Proposed executable | Windows x86-64 | Linux x86-64 |
| --- | --- | ---: | ---: |
| KITE Apex | `kite` | 39.24 MB measured | 40.88 MB measured |
| KITE Apex Affinity, experimental | `kite-affinity` | 460.50 MB estimate | 462.13 MB estimate |

Sizes use decimal MB. The measured baseline is the standalone.4 delivery. The estimates add a measured 421,257,897-byte FP16 weight archive to that baseline. The final inference code and any bundled runtime will affect the download size.

### How the editions fit together

* Build the affinity edition as an opt-in target with its own artifacts and release tags. Keep one source of truth for the four docking modes. Tie each affinity build to the exact core revision used for its standard counterpart.
* The standard standalone build already supports CUDA for the three GNINA CNNs. GPU operation requires a supported device and runtime. The extended edition adds a second model for predicting affinity from a fixed geometry and the corresponding sequence alignment.
* Preserve the CNN-selected pose and rank. Report the Boltz regression values and their mean in distinct fields from GNINA pose scores and predicted affinities. Preserve the pose hash and record the alignment and weights used.
* Distribute platform-specific executables under distinct names so both can be installed together. Verify on a clean host which CUDA and inference libraries are required before describing the new executable as self-contained.

### Acceptance before release

1. Compare ordinary docking outputs between editions using the same core, inputs, seed, budget and device. Record differences in coordinates, ranks, CNN pose scores and CNN affinities.
2. With weights embedded, score a saved Apex pose, then replay the 406 prespecified ligand–series pairs. Compare both regression heads with the reference model on matching inputs. Report within-series Spearman and Pearson for Ki and Kd separately.
3. Report CPU/GPU wall time per ligand with the model resident, startup time, peak memory, final executable sizes and runtime requirements for each platform. Publish the extended edition after these checks.

This document describes an experimental edition. The existing measured GPU timings are from the reference fixed-pose implementation.
