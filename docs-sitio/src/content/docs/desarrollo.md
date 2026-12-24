---
title: Desarrollo
description: Compila, prueba y modifica Tasaria con Rust y Slint.
---

La aplicación usa Rust y [Slint](https://slint.dev). No tiene base de datos ni servicios externos.

```sh
cargo run --release     # abre la aplicación
cargo test --release    # ejecuta las pruebas
```

## Estructura

| Ruta | Contenido |
|---|---|
| `src/calculo.rs` | Reglas de la liquidación, sin interfaz |
| `src/catalogo.rs` | Lectura y búsqueda de los datos |
| `src/almacen.rs` | Archivo de operaciones |
| `src/exportar.rs` | CSV y liquidación imprimible |
| `src/app.rs`, `src/operacion.rs` | Unión entre la interfaz y la lógica |
| `ui/` | Interfaz en Slint |
| `datos/` | Catálogos y sus fuentes oficiales |
| `herramientas/` | Instalador de Windows |

## Paquetes

El programa de Linux sale de `cargo build --release`, con Rust 1.95 o posterior. El instalador de Windows se arma desde Linux, con [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild), LLVM y NSIS o Docker:

```sh
rustup target add x86_64-pc-windows-gnu
herramientas/instalador_windows.sh
```

## Capturas y video

Las imágenes de esta documentación salen de la aplicación, sin abrir una ventana:

```sh
TASARIA_ESCALA=2 TASARIA_CAPTURA=carpeta cargo test --release captura::captura
```

## Reglas para los datos

- No se deben inventar tasas, claves ni fundamentos legales. Cada dato lleva fuente y fecha.
- Un dato desconocido nunca vale `0`.
- No se deben agregar datos reales de clientes, ni en pruebas ni en capturas.
