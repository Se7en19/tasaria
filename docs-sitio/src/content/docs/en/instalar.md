---
title: Install
description: Install Tasaria on Windows or Linux with the package for your system.
head:
  - tag: title
    content: "Install Tasaria on Linux and Windows | Tasaria"
---

The current version is on the [download page](/en/#descargar). The app interface is in Spanish.

## Linux

Requires Ubuntu 22.04, Debian 12 or a newer distribution (glibc 2.35 or later).

1. Download `tasaria-x.y.z-linux-x86_64.tar.gz` from the [Tasaria site](/en/#descargar).
2. Unpack it and run its installer:

```sh
tar -xzf tasaria-x.y.z-linux-x86_64.tar.gz
tasaria-x.y.z/instalar.sh
```

The installer adds the app to your application menu. It does not need `sudo` and only writes to your home folder:

| File | Location |
|---|---|
| Program | `~/.local/bin/tasaria` |
| Menu entry | `~/.local/share/applications/tasaria.desktop` |
| Icon | `~/.local/share/icons/hicolor/scalable/apps/tasaria.svg` |

To update, repeat the steps with the new version. To uninstall, delete those three files. Your operations are stored in [another folder](/documentacion/en/privacidad/) and are kept.

## Windows

1. Download `Tasaria-Setup-x.y.z.exe` from the [Tasaria site](/en/#descargar).
2. Run it and follow the wizard. You can choose the install folder and create a desktop shortcut.

The install is per user and does not need administrator rights. To update, open the installer of the new version.

To uninstall, find Tasaria in **Settings > Apps**. Your operations are kept.

:::note
The installer has no digital signature. Windows may show a SmartScreen warning on first run. This version was built on Linux and has not been tested on a Windows computer yet.
:::

## macOS

There is no macOS version for now. The code does not depend on Linux or Windows, but it has not been built or tested there.
