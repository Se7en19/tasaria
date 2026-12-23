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
3. Copia tu respaldo en su lugar. Sin respaldo, la app empieza con una lista vacía.

**«El archivo de operaciones es de una versión más nueva.»** Abriste el archivo con una versión anterior de la app. Instala la más reciente.

## Al exportar

**«Captura la cantidad, el precio y el tipo de cambio para exportar».** La liquidación necesita un valor en aduana. Completa esos campos e inténtalo de nuevo.

## Al iniciar sesión

| Aviso | Solución |
|---|---|
| El correo o la contraseña no coinciden. | Revisa ambos o usa **¿Olvidaste tu contraseña?**. |
| Falta confirmar tu correo. | Abre el vínculo que te enviamos. Revisa también el correo no deseado. |
| No hay conexión con el servidor de cuentas. | Elige **Usar sin cuenta** y sigue trabajando. |
| Sin llavero en este equipo. | En Linux, instala GNOME Keyring o KWallet para conservar la sesión. |

## Al instalar en Windows

SmartScreen puede mostrar un aviso porque el instalador no tiene firma digital. Ábrelo solo si lo obtuviste de una fuente en la que confías.
