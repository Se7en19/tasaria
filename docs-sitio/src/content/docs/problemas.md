---
title: Solución de problemas
description: Causa y solución de los avisos y errores más comunes de Tasaria.
---

## Al capturar

| Aviso | Solución |
|---|---|
| Escribe un número. Usa punto para decimales. | Cambia `28,50` por `28.50`. La coma solo separa miles. |
| Debe ser mayor que cero. | La cantidad, el precio y el tipo de cambio no aceptan `0`. |
| Usa dd/mm/aaaa. | Escribe la fecha completa, por ejemplo `23/12/2026`. |
| Elige un país de la lista. | Escribe las primeras letras y elige el nombre de la lista. |

## Al abrir una operación guardada

**«La fracción no está en esta tarifa. Elige otra.»** La tarifa de la app cambió y ya no tiene esa fracción. Busca la que la sustituye.

**«El total cambió desde que guardaste esta operación. Revísalo.»** La versión actual de la app calcula un total distinto. Compara los renglones y guarda otra vez cuando estés de acuerdo.

## Al guardar

**«El archivo de operaciones está dañado. No se modificó.»** La app no pudo leer el archivo y lo dejó como estaba.

1. Cierra la app.
2. Mueve `operaciones.json` a otra carpeta.
3. Abre la app. Empieza con una lista vacía.
4. En **Ajustes > Archivos**, pulsa **Restaurar** y elige tu respaldo.

**«El archivo de operaciones es de una versión más nueva.»** Abriste el archivo con una versión anterior de la app. Instala la más reciente.

## Al restaurar

**El archivo no es un respaldo de Tasaria.** Elige el archivo `Respaldo de Tasaria.json`. Tus operaciones no cambiaron.

**No se abre la ventana para elegir archivos.** En Linux, instala `xdg-desktop-portal` o `zenity`.

## Al exportar

**«Captura la cantidad, el precio y el tipo de cambio para exportar».** La liquidación necesita un valor en aduana. Completa esos campos e inténtalo de nuevo.

## Al instalar en Windows

SmartScreen puede mostrar un aviso porque el instalador no tiene firma digital. Ábrelo solo si lo obtuviste de una fuente en la que confías.
