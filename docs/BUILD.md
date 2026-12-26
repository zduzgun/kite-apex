# Native chemistry development build

For Apple Silicon, use the [Metal build and checks](../METAL.md). The following instructions cover the inherited non-Metal paths.

Use the Cargo root and [runtime requirements](../README.md). Rust 1.99.1 with the x86_64-unknown-linux-gnu target was used for local type checking. Provide a suitable native toolchain for linking on your target.

```sh
cargo check --locked --features embedded-cnn
cargo check --locked --features benchmark-controls
cargo check --locked --features benchmark-controls,cuda-cnn
cargo build --release --locked --features embedded-cnn
```

For benchmark seeds build with benchmark-controls. Set KITE3_BENCH_SEED to the requested integer. Keep full output when comparing poses. Do not set a generator subset or pool-only override for the control.

The feature name embedded-cnn enables scoring support. Model files are read from KITE_CNN_MODEL_DIR. The separate standalone-cpu feature requires build-time data excluded here. No external per-case preparation sidecars are part of this package.
