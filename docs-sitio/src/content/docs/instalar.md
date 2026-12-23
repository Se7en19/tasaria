---
title: Instalar
description: Instala Tasaria en Linux con un script, o ábrela en Windows sin instalador.
head:
  - tag: title
    content: "Instalar Tasaria en Linux y Windows | Tasaria"
---

La versión actual es la 0.1.0. Todavía no hay paquetes publicados: la app se instala desde la carpeta del proyecto.

## Linux

Necesitas [Rust](https://www.rust-lang.org/tools/install) 1.95 o posterior.

```sh
herramientas/instalar_linux.sh
```

El script compila la app y la agrega a tu menú de aplicaciones. No pide `sudo` y solo escribe en tu carpeta personal:

| Archivo | Ubicación |
|---|---|
| Programa | `~/.local/bin/tasaria` |
| Acceso del menú | `~/.local/share/applications/tasaria.desktop` |
| Icono | `~/.local/share/icons/hicolor/scalable/apps/tasaria.svg` |

Para desinstalarla, borra esos tres archivos. Tus operaciones están en [otra carpeta](/documentacion/privacidad/) y no se borran.

## Windows

Copia `Tasaria.exe` a la carpeta que prefieras y ábrelo. Es un solo archivo y no necesita instalador.

:::note
El ejecutable no tiene firma digital. Windows puede mostrar un aviso de SmartScreen la primera vez. Esta versión se compiló desde Linux y falta probarla en un equipo con Windows.
:::

## macOS

No hay una versión preparada para macOS. El código no depende de Linux ni de Windows, pero nadie lo ha compilado ni probado ahí.
