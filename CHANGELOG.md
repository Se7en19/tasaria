# Cambios

Tasaria usa números `x.y.z`. Cada versión publicada tiene su etiqueta `vx.y.z` y su [release en GitHub](https://github.com/Se7en19/tasaria/releases).

## [1.5.0] - 2026-12-25

### Cambios
- Elegir una fracción favorita en Inicio abre una operación nueva. Antes cambiaba la operación abierta, y el cambio se guardaba solo.
- **Usar en la operación** pide confirmación si la operación abierta ya tiene otra fracción.
- Las cifras tienen ancho fijo: los importes se alinean en las columnas.
- En Operaciones y Favoritas basta un clic para abrir una fila. El filtro de estado dice cuántas operaciones hay de cada uno, y la tabla muestra más filas.
- Inicio dice si el desglose incluye operaciones parciales, y muestra «Falta» en lugar de «$0.00 parcial». Los pendientes de los catálogos quedan solo en **Datos**.
- En el cálculo, **Pedimento** es el botón principal. Los botones que solo tienen icono dicen su nombre al dejar el puntero encima.
- La estrella de una fracción favorita se rellena.
- En el tema oscuro se distinguen mejor el total, la raya del subtotal y la fila elegida.
- Las diferencias usan el mismo formato que los datos: «1,000 kilos», «Baja 1.00 USD».

### Correcciones
- La barra de desplazamiento ya no toca los importes de la liquidación.

## [1.4.0] - 2026-12-24

### Nuevo
- Aviso de versiones nuevas, opcional y apagado al instalar. En **Ajustes > Acerca de** lo enciendes o buscas a mano. Pregunta a GitHub y no envía tus datos.
- Tour de la aplicación: siete pasos que señalan cada parte. Sale la primera vez, se puede omitir y se repite en **Ajustes > Tour**.

### Cambios
- La operación se guarda sola al dejar de escribir, al cambiar de operación y al cerrar. Ya no pregunta por cambios sin guardar. <kbd>Ctrl</kbd> <kbd>S</kbd> sigue guardando y marca una versión en el historial.
- El nombre de la operación se edita en la cabecera, como el título de una hoja de cálculo, con el estado del guardado debajo.
- El botón **Guardar** solo aparece en la simulación, como **Guardar copia**.
- Los avisos de abajo se cierran con una X, duran menos y se desvanecen. Con el puntero encima, esperan.
- El aviso de algo exportado trae **Abrir**, que lleva a su carpeta. Con teclado, <kbd>Ctrl</kbd> <kbd>O</kbd>.

## [1.3.0] - 2026-12-24

### Nuevo
- Comparar dos operaciones muestra una tabla de antes y después, que dice en palabras y con color qué sube, qué baja y qué cambió. Sirve para preparar una rectificación.
- Historial de cambios de cada operación, dentro del archivo cifrado.
- **Simular**: prueba otro tratado, tipo de cambio o Incoterm sin tocar la operación guardada.
- **Factura**: toma cantidad, unidad, precio y moneda de una línea de un CFDI, un Excel (.xlsx) o un CSV.
- La cantidad lleva la unidad de la factura. Al elegir la fracción aparece la de la tarifa, y puedes cambiarla. Si no hay equivalencia exacta, la app pide la cantidad para la tarifa.
- Una «i» junto a los campos explica qué va en cada uno. Con teclado, F1.
- Incoterms y aduanas: dos vistas con detalle. El Incoterm y la aduana se usan en la operación con un botón.
- Quinto archivo del pedimento: un borrador del archivo M3, sin firma. La revisión dice qué le falta.
- Transportista y RFC del transportista en el pedimento.

### Cambios
- La liquidación, las tablas y los archivos exportados dicen que los importes están en pesos (MXN). El tipo de cambio dice MXN por la moneda de la factura.
- El domicilio del importador se captura por partes. Lo que ya tenías queda completo en la calle: repártelo en los campos nuevos.
- El CSV de operaciones agrega dos columnas al final: Unidad y Moneda de los importes.
- La versión 1.2.0 no lee la unidad de la factura y borra el historial de cambios al guardar. Si guardas con esta versión, no regreses a la anterior.

## [1.2.0] - 2026-12-23

### Cambios
- Colores nuevos, iguales a los de la página: fondos en gris neutro, acciones en menta y datos faltantes en coral, en claro y en oscuro.
- El aviso de los PDF del pedimento usa el mismo coral.
- Ajustes > Apariencia: Menta y Olivo sustituyen a Añil y Bosque. Si usabas uno de esos dos, la app abre con el que ocupa su lugar.

## [1.1.1] - 2026-12-23

### Correcciones
- El paquete de Linux abre en Ubuntu 22.04, Debian 12 y versiones posteriores. Los de la 1.0.0 y la 1.1.0 pedían glibc 2.43.
- Ajustes > Seguridad explica qué hacer si alguien conoció tu contraseña: cambiarla y crear otro código.

## [1.1.0] - 2026-12-23

### Nuevo
- Tus datos se guardan cifrados en tu equipo con AES-256-GCM. La llave queda en el llavero de tu sesión y Tasaria abre sin preguntar.
- Código de recuperación, para cambiar de equipo o si falla el llavero. Se muestra una vez y se guarda en PDF, en la carpeta que elijas.
- Ajustes > Seguridad: código nuevo y contraseña opcional al abrir.
- «Empezar de nuevo» cuando el archivo no se puede abrir. Lo aparta sin borrarlo.

### Cambios
- La primera vez que abres esta versión, cifra lo que ya tenías después de que guardas el código. La versión 1.0.0 no abre el archivo cifrado.
- Los respaldos van cifrados. Los de la 1.0.0 se pueden restaurar; bórralos si ya no los necesitas, porque no están cifrados.
- Términos de uso 2.1 y aviso de privacidad 2.1, con los límites del cifrado.

Ningún especialista independiente ha auditado el cifrado. Los PDF, CSV y HTML que exportas no van cifrados.

## [1.0.0] - 2026-12-23

### Nuevo
- Tasas preferenciales del T-MEC, el TLCUEM y el TIPAT, con las tasas publicadas en el DOF. Tú eliges el trato, porque exige una certificación de origen. También ajusta el DTA. Con cupo o tasa dudosa dice «Falta».
- Permisos, avisos y NOM de la Secretaría de Economía por fracción, con corte 24/11/2026. No incluye otras dependencias.
- Comparación de dos o tres operaciones, renglón por renglón.
- Respaldo y restauración de todos los datos. Restaurar pide confirmación y guarda una copia de lo anterior.
- Ajustes: cinco colores, tamaño del texto, valores iniciales, datos del importador, carpeta para exportar y borrar todas las operaciones.

### Cambios
- La app ya no tiene cuentas ni se conecta a internet. Tus operaciones se conservan.
- Aviso de privacidad 2.0 y términos de uso 2.0, sin cuentas y con correo de contacto.
- Ajustes se abre en una ventana centrada, con secciones. Se cierra con Esc, con la X o con un clic afuera.
- El CSV de operaciones tiene una columna nueva al final: trato preferencial.

### Correcciones
- El desglose de Inicio ya no muestra $0.00 cuando el importe se desconoce.
- Con un diálogo abierto sobre Ajustes, el teclado responde al diálogo.

## [0.5.0] - 2026-12-23

### Nuevo
- Borrador del pedimento de importación definitiva: tres PDF y un CSV con los campos del Anexo 22 de las RGCE 2026. Lo que falta sale marcado. No tiene validez ante la aduana.
- Claves de aduana y sección, con fuente del Anexo 22 (DOF 23/11/2026).

### Cambios
- Términos de uso 1.1: explican que los borradores de pedimento no tienen validez y que debes revisarlos.

## [0.4.0] - 2026-12-23

### Nuevo
- Cálculo del IEPS. Eliges el bien gravado y la app aplica la tasa, la cuota o ambas, con los valores de 2026 y 2027.
- DTA de 2027 cuando la cuota mínima no puede influir en el importe.

### Cambios
- Tarifa con corte 14/10/2026. Cambia una fracción: 9803.00.01 pasa de 10 % a exenta.

### Correcciones
- El DTA se ajusta a pesos como indica el artículo 6o. de la LFD: hasta 50 centavos baja. Antes siempre subía. En operaciones guardadas, el total puede bajar un peso o poco más.

## [0.3.0] - 2026-12-23

### Nuevo
- Términos de uso y aviso de privacidad, con vínculos desde la app, la página y la documentación.
- Paquete de Linux con instalador, icono y licencias. Ya no necesita Rust.
- Lista completa de licencias de terceros en cada descarga.
- Cada release incluye `SHA256SUMS` para comprobar los archivos.

### Cambios
- El registro de cuentas está cerrado mientras se completa el aviso de privacidad. La app funciona igual sin cuenta.
- La app usa el servidor de cuentas de producción.

## [0.2.0] - 2026-12-23

### Nuevo
- Cuenta opcional. Las operaciones se quedan en el equipo.
- Instalador de Windows en español, sin permisos de administrador.
- Licencia Apache 2.0.

## [0.1.0] - 2026-12-23

### Nuevo
- Cálculo de contribuciones, tarifa con textos de la ley, cuotas compensatorias y operaciones guardadas. Se distribuyó sin release.
