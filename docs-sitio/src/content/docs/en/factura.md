---
title: Read an invoice
description: Take quantity, price and currency from a CFDI, an Excel sheet or a CSV file.
---

1. In the operation, select **Factura** (Invoice).
2. Choose the file: XML (Mexican CFDI), Excel `.xlsx` or CSV.
3. Choose one line. Each operation holds a single product.
4. Check every value. The app says at the top what it could not read.

The app takes the description, quantity, unit, unit price and currency. From a CFDI it also takes the number, date and Incoterm. It does not choose the tariff item or the country of origin.

If the open operation was already saved, the line goes into a new operation.

## Excel and CSV

The sheet needs a header row with **Quantity** and **Unit price** (or *Cantidad* and *Precio unitario*). **Description**, **Unit** and **Currency** are optional.

Use a period for decimals. If the file uses a decimal comma, numbers with a comma are left empty: the app does not convert them.

## Limits

- It does not read PDF, `.xls`, `.ods` or XML other than CFDI.
- Files up to 5 MB and 500 lines.
- The file is read on your computer. The app does not keep a copy.
