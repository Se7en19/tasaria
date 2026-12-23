# Prompts para Google Stitch: Tasaria

## Reglas

- Sin datos de ejemplo. Las pantallas se diseñan vacías.
- Poco texto. No se agregan instrucciones, subtítulos ni ayudas.
- Stitch es un servicio externo. No pegues operaciones reales.
- No uses las sugerencias de Stitch que dicen "sample" o "populated".

## Orden

1. Crea un proyecto **nuevo** en https://stitch.withgoogle.com, para que no herede el estilo anterior.
2. Importa `DESIGN.md`, o pega el archivo completo antes del primer prompt.
3. Marca: M1 y M2.
4. Fase 1: prompts 1 y 2, usando la marca elegida.
5. Fase 2: prompts 3 a 5, cuando la fase 1 esté aprobada.

Guarda las imágenes aprobadas en `docs/` con **Export**.

## M1: exploración de marca

```
Design a brand identity for "Tasaria", a desktop app that calculates import taxes for Mexican customs professionals. Character: elegant, formal, quietly expensive. Think of a private bank's ledger, not a tech startup.

The idea to draw from: a sum on paper, ruled rows and the heavy line above the total.

Show three clearly different directions side by side on an off-white sheet, each with a symbol, the wordmark "Tasaria", and the symbol alone at 64px, 32px and 16px:
A) a geometric symbol built from rules of different weight, with a refined sans wordmark.
B) a monogram "T" whose crossbar is the total line, with a refined sans wordmark.
C) a wordmark-led direction with a high-contrast serif and a very small symbol.
Flat, one color, deep ink #111728. No gradients, shadows, 3D, globes, ships, containers, flags, calculators, shields, currency signs or taglines.
```

## M2: marca elegida

Dirección elegida: **B**. Stitch debe usar Inter.

```
Develop direction B: a monogram T whose crossbar is the total line, under a fine ledger rule, with the wordmark in Inter. Show one sheet with: the horizontal lockup in ink on off-white and in off-white on ink; the app icon on an ink rounded square at 512px, 64px, 32px and 16px; clear space and minimum size. Keep it flat and single color. Simplify the symbol until it reads at 16px. Add nothing else.
```

## Fase 1, prompt 1: operación

```
Design the main window of Tasaria using the attached DESIGN.md and the approved brand. Phase 1. Light theme, content area only at 1280x800, no title bar, nothing scrolls. All UI text in Mexican Spanish, exactly as written. Empty state: no prefilled values, examples, helper texts or instructions. Add nothing that is not listed. It should look elegant, formal and expensive: generous air, few lines, precise alignment.

HEADER (56px, ink): the brand symbol and "Tasaria". Nothing else.

FORM (left), three white panels on the canvas:
"Mercancía": field "Fracción o descripción", focused.
"Operación y valor": "País de origen" (dropdown), "Fecha" (date), then "Cantidad", "Precio unitario", "Moneda" (dropdown), "Tipo de cambio".
"Incoterm e incrementables": "Incoterm" (dropdown) on its own row, then "Flete", "Seguro", "Otros", each an amount field joined to a currency dropdown reading "Moneda".

SETTLEMENT (right, 408px): white panel titled "Liquidación" with a text button "Ver cuenta". Nine single-line numbered rows of 36px, each with "—" at the right: 1 "Valor comercial", 2 "Incrementables", 3 "Valor en aduana", 4 "IGI", 5 "Cuota compensatoria", 6 "IEPS", 7 "DTA", 8 "IVA", 9 "PRV y CNT". Row 3 is focused and expanded, showing "(1) + (2)", with rows 1 and 2 lightly marked. At the foot of the panel, an ink block: "Total", "—" large, "Faltan la mercancía y el valor".

STATUS BAR (28px): "Tarifa con corte 20/04/2026" left, "Herramienta de apoyo. No sustituye al agente aduanal." right.
```

## Fase 1, prompt 2: buscador de fracción

```
Same window and DESIGN.md. The user is typing in "Fracción o descripción" and a floating results panel opens below that field, above the other panels, without moving them. The settlement stays visible. Empty state only: column headers "Fracción", "NICO", "Descripción", "Unidad", "IGI", one centered line "Escribe una clave o una mercancía" and a footer "Enter para usar, Esc para cerrar". No results. Also draw the no-results state: "Sin coincidencias".
```

## Fase 2, prompt 3: tablero de operaciones

```
Same DESIGN.md and brand. Phase 2 home screen at 1280x800. Ink sidebar 224px: brand lockup, "Operaciones" (selected), "Tarifa", "Datos", and "Ajustes" at the bottom. Page header: title "Operaciones" and one primary button "Nueva operación". Below, three summary panels with label and figure only: "Operaciones" "—", "Con datos faltantes" "—", "Tarifa al corte" "20/04/2026". Then one panel with a search field "Buscar", table headers "Operación", "Origen", "Fecha", "Total", "Estado", and the empty state "Aún no hay operaciones". No charts, rows, avatars, greetings or notifications.
```

## Fase 2, prompt 4: tarifa

```
Same shell, "Tarifa" selected. Page title "Tarifa" with muted text "Corte 20/04/2026". One panel: a large search field "Fracción o descripción" and a dense table with headers "Fracción", "NICO", "Descripción", "Unidad", "IGI", in empty state with the line "Escribe para buscar". Nothing else.
```

## Fase 2, prompt 5: datos

```
Same shell, "Datos" selected. Page title "Datos". One panel with a table "Catálogo", "Fecha de corte", "Estado":
"Tarifa LIGIE", "20/04/2026", "Fuente oficial"
"Cuotas compensatorias", "06/01/2026", "Fuente oficial"
"IEPS", "Sin fecha", "Incompleto"
"Tratados", "Sin fecha", "Incompleto"
"Incoterms, países y aduanas", "Sin fecha", "Sin validar"
Status is plain text; only the last three use the amber color with an icon. Nothing else.
```

## Corrección (si sale saturado, genérico o con datos inventados)

```
Revise against DESIGN.md. Remove every invented value, helper text, subtitle, badge, chart, decorative icon and anything I did not write. Increase breathing room, align every edge to the same grid, keep one strong element per screen. Change nothing else.
```
