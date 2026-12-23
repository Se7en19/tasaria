---
version: alpha
name: Tasaria
description: App de escritorio para calcular contribuciones de comercio exterior en México. Elegante, formal y callada.
colors:
  primary: "#1E3FA8"
  on-primary: "#FFFFFF"
  light:
    canvas: "#F5F5F4"
    surface: "#FFFFFF"
    sidebar: "#ECECEB"
    selected: "#EEF0F6"
    text: "#14161A"
    text-secondary: "#4B4F57"
    text-muted: "#63676F"
    line: "#E4E4E3"
    control-border: "#858890"
    accent: "#1E3FA8"
    accent-hover: "#17327F"
    on-accent: "#FFFFFF"
    ink: "#111728"
    ink-raised: "#1F2740"
    on-ink: "#F4F5F8"
    on-ink-muted: "#A9B0C3"
    warning: "#8A4B00"
    warning-surface: "#FBF1E1"
    error: "#A8261C"
    error-surface: "#FBEAE8"
  dark:
    canvas: "#0F1012"
    surface: "#17181C"
    sidebar: "#15161A"
    selected: "#232838"
    text: "#ECEDEF"
    text-secondary: "#B4B7BE"
    text-muted: "#989CA5"
    line: "#2A2C32"
    control-border: "#747881"
    accent: "#9DB4FF"
    accent-hover: "#B7C8FF"
    on-accent: "#0B1230"
    ink: "#1C2338"
    ink-raised: "#29324F"
    on-ink: "#F4F5F8"
    on-ink-muted: "#A9B0C3"
    warning: "#E5B062"
    warning-surface: "#33291A"
    error: "#F08D82"
    error-surface: "#3A2220"
typography:
  total:
    fontFamily: Inter
    fontSize: 32px
    fontWeight: 500
    lineHeight: 40px
  page-title:
    fontFamily: Inter
    fontSize: 22px
    fontWeight: 500
    lineHeight: 28px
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
    duration: 180ms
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
    height: 36px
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

Versión 5, 23/12/2026. Describe la app construida: cálculo y tablero. Se ajusta con las opiniones de usuarios reales.

## Overview

**Producto.** Calcula las contribuciones de una importación a México. Lo usan agentes aduanales, importadores y estudiantes, muchas horas seguidas y con teclado.

**Carácter.** Elegante, formal, sereno. Se ve como una herramienta cara porque está bien medida, no porque está adornada.

**Regla principal: callar.** La pantalla muestra lo necesario para capturar y para leer el resultado. Todo lo demás aparece cuando el usuario lo pide o cuando algo requiere su atención. No hay textos de instrucciones ni ayudas permanentes.

**Páginas.** Trabajo: Inicio, Operaciones y Nueva operación. Consulta: Tarifa, Cuotas compensatorias, Incoterms y aduanas, y Favoritas. Al pie: Datos y Ajustes.

**Sin datos de ejemplo en la app.** La app abre vacía. Las capturas y el video usan operaciones de ejemplo, y la página lo dice. Nunca llevan datos reales de clientes.

**Marca.** Dirección B: una T cuyo travesaño es la raya gruesa del total, con una línea fina encima. Plana, de un solo color y legible a 16px. Va acompañada de la palabra "Tasaria" en Inter. No usa globos, barcos, contenedores, banderas, calculadoras ni escudos. A 16px la línea fina desaparece: la versión pequeña quita esa línea y deja la T con su raya gruesa. Fondo de la app: tinta `#111728` con la T en `#F5F5F4`. El nombre sigue siendo candidato.

**Firma: la cuenta a la vista.** La liquidación tiene renglones numerados. Al enfocar un renglón, se abre su operación y su fuente, y se marcan los renglones que usa. El botón "Ver cuenta" abre todos.

## Colors

La marca es tinta: un azul casi negro. El trabajo ocurre sobre papel claro.

- **Tinta (`ink`):** marca y bloque del total. Es el peso visual de la app.
- **Azul (`accent`):** botón principal, foco, vínculos y lo que la persona capturó.
- **Negro (`text`):** lo que viene del catálogo o lo que la app calcula.
- **Ámbar (`warning`):** falta un dato que la app ya sabe que necesita.
- **Rojo (`error`):** captura inválida o fallo.

**Temas de color.** Ajustes ofrece Añil, que es el de la marca, y Bosque, Petróleo, Ciruela y Grafito. Un tema cambia el acento, la tinta y el tono de los fondos, en claro y en oscuro. Textos, avisos y errores son iguales en todos. Los valores están en `Tema`, en `ui/controles.slint`. Todo texto conserva un contraste de 4.5 a 1 o más sobre cada fondo: mídelo si cambias un valor.

No hay más colores. El color nunca es la única señal. El tema oscuro usa el grupo `dark` y sigue el tema del sistema.

## Typography

**Inter** para la interfaz, la marca y las cifras, con `tnum` en importes y fechas. **IBM Plex Mono** solo para claves. Ambas tienen licencia OFL. Las cifras de Inter tienen ancho fijo con `tnum`.

Pesos 400 y 500. Mayúscula solo al inicio de la frase. Ningún texto baja de 12px. Ajustes ofrece tres tamaños: normal, grande (1.12) y mayor (1.25). El factor `Tema.letra` multiplica letra, alturas de fila, columnas y ancho mínimo de la ventana: úsalo en cada medida nueva que contenga texto. Formato único: `$#,###.##`, `## %`, `dd/mm/aaaa`, `0000.00.00`.

## Layout

Ventana de referencia: 1280 × 800. Mínima: 720 × 600. El sistema operativo dibuja la barra de título. La ventana no se desplaza: solo se desplaza la columna del formulario.

- Barra lateral gris del lienzo, 232px. En la pantalla de cálculo y en ventanas angostas se contrae a iconos.
- Barra superior: contraer, buscar en la tarifa (Ctrl K) y cambiar de tema.
- Encabezado de página con el título y una acción principal.
- Inicio: cifras, recientes, desglose, favoritas, países y pendientes.
- Cálculo: tres paneles a la izquierda y la liquidación fija a la derecha, con el total en tinta. Los campos se reparten el ancho con `FlexboxLayout`.
- Tarifa y cuotas: tabla y panel de detalle.
- Barra de estado, 28px.

Retícula de 4px. 16px entre paneles, 24px dentro de cada panel. El espacio vacío es parte del diseño. No se rellena.

## Elevation & Depth

Los paneles flotan apenas sobre el lienzo: borde de 1px y sombra `0 1px 2px rgba(17,23,40,0.06)`. Menús y diálogos: `0 8px 24px rgba(17,23,40,0.12)`. Sin vidrio, desenfoque ni brillos.

## Shapes

Controles 8px, paneles 12px. Sin píldoras. Un panel nunca contiene otro panel. El bloque del total va al pie de la liquidación.

## Motion & Micro-interaction

La respuesta aparece al presionar. Las cifras no se animan. Abrir el detalle de un renglón tarda 180ms. El foco aparece sin transición. Con movimiento reducido no hay animación.

## Voice & Content Strategy

Español de México, breve y formal. Sin signos de exclamación ni emojis.

- Etiquetas de una a tres palabras.
- Un botón dice lo que hace: "Capturar cuota".
- Un error dice qué pasó y qué hacer, en una frase.
- Se escribe "Sin dato" o "Falta". Nunca "0 %" para algo desconocido.
- Nunca se escribe "oficial" sobre un resultado de la app.

## Components

- **Panel.** Título corto y campos. Sin subtítulo.
- **Campo.** Etiqueta arriba, siempre visible. Unidad o moneda dentro del campo. El ancho sigue al contenido y los números van a la derecha. El error aparece debajo, solo cuando ocurre.
- **Importe con moneda.** Flete, seguro y otros incrementables llevan su lista de moneda (USD, EUR, CAD, JPY, MXN). Vacía, dice "Moneda". Si la moneda no es MXN ni la de la factura, aparece un campo para su tipo de cambio. La app no supone ningún tipo de cambio.
- **Renglón de liquidación.** Una línea de 36px: número, concepto, importe. Con foco muestra la operación y la fuente con su fecha. El renglón 3 es subtotal.
- **Sin captura.** El importe muestra "—". Nunca 0.
- **Dato faltante.** El importe se sustituye por "Falta" en ámbar, con la acción para capturarlo.
- **Total.** Bloque de tinta. "Total", "Total parcial" o "Sin total", con una sola línea que dice qué falta.
- **Cifra de resumen.** Etiqueta, número y una línea. Un icono pequeño nombra el estado. Sin minigráficas ni flechas.
- **Lista desplegable.** Se dibuja propia; un `ComboBox` invisible encima da teclado, menú y accesibilidad.
- **Tabla.** Encabezado fijo, filas de 40px, líneas horizontales. Selección y foco se distinguen.
- **Resultado de fracción.** Bajo la descripción, en 12px y `text-muted`, los niveles superiores de la ley, del más cercano a la partida.
- **Ventana de Ajustes.** Centrada, 760 × 520 como máximo, sobre la página atenuada. Cinco secciones a la izquierda (Apariencia, Valores iniciales, Importador, Archivos y Acerca de), en el gris de la barra lateral; filas con línea fina a la derecha, sin paneles. Se cierra con Esc, la X o un clic afuera. Tab no sale de ella.
- **Muestras de color.** Círculos de 20px en una fila, con el nombre del elegido debajo. El elegido lleva un aro separado. Un solo punto de Tab; las flechas cambian el color.
- **Comparar.** Una columna por operación, de dos a tres. Bajo cada importe, en 12px y `text-muted`, la diferencia contra la primera. Sin verde ni rojo: pagar más o menos no es un error.
- **Permisos y NOM.** Bajo la mercancía, una línea por regulación con el icono de aviso, y siempre la nota de qué dependencias faltan.
- **Vista vacía.** Una frase y una acción. Sin ilustraciones.
- **Estados.** Todo control: normal, puntero encima, presionado, foco, desactivado y error. Toda vista con datos: cargando, vacía, error y llena.
- **Foco.** Contorno de 2px en `accent`, separado 2px.
- **Iconos.** Lucide, 16px, trazo de 1.5.

## Do's and Don'ts

- Ante la duda, quita texto.
- Da a cada pantalla un solo elemento fuerte y un solo botón principal.
- La fuente y la fecha de un dato están a un clic o a una tecla. El documento exportado las muestra todas.
- Deja que todo se pueda hacer con teclado.
- No uses degradados, brillos, insignias ni gráficas decorativas.
- No uses elementos de sitio web: portada ni pie de página.
- No uses efectos que el kit nativo no dibuje bien.
- No pongas datos de ejemplo ni datos reales de clientes.

## Sitio web

La página (`landing/`) y la documentación (`docs-sitio/`) usan estos colores, letra y pesos, con títulos más grandes. Las reglas de la app sobre portada y pie no aplican aquí.

- La página va siempre en oscuro, sobre el lienzo de la app, para que los videos se integren. La documentación tiene los dos temas, con cabecera y portada en tinta. El azul de fondo aparece una sola vez, en la descarga.
- La firma se repite: en la portada de la página, la liquidación es una pieza en perspectiva, y más abajo se puede editar. En la documentación, los nueve renglones son el índice.
- La barra lateral de la documentación copia la de la app: grupos en gris y fila elegida en blanco.
- Los videos van en bucle, sin controles encima. Se detienen al mantenerlos presionados. Un botón discreto abajo a la derecha los pausa: es obligatorio por accesibilidad.
- Movimiento: entradas de 700 a 1000 ms una sola vez, respuesta al presionar de 160 ms y nada en las páginas de consulta. Con movimiento reducido, los videos no arrancan solos.
- Las imágenes y los videos salen de la app. Sin fotos de archivo, logotipos de clientes, cifras de uso ni testimonios inventados.
