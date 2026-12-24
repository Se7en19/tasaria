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
| `herramientas/` | Extracción de datos, instalador y sitio local |

## Paquetes

Los dos se arman desde Linux. El de Windows usa [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild), LLVM y NSIS o Docker:

```sh
herramientas/paquete_linux.sh
rustup target add x86_64-pc-windows-gnu
herramientas/instalador_windows.sh
```

Para instalar tu copia del código, usa `herramientas/instalar_linux.sh`. Necesita Rust 1.95 o posterior.

## Capturas y video

Las imágenes de esta documentación salen de la aplicación, sin abrir una ventana:

```sh
TASARIA_ESCALA=2 TASARIA_CAPTURA=carpeta cargo test --release captura::captura
herramientas/videos_sitio.sh   # videos de la página, necesita ffmpeg
```

## Reglas para los datos

- No se deben inventar tasas, claves ni fundamentos legales. Cada dato lleva fuente y fecha.
- Un dato desconocido nunca vale `0`.
- No se deben agregar datos reales de clientes, ni en pruebas ni en capturas.
