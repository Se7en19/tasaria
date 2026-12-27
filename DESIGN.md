---
version: alpha
name: Tasaria
description: App de escritorio para calcular contribuciones de comercio exterior en México. Elegante, formal y callada.
colors:
  primary: "#0F6B50"
  on-primary: "#FFFFFF"
  light:
    canvas: "#F5F5F5"
    surface: "#FFFFFF"
    sidebar: "#EEEEEE"
    selected: "#EEEEEE"
    text: "#161616"
    text-secondary: "#4F4F4F"
    text-muted: "#646464"
    line: "#DEDEDE"
    control-border: "#888888"
    accent: "#0F6B50"
    accent-hover: "#0A503B"
    on-accent: "#FFFFFF"
    ink: "#232323"
    on-ink: "#F5F5F5"
    on-ink-muted: "#BABABA"
    warning: "#A8380F"
    warning-surface: "#FCEDE7"
    error: "#B0123F"
    error-surface: "#FBE9EE"
  dark:
    canvas: "#0A0A0A"
    surface: "#121212"
    sidebar: "#0E0E0E"
    selected: "#282828"
    text: "#F2F2F2"
    text-secondary: "#ADADAD"
    text-muted: "#8F8F8F"
    line: "#262626"
    control-border: "#717171"
    accent: "#8EDCC0"
    accent-hover: "#B0E8D4"
    on-accent: "#06231A"
    ink: "#333333"
    on-ink: "#F5F5F5"
    on-ink-muted: "#BABABA"
    warning: "#FF9E80"
    warning-surface: "#2E1B16"
    error: "#FF7B93"
    error-surface: "#31161D"
typography:
  total:
    fontFamily: Inter
    fontSize: 32px
    fontWeight: 500
    lineHeight: 40px
  page-title:
    fontFamily: Inter
    fontSize: 24px
    fontWeight: 500
    lineHeight: 32px
  name:
    fontFamily: Inter
    fontSize: 20px
    fontWeight: 500
    lineHeight: 28px
  dialog-title:
    fontFamily: Inter
    fontSize: 17px
    fontWeight: 500
    lineHeight: 24px
  section:
    fontFamily: Inter
    fontSize: 15px
    fontWeight: 500
    lineHeight: 20px
  body:
    fontFamily: Inter
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
  label:
    fontFamily: Inter
    fontSize: 13px
    fontWeight: 500
    lineHeight: 16px
  detail:
    fontFamily: Inter
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
  code:
    fontFamily: IBM Plex Mono
    fontSize: 13px
    fontWeight: 400
    lineHeight: 20px
rounded:
  control: 8px
  panel: 12px
  dialog: 16px
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
  xxl: 32px
motion:
  feedback:
    duration: 120ms
    timingFunction: cubic-bezier(0.22, 1, 0.36, 1)
  disclosure:
    duration: 220ms
    timingFunction: cubic-bezier(0.22, 1, 0.36, 1)
components:
  sidebar:
    backgroundColor: "{colors.light.sidebar}"
    textColor: "{colors.light.text-secondary}"
    width: 232px
  sidebar-item-selected:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.text}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: 34px
  panel:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.text}"
    rounded: "{rounded.panel}"
    padding: 24px
  total-block:
    backgroundColor: "{colors.light.ink}"
    textColor: "{colors.light.on-ink}"
    typography: "{typography.total}"
    rounded: "{rounded.panel}"
    padding: 20px
  row-focused:
    backgroundColor: "{colors.light.selected}"
    textColor: "{colors.light.text}"
  row-number:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.text-muted}"
    typography: "{typography.code}"
    width: 24px
  row-detail:
    backgroundColor: "{colors.light.selected}"
    textColor: "{colors.light.text-secondary}"
    typography: "{typography.detail}"
  input:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.accent}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    height: 36px
    padding: 12px
  button-primary:
    backgroundColor: "{colors.light.accent}"
    textColor: "{colors.light.on-accent}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: 36px
    padding: 16px
  button-primary-hover:
    backgroundColor: "{colors.light.accent-hover}"
    textColor: "{colors.light.on-accent}"
  missing-value:
    backgroundColor: "{colors.light.warning-surface}"
    textColor: "{colors.light.warning}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
  field-error:
    backgroundColor: "{colors.light.error-surface}"
    textColor: "{colors.light.error}"
    typography: "{typography.detail}"
  status-bar:
    backgroundColor: "{colors.light.canvas}"
    textColor: "{colors.light.text-muted}"
    typography: "{typography.detail}"
    height: 28px
---

# Tasaria

Versión 6, 25/12/2026. Describe la app construida: cálculo y tablero. Se ajusta con las opiniones de usuarios reales.

## Overview

**Producto.** Calcula las contribuciones de una importación a México. Lo usan agentes aduanales, importadores y estudiantes, muchas horas seguidas y con teclado.

**Carácter.** Elegante, formal, sereno. Se ve como una herramienta cara porque está bien medida, no porque está adornada.

**Regla principal: callar.** La pantalla muestra lo necesario para capturar y para leer el resultado. Todo lo demás aparece cuando el usuario lo pide o cuando algo requiere su atención. No hay textos de instrucciones ni ayudas permanentes. Si el nombre de un campo no basta, lleva una «i» (`Ayuda`) que se abre al pulsarla o con F1: dos o tres frases sobre qué va ahí.

**Páginas.** Trabajo: Inicio, Operaciones y Nueva operación. Consulta: Tarifa, Cuotas compensatorias, Incoterms y aduanas, y Favoritas. Al pie: Datos y Ajustes.

**Sin datos de ejemplo en la app.** La app abre vacía. Las capturas y el video usan operaciones de ejemplo, y la página lo dice. Nunca llevan datos reales de clientes.

**Marca.** Dirección B: una T cuyo travesaño es la raya gruesa del total, con una línea fina encima. Plana, de un solo color y legible a 16px. Va acompañada de la palabra "Tasaria" en Inter. No usa globos, barcos, contenedores, banderas, calculadoras ni escudos. A 16px la línea fina desaparece: la versión pequeña quita esa línea y deja la T con su raya gruesa. Fondo de la app: tinta `#111728` con la T en `#F5F5F4`. El nombre sigue siendo candidato.

**Firma: la cuenta a la vista.** La liquidación tiene renglones numerados. Al enfocar un renglón, se abre su operación y su fuente, y se marcan los renglones que usa. El botón "Ver cuenta" abre todos.

## Colors

Superficies, líneas y textos son los grises neutros de la página (`web/app/tonos.css`). El color queda para acciones y estados. El icono conserva la tinta `#111728`.

- **Tinta (`ink`):** marca y bloque del total. Es el peso visual de la app. En oscuro es más clara, para que el bloque se distinga del panel.
- **Selección (`selected`):** la fila elegida siempre destaca más que la fila bajo el puntero.
- **Menta (`accent`):** botón principal, foco, vínculos y lo que la persona capturó.
- **Negro (`text`):** lo que viene del catálogo o lo que la app calcula.
- **Coral (`warning`):** falta un dato que la app ya sabe que necesita. Es cálido frente a la menta, así que se nota sobre los grises.
- **Frambuesa (`error`):** captura inválida o fallo.

**Temas de color.** Ajustes ofrece Menta, que es el inicial, y Olivo, Petróleo, Ciruela y Grafito. Un tema cambia solo el acento, en claro y en oscuro. Fondos, textos, avisos y errores son iguales en todos. El archivo del usuario guarda la posición: no cambies el orden. Los valores están en `Tema`, en `ui/controles.slint`. Todo texto conserva un contraste de 4.5 a 1 o más sobre cada fondo: mídelo si cambias un valor.

**Colores de las diferencias.** Solo en la comparación, iguales en todos los temas y tomados de la paleta de la app:

| Uso | Claro | Oscuro | De dónde sale |
|---|---|---|---|
| Sube | `#0F6B50` | `#8EDCC0` | Menta |
| Baja | `#B0123F` | `#FF7B93` | Frambuesa |
| Antes, título y fondo | `#6D3585` sobre `#F5EFF8` | `#D3AEE6` sobre `#1C1521` | Ciruela |
| Después, título y fondo | `#0D6172` sobre `#EAF4F6` | `#86CBDB` sobre `#101D21` | Petróleo |

Verde y frambuesa dicen la dirección, no si es bueno o malo, y siempre van junto a la palabra «Sube» o «Baja» o al signo. Los valores de las celdas van en grises.

No hay más colores. El color nunca es la única señal. El tema oscuro usa el grupo `dark` y sigue el tema del sistema.

## Typography

**Inter** para la interfaz, la marca y las cifras, con `tnum` en importes y fechas. **IBM Plex Mono** solo para claves. Ambas tienen licencia OFL. El archivo `ui/fonts/Inter.ttf` está modificado: sus cifras normales son las de ancho fijo, porque Slint no permite pedir `tnum`. Si cambias la letra, repite ese ajuste.

Pesos 400 y 500. Tamaños: 32 el total, 24 títulos de página y cifras de resumen, 20 nombre de la operación y claves del detalle, 17 títulos de diálogo, 15 paneles, 14, 13 y 12. Mayúscula solo al inicio de la frase. Ningún texto baja de 12px. Ajustes ofrece tres tamaños: normal, grande (1.12) y mayor (1.25). El factor `Tema.letra` multiplica letra, alturas de fila, columnas y ancho mínimo de la ventana: úsalo en cada medida nueva que contenga texto. Formato único: `$#,###.##`, `## %`, `dd/mm/aaaa`, `0000.00.00`.

## Layout

Ventana de referencia: 1280 × 800. Mínima: 900 × 600. El sistema operativo dibuja la barra de título. La ventana no se desplaza: solo se desplaza la columna del formulario.

- Barra lateral gris del lienzo, 232px. En la pantalla de cálculo y en ventanas angostas se contrae a iconos.
- Barra superior: contraer, buscar en la tarifa (Ctrl K) y cambiar de tema.
- Encabezado de página con el título y una acción principal.
- Inicio: cifras, recientes, desglose, favoritas y países. Sin operaciones: una frase y un botón. Lo pendiente de los catálogos va en Datos: en Inicio restaba fuerza a «Falta».
- Cálculo: tres paneles a la izquierda y la liquidación fija a la derecha, con el total en tinta. Los campos se reparten el ancho con `FlexboxLayout`.
- Operaciones: filtros con su conteo y la tabla. Sin tarjetas: repetían los filtros.
- Tarifa y cuotas: tabla y panel de detalle.
- Barra de estado, 28px.

Retícula de 4px. 16px entre paneles, 24px dentro de cada panel. El espacio vacío es parte del diseño. No se rellena.

## Elevation & Depth

Los paneles son planos, con borde de 1px. Menús: `0 8px 24px` negro al 20 %. Diálogos: `0 16px 40px` negro al 35 %, sobre la página atenuada. Sin vidrio, desenfoque ni brillos.

## Shapes

Controles 8px, paneles 12px, diálogos 16px. Sin píldoras. Un panel nunca contiene otro panel. El bloque del total va al pie de la liquidación.

## Motion & Micro-interaction

La respuesta aparece al presionar: las filas se oscurecen y los controles bajan a 70 % de opacidad. Las cifras no se animan y el detalle de un renglón se abre al instante. Los diálogos entran en 220ms, con 8px de subida. El foco aparece sin transición. Con movimiento reducido no hay animación.

## Voice & Content Strategy

Español de México, breve y formal. Sin signos de exclamación ni emojis.

- Etiquetas de una a tres palabras.
- Un botón dice lo que hace: "Capturar cuota".
- Un error dice qué pasó y qué hacer, en una frase.
- Se escribe "Sin dato" o "Falta". Nunca "0 %" para algo desconocido.
- Nunca se escribe "oficial" sobre un resultado de la app.

## Components

- **Nombre de la operación.** En la cabecera del cálculo, en lugar del título: texto de 20px sin caja. La caja aparece al pasar el puntero y al escribir. Vacío dice «Operación sin nombre». Debajo, en 12px, el estado: «Guardando…», «Guardado en tu equipo» o «No se pudo guardar». No hay botón «Guardar», salvo en la simulación.
- **Aviso.** Una línea abajo, al centro: tinta, o frambuesa si es un error. Lleva una X. Si nombra algo recién guardado, lleva **Abrir**. Dura 4 s; 6 s si es error o tiene **Abrir**; con el puntero encima, espera. Se desvanece en 450 ms.
- **Tour.** Sale una vez y se repite en Ajustes. Atenúa la ventana, deja clara una parte con un contorno de 2px en `accent` y la explica en una tarjeta de 360px: paso, título, dos o tres frases, **Omitir tour**, **Anterior** y **Siguiente**. La tarjeta va a un lado de lo alto y debajo o encima de lo bajo. No escribe datos.
- **Versión nueva.** Un botón en la barra superior, junto al tema: «Versión x.y.z disponible». Se queda hasta actualizar. Sin ventanas ni avisos que interrumpan.
- **Acciones del cálculo.** Sin borde, salvo una: **Pedimento** es el botón principal. En la simulación lo es **Guardar copia**, y en el pedimento, **Generar los 5 archivos**. Leer una factura lleva el icono de entrada; el de descarga es solo para exportar.
- **Favorita.** Estrella rellena en `accent` si lo es. El botón no cambia de ancho.
- **Nombre de un icono.** Un botón sin texto dice su nombre a los 400ms de tener el puntero encima, en tinta.
- **Clic en una fila.** Si la fila lleva a otra pantalla, basta un clic. Si tiene detalle al lado, un clic la elige y dos la usan.
- **Cambiar la fracción.** Desde Inicio, una favorita empieza otra operación. Desde Tarifa o Favoritas, si la operación abierta ya tiene otra fracción, se pide permiso.
- **Panel.** Título corto y campos. Sin subtítulo.
- **Campo.** Etiqueta arriba, siempre visible. Unidad o moneda dentro del campo. El ancho sigue al contenido y los números van a la derecha. El error aparece debajo, solo cuando ocurre.
- **Importe con moneda.** Flete, seguro y otros incrementables llevan su lista de moneda (USD, EUR, CAD, JPY, MXN). Vacía, dice "Moneda". Si la moneda no es MXN ni la de la factura, aparece un campo para su tipo de cambio. La app no supone ningún tipo de cambio.
- **Renglón de liquidación.** Una línea de 36px: número, concepto, importe. Con foco muestra la operación y la fuente con su fecha. El renglón 3 es subtotal.
- **Sin captura.** El importe muestra "—". Nunca 0.
- **Dato faltante.** El importe se sustituye por "Falta" en coral, con la acción para capturarlo.
- **Total.** Bloque de tinta. "Total", "Total parcial" o "Sin total", con una sola línea que dice qué falta.
- **Cifra de resumen.** Solo en Inicio. Etiqueta, número y una línea. Un icono pequeño nombra el estado. Sin minigráficas ni flechas.
- **Lista desplegable.** Se dibuja propia; un `ComboBox` invisible encima da teclado, menú y accesibilidad.
- **Tabla.** Encabezado fijo, filas de 40px, líneas horizontales. Selección y foco se distinguen.
- **Resultado de fracción.** Bajo la descripción, en 12px y `text-muted`, los niveles superiores de la ley, del más cercano a la partida.
- **Ventana de Ajustes.** Centrada, 760 × 520 como máximo, sobre la página atenuada. Siete secciones a la izquierda (Apariencia, Valores iniciales, Importador, Archivos, Seguridad, Acerca de y Tour), en el gris de la barra lateral; filas con línea fina a la derecha, sin paneles. Se cierra con Esc, la X o un clic afuera. Tab no sale de ella.
- **Muestras de color.** Círculos de 20px en una fila, con el nombre del elegido debajo. El elegido lleva un aro separado. Un solo punto de Tab; las flechas cambian el color.
- **Diferencias.** Para quien no sabe leer un `git diff`: una fila por dato, con las columnas **Dato**, **Antes**, **Después** y **Qué pasó**, en palabras («Sube», «Baja», «Cambió», «Se agregó»). Sin signos ni flechas. Arriba, la frase del total: «El total baja $X: de $A a $B». Dos grupos: **Datos capturados** e **Importes calculados**. Colores: ver «Colores de las diferencias». Lo que sube o baja lo dice en las cantidades y los importes; una clave o un número de factura solo «Cambió». Lo que no cambió queda oculto. La usan la comparación de dos operaciones, el historial y la simulación.
- **Comparar.** Con tres operaciones, una columna por operación. Bajo cada importe, en 12px, la diferencia contra la primera: `sube` si es mayor y `baja` si es menor, con su signo.
- **Permisos y NOM.** Bajo la mercancía, una línea por regulación con el icono de aviso, y siempre la nota de qué dependencias faltan.
- **Vista vacía.** Una frase y una acción. Sin ilustraciones.
- **Estados.** Todo control: normal, puntero encima, presionado, foco, desactivado y error. Toda vista con datos: cargando, vacía, error y llena.
- **Foco.** Contorno de 2px en `accent`, separado 2px.
- **Iconos.** Lucide, 16px, trazo de 1.5.

## Do's and Don'ts

- Ante la duda, quita texto.
- Todo número lleva su unidad: la cantidad, la de la factura; el precio, su moneda; los importes de la liquidación, MXN. El tipo de cambio dice MXN por moneda.
- Un catálogo no es una lista muerta: la fila se elige, el detalle va a la derecha y un botón la lleva a la operación.
- Da a cada pantalla un solo elemento fuerte y un solo botón principal.
- La fuente y la fecha de un dato están a un clic o a una tecla. El documento exportado las muestra todas.
- Deja que todo se pueda hacer con teclado.
- No uses degradados, brillos, insignias ni gráficas decorativas.
- No uses elementos de sitio web: portada ni pie de página.
- No uses efectos que el kit nativo no dibuje bien.
- No pongas datos de ejemplo ni datos reales de clientes.

## Sitio web

La página (`web/`) va en escala de grises; solo las capturas y los videos de la app van a color, a petición del usuario. La composición adapta la de resend.com: portada partida con el video de la liquidación a la derecha, título en dos tonos, tarjetas con video, rejilla de funciones y el nombre en grande al cierre. Las aclaraciones llevan un número pequeño en el texto y su nota al pie de la sección. La documentación (`docs-sitio/`) usa los mismos grises, rayas en su portada y títulos con segunda línea, y conserva su cabecera flotante. Los colores salen de `web/app/tonos.css` y las rayas de `web/lib/rayas.js`. Las dos usan la misma letra y pesos, con títulos más grandes. Las reglas de la app sobre portada y pie no aplican aquí.

- La página y la documentación están en español de México y en inglés (`/en/` y `/documentacion/en/`). Un botón `EN`/`ES` en la cabecera lleva a la misma página en el otro idioma. La app solo está en español, y el texto en inglés lo dice. Las páginas legales no se traducen sin un abogado.
- La página sigue al sistema, en claro u oscuro, y un botón lo cambia; la elección es la misma en la documentación, que tiene cabecera y portada en tinta. Fondo negro o papel, hasta 1216 px de contenido. El texto usa tuteo con tono formal, de empresa de tecnología. Cada título se completa con una segunda línea en gris. Los videos y las capturas de la app cambian con el tema; el total va siempre en oscuro. La hoja del pedimento tiene una versión oscura solo para la página: el PDF que genera la app es blanco, para imprimirlo.
- La firma de la página son las rayas diagonales de la portada, en pares de una fina y una gruesa como el travesaño de la T. Son el único fondo animado y se quedan quietas con movimiento reducido o sin tarjeta gráfica. El desvanecido solo recorta la orilla de las rayas. En la documentación, los nueve renglones son el índice.
- La barra lateral de la documentación copia la de la app: grupos en gris y fila elegida en blanco.
- Los videos van en bucle, sin controles encima. Se detienen al mantenerlos presionados. Un botón discreto abajo a la derecha los pausa: es obligatorio por accesibilidad. El recorrido lleva cuatro botones debajo que saltan a cada parte.
- Las pantallas de la app van en pestañas con la captura debajo (`web/componentes/Pestanas.jsx`). La sección «Revisa cada cambio» agrega una frase y su vínculo a la documentación. Morado, azul, verde y frambuesa solo aparecen dentro de la captura.
- Movimiento: entradas de 700 a 1000 ms una sola vez, respuesta al presionar de 160 ms y nada en las páginas de consulta. Con movimiento reducido, los videos no arrancan solos.
- Las imágenes y los videos salen de la app. Sin fotos de archivo, logotipos de clientes, cifras de uso ni testimonios inventados.
