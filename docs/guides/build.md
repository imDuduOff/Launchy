# Build

## Linux

```bash
cargo build --release --bins
```

## Windows depuis Arch Linux

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --bins --target x86_64-pc-windows-gnu
```

Le linker MinGW est configuré dans `.cargo/config.toml`.

## Windows natif

```powershell
powershell -ExecutionPolicy Bypass -File scripts/windows/build-windows.ps1
```

## macOS

```bash
cargo build --release --bins
```

Les deux binaires `launchy` et `gamecheck` doivent rester dans le même dossier de sortie.
