# /// script
# dependencies = ["openpyxl"]
# ///
"""Compara datos/ligie.json con el Excel oficial más reciente de la SNICE. Sin diferencias, termina en 0.

Uso: uv run herramientas/revisar_tarifa.py
"""
import json
import re
import sys
from pathlib import Path

import openpyxl

raiz = Path(__file__).resolve().parent.parent
excel = max((raiz / "datos/fuentes").glob("FRACCIONESARANCELARIAS-LIGIE_*.xlsx"))
libro = openpyxl.load_workbook(excel, read_only=True)


def filas(hoja):
    for r in libro[hoja].iter_rows(values_only=True):
        c = [str(x).strip() for x in r if x is not None]
        if c and re.fullmatch(r"\d{4}\.\d\d\.\d\d", c[0]):
            yield c


oficial = {c[0]: c[-2] for c in filas("FA")}
nicos = {(c[0], c[1].zfill(2)) for c in filas("NICO")}
datos = json.loads((raiz / "datos/ligie.json").read_text())
malas = []
for d in datos:
    igi = oficial.get(d["fraccion"])
    if igi is None:
        malas.append(f"{d['fraccion']}: no está en el Excel")
    elif igi == "Ex.":
        if d["igiGeneral"] != 0 or d["igiEspecial"]:
            malas.append(f"{d['fraccion']}: el Excel dice exenta")
    elif re.fullmatch(r"[\d.]+", igi):
        if d["igiEspecial"] or abs(d["igiGeneral"] - float(igi)) > 1e-9:
            malas.append(f"{d['fraccion']}: {d['igiGeneral']} y el Excel dice {igi}")
    elif not d["igiEspecial"] and not d["prohibidaImportacion"]:
        malas.append(f"{d['fraccion']}: el Excel dice {igi}")
propios = {(d["fraccion"], d["nico"]) for d in datos}
malas += [f"Falta la fracción {f}" for f in oficial.keys() - {d["fraccion"] for d in datos}]
malas += [f"Falta el NICO {f} {n}" for f, n in sorted(nicos - propios)]
print(excel.name, len(oficial), "fracciones,", len(nicos), "NICO")
print("\n".join(sorted(set(malas))) or "Sin diferencias")
sys.exit(bool(malas))
