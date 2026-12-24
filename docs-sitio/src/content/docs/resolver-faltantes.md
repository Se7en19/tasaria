---
title: Resolver «Falta» y «Parcial»
description: Significado de cada aviso de la liquidación y el dato necesario para completarla.
head:
  - tag: title
    content: "Completar una liquidación parcial | Tasaria"
---

El recuadro del total enumera los datos pendientes. Por ejemplo, «Falta: cuota compensatoria, IEPS» señala los dos renglones que debes revisar.

## Acciones por renglón

| Aviso | Acción |
|---|---|
| Falta el flete, el seguro o los otros gastos | Escribe el importe. Escribe `0` si no hay. |
| Falta la moneda de un gasto | Elígela al final del mismo campo. |
| Falta el tipo de cambio de un gasto | Escribe el tipo de cambio de ese gasto. |
| Arancel especial | Calcula el IGI con el texto de la tarifa y captura el importe. |
| La tasa preferencial tiene cupo o no es clara | Consulta el decreto del tratado y captura el importe del IGI. |
| La fracción figura en el listado. Elige el país de origen | Elige el país. La aplicación revisa si la cuota aplica. |
| La aplicación no tiene la cuota de este país | Consulta el DOF y captura el importe. Escribe `0` si no aplica. |
| Depende del producto. Elige el bien | Elige el bien gravado. Escribe `0` si no causa IEPS. |
| Falta la cantidad | Escribe la cantidad en la unidad que pide el renglón. |
| Falta la fecha de la operación | Escribe la fecha. El DTA y el IEPS la necesitan. |
| La aplicación no tiene la cuota mínima de tu año | Captura el DTA del año de tu operación. |

## Por qué el IVA dice «parcial»

La base del IVA suma los renglones 3 a 7. Si falta uno, el IVA se calcula con los que hay y queda parcial. Cuando completas el que falta, el IVA se corrige solo.

## Cuándo capturar 0

Captura `0` únicamente cuando hayas confirmado que la contribución no aplica o que el gasto no existe. Si tienes duda, deja el campo vacío: el total permanecerá parcial.

## Cuando no hay total

| Mensaje del recuadro | Dato pendiente |
|---|---|
| Faltan la mercancía y el valor | La fracción, la cantidad, el precio y el tipo de cambio. |
| Falta la mercancía | Elige una fracción de la tarifa. |
| Falta el valor | La cantidad, el precio, la moneda o el tipo de cambio. |
| La importación está prohibida | La tarifa prohíbe importar esa fracción. No hay cálculo. |
