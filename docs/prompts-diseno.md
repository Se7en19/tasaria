# Google Stitch prompts: SICEM 2026 (native desktop app: Windows, macOS, Linux)

Paste prompt 1 first. Then send the others one at a time, in the same Stitch project.

## Prompt 1: design system + main calculator (desktop)

```
Redesign the main screen of SICEM 2026, a native desktop application (Windows, macOS, Linux) used by Mexican customs brokers and importers to classify goods and calculate import taxes. All UI text must be in Mexican Spanish, exactly as written below.

Character: exact, calm, accountable. It should feel like a well-set customs declaration, not a marketing SaaS dashboard. It must feel like installed desktop software: no browser chrome, URL bar, web header, footer, login or landing page.

Style: data-dense but easy to scan, light mode. Background #F8FAFC, white surfaces, 1px #E2E8F0 borders, no card shadows. Text #020617, secondary #475569. One accent #0369A1 for actions and focus. Red, amber and green only for status, always with an icon and text. Font Outfit for UI, JetBrains Mono with tabular figures for money, tariff codes and dates. 4px spacing grid, 8px radius on controls, 12px on panels, one line-icon set. No gradients, glows, emoji, pill badges or uppercase tracked labels.

Signature detail: each calculated amount carries a small mono legal reference next to it (Art. 65 L.A., Art. 49 LFD).

Window: draw only the content area, 1280x800. The operating system supplies the title bar and window buttons, so do not draw them. The window itself never scrolls: sidebar, toolbar, liquidation panel and status bar stay fixed, and only the form scrolls. Compact controls, 32px tall, 13-14px text.

Layout:
1. Left sidebar (232px): logo "SICEM 2026", then "Calculadora", "Buscador LIGIE", "Incoterms", "Auditoría PAMA", "Dictamen", "Asistente". Selected item is a quiet filled row.
2. Toolbar (44px): operation title "Operación · China → Manzanillo · 21/09/2026", and the exchange rate "$17.2450 MXN/USD · Manual, sin verificar" in amber with a "Consultar Banxico" button.
3. Center column: one continuous form split into numbered sections with thin dividers, not separate floating cards:
   1 "Operación": país de procedencia, país de origen, medio de transporte, aduana, fecha.
   2 "Clasificación": inputs "Fracción arancelaria" and "Descripción de la mercancía". Below, the confirmed result: "7304.19.01 · NICO 01", "De diámetro exterior inferior a 60.3 mm, de acero sin alear", IGI 35%, Unidad Kg, IEPS 0%, and an amber "Cuota compensatoria: especial" with "Ver detalle". Small source line "LIGIE 2026, verificado 20/04/2026".
   3 "Valor comercial": cantidad 1000, precio unitario 28.50, moneda USD.
   4 "Incoterm e incrementables": FOB, fletes 1500, seguro 220, otros 80 USD, with a one-line explanation of FOB.
   5 "Tratado y DTA": DTA modality and a treaty preference switch.
4. Right panel (360px), fixed, the one strong element on the screen: a liquidation sheet styled like a clean customs document.
   "Valor comercial 28,500.00 USD"
   "Incrementables (Art. 65) +$31,041.00"
   "Valor en aduana $522,523.50"
   "IGI 35% $182,883.22"
   "Cuota compensatoria: Pendiente" in red, with a button "Capturar monto manual"
   "DTA $4,181.00"
   "PRV + CNT $696.00"
   "IVA 16% $113,534.04"
   Large total "$301,294 MXN" labelled "Total parcial: no incluye cuota compensatoria".
   Primary button "Generar dictamen", secondary "Revisar PAMA".
5. Status bar (26px): "Catálogo LIGIE local · 11,556 fracciones", "Sin conexión: tipo de cambio manual", and "Herramienta de apoyo. Verifica contra SAT/ANAM" with a "Ver aviso" link.

Alerts appear inline next to the field they affect, never as a stack above the form. Fully usable by keyboard, with a visible focus ring. Show shortcuts as small muted keycaps (Ctrl+K buscar, Ctrl+P imprimir). Text contrast at least 4.5:1.
```

## Prompt 2: window sizes and dark theme

```
Create three variants of the calculator window, same design system and Spanish text.
A) Dark theme, 1280x800: background #0B1220, surfaces #111A2B, borders #243044, text #E6EDF5, accent #38BDF8 with dark text on it. Same hierarchy as light, no glows.
B) Half-screen tile, 960x1040, for tiling window managers and snapped windows: sidebar collapses to a 52px icon rail with tooltips, form and liquidation panel stay side by side.
C) Narrow tile, 640x800: icon rail, single-column form, and the liquidation becomes a fixed bottom bar "Total parcial $301,294 MXN" that expands upward.
No horizontal scrolling and no mobile phone patterns.
```

## Prompt 3: tariff search

```
Add the "Buscador LIGIE" screen, same design system and window frame. One large search field "Fracción (8 dígitos) o descripción", with a counter "11,556 fracciones/NICO". Results as a dense table: Fracción, NICO, Descripción, Unidad, IGI, and a "Usar en calculadora" action. Highlight the matched words. Include three states: before searching (with example searches), no results (with suggestions to refine), and loading skeleton. Arrow keys move the selected row and Enter uses it; show the selected row and its keyboard focus distinctly.
```

## Prompt 4: PAMA audit

```
Add the "Auditoría PAMA" screen, same design system. Left: a 7-item document checklist for Art. 36-A with checkboxes and a progress count "5 de 7". Right: a risk summary that states the level in words and icon (Bajo, Medio, Alto), lists what is missing, and lists the main PAMA causes under Art. 151 L.A.
```

## Prompt 5: printable report

```
Add the "Dictamen" screen, same design system: a preview of a letter-size printable technical report on a grey canvas. Sections: datos de la operación, clasificación arancelaria, valoración, liquidación, regulaciones, firma "Dictaminador de Comercio Exterior", and a visible disclaimer that it is a support document and not an official resolution. Toolbar with "Imprimir" (Ctrl+P) and "Exportar PDF" (opens the system save dialog). Black text, hairline tables, no colored blocks.
```

## Prompt 6: Incoterms and assistant

```
Add two screens, same design system. "Incoterms": a comparison table of Incoterms 2020 with columns Regla, Descripción, Fletes incrementables (Sí/No), Seguros incrementables (Sí/No), with the selected rule highlighted. "Asistente": a simple chat titled "Consultas rápidas" with four suggested questions (DTA, incrementables, PAMA, cuota compensatoria) and a note that answers are general guidance.
```

## Conversion prompt: only if you already generated the web version

```
Convert this design from a web page into a native desktop application window for Windows, macOS and Linux. Keep the colors, typography, data and Spanish text. Draw only the content area at 1280x800: no browser chrome, web header, footer or custom title bar, because the operating system supplies the title bar. The window never scrolls; only the form scrolls. Keep the 232px sidebar, a 44px toolbar and the liquidation panel (360px) fixed. Add a 26px status bar with "Catálogo LIGIE local · 11,556 fracciones", "Sin conexión: tipo de cambio manual" and "Herramienta de apoyo. Verifica contra SAT/ANAM". Use compact 32px controls, 13-14px text, visible keyboard focus and small keycaps for shortcuts (Ctrl+K buscar, Ctrl+P imprimir).
```
