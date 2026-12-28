# Rusty for macOS

Install the Xcode Command Line Tools and a Rust toolchain, then run from the Rusty checkout:

```sh
cargo run --locked --release -p rusty
```

Cargo builds the executable at `target/release/Rusty`. Your Rusty session and settings are stored in `~/Library/Application Support/Rusty`. Build configuration disables Rustify’s update check.

## Building with GitHub Actions

The release workflow defines the macOS packaging steps. For local packaging, see [package-macos.sh](scripts/package-macos.sh).
