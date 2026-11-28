# KITE Apex 1.0.0-alpha.4 prerelease

Apex, Soar, Cruise and Hop accept a receptor PDB, a heavy-atom ligand SDF and a known pocket in UTF-8 TXT or JSON. TXT uses `center_x`, `center_y`, `center_z`, `size_x`, `size_y` and `size_z` in Å. TXT runs record the normalized box in `pocket.json`.

This prerelease is built from the Alpha.3 source under review with the original KITE Apex pose generators and CNN scoring. The Alpha.3 source and results remain the frozen comparison baseline. The Kabsch fixture test permits an absolute difference of 3e-14 for the two-pass transform and still checks the same number of input pairs. Set `KITE_KABSCH_STRICT=1` to require the original bit-for-bit assertion. The standalone SVD fixture remains bit exact.

## Assets

- Windows x86-64 and Linux x86-64 ZIPs with licenses, preparation tools and matching source.
- A matching source archive and SHA-256 checksums.
- PDB examples for the short 5V8O Hop run and the 8A9O Apex run, with both pocket formats.

Prepare MMFF94 parameters and the three GNINA ONNX models once using the [quickstart](../guide/QUICKSTART.md) and [model guide](../../MODELS.md). The packages contain CPU inference. CUDA inference needs a compatible driver and a user-supplied ONNX Runtime. See [component licensing](../../LICENSING.md), [source build instructions](../BUILD.md) and [LGPL rebuild instructions](../../RELINKING.md).

[Alpha.3 review record](ALPHA.3.md)
