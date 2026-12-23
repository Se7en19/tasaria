# Fase 2: tablero de Tasaria

23/12/2026. Alcance y guardado elegidos por quien encarga la app.

## Intención
El export de Stitch quedó pobre. La app debe verse como un tablero completo, con tema oscuro, sin datos de ejemplo.

## Alcance
Barra lateral agrupada:
- **Trabajo:** Inicio, Operaciones, Nueva operación.
- **Consulta:** Tarifa, Cuotas compensatorias, Incoterms y aduanas, Favoritas.
- **Sistema:** Datos, Ajustes.

Además: tema claro, oscuro o del sistema; guardar, abrir, duplicar y borrar operaciones; exportar a CSV; liquidación imprimible en HTML.

**Fuera:** cuentas, red, telemetría, cifrado, importar archivos, tasas preferenciales.

## Guardado (decidido)
Un archivo JSON en la carpeta de datos del usuario, sin cifrar, legible solo por su cuenta (0600 en Unix).
- Se escribe en un archivo temporal y se renombra.
- Si el archivo no se puede leer, la app no lo sobrescribe.

## Enfoques considerados
1. **Una ventana, una página por componente y estado en globales de Slint (elegido).** La captura en curso sobrevive al cambiar de sección.
2. Todo en `app.slint` con bloques condicionales. Menos archivos, pero imposible de mantener.
3. Una ventana por sección. No se parece a un tablero.

## Reglas
- Las cifras salen solo de operaciones guardadas y catálogos reales. Sin ellas, vista vacía.
- Los colores y la tipografía son los de `DESIGN.md`. La barra lateral es de tinta.
- Salir de una captura con cambios pide confirmación. Borrar también.

## Pasos
1. Tema claro/oscuro, piezas comunes e iconos.
2. Guardado y exportación, con pruebas.
3. Armazón: barra lateral, barra superior, atajos, diálogos.
4. Páginas.
5. Pruebas de flujo, capturas en ambos temas y actualizar `DESIGN.md` y `CLAUDE.md`.
