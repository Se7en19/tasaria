---
title: Privacidad y archivos
description: Dónde se guardan tus operaciones, cómo respaldarlas y qué no hace la app con ellas.
---

La app no envía tus operaciones a ningún lado y no tiene telemetría. No se conecta a internet. Los vínculos de **Acerca de** se abren en tu navegador. El sitio tiene su [aviso de privacidad](/documentacion/aviso-de-privacidad/).

## Dónde están

| Sistema | Archivo |
|---|---|
| Linux | `~/.local/share/tasaria/operaciones.json` |
| Windows | `%APPDATA%\tasaria\operaciones.json` |

**Ajustes > Archivos** muestra la ruta exacta y abre la carpeta. El archivo contiene tus operaciones, tus favoritas y tus ajustes. Si llenas el [pedimento](/documentacion/pedimento/) o los datos del importador, también guarda el RFC, la CURP y los domicilios que escribas.

:::caution
El archivo no está cifrado. En Linux solo tu usuario puede leerlo. Si compartes el equipo o guardas datos de clientes, cifra el disco.
:::

## Respaldar

En **Ajustes > Archivos**, pulsa **Respaldar**. La app guarda `Respaldo de Tasaria.json` en tu carpeta para exportar, con operaciones, favoritas, valores iniciales y datos del importador.

:::caution
El respaldo no está cifrado. Guárdalo donde guardarías un expediente.
:::

## Restaurar

1. En **Ajustes > Archivos**, pulsa **Restaurar**.
2. Elige el respaldo.
3. Confirma. Las operaciones del respaldo reemplazan a las actuales.

Antes de reemplazar, la app guarda lo que tenías en `Antes de restaurar.json`, junto a `operaciones.json`. Si el archivo no es un respaldo de Tasaria, no cambia nada.

## Borrar todo

**Borrar todo** elimina las operaciones guardadas y pide confirmación. Los archivos que ya exportaste se quedan donde están.

## Usar otra carpeta

La variable `TASARIA_DATOS` cambia la carpeta de datos:

```sh
TASARIA_DATOS=/ruta/de/pruebas tasaria
```

## Si el archivo se daña

Si la app no puede leer el archivo, lo avisa y no lo reemplaza. Muévelo a otra carpeta para empezar de nuevo, o restaura tu respaldo.
