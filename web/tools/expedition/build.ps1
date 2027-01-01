# Compile from the installed nightly toolchain's own vendored rust-src. No network or installation.
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path "$PSScriptRoot/../../..").Path
$config = Join-Path (rustc +nightly --print sysroot) 'lib/rustlib/src/rust/library/.cargo/config.toml'
$target = Join-Path $repo 'target/arcade'
cargo +nightly build --offline --locked --release --manifest-path "$PSScriptRoot/Cargo.toml" --target-dir $target -Z build-std=core,compiler_builtins --target wasm32-unknown-unknown --config $config
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
Copy-Item "$target/wasm32-unknown-unknown/release/expedition.wasm" "$repo/web/public/grove/expedition.wasm"
