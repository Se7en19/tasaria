---
title: Privacidad y archivos
description: Almacenamiento, cifrado y respaldo de tus operaciones, y lo que la aplicación no hace con ellas.
---

La aplicación no se conecta a internet, no envía tus operaciones y no incluye telemetría. Los vínculos de **Acerca de** se abren en tu navegador. El sitio tiene su [aviso de privacidad](/documentacion/aviso-de-privacidad/).

## Ubicación de los datos

| Sistema | Archivo |
|---|---|
| Linux | `~/.local/share/tasaria/operaciones.json` |
| Windows | `%APPDATA%\tasaria\operaciones.json` |

**Ajustes > Archivos** muestra la ruta exacta y abre la carpeta. El archivo contiene tus operaciones, tus favoritas y tus ajustes. Si llenas el [pedimento](/documentacion/pedimento/) o los datos del importador, también guarda el RFC, la CURP y los domicilios que escribas. Cada operación conserva además sus [versiones anteriores](/documentacion/operaciones/#cambios-guardados), que pueden incluir esos datos; se borran con la operación. Las [facturas](/documentacion/factura/) se leen en tu equipo y no se guarda una copia.

## Cifrado

Tus datos se guardan cifrados en tu equipo con AES-256-GCM. La llave se genera al azar y permanece en el llavero de tu sesión: el Administrador de credenciales en Windows o el servicio de llaves en Linux. Por eso Tasaria abre sin preguntar.

La primera vez, la aplicación muestra un **código de recuperación**.

1. Selecciona **Guardar PDF** y elige la carpeta, o selecciona **Copiar**.
2. Guarda el código fuera de este equipo. Por ejemplo, impreso o en un gestor de contraseñas.
3. Escribe los últimos 4 caracteres y selecciona **Continuar**.

El código es necesario si cambias de equipo, si falla el llavero o si olvidas tu contraseña.

:::danger
Si pierdes el código y tampoco puedes abrir Tasaria en tu equipo, no es posible recuperar tus datos. Los autores no conservan ninguna copia.
:::

### Contraseña

Es opcional y se recomienda si otras personas usan tu sesión. Créala en **Ajustes > Seguridad**, con 12 caracteres o más. Entonces la llave sale del llavero y Tasaria pide la contraseña cada vez que abre.

Crear o cambiar la contraseña no cambia la llave de tus datos. Si otra persona conoció tu contraseña, o usó tu sesión antes de que la crearas, haz estos pasos:

1. Cambia la contraseña.
2. Crea un [código nuevo](#código-nuevo). Este paso cambia la llave.

Las copias anteriores del archivo todavía abren con la contraseña o el código de antes.

### Código nuevo

Si perdiste el código o quedó expuesto, crea otro en **Ajustes > Seguridad**. El anterior deja de abrir tu archivo, pero todavía abre los respaldos y las copias que hiciste antes.

### Lo que el cifrado no protege

- Los PDF, CSV y HTML que exportas, y la hoja del código.
- Los respaldos y las copias que hiciste con la versión 1.0.0 o anteriores. Bórralos si ya no los necesitas. Un disco puede conservar restos del archivo anterior.
- Tu sesión abierta. Otro programa que corra en ella puede pedir la llave.
- El portapapeles. Si seleccionas **Copiar**, el código queda ahí: pégalo y borra el historial.
- Un equipo con programas dañinos.

Ningún especialista independiente ha auditado este cifrado. Si guardas datos de clientes, cifra también el disco. Lee los [términos](/documentacion/terminos/#cifrado-y-código-de-recuperación).

### Detalles técnicos

Cada vez que guardas, la aplicación usa un nonce nuevo y autentica la cabecera del archivo. El código y la contraseña protegen una copia de la llave con Argon2id (64 MiB, 3 pasadas). La aplicación usa las bibliotecas de [RustCrypto](https://github.com/RustCrypto).

## Respaldar

En **Ajustes > Archivos**, selecciona **Respaldar**. La aplicación guarda `Respaldo de Tasaria.json` en tu carpeta para exportar, con operaciones, favoritas, valores iniciales y datos del importador.

El respaldo va cifrado. Se abre con el código o la contraseña que tenías al hacerlo, así que conserva también ese código.

## Restaurar

1. En **Ajustes > Archivos**, selecciona **Restaurar**.
2. Elige el respaldo. Si es de otro equipo o de otro código, la aplicación pide su código o su contraseña.
3. Confirma. Las operaciones del respaldo reemplazan a las actuales.

Antes de reemplazar, la aplicación guarda lo que tenías en `Antes de restaurar.json`, junto a `operaciones.json`. Si el archivo no es un respaldo de Tasaria, no cambia nada. Los respaldos de la versión 1.0.0, sin cifrar, también se pueden restaurar.

## Borrar todo

**Borrar todo** elimina las operaciones guardadas y pide confirmación. Los archivos que ya exportaste se quedan donde están.

## Usar otra carpeta

La variable `TASARIA_DATOS` cambia la carpeta de datos:

```sh
TASARIA_DATOS=/ruta/de/pruebas tasaria
```

## Archivo dañado

Si la aplicación no puede leer el archivo, lo avisa y no lo reemplaza. Selecciona **Empezar de nuevo**: la aplicación abre vacía y conserva el archivo dañado como `Operaciones sin abrir 1.json`. Después restaura tu respaldo.
