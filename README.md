<p align="center">
  <img src="docs/marca/icono-app.svg" width="96" alt="Símbolo de Tasaria: una T formada por la raya del total">
</p>

<h1 align="center">Tasaria</h1>

<p align="center">Calcula las contribuciones de una importación a México en tu computadora.</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="landing/capturas/calculo-oscuro.webp">
  <img src="landing/capturas/calculo-claro.webp" alt="Una operación en Tasaria con su liquidación de nueve renglones">
</picture>

Tasaria es una app de escritorio para agentes aduanales, importadores y estudiantes. Calcula IGI, cuota compensatoria, IEPS, DTA, IVA, prevalidación y contraprestación, y muestra la operación y la fuente de cada renglón. Tus operaciones se guardan en un archivo de tu equipo y no se envían a ningún servidor. No hay telemetría, y la cuenta es opcional.

> [!WARNING]
> Es una herramienta de apoyo. No sustituye al agente aduanal ni a la autoridad, y se entrega sin garantía. Ningún agente aduanal ha validado el cálculo todavía.

## Qué incluye

- **Cálculo** con nueve renglones. Un dato que falta dice «Falta» y el total queda parcial. Nunca se rellena con cero.
- **Tarifa** con 11,556 registros con NICO y los textos de partida y subpartida de la ley.
- **Cuotas compensatorias**, Incoterms, aduanas y fracciones favoritas.
- **Operaciones** guardadas, con filtros, duplicado y exportación a CSV.
- **Liquidación imprimible** en HTML.
- **Borrador del pedimento** en PDF y CSV, con los campos del Anexo 22. No tiene validez ante la aduana.
- **Cuenta opcional** con [Better Auth](https://better-auth.com), administrado por AWS Amplify. Solo guarda nombre, correo y sesiones.
- Tema claro y oscuro, y uso completo con teclado.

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
| `landing/` | Página de la app, capturas y videos |
| `docs/marca/` | Logotipo |

### Compilar los ejecutables

```sh
# Linux
herramientas/paquete_linux.sh

# Windows, desde Linux. Necesita rustup, cargo-zigbuild, zig, LLVM y NSIS o Docker.
rustup target add x86_64-pc-windows-gnu
herramientas/instalador_windows.sh
```

### Servidor de cuentas

`amplify.jsonc` define el inicio de sesión y `recursos/cuenta.json` guarda su dirección pública y su clave publicable, que no es secreta. Con `"servidor": ""`, la app se compila sin cuentas. `"registro": false` y `disableSignUp` cierran el alta de cuentas nuevas.

Para probar el ciclo completo de una cuenta, levanta un servidor local con `aws amplifygen3 local run` y ejecuta:

```sh
TASARIA_PRUEBA_CUENTA=http://localhost:3001 TASARIA_PRUEBA_CORREO=http://localhost:8025 cargo test --release cuenta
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

No aplica tasas preferenciales de tratados, no incluye RRNA ni NOM, no decide si una mercancía causa IEPS y solo conoce la cuota mínima del DTA de 2026. La lista completa está en [Límites](docs-sitio/src/content/docs/limites.md).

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

El código de Tasaria tiene licencia [Apache 2.0](LICENSE), que excluye garantía y responsabilidad. Los créditos de terceros están en [NOTICE](NOTICE) y sus textos en [LICENCIAS.txt](recursos/LICENCIAS.txt). El uso de la app y del sitio sigue los [términos de uso](docs-sitio/src/content/docs/terminos.md) y el [aviso de privacidad](docs-sitio/src/content/docs/aviso-de-privacidad.md). La app usa Slint con su licencia gratuita, que pide mostrar su crédito. Inter e IBM Plex Mono tienen licencia OFL, y los iconos Lucide, licencia ISC.
