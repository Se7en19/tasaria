---
title: Instalar
description: Instala Tasaria en Windows con su instalador, o en Linux con un script.
head:
  - tag: title
    content: "Instalar Tasaria en Linux y Windows | Tasaria"
---

La versión actual está en la [página de descargas](/#descargar).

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

1. Descarga `Tasaria-Setup-x.y.z.exe` desde la [página de Tasaria](/#descargar).
2. Ábrelo y sigue los pasos. Puedes elegir la carpeta y agregar un acceso directo al escritorio.

El instalador trabaja solo para tu usuario y no pide permisos de administrador. Para actualizar, abre el instalador de la versión nueva.

Para desinstalar, busca Tasaria en **Configuración > Aplicaciones**. Tus operaciones se conservan.

:::note
El instalador no tiene firma digital. Windows puede mostrar un aviso de SmartScreen la primera vez. Esta versión se compiló desde Linux y falta probarla en un equipo con Windows.
:::

## macOS

No hay una versión preparada para macOS. El código no depende de Linux ni de Windows, pero nadie lo ha compilado ni probado ahí.
