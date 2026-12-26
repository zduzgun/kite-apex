# Private native.4 preparation

Version 1.0.0-rc.3.native.4. Keep native.3 and V7 as separate controls. Use the dependency preparation in [NATIVE3.md](NATIVE3.md), including the verified Chematic FF correction. Build the product from this directory with the native-h-relax feature. In run metadata expect native-chem-4-mmff. Check the per-engine preparation fields as well.

## Changes

The standard heavy-only peptide path generates polar sites and role assignments in Rust. The adapter constructs temporary typed records in memory for the existing QVina2 and KITE-GA parsers. This path does not read a case-specific PDBQT, hydrogen template or archived pose. The original optional benchmark inputs remain separate. Residue names, missing backbone links and explicit hydrogens affect the route. Nonstandard or already hydrogenated receptors can take the general path. This is a compatibility model and does not infer all possible protonation states.

The KITE-GA path preserves supplied heavy-atom coordinates, relaxes newly added H sites with the existing MMFF94 dependency and exports the complete ligand at six decimals for the search. A bounded correction accepts only decreases of the squared free-site gradient norm near convergence. Native.3 polar completion used by GNINA is unchanged. V7-style symmetry counting and the original genetic search settings are retained. Explicit hydrogens, hydrogenated ligands in unsupported formats and fully raw V2000 inputs are distinct cases.

The QVina2 path uses the first heavy atom of the root group, three-decimal positions, recomputed local offsets, and a movable count that includes implicit N/O/S polar H. The existing torsion tree is retained. No new sampling budget multiplier or score correction is used.

## Evidence and limits

One rigid development case, 9MJW, was used to derive and test these rules on Windows. All 57 poses matched V7 at the same engine rank for 15 heavy atoms at SDF precision across three seeds. Five methyl hydrogen coordinates differed by 0.0001 Å. All 57 corresponding ligand frames and joint grids were identical at FP32 precision. This is an isolated search regression. The complete command, CNN predictions, flexible ligands, Linux runtime, accelerator performance, other cases, and aggregate success rate remain unverified for this revision. Do not reuse the V7 success rate as a native.4 measurement. Existing runtime data and redistribution requirements still apply.
