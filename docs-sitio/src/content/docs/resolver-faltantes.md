---
title: Resolver «Falta» y «Parcial»
description: Qué significa cada aviso de la liquidación y qué dato tienes que capturar para completarla.
head:
  - tag: title
    content: "Completar una liquidación parcial | Tasaria"
---

El recuadro del total nombra lo que falta. Empieza por ahí: «Falta: cuota compensatoria, IEPS» indica los dos renglones que debes abrir.

## Qué hacer en cada renglón

| La cuenta dice | Qué hacer |
|---|---|
| Falta el flete, el seguro o los otros gastos | Escribe el importe. Escribe `0` si no hay. |
| Falta la moneda de un gasto | Elígela al final del mismo campo. |
| Falta el tipo de cambio de un gasto | Escribe el tipo de cambio de ese gasto. |
| Arancel especial | Calcula el IGI con el texto de la tarifa y captura el importe. |
| La tasa preferencial tiene cupo o no es clara | Consulta el decreto del tratado y captura el importe del IGI. |
| La fracción figura en el listado. Elige el país de origen | Elige el país. La app revisa si la cuota aplica. |
| La app no tiene la cuota de este país | Consulta el DOF y captura el importe. Escribe `0` si no aplica. |
| Depende del producto. Elige el bien | Elige el bien gravado. Escribe `0` si no causa IEPS. |
| Falta la cantidad | Escribe la cantidad en la unidad que pide el renglón. |
| Falta la fecha de la operación | Escribe la fecha. El DTA y el IEPS la necesitan. |
| La app no tiene la cuota mínima de tu año | Captura el DTA del año de tu operación. |

## Por qué el IVA dice «parcial»

La base del IVA suma los renglones 3 a 7. Si falta uno, el IVA se calcula con los que hay y queda parcial. Cuando completas el que falta, el IVA se corrige solo.

## Cuándo escribir 0

Escribe `0` solo si confirmaste que la contribución no aplica o que el gasto no existe. Si no lo sabes, deja el campo vacío: así el total sigue parcial y no parece terminado.

## Cuando no hay total

| El recuadro dice | Qué falta |
|---|---|
| Faltan la mercancía y el valor | La fracción, la cantidad, el precio y el tipo de cambio. |
| Falta la mercancía | Elige una fracción de la tarifa. |
| Falta el valor | La cantidad, el precio, la moneda o el tipo de cambio. |
| La importación está prohibida | La tarifa prohíbe importar esa fracción. No hay cálculo. |
