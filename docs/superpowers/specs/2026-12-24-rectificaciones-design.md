# Rectificaciones, bitácora, simulación y lectura de factura

24/12/2026. El usuario pidió las cuatro funciones. La comparación se entiende de un vistazo, como un `git diff`. Después pidió que también la entienda quien no sabe leer un `git diff`: es una tabla de antes y después, en palabras.

## Intención

Menos captura a mano y menos errores descubiertos tarde. Sigue siendo una sola partida por operación.

## Diseño

1. **Una sola vista de diferencias** (`ui/paginas/diferencias.slint`, datos en `src/diferencias.rs`). La usan las otras tres funciones.
   - Cada dato que cambió: una fila con **Antes**, **Después** y **Qué pasó** («Sube», «Baja», «Cambió»). Sin signos `−` ni `+`.
   - Lo que no cambió queda oculto. "Ver todo" lo muestra sin color.
   - Arriba, cuántos datos cambiaron y el total antes y después.
   - Compara todo lo capturado, también los datos del pedimento, más los nueve renglones y el total.
2. **Rectificación (R1).** Original: una operación guardada. Se duplica, se corrige y se marcan las dos. Con dos, "Comparar" abre la vista de diferencias; la base es la creada primero. Con tres queda la tabla por columnas. No calcula actualizaciones ni recargos.
3. **Bitácora.** `Operacion.anteriores` guarda cada versión reemplazada, dentro del archivo cifrado. Solo si cambió la captura o el total. Borrar la operación borra su historial.
4. **Simulación.** "Simular" fija la operación en pantalla como base. Lo que se cambie se compara contra ella. "Salir" la restaura. Guardar durante la simulación crea una operación nueva.
5. **Lectura de factura** (`src/factura.rs`). CFDI en XML, Excel `.xlsx` y CSV. La persona elige una línea. Solo se llena lo que el archivo dice; lo desconocido queda como está o vacío y se avisa. Nunca elige fracción ni país. Sin PDF.

## Aproximaciones

- Vista única para las tres comparaciones (elegida): un solo sitio que entender y probar.
- Una pantalla por función: más código y tres formas de leer lo mismo.
- Excel con `calamine`: menos código, pero reserva memoria según las celdas extremas del archivo. Se eligió `zip` + `roxmltree` con límites de lectura.

## Límites

- Sin varias partidas ni prorrateo. Sin PDF, `.xls`, `.ods` ni UBL.
- La versión 1.2.0 borra el historial si guarda sobre el archivo.
- Factura: 5 MB por archivo, 20 MB por parte descomprimida, 500 líneas.

## Plan

- [x] 1. `Operacion.anteriores` en `src/almacen.rs`. Prueba: guardar dos veces distinto deja una versión; guardar igual no agrega.
- [x] 2. `src/diferencias.rs`: `comparar(antes: &[Dato], despues: &[Dato])`. Prueba: marca solo lo que cambió, con diferencia de importes.
- [x] 3. Vista, colores en `Tema`, comparar dos operaciones e historial.
- [x] 4. Simulación. Prueba: la operación guardada no cambia.
- [x] 5. `src/factura.rs` y su selector de líneas. Pruebas: CFDI, xlsx, CSV, archivos hostiles.
- [x] 6. Documentación (es y en), aviso de privacidad, CHANGELOG, CLAUDE.md, DESIGN.md.
- [x] 7. `cargo test --release`, capturas revisadas a la vista y revisión de seguridad.

## Qué puede salir mal

- Un Excel con "28,50": no se convierte en 2850. La cantidad o el precio quedan vacíos y se avisa.
- Una factura en una moneda que la app no tiene: la moneda queda sin elegir.
- Una unidad no reconocida: se avisa; no se supone la de la tarifa en silencio.
- Un archivo enorme o con DTD: se rechaza sin agotar la memoria.
- Abrir otra operación durante una simulación: la simulación termina.
