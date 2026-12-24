# SICEM

App de escritorio nativa que ayuda a llenar pedimentos y calcular contribuciones de comercio exterior en México.
Empezó como proyecto web de una clase. Este directorio es el inicio del proyecto serio.

## Decidido
- App nativa y rápida para Windows, macOS y Linux (Debian, Ubuntu, Arch, CachyOS, Omarchy).
- **Confidencial:** lo que genera el usuario se queda en su equipo. Sin telemetría y sin cuentas. Trabaja sin internet; la única conexión es el aviso de versiones nuevas (`src/version.rs`), apagado al instalar, pedido por el usuario el 24/12/2026. No agregues otra conexión sin preguntar. Hubo una cuenta opcional; el usuario la quitó en la 1.0.0 (23/12/2026) para no publicar su domicilio.
- **Configurable:** cada usuario adapta la app a su trabajo. No está hecha por expertos en comercio exterior.
- **Alcance inicial:** solo lo indispensable, con datos oficiales y actualizados.
- **Colaborativo:** el objetivo es que quienes trabajan en el área aporten.
- **Sin responsabilidad por el uso:** es una herramienta de apoyo. No sustituye al agente aduanal ni a la autoridad.
- La interfaz va en español de México.
- **Stack:** Rust con Slint (22/12/2026). La app está en `src/` y `ui/`; `cargo run --release` la abre y `cargo test --release` la prueba. `TASARIA_CAPTURA=carpeta cargo test --release captura` guarda capturas. La licencia gratuita de Slint exige su crédito en "Acerca de".
- Dos fases, ambas construidas (23/12/2026): cálculo y tablero con barra lateral, tema claro y oscuro. Estilo en `DESIGN.md`.
- **Repositorio:** `Se7en19/tasaria` en GitHub, público desde el 23/12/2026. El anterior quedó privado como `Se7en19/tasaria-archivo`. Los commits usan el correo privado de GitHub de la cuenta, sin líneas de coautoría: no pongas otro correo.
- **Operaciones:** un archivo local, `operaciones.json`, en la carpeta de datos del usuario (`TASARIA_DATOS` la cambia). Permiso 0600 en Linux, cifrado desde la 1.1.0 (`src/boveda.rs`).
- **Publicación (23/12/2026, pedida por el usuario):** el sitio está en AWS Amplify, app `tasaria`, región `us-east-1`, entornos `production` (https://tasaria.amplify.app) y `preview` (https://preview-fsz3--tasaria.amplify.app). Cada despliegue a `production` necesita confirmación. Usa siempre `herramientas/publicar.sh`: `aws amplifygen3 deploy` sin `--prebuilt` sube todo el proyecto. `herramientas/ver_sitio.sh` muestra el sitio en `127.0.0.1`.

## Por decidir (hablar antes de programar)
1. Primera función: qué tarea del pedimento quita más tiempo. Preguntar a los usuarios reales.
2. Cómo se actualizan los datos y quién los revisa.
3. Tipo de cambio: Banxico pide token. Nunca incluir uno en la app; captura manual o token del usuario.
4. Nombre definitivo. De momento: **Tasaria**. El 22/12/2026, la búsqueda simple en Marcanet 2.0 (todas las clases) no dio coincidencias. Falta la búsqueda fonética, el registrador de dominios y las tiendas de apps. Alternativas: **Pedimia**, **Aduanova**.

## Reglas para los datos
- Nunca inventar tasas, claves ni fundamentos legales. Cada dato lleva fuente y fecha.
- "Desconocido" y "0" son cosas distintas. Si falta un dato, el total se muestra como parcial.
- No poner datos reales de clientes en el repositorio, ni en pruebas o capturas.

## Contenido
- `datos/ligie.json`: 11,556 registros con NICO, 8,183 fracciones únicas. Corte 14/10/2026. `uv run herramientas/revisar_tarifa.py` lo compara con el Excel de la SNICE.
- `datos/cuotas-compensatorias.json`: 155 fracciones. Corte 06/01/2026.
- `datos/descripciones.json`: textos de partida y niveles superiores de cada fracción. Ley con última reforma 29/12/2025.
- `datos/ieps.json`: 25 bienes gravados con tasa y cuotas de 2026 y 2027, tomados de la LIEPS y del Acuerdo 189/2026. La persona elige el bien: la fracción no basta. Cada diciembre hay cuotas nuevas.
- `datos/cuotas-listado.json`: 167 fracciones del listado oficial de la SE (06/01/2026). Lo genera `herramientas/extraer_listado_cuotas.py`.
- `datos/preferencias.json`: tasas del T-MEC, el TLCUEM y el TIPAT por fracción y año. Lo genera `herramientas/extraer_preferencias.py` con los textos del DOF en `datos/fuentes/`. Si cambia un decreto o empieza un año con otra desgravación, vuelve a generarlo.
- `datos/regulaciones.json`: permisos, avisos y NOM de la Secretaría de Economía. Corte 24/11/2026. Lo genera `herramientas/extraer_regulaciones.py`. No incluye otras dependencias.
- `datos/{incoterms,paises}.json`: curados a mano, sin validar por un experto. `datos/tratados.json` ya no lo usa la app.
- `datos/fuentes/`: documentos oficiales originales.
- `referencia/`: código web anterior, solo en el equipo local (en `.gitignore`). Sirve para consultar la lógica, no como base.
- `docs/`: marca, diseños aprobados, prompts y captura de la web.
- `web/`: página de la app, en Next.js con React (23/12/2026), exportada como archivos estáticos. Textos en `web/componentes/Pagina.jsx`, español e inglés juntos con `t(es, en)`; las rutas están en `web/app/(es)` y `web/app/(en)/en`. Estilo en `web/app/estilo.css`, piezas interactivas en `web/componentes/`. `web/lib/cuenta.js` calcula en vivo un solo ejemplo. Toma la versión de `Cargo.toml`. Su composición adapta la de resend.com (antes raycast.com), a petición del usuario; no copia su marca, textos, imágenes ni letras, y no lleva logotipos de clientes ni testimonios. El texto usa tuteo con tono formal. `web/public/` se genera al compilar.
- `landing/`: capturas, videos, letras e imágenes que usan `web/`, el README y la documentación. `herramientas/videos_sitio.sh` graba los videos en oscuro (`nombre`) y en claro (`nombre-claro`), y la hoja del pedimento en los dos; la hoja oscura es solo para la página. `faltante.mp4` y `pedimento.mp4` salen de los segundos que imprime la prueba `captura::video`. Los segundos de `web/componentes/Demo.jsx` dependen de `recorrido.mp4`: si lo grabas de nuevo, ajústalos. `index.html`, `estilo.css`, `pagina.js` y `cuenta.js` son la página anterior: ya no se publican.
- `docs-sitio/`: documentación con Astro Starlight, con cabecera, inicio y títulos propios en `src/components/`. Comparte con la página los colores (`web/app/tonos.css`), las rayas (`web/lib/rayas.js`) y las capturas. El inglés está en `src/content/docs/en/`; cambia las dos versiones a la vez. `terminos` y `aviso-de-privacidad` no tienen traducción: Starlight muestra el español con un aviso.
- **Si cambia el cálculo o un límite**, actualiza la documentación, `docs-sitio/src/renglones.ts`, `web/lib/cuenta.js` y las muestras de catálogos en `web/componentes/Pagina.jsx`. `node herramientas/prueba_cuenta.mjs` comprueba el ejemplo contra el caso de regresión.
- `TASARIA_SITIO` pone el dominio en los vínculos canónicos, el mapa del sitio y las vistas previas. Todavía no hay dominio. `landing/social.png` es la imagen al compartir.

## Huecos conocidos de la versión web (no repetir)
- **Tratados:** ninguna fracción trae tasa preferencial. Aunque se active un tratado, se cobra el IGI general.
- **RRNA/NOM:** ninguna fracción las trae.
- **IEPS:** fuera de las 3 fracciones de tabaco aparece 0 %, aunque el dato se desconoce.
- **IGI especial:** 93 registros no son un porcentaje simple y se calculan con 0 %.
- **Cuota compensatoria especial:** no se suma, pero la pantalla dice "Total a pagar".
- **Descripciones sin contexto:** 2,947 de 11,556 registros empiezan con "Los demás". El XLSX de la tarifa no trae los textos de partida y subpartida. Sí los trae la ley: `datos/fuentes/LIGIE_texto_vigente_reforma_29122025.pdf` (Cámara de Diputados, última reforma DOF 29/12/2025, descargado el 22/12/2026 de https://www.diputados.gob.mx/LeyesBiblio/pdf/LIGIE_2022.pdf). Contiene las 1,235 partidas y 5,619 subpartidas del catálogo. `uv run herramientas/extraer_descripciones.py` genera `datos/descripciones.json`, y el buscador lo usa. **Pendiente:** que un agente aduanal revise los textos. Usar del PDF solo los textos, no las tasas.
- 9 fracciones con cuota compensatoria no existen en el catálogo LIGIE. Falta revisar la causa.
- EUR, CAD, JPY y MXN usan factores fijos en el código. Pueden estar desactualizados.
- IVA fijo de 16 %. PRV + CNT fijo de $696, sin fuente citada.
- El DTA de $462 corresponde a 2026 ($461.61 ajustado). La cuota de 2027 sale en el Anexo 4 de la RMF 2027: agrégala a `src/calculo.rs` cuando se publique.

## Cálculo en la app
- `src/calculo.rs` marca "parcial" o "Falta" cuando no tiene un dato. No rellena con 0.
- **Pendiente:** el PDF de la SE y `cuotas-compensatorias.json` difieren: 22 fracciones solo en el PDF y 10 solo en el JSON. La app pide revisión si la fracción está en cualquiera de los dos. Falta que un experto corrija el JSON.
- `paises.json`: se agregaron Alemania (TLCUEM) y Hong Kong (NMF) el 23/12/2026. Falta validarlos.
- El país se guarda con el nombre del catálogo, aunque se escriba sin acento o en minúsculas.
- Exportar: el CSV neutraliza fórmulas y deja vacío lo desconocido; el HTML escapa el texto. Ningún archivo se sobrescribe.
- `herramientas/instalador_windows.sh` compila `Tasaria.exe` y arma `Tasaria-Setup-x.y.z.exe` con NSIS (`recursos/instalador/`). No se ha probado en Windows real. Sin `rustup` en el equipo, compila el ejecutable en un contenedor Ubuntu 24.04 con las versiones de `windows.yml` y pásalo con `TASARIA_EXE`. Si el contenedor no corre como root, copia antes `api-ms-win-core-synch-l1-2-0.def` como `synchronization.def` en `lib-common` de zig.
- La versión x.y.z vive solo en `Cargo.toml`; la app, el instalador y la página la toman de ahí.
- **Firma de Windows:** todavía no hay. El camino y la pregunta a SignPath están en `docs/firma-windows.md`. `.github/workflows/windows.yml` compila el instalador en GitHub y se inicia a mano.
- **Pedimento:** `src/pedimento.rs` arma un borrador A1/IMD de una partida y escribe tres PDF, un CSV y un borrador M3 en una carpeta nueva. `src/pdf.rs` es un generador propio, sin dependencias. `datos/anexo22.json` sale de `herramientas/extraer_anexo22.py` (Anexo 22, DOF 23/11/2026); 11 aduanas no traen clave en la fuente. Las claves de `GRUPOS` se guardan en el archivo: no las renombres. Los nombres y direcciones de importadores se guardan solo en el equipo. **Pendiente:** que lo revise un agente aduanal, y separar PRV de IVA/PRV.
- **Unidades (`src/unidades.rs`):** `Captura.unidad` es la clave del Apéndice 7 de la factura; vacía, es la de la tarifa. Cantidad y precio van en esa unidad. Solo se convierten equivalencias exactas; las demás piden `cantidad_tarifa`. Lo guardado por la 1.2.0 se pasa con `Datos::al_dia`.
- **Borrador M3 (`src/m3.rs`):** sale de los mismos bloques que el PDF. Estructura de los Lineamientos VOCE-SAAI M3 9.0 (agosto de 2021). Lo incompleto queda vacío y se anota en `3 Revisión y documentos.pdf`. Tasaria no firma, no prevalida y no transmite. **Pendiente:** que un prevalidador lo pruebe, y varias partidas.
- **Ayudas:** `Campo.ayuda` en `ui/controles.slint` y en `GRUPOS`. Solo donde el nombre del campo no basta.
- **Tratados:** la app nunca aplica un trato sola; la persona lo elige porque exige certificación de origen. T-MEC exenta del DTA (regla 5.1.4 RGCE); TLCUEM y TIPAT pagan la cuota fija (art. 49 fr. IV LFD, regla 5.1.5). Cupo o tasa dudosa: "Falta", nunca 0.
- **Respaldo:** `Almacen::restaurar` guarda antes una copia en `Antes de restaurar.json`.
- **Cifrado (1.1.0):** diseño en `docs/superpowers/specs/2026-12-23-cifrado-design.md`. AES-256-GCM con llave al azar en el llavero del sistema; el archivo la lleva cifrada con el código y, si existe, con la contraseña (Argon2id). El archivo dice `"version": 2` para que la 1.0.0 lo rechace: no bajes ese número ni cambies los parámetros de Argon2id sin subirlo. Las pruebas usan un llavero en memoria; `cargo test --release llavero_real -- --ignored` usa el real. No prometas seguridad total en ningún texto. **Pendiente:** auditoría externa y probar el llavero en Windows real.
- **Rectificación, bitácora y simulación:** `src/diferencias.rs` compara dos operaciones dato por dato y `ui/paginas/diferencias.slint` las muestra en una tabla de antes y después, en palabras y con color, para quien no lee un `git diff`; las tres funciones usan esa vista. `Operacion.anteriores` guarda cada versión reemplazada dentro del archivo cifrado. La simulación nunca escribe sobre la operación de la que partió. No calcula actualizaciones ni recargos de R1.
- **Facturas:** `src/factura.rs` lee CFDI, `.xlsx` y CSV con límites (5 MB, 20 MB por parte, 500 líneas, sin DTD). Una línea por operación. No elige fracción ni país y no convierte decimales con coma. **Pendiente:** probarlo con facturas reales anonimizadas, varias partidas, prorrateo y PDF. Diseño en `docs/superpowers/specs/2026-12-24-rectificaciones-design.md`.
- **Autoguardado:** un `Timer` en `ui/app.slint` llama a `autoguardar`; guarda cuando la captura deja de cambiar, y antes de cambiar de operación o cerrar. No guarda simulaciones ni escribe en el campo del nombre. `base` es siempre lo que está en pantalla, no lo guardado: así, abrir no reescribe la operación. La bitácora guarda una versión por sesión de edición, no por cada guardado.
- **Tour y avisos:** los pasos están en el global `Tour` de `ui/estado.slint`; cada parte señalada lleva un `Senal { paso: n; }`, así que al mover o quitar un paso cambia esos números. `tour_visto` vive en el archivo cifrado y no se restaura desde un respaldo. Un aviso con botón **Abrir** se pone con `App::avisar_guardado`. Las pruebas cierran el tour antes de usar el teclado.
- **Aviso de versiones:** pregunta a `api.github.com` por la etiqueta del último release, con `ureq`, rustls y `ring` (no `aws-lc-rs`: complica compilar para Windows). No envía la versión instalada, no descarga y abre una dirección fija. `cargo test --release github_real -- --ignored` usa la red. No sigue redirecciones, solo acepta 200 y usa de la respuesta únicamente tres números: no aflojes esos límites. Antes de cada release corre `cargo audit` y las pruebas `_real` de `src/version.rs`. Si cambia qué se consulta, actualiza el aviso de privacidad y "Conexión a internet" en `privacidad.md`. **Pendiente:** que un abogado revise ese apartado.
- **Temas y tamaño de texto:** `Tema` en `ui/controles.slint`. Las reglas están en `DESIGN.md`.
- **Legal:** `terminos.md` y `aviso-de-privacidad.md` adaptan las plantillas CC0 de General Legal a la LFPDPPP (DOF 20/03/2025, reforma 14/11/2025) y a la LFPC (art. 90: no admite tribunales extranjeros, renuncia de derechos ni excluir toda la responsabilidad civil). **Pendiente:** que los revise un abogado mexicano. Si cambia qué datos se tratan, actualiza el aviso. El aviso da nombre y correo, sin domicilio, por decisión del usuario: el art. 15 fr. I de la LFPDPPP lo pide, así que falta que un abogado lo confirme. Nunca publiques su domicilio.
- **Paquete de Linux (1.1.1):** `herramientas/paquete_linux.sh` compila en un contenedor con Ubuntu 22.04 (glibc 2.35). No lo cambies por `cargo build` del equipo: la 1.0.0 y la 1.1.0 salieron así y piden glibc 2.43.
- **Releases:** `CHANGELOG.md`, etiqueta `vx.y.z` y `herramientas/lanzar.sh`. Los pasos están en "Versiones" del README. Nunca reemplaces los archivos de un release publicado: sube la versión.
- La app no aplica el estímulo fronterizo de IVA.

## Caso de regresión (no es un cálculo validado)
7304.19.01, China, FOB, 1000 × 28.50 USD, incrementables 1500 + 220 + 80 USD, TC 17.2450:
valor en aduana 522,523.50; IGI 35 % 182,883.22; DTA 4,180; IVA 113,533.88; PRV + CNT 696; total 301,293 **sin** cuota compensatoria.
La web daba DTA 4,181 y total 301,294 porque siempre redondeaba hacia arriba. El art. 6o. LFD manda bajar hasta 50 centavos (corregido el 23/12/2026).
La app muestra IGI 182,883.23: redondea en decimal (522,523.50 × 35 % = 182,883.225). El total es el mismo.
Un agente aduanal debe aportar casos reales anonimizados para validar el cálculo.
