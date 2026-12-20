param(
    [string]$Target = "x86_64-pc-windows-msvc"
)
$ErrorActionPreference = "Stop"
rustup target add $Target
cargo build --release --bins --target $Target
