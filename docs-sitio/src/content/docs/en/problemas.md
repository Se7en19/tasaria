---
title: Troubleshooting
description: Cause and fix for the most common Tasaria notices and errors.
---

The app is in Spanish. Messages are quoted as they appear, with their meaning.

## While entering data

| Notice | Fix |
|---|---|
| Escribe un número. Usa punto para decimales. (Enter a number with a decimal period.) | Change `28,50` to `28.50`. The comma only separates thousands. |
| Debe ser mayor que cero. (Must be greater than zero.) | Quantity, price and exchange rate do not accept `0`. |
| Usa dd/mm/aaaa. | Type the full date, such as `23/12/2026`. |
| Elige un país de la lista. (Choose a country from the list.) | Type the first letters and pick the name from the list. |

## When opening a saved operation

**"La fracción no está en esta tarifa. Elige otra."** The app's tariff changed and no longer has that item. Find the item that replaces it.

**"El total cambió desde que guardaste esta operación. Revísalo."** The current version calculates a different total. Compare the lines and save again once you confirm it.

## When the app opens

**"Abre tus datos" (Open your data).** The computer does not have the key, or you created a password. Enter your recovery code or password. You can type the code without hyphens and in lowercase.

**I lost the code and the password.** That file cannot be recovered. If Tasaria still opens on another computer or session, create a new code under **Ajustes > Seguridad**. If it does not open, select **Empezar de nuevo** (Start over): the app opens empty and keeps the file as `Operaciones sin abrir 1.json`.

**"Este equipo no tiene un llavero disponible" (No keyring available).** On Linux, install GNOME Keyring or KWallet to open without a password. You can also keep using the password.

**"El archivo cambió fuera de esta ventana" (The file changed outside this window).** You created a new code in another window. Close Tasaria and open it again.

## When saving

**"El archivo de operaciones está dañado o no es de Tasaria. No se modificó nada."** The app could not read the file and left it unchanged.

1. Select **Empezar de nuevo**. The app keeps the damaged file under another name.
2. Save your new recovery code.
3. Under **Ajustes > Archivos**, select **Restaurar** and choose your backup.

**"El archivo de operaciones es de una versión más nueva."** You opened the file with an older version. Install the newest one.

## When restoring

**The file is not a Tasaria backup.** Choose the file `Respaldo de Tasaria.json`. Your operations did not change.

**The file picker does not open.** On Linux, install `xdg-desktop-portal` or `zenity`.

## When exporting

**"Captura la cantidad, el precio y el tipo de cambio para exportar".** The assessment needs a customs value. Fill in those fields and try again.

## When installing on Windows

SmartScreen may show a notice because the installer has no digital signature. Run it only if you got it from a trusted source.
