# KITE Apex+ native chemistry candidate

**Private experimental source.** Version 1.0.0-rc.3.native.4. The V7 control remains the scientific reference. This version has no certified F_Bench Top1 result.

## Native.4 configuration

Read the [native.4 scope and build guide](NATIVE4.md). The raw preparation changes are active with native-h-relax. QVina2 and KITE-GA construct the peptide sites in Rust. KITE-GA retains relaxed ligand hydrogens, while QVina2 uses the heavy-atom input with polar-site counting and search-frame conversion. The earlier archived input controls remain available for testing.

## Inherited native.3 configuration

Read [the native preparation and build guide](NATIVE3.md) first. The tested raw-ligand path uses the optional native-h-relax feature with a local Chematic FF type correction. It keeps supplied coordinates fixed, optimizes added hydrogen sites and passes only the new polar sites to GNINA. Geometry-only builds retain an approximate completion path. The receptor model uses local geometry and component conventions developed on the regression set.

## What the Rust code computes

* The SDF graph, implicit polar sites, aromaticity, coordinates and CNN channels come from the input atoms and bonds. The receptor features come from PDB atoms, residue names, charges and local geometry. No per-pose chemistry file, receptor patch map, case identifier or external chemical preparation executable is required for these transformations.
* The GNINA arm performs refinement, three-CNN preselection and diversity filtering even for raw Apex inputs. The search and the shared ranking have separate feature conventions. The shared CNN path uses the same coordinate-frame order with or without optional prepared inputs.
* Native KITE-GA constructs a rotor tree when a prepared tree is absent. The optional PDBQT path remains available to reproduce older controls.
* Apex+ uses an external KITE2 launcher on Linux. Verified E_NO_VALID_SAMPLE and E_RES_NUMBERING reports with the expected seed and exit code continue with the four native Apex engines in the same process. Other errors propagate.
* The new chemistry code does not require Open Babel or archived preparation tables at runtime. This does not cover generation of a new 3D structure, synthesis of training weights or KITE2 sampling.

## Building and using the candidate

Use this directory as the Cargo root. See [the build notes](docs/BUILD.md) and [the model notes](MODELS.md). Supply the three verified ONNX files in KITE_CNN_MODEL_DIR and the MMFF94 file in KITE_MMFF94_DATA when using KITE-GA. Model files, MMFF94 data and the external launcher are excluded from this source archive. Keep the input ligand's explicit hydrogen coordinates if available.

```sh
# For the validated preparation path, build as described in NATIVE3.md first.
target/release/kite3 type-raw receptor.pdb poses.sdf
target/release/kite3 score receptor.pdb poses.sdf
target/release/kite3 dock --mode apex --output-poses all receptor.pdb query.sdf config.txt apex-output
target/release/kite3 dock --mode apex+ --kite2 /path/to/kite2 --output-poses all receptor.pdb query.sdf config.txt plus-output
```

The CPU scoring path uses Rust and tract. The optional cuda-cnn feature needs an appropriate GPU runtime. Cargo check for a Linux target is a static build check. A linked release and full Linux KITE2 execution still require separate verification.

## Limits of the local regression

On the development panel, three receptor stages agreed for 308 complexes. The GNINA arm was run afresh for one complex at three seeds. The 382-run comparison re-scored the shortlisted GNINA poses after reconstructing polar sites on the archived heavy-atom geometries. It preserved the shortlisted order but the individual CNN outputs were numerically different. The reference layout comparison on the archived full pools measures feature parity only. No full-panel docking or independent generalization test is implied.

License and provenance files include historical records. This private development snapshot grants no new rights to any third-party components. Distribution has not been cleared.
