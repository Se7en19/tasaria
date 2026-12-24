---
title: Resolve "Falta" and "Parcial"
description: What each notice in the assessment means and the value needed to complete it.
head:
  - tag: title
    content: "Complete a partial assessment | Tasaria"
---

The app is in Spanish. **Falta** means missing and **parcial** means partial.

The total box lists the pending values. For example, "Falta: cuota compensatoria, IEPS" points to the two lines you need to review.

## Actions by line

| Notice | What to do |
|---|---|
| Freight, insurance or other expenses are missing | Enter the amount. Enter `0` if there is none. |
| An expense has no currency | Choose it at the end of the same field. |
| An expense has no exchange rate | Enter the exchange rate for that expense. |
| Special tariff | Work out the import duty from the tariff text and enter the amount. |
| The preferential rate has a quota or is unclear | Check the agreement decree and enter the import duty amount. |
| The tariff item is on the list. Choose the country of origin | Choose the country. The app checks whether the duty applies. |
| The app does not have the duty for this country | Check the Official Gazette (DOF) and enter the amount. Enter `0` if it does not apply. |
| It depends on the product. Choose the good | Choose the taxed good. Enter `0` if it does not cause IEPS. |
| The quantity is missing | Enter the quantity in the unit the line asks for. |
| The operation date is missing | Enter the date. DTA and IEPS need it. |
| The app does not have the minimum fee for your year | Enter the DTA for the year of your operation. |

## Why VAT says "parcial"

The VAT base adds lines 3 to 7. If one is missing, VAT is calculated with the ones available and stays partial. When you complete the missing one, VAT updates by itself.

## When to enter 0

Enter `0` only when you have confirmed that the tax does not apply or the expense does not exist. If in doubt, leave the field empty: the total stays partial.

## When there is no total

| Message in the box | Pending value |
|---|---|
| Goods and value are missing | Tariff item, quantity, price and exchange rate. |
| Goods are missing | Choose a tariff item. |
| Value is missing | Quantity, price, currency or exchange rate. |
| The import is prohibited | The tariff prohibits importing that item. There is no calculation. |
