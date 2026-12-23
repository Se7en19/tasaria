---
title: Privacidad y archivos
description: Dónde se guardan tus operaciones, cómo respaldarlas y qué no hace la app con ellas.
---

Tasaria no tiene servidor, cuentas ni telemetría. La app no envía tus operaciones a ningún lado.

## Dónde están

| Sistema | Archivo |
|---|---|
| Linux | `~/.local/share/tasaria/operaciones.json` |
| Windows | `%APPDATA%\tasaria\operaciones.json` |

**Ajustes** muestra la ruta exacta de tu equipo. El archivo contiene tus operaciones, tus favoritas y tus preferencias.

:::caution
El archivo no está cifrado. En Linux solo tu usuario puede leerlo. Si compartes el equipo o guardas datos de clientes, cifra el disco.
:::

## Respaldar

Cierra la app y copia `operaciones.json` a otro lugar. Para restaurarlo, cierra la app y devuelve el archivo a la misma carpeta.

## Usar otra carpeta

La variable `TASARIA_DATOS` cambia la carpeta de datos:

```sh
TASARIA_DATOS=/ruta/de/pruebas tasaria
```

## Si el archivo se daña

Si la app no puede leer el archivo, lo avisa y no lo reemplaza. Muévelo a otra carpeta para empezar de nuevo, o restaura tu respaldo.
