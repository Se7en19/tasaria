---
title: Cómo se calcula
description: Regla, base y fuente de cada renglón de la liquidación.
---

Los números entre paréntesis son los renglones de la liquidación.

| # | Concepto | Operación | Estado del dato |
|---|---|---|---|
| 1 | Valor comercial | Cantidad × precio × tipo de cambio | Lo capturas |
| 2 | Incrementables | Cada gasto × su tipo de cambio | Lo capturas |
| 3 | Valor en aduana | (1) + (2) | Calculado |
| 4 | IGI | Tasa × (3) | LIGIE, corte 20/04/2026 |
| 5 | Cuota compensatoria | Porcentaje × (3), o captura | Listado de la SE, 06/01/2026. Por validar |
| 6 | IEPS | Lo capturas | La app solo identifica 3 fracciones de tabaco |
| 7 | DTA | 8 al millar de (3), mínimo $462 | Art. 49 LFD, 2026. Por validar |
| 8 | IVA | 16 % × (3 a 7) | Art. 27 LIVA. Por validar |
| 9 | PRV y CNT | $310 + $290 + $96 de IVA | Sin fuente citada. Por validar |

El total suma los renglones 4 a 9 y se redondea a pesos.

## Incrementables

El Incoterm define qué gastos se suman. En FOB se suman flete, seguro y otros. En CIF ya van en el precio: aunque los captures, la app no los suma y lo dice en la cuenta.

Si un gasto está en una moneda distinta a la de la factura, la app pide su tipo de cambio. Nunca supone uno.

## IGI

La app aplica la tasa general. No aplica tasas preferenciales de tratados. Si tu mercancía tiene trato preferencial, captura el importe del IGI.

Cuando el arancel no es un porcentaje simple, el renglón dice «Falta» y muestra el texto de la tarifa. Si la importación está prohibida, no hay total.

## DTA

La app conoce la cuota mínima de 2026. Con una fecha de otro año, pide el importe. Si la operación está exenta, escribe `0`.

## Importes que escribes

Puedes capturar IGI, cuota, IEPS y DTA. Tu importe reemplaza al calculado, y la cuenta indica que lo escribiste tú.

## Parcial y Falta

- **Falta:** la app sabe que necesita un dato y no lo tiene.
- **Parcial:** hay un importe, pero depende de un renglón al que le falta algo.
- **—:** todavía no hay captura.
