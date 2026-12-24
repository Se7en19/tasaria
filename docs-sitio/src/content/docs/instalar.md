---
title: Instalar
description: Instala Tasaria en Windows o en Linux con el paquete correspondiente a tu sistema.
head:
  - tag: title
    content: "Instalar Tasaria en Linux y Windows | Tasaria"
---

La versión actual está en la [página de descargas](/#descargar).

## Linux

Requiere Ubuntu 22.04, Debian 12 o una distribución más reciente (glibc 2.35 o posterior).

1. Descarga `tasaria-x.y.z-linux-x86_64.tar.gz` desde la [página de Tasaria](/#descargar).
2. Descomprímelo y ejecuta su instalador:

```sh
tar -xzf tasaria-x.y.z-linux-x86_64.tar.gz
tasaria-x.y.z/instalar.sh
```

El instalador agrega la aplicación a tu menú de aplicaciones. No requiere `sudo` y solo escribe en tu carpeta personal:

| Archivo | Ubicación |
|---|---|
| Programa | `~/.local/bin/tasaria` |
| Acceso del menú | `~/.local/share/applications/tasaria.desktop` |
| Icono | `~/.local/share/icons/hicolor/scalable/apps/tasaria.svg` |

Para actualizar, repite los pasos con la versión nueva. Para desinstalar, elimina esos tres archivos. Tus operaciones se guardan en [otra carpeta](/documentacion/privacidad/) y se conservan.

## Windows

1. Descarga `Tasaria-Setup-x.y.z.exe` desde la [página de Tasaria](/#descargar).
2. Ejecútalo y sigue el asistente. Puedes elegir la carpeta de instalación y crear un acceso directo en el escritorio.

La instalación es individual por usuario y no requiere permisos de administrador. Para actualizar, abre el instalador de la versión nueva.

Para desinstalar, localiza Tasaria en **Configuración > Aplicaciones**. Tus operaciones se conservan.

:::note
El instalador no tiene firma digital. Windows puede mostrar una advertencia de SmartScreen en la primera ejecución. Esta versión se compiló desde Linux y aún no se ha validado en un equipo con Windows.
:::

## macOS

Por ahora no hay una versión para macOS. El código no depende de Linux ni de Windows, pero no se ha compilado ni probado en esa plataforma.
