# Regression head parity check

Developer-only test of the final two Boltz-2 readouts. The input JSON contains two arrays of 128 pooled features for the same pose. A reference feature extractor supplies them. This test cannot score a PDB/SDF pair on its own.

Export the original model's plain state dictionary (`torch.save(model.state_dict(), path)`) and run `python pack_readouts.py state.pt head-weights.bin`. Build with `KITE_POOLED_WEIGHTS` set to the absolute path of that file. Run `cargo run --release -- pooled.json` from this directory. The binary prints the two raw regression outputs and their mean. Building the default docking package does not compile this test or embed these weights.
