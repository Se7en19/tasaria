---
title: Development
description: Build, test and change Tasaria with Rust and Slint.
---

The app uses Rust and [Slint](https://slint.dev). It has no database or external services. The code and its names are in Spanish.

```sh
cargo run --release     # opens the app
cargo test --release    # runs the tests
```

## Structure

| Path | Contents |
|---|---|
| `src/calculo.rs` | Assessment rules, no interface |
| `src/catalogo.rs` | Reading and searching the data |
| `src/almacen.rs` | Operations file |
| `src/exportar.rs` | CSV and printable assessment |
| `src/app.rs`, `src/operacion.rs` | Glue between interface and logic |
| `ui/` | Slint interface |
| `datos/` | Catalogs and their official sources |
| `herramientas/` | Windows installer |

## Packages

The Linux program comes from `cargo build --release`, with Rust 1.95 or later. The Windows installer is built from Linux, with [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild), LLVM and NSIS or Docker:

```sh
rustup target add x86_64-pc-windows-gnu
herramientas/instalador_windows.sh
```

## Screenshots and video

The images in these docs come from the app, without opening a window:

```sh
TASARIA_ESCALA=2 TASARIA_CAPTURA=folder cargo test --release captura::captura
```

## Data rules

- Never invent rates, codes or legal basis. Every value has a source and a date.
- An unknown value is never `0`.
- Never add real client data, in tests or screenshots.
