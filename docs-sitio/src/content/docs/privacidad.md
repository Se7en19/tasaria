---
title: Privacidad y archivos
description: Dónde se guardan tus operaciones, cómo respaldarlas y qué no hace la app con ellas.
---

La app no envía tus operaciones a ningún lado y no tiene telemetría. Solo se conecta a internet si usas una [cuenta](/documentacion/cuenta/), que es opcional. El tratamiento de tus datos está en el [aviso de privacidad](/documentacion/aviso-de-privacidad/).

## Dónde están

| Sistema | Archivo |
|---|---|
| Linux | `~/.local/share/tasaria/operaciones.json` |
| Windows | `%APPDATA%\tasaria\operaciones.json` |

**Ajustes** muestra la ruta exacta de tu equipo. El archivo contiene tus operaciones, tus favoritas y tus preferencias. Si llenas el [pedimento](/documentacion/pedimento/), también guarda el RFC, la CURP y los domicilios que escribas.

:::caution
El archivo no está cifrado. En Linux solo tu usuario puede leerlo. Si compartes el equipo o guardas datos de clientes, cifra el disco.
:::

## Qué guarda la cuenta

| Dato | Dónde |
|---|---|
| Nombre y correo | Servidor de cuentas, en AWS (Estados Unidos) |
| Contraseña | El mismo servidor, cifrada de forma que no se puede leer |
| Sesiones: fecha, dirección IP y versión de la app | El mismo servidor |
| Sesión de este equipo | Llavero del sistema: Secret Service en Linux, Administrador de credenciales en Windows |

Tus operaciones, tus favoritas y tus preferencias no forman parte de la cuenta. Para borrar estos datos, usa **Ajustes > Borrar cuenta**.

## Respaldar

Cierra la app y copia `operaciones.json` a otro lugar. Para restaurarlo, cierra la app y devuelve el archivo a la misma carpeta.

## Usar otra carpeta

La variable `TASARIA_DATOS` cambia la carpeta de datos:

```sh
TASARIA_DATOS=/ruta/de/pruebas tasaria
```

## Si el archivo se daña

Si la app no puede leer el archivo, lo avisa y no lo reemplaza. Muévelo a otra carpeta para empezar de nuevo, o restaura tu respaldo.
