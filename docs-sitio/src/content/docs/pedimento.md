---
title: Pedimento
description: Genera un borrador del pedimento de importación en PDF, CSV y M3 para revisarlo con tu agente aduanal.
---

Tasaria genera un borrador del pedimento de importación definitiva (clave A1) con los campos del Anexo 22 de las Reglas Generales de Comercio Exterior 2026.

:::caution
Tasaria no se hace responsable de los errores de estos archivos, en lo que la ley permite. Es tu obligación revisar cada dato y que el pedimento se genere de manera adecuada. El borrador no tiene validez ante la aduana: no está validado, firmado ni pagado.
:::

## Generar los archivos

1. Captura la operación en **Cálculo**: fracción, país, cantidad, precio, tipo de cambio e Incoterm.
2. Selecciona **Pedimento**.
3. Completa los datos del importador, el proveedor, el transporte y el pago. Los del importador pueden venir de [Ajustes](/documentacion/ajustes/#importador).
4. Selecciona **Generar los 5 archivos**.

La aplicación crea una carpeta nueva, muestra su ruta y nunca reemplaza una anterior.

| Archivo | Contenido |
|---|---|
| `1 Pedimento borrador.pdf` | Los campos del pedimento en el orden del formato oficial |
| `2 Valor en aduana.pdf` | Los datos para preparar la manifestación de valor |
| `3 Revisión y documentos.pdf` | Lo que falta, lo que debes comprobar y los documentos que pide la Ley Aduanera |
| `4 Datos del pedimento.csv` | Cada campo con su valor y su situación, para una hoja de cálculo |
| `5 Borrador M3.txt` | Los registros del archivo de validación SAAI M3 que la aplicación puede llenar |

## Unidades

El pedimento lleva dos cantidades: la de la factura (UMC) y la de la tarifa (UMT). La aplicación toma la primera de **Cantidad**. Si las unidades son distintas, convierte solo lo exacto: gramos, kilos y toneladas, o piezas, decenas, docenas, cientos y millares. En los demás casos pide **Cantidad para la tarifa**. Por ejemplo, si la factura cuenta piezas y la tarifa pide kilos.

## Borrador M3

El archivo M3 es el que un agente aduanal envía a su prevalidador. Tasaria escribe un borrador con la estructura de los Lineamientos Técnicos VOCE-SAAI M3, versión 9.0 (SAT, agosto de 2021), la más reciente que encontró.

- Un dato que falta o que debes revisar queda vacío. Nunca se rellena con cero.
- `3 Revisión y documentos.pdf` lista lo que le falta, registro por registro.
- El grupo **Agente aduanal, para el archivo M3** es opcional. Sirve si ya tienes la patente y el número de pedimento.
- No incluye la e.firma, los identificadores, los permisos, la prevalidación ni la clave del prevalidador.

:::caution
Ningún prevalidador ha probado este archivo. No lo transmitas sin que tu agente aduanal lo complete y lo revise.
:::

## Cómo se marcan los datos

- **Falta**: el campo se necesita y no tiene dato.
- **(revisar)**: tiene un dato parcial o mal escrito.
- **Agente o aduana**: lo asigna el agente aduanal, la aduana o el sistema. Por ejemplo, el número de pedimento.
- **—**: es opcional y no tiene dato.

## Fuera de alcance

- No firma, no prevalida y no transmite el pedimento.
- Solo prepara importaciones definitivas con una partida.
- No completa los identificadores del Apéndice 8. El archivo de revisión lista los permisos y NOM de la Secretaría de Economía, no los de otras dependencias.
- No genera la manifestación de valor. La presenta el importador.

## Dónde quedan los datos

El RFC, la CURP y los domicilios se guardan con la operación en `operaciones.json`, que va cifrado. Los archivos que generas no van cifrados. La aplicación no envía ningún dato. Consulta [Privacidad y archivos](/documentacion/privacidad/).
