<p align="center">
  <img src="docs/marca/icono-app.svg" width="96" alt="Símbolo de Tasaria: una T formada por la raya del total">
</p>

<h1 align="center">Tasaria</h1>

<p align="center">Calcula las contribuciones de una importación a México en tu computadora.</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="landing/capturas/calculo-oscuro.webp">
  <img src="landing/capturas/calculo-claro.webp" alt="Una operación en Tasaria con su liquidación de nueve renglones">
</picture>

Tasaria es una app de escritorio para agentes aduanales, importadores y estudiantes. Calcula IGI, cuota compensatoria, DTA, IVA, prevalidación y contraprestación, y muestra la operación y la fuente de cada renglón. Tus operaciones se guardan en un archivo de tu equipo: no hay cuenta, servidor ni telemetría.

> [!WARNING]
> Es una herramienta de apoyo. No sustituye al agente aduanal ni a la autoridad, y se entrega sin garantía. Ningún agente aduanal ha validado el cálculo todavía.

## Qué incluye

- **Cálculo** con nueve renglones. Un dato que falta dice «Falta» y el total queda parcial. Nunca se rellena con cero.
- **Tarifa** con 11,556 registros con NICO y los textos de partida y subpartida de la ley.
- **Cuotas compensatorias**, Incoterms, aduanas y fracciones favoritas.
- **Operaciones** guardadas, con filtros, duplicado y exportación a CSV.
- **Liquidación imprimible** en HTML.
- Tema claro y oscuro, y uso completo con teclado.

## Instalar

**Linux.** Necesitas Rust 1.95 o posterior. El script agrega Tasaria al menú de aplicaciones y no usa `sudo`.

```sh
herramientas/instalar_linux.sh
```

**Windows.** Copia `dist/windows/Tasaria.exe` y ábrelo. No tiene firma digital y falta probarlo en un equipo con Windows.

`dist/` no se guarda en el repositorio. [Compilar los ejecutables](#compilar-los-ejecutables) explica cómo generarlos.

## Desarrollar

```sh
cargo run --release     # abre la app
cargo test --release    # ejecuta las pruebas
herramientas/ver_sitio.sh   # página y documentación en http://127.0.0.1:4400
herramientas/videos_sitio.sh   # vuelve a grabar los videos de la página, con ffmpeg
```

| Ruta | Contenido |
|---|---|
| `src/` | Cálculo, catálogos, almacenamiento y exportación, en Rust |
| `ui/` | Interfaz en [Slint](https://slint.dev) |
| `datos/` | Catálogos con su fuente y fecha |
| `docs-sitio/` | Documentación, con Astro Starlight |
| `landing/` | Página de la app, capturas y videos |
| `docs/marca/` | Logotipo |

### Compilar los ejecutables

```sh
# Linux. La opción quita la ruta de tu carpeta personal del programa.
RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --target-dir target/dist
install -D target/dist/release/tasaria dist/linux/tasaria

# Windows, desde Linux. Necesita rustup, cargo-zigbuild, zig y LLVM.
rustup target add x86_64-pc-windows-gnu
RUSTFLAGS="--remap-path-prefix=$HOME=/build" CROSS_COMPILE=llvm- cargo zigbuild --release --target x86_64-pc-windows-gnu
install -D target/x86_64-pc-windows-gnu/release/tasaria.exe dist/windows/Tasaria.exe
```

### Publicar el sitio

La página y la documentación se publican en AWS Amplify como archivos estáticos. La app no se ejecuta en AWS, y las operaciones de cada persona siguen en su equipo.

```sh
aws login
TASARIA_SITIO=https://dominio herramientas/publicar.sh            # entorno de prueba
TASARIA_SITIO=https://dominio herramientas/publicar.sh production
```

El script sube solo `dist/sitio`. No uses `aws amplifygen3 deploy` sin él: ese comando sube todo el proyecto.

## Límites

No aplica tasas preferenciales de tratados, no incluye RRNA ni NOM, no calcula IEPS y solo conoce la cuota mínima del DTA de 2026. La lista completa está en [Límites](docs-sitio/src/content/docs/limites.md).

## Marca

| | Uso |
|---|---|
| <img src="docs/marca/icono-app.svg" width="40" alt=""> | `icono-app.svg`: icono de la app |
| <img src="docs/marca/icono-16.svg" width="24" alt=""> | `icono-16.svg`: tamaños de 16 px, sin la línea fina |

El símbolo es una T. Su travesaño es la raya que se dibuja sobre un total. `simbolo.svg` va sobre fondo claro y `simbolo-claro.svg` sobre fondo oscuro.

| Color | Claro | Oscuro |
|---|---|---|
| Tinta | `#111728` | `#1C2338` |
| Azul | `#1E3FA8` | `#9DB4FF` |
| Lienzo | `#F5F5F4` | `#0F1012` |
| Aviso | `#8A4B00` | `#E5B062` |

La letra es Inter. IBM Plex Mono se usa solo para claves. Las reglas completas están en [DESIGN.md](DESIGN.md). El nombre «Tasaria» es provisional.

## Licencias

La licencia del proyecto está por decidir. La app usa Slint con su licencia gratuita, que pide mostrar su crédito. Inter e IBM Plex Mono tienen licencia OFL, y los iconos Lucide, licencia ISC.
