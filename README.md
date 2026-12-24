<p align="center">
  <img src="docs/marca/icono-app.svg" width="96" alt="Símbolo de Tasaria: una T formada por la raya del total">
</p>

<h1 align="center">Tasaria</h1>

<p align="center">Calcula las contribuciones de una importación a México en tu computadora.</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="landing/capturas/calculo-oscuro.webp">
  <img src="landing/capturas/calculo-claro.webp" alt="Una operación en Tasaria con su liquidación de nueve renglones">
</picture>

Tasaria es una app de escritorio para agentes aduanales, importadores y estudiantes. Calcula IGI, cuota compensatoria, IEPS, DTA, IVA, prevalidación y contraprestación, y muestra la operación y la fuente de cada renglón. Tus operaciones se guardan cifradas en un archivo de tu equipo y no se envían a ningún servidor. No hay telemetría ni cuentas. La app trabaja sin internet: solo se conecta si enciendes el aviso de versiones nuevas o lo buscas a mano.

> [!WARNING]
> Es una herramienta de apoyo. No sustituye al agente aduanal ni a la autoridad, y se entrega sin garantía. Ningún agente aduanal ha validado el cálculo todavía.

## Qué incluye

- **Cálculo** con nueve renglones. Un dato que falta dice «Falta» y el total queda parcial. Nunca se rellena con cero.
- **Tarifa** con 11,556 registros con NICO y los textos de partida y subpartida de la ley.
- **Cuotas compensatorias**, Incoterms, aduanas y fracciones favoritas.
- **Tasas preferenciales** del T-MEC, el TLCUEM y el TIPAT, con su efecto en el DTA.
- **Permisos, avisos y NOM** de la Secretaría de Economía por fracción.
- **Operaciones** guardadas, con filtros, respaldo, exportación a CSV e historial de cambios.
- **Comparación** de antes y después para preparar una rectificación, y **simulación** de cambios sin tocar lo guardado.
- **Lectura de facturas** CFDI, Excel y CSV, línea por línea.
- **Liquidación imprimible** en HTML.
- **Borrador del pedimento** en PDF y CSV, con los campos del Anexo 22, y borrador del archivo M3 sin firma. No tiene validez ante la aduana.
- Tema claro y oscuro, cinco colores, tres tamaños de texto y uso completo con teclado.

## Instalar

Los paquetes están en [Releases](https://github.com/Se7en19/tasaria/releases), con `SHA256SUMS` para comprobarlos.

**Linux.** Descomprime `tasaria-x.y.z-linux-x86_64.tar.gz` y ejecuta `instalar.sh`. Agrega Tasaria al menú de aplicaciones y no usa `sudo`. Para compilar tu copia del código, usa `herramientas/instalar_linux.sh` con Rust 1.95 o posterior.

**Windows.** Abre `Tasaria-Setup-x.y.z.exe`. Instala Tasaria solo para tu usuario y no pide permisos de administrador. No tiene firma digital y falta probarlo en un equipo con Windows.

`dist/` no se guarda en el repositorio. [Compilar los ejecutables](#compilar-los-ejecutables) explica cómo generarlos.

## Versiones

Tasaria usa números `x.y.z`: `x` cambia si algo deja de ser compatible, `y` si hay funciones nuevas y `z` si solo hay correcciones. El número se cambia en `Cargo.toml`; la app, los paquetes y la página lo toman de ahí.

Para publicar una versión:

1. Cambia `version` en `Cargo.toml` y agrega su sección a [CHANGELOG.md](CHANGELOG.md).
2. Si cambiaron las dependencias, corre `herramientas/licencias.sh`.
3. Corre las pruebas, `herramientas/paquete_linux.sh` y `herramientas/instalador_windows.sh`.
4. Haz commit y push a `main`.
5. Corre `herramientas/lanzar.sh`. Crea la etiqueta y el release con las notas, los paquetes y sus sumas.
6. Publica el sitio con `herramientas/publicar.sh`.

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
| `web/` | Página de la app (Next.js) |
| `landing/` | Capturas, videos y letras de la página |
| `docs/marca/` | Logotipo |

### Compilar los ejecutables

```sh
# Linux. Necesita Docker: compila en Ubuntu 22.04 para que el programa abra en esa versión y en las posteriores.
herramientas/paquete_linux.sh

# Windows, desde Linux. Necesita rustup, cargo-zigbuild, zig, LLVM y NSIS o Docker.
rustup target add x86_64-pc-windows-gnu
herramientas/instalador_windows.sh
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

Solo trae tasas de tres tratados y las regulaciones de una dependencia, no decide si una mercancía causa IEPS y solo conoce la cuota mínima del DTA de 2026. La lista completa está en [Límites](docs-sitio/src/content/docs/limites.md).

## Marca

| | Uso |
|---|---|
| <img src="docs/marca/icono-app.svg" width="40" alt=""> | `icono-app.svg`: icono de la app |
| <img src="docs/marca/icono-16.svg" width="24" alt=""> | `icono-16.svg`: tamaños de 16 px, sin la línea fina |

El símbolo es una T. Su travesaño es la raya que se dibuja sobre un total. `simbolo.svg` va sobre fondo claro y `simbolo-claro.svg` sobre fondo oscuro.

| Color | Claro | Oscuro |
|---|---|---|
| Tinta | `#232323` | `#232323` |
| Menta | `#0F6B50` | `#8EDCC0` |
| Lienzo | `#F5F5F5` | `#0A0A0A` |
| Aviso | `#A8380F` | `#FF9E80` |

La letra es Inter. IBM Plex Mono se usa solo para claves. La app ofrece otros cuatro colores en Ajustes; el inicial es Menta. Las reglas completas están en [DESIGN.md](DESIGN.md). El nombre «Tasaria» es provisional.

## Licencias

El código de Tasaria tiene licencia [Apache 2.0](LICENSE), que excluye garantía y responsabilidad. Los créditos de terceros están en [NOTICE](NOTICE) y sus textos en [LICENCIAS.txt](recursos/LICENCIAS.txt). El uso de la app y del sitio sigue los [términos de uso](docs-sitio/src/content/docs/terminos.md) y el [aviso de privacidad](docs-sitio/src/content/docs/aviso-de-privacidad.md). La app usa Slint con su licencia gratuita, que pide mostrar su crédito. Inter e IBM Plex Mono tienen licencia OFL, y los iconos Lucide, licencia ISC.
