# KITE Apex and KITE Apex Affinity

The two editions are **KITE Apex** and **KITE Apex Affinity**. Both use the same versioned KITE docking core and three-model GNINA pose ranking. Choose KITE Apex for docking and CNN scoring. The experimental KITE Apex Affinity build also scores a saved pose with the two Boltz-2 regression heads. Its first end-to-end test uses an external Boltzina/PyTorch runtime and a prepared fixed pose with an MSA.

| Edition | Executable | Windows x86-64 | Linux x86-64 |
| --- | --- | ---: | ---: |
| KITE Apex | `kite` | 39.24 MB measured | 40.88 MB measured |
| KITE Apex Affinity, experimental | `kite-affinity` | 460.82 MB measured | 462.45 MB measured |

Sizes use decimal MB. Both experimental executables include the same 421,568,081-byte model and configuration. The baseline is the standalone.4 delivery. The Python environment and chemical-component dictionary used in the affinity replay are external to these sizes.

### How the editions fit together

* Build the affinity edition as an opt-in target with its own artifacts and release tags. Keep one source of truth for the four docking modes. Tie each affinity build to the exact core revision used for its standard counterpart.
* The standard standalone build already supports CUDA for the three GNINA CNNs. GPU operation requires a supported device and runtime. The extended edition adds a second model for predicting affinity from a fixed geometry and the corresponding sequence alignment.
* Preserve the CNN-selected pose and rank. Report the Boltz regression values and their mean in distinct fields from GNINA pose scores and predicted affinities. Preserve the pose hash and record the alignment and weights used.
* Distribute platform-specific executables under distinct names so both can be installed together. Verify on a clean host which CUDA and inference libraries are required before describing the new executable as self-contained.

### Fixed-pose benchmark

On 406 archived Apex Top1 ligand–series pairs, the Linux Affinity executable reproduced both regression outputs of the matched FP16-weight H100 reference exactly (812 scalar comparisons). Against the FP32-weight reference, the absolute difference between the two-head means had median 0.00668 and maximum 0.03682. Nine pairs exceeded 0.02. Docking and pose ranking had finished before this replay.

| Experimental endpoint | Scored pairs | Pairs / series used for correlations | Median within-series Spearman / Pearson | Median warm H100 seconds per ligand |
| --- | ---: | ---: | ---: | ---: |
| Ki | 228 | 226 / 12 | 0.430 / 0.440 | 2.73 |
| Kd | 178 | 171 / 8 | 0.798 / 0.786 | 2.29 |

Timing starts with the prepared pose and alignment when the model is resident. Both executables passed the CLI and docking-profile comparison with the standard build. The scientific replay used Linux. Windows native affinity inference, fresh-host installation and docking-output regression for the extended edition remain open.

### Acceptance before release

1. Compare ordinary docking outputs between editions using the same core, inputs, seed, budget and device. Record differences in coordinates, ranks, CNN pose scores and CNN affinities.
2. Qualify the separate native inference implementation on the same poses and alignments. Compare each output and measure peak memory and per-ligand time on CPU and GPU.
3. Test the installable artifacts and their runtime requirements on clean Windows and Linux hosts before offering a standalone release.

The [experimental build and replay instructions](../editions/affinity/README.md) describe the fixed-pose path and its dependencies.
