---
title: Pedimento
description: Create a draft of the Mexican import declaration in PDF, CSV and M3 to review with your customs broker.
---

Tasaria creates a draft of the definitive import pedimento (code A1) with the fields of Annex 22 of the 2026 General Foreign Trade Rules.

:::caution
Tasaria is not responsible for errors in these files, to the extent the law allows. You must check every value and make sure the pedimento is prepared properly. The draft has no legal validity before customs: it is not validated, signed or paid.
:::

## Create the files

1. Enter the operation under **Cálculo** (Calculation): tariff item, country, quantity, price, exchange rate and Incoterm.
2. Select **Pedimento**.
3. Fill in the importer, supplier, transport and payment details. Importer details can come from [Settings](/documentacion/en/ajustes/#importer).
4. Select **Generar los 5 archivos** (Generate the 5 files).

The app creates a new folder, shows its path and never replaces an earlier one.

| File | Contents |
|---|---|
| `1 Pedimento borrador.pdf` | The pedimento fields in the order of the official form |
| `2 Valor en aduana.pdf` | The data to prepare the value declaration |
| `3 Revisión y documentos.pdf` | What is missing, what to check and the documents the Customs Law requires |
| `4 Datos del pedimento.csv` | Every field with its value and status, for a spreadsheet |
| `5 Borrador M3.txt` | The records of the SAAI M3 validation file that the app can fill in |

## Units

The pedimento carries two quantities: the one on the invoice (UMC) and the one in the tariff (UMT). The app takes the first from **Cantidad** (Quantity). If the units differ, it only converts what is exact: grams, kilograms and tonnes, or pieces, tens, dozens, hundreds and thousands. Otherwise it asks for **Cantidad para la tarifa** (Quantity for the tariff). For example, when the invoice counts pieces and the tariff asks for kilograms.

## M3 draft

The M3 file is what a customs broker sends to a pre-validator. Tasaria writes a draft with the structure of the VOCE-SAAI M3 Technical Guidelines, version 9.0 (SAT, August 2021), the latest it found.

- A value that is missing or needs checking is left empty. It is never filled with zero.
- `3 Revisión y documentos.pdf` lists what is missing, record by record.
- The group **Agente aduanal, para el archivo M3** (Customs broker, for the M3 file) is optional. Use it if you already have the license and pedimento numbers.
- It does not include the e-signature, identifiers, permits, pre-validation or the pre-validator code.

:::caution
No pre-validator has tested this file. Do not submit it until your customs broker completes and reviews it.
:::

## How values are marked

- **Falta** (Missing): the field is needed and has no value.
- **(revisar)** (check): it has a partial or badly written value.
- **Agente o aduana** (Broker or customs): assigned by the customs broker, customs or the system, such as the pedimento number.
- **—**: optional and empty.

## Out of scope

- It does not sign, pre-validate or submit the pedimento.
- It only prepares definitive imports with one line item.
- It does not fill in the Appendix 8 identifiers. The review file lists Ministry of Economy permits and NOMs, not those of other agencies.
- It does not create the value declaration. The importer files it.

## Where the data is kept

RFC, CURP and addresses are saved with the operation in `operaciones.json`, which is encrypted. The files you create are not encrypted. The app sends nothing. See [Privacy and files](/documentacion/en/privacidad/).
