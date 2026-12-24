---
title: Leer una factura
description: Toma la cantidad, el precio y la moneda de un CFDI, un Excel o un CSV.
---

1. En la operación, selecciona **Factura**.
2. Elige el archivo: XML (CFDI), Excel `.xlsx` o CSV.
3. Elige una línea. Cada operación lleva una sola mercancía.
4. Revisa cada dato. La aplicación dice arriba lo que no pudo leer.

La aplicación toma la descripción, la cantidad, la unidad, el precio unitario y la moneda. De un CFDI también toma el número, la fecha y el Incoterm. No elige la fracción ni el país de origen.

Si la operación abierta ya estaba guardada, la línea se pone en una operación nueva.

## Excel y CSV

La hoja necesita una fila de títulos con **Cantidad** y **Precio unitario** (o *Quantity* y *Unit price*). **Descripción**, **Unidad** y **Moneda** son opcionales.

Usa punto para los decimales. Si el archivo usa coma decimal, los números con coma quedan vacíos: la aplicación no los convierte.

## Límites

- No lee PDF, `.xls`, `.ods` ni XML distinto de CFDI.
- Archivos de hasta 5 MB y 500 líneas.
- El archivo se lee en tu equipo. La aplicación no guarda una copia.
