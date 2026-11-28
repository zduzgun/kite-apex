# 5V8O / 8ZM example

This example runs a known-pocket CPU docking job using a human cGAS crystal structure. It is intended for checking installation and input formats.

- `receptor.pdb` is derived from author chain A of PDB 5V8O, deposited by J. Hall and colleagues. It retains protein `ATOM` records and deposited structural Zn A601. Alternate location A is retained alongside unlabelled records, with selected alternate labels cleared. Water, bound ligand, chain B and other records are excluded. [RCSB PDB 5V8O](https://www.rcsb.org/structure/5V8O) · [PDB DOI](https://doi.org/10.2210/pdb5V8O/pdb)
- `ligand.sdf` comes from the RCSB Chemical Component Dictionary ideal V2000 SDF for component 8ZM. The seven explicit hydrogens and their bonds were removed. The 16 heavy atoms retain their ideal coordinates, order and heavy-atom bond orders. [RCSB 8ZM](https://www.rcsb.org/ligand/8ZM) · [Upstream ideal SDF](https://files.rcsb.org/ligands/view/8ZM_ideal.sdf)
- `box.json` centers a 20 Å cube on the axis-aligned heavy-atom bounds of deposited 8ZM A602. The center is in the receptor's coordinate frame. The input SDF uses the CCD ideal conformer. [Deposited PDB coordinates](https://files.rcsb.org/download/5V8O.pdb)

The example uses wwPDB archive data under CC0 1.0. Please credit the original structure authors. [wwPDB usage policy](https://www.wwpdb.org/about/usage-policies) · [RCSB usage policy](https://www.rcsb.org/pages/policies)

The alpha.3 Hop CPU run produced nine poses on local Windows x86-64 and Linux x86-64 under WSL. Run the commands in the quickstart to generate outputs.

[Example ZIP](KITE-Apex-example-5V8O.zip) · [Example SHA-256](EXAMPLE-SHA256SUMS) · [Quickstart](QUICKSTART.md)
