#!/usr/bin/env python3
"""Saca del Anexo 22 de las RGCE las claves que usa el borrador del pedimento.

Uso, desde la raíz del proyecto:  python3 herramientas/extraer_anexo22.py
Requiere `pdftotext` (poppler). También agrega a paises.json la clave SAAI M3 de cada país.
"""
import json
import re
import subprocess
import unicodedata

PDF = "datos/fuentes/Anexo22_RGCE2026_compilado_23112026.pdf"
SALIDA = "datos/anexo22.json"
PAISES = "datos/paises.json"
RUIDO = re.compile(
    r"NOTA: Este documento|de dar a conocer el texto|de los Derechos del Contrib|se deberá utilizar la pub"
    r"|^de la Federación\.|Página \d+ de|^\s*$"
)
# Países que el Apéndice 4 escribe de otra forma. Revisados a mano el 23/12/2026.
OTROS = dict(
    x.split(":")
    for x in (
        "BD:BGD BH:BHR BW:BWA QA:QAT KP:PRK KR:KOR SK:SVK US:USA SZ:SWZ FJ:FJI GA:GAB GW:GNB KZ:KAZ KE:KEN KG:KGZ "
        "LA:LAO LS:LSO MK:MKD MW:MWI FM:DSM PW:PLW GB:GBR CD:COD CG:COG RW:RWA RS:SRB TJ:TJK UZ:UZB DJ:DJI ZW:ZWE"
    ).split()
)


def plano(t):
    t = unicodedata.normalize("NFD", t.lower())
    return re.sub(r"[^a-z ]", "", "".join(c for c in t if not unicodedata.combining(c))).strip()


def main():
    texto = subprocess.run(["pdftotext", "-layout", PDF, "-"], capture_output=True, text=True, check=True).stdout
    assert "23 de noviembre de 2026" in texto, "cambió el documento: revisa la fecha"
    texto = texto.replace("\f", "\n")
    lineas = []
    for x in texto.splitlines():
        if RUIDO.search(x):
            continue
        # Un renglón cortado sigue en el siguiente: la descripción termina en punto.
        if lineas and re.match(r"\s*[\dA-Z]{1,3}(\s+\d)?\s{2,}\S.*[^.\s]\s*$", lineas[-1]) and re.match(r"\s{14,}[A-Za-zñáéíóú]\S*[^:]*\.\s*$", x):
            lineas[-1] = lineas[-1].rstrip() + " " + x.strip()
        else:
            lineas.append(x)
    # El título centrado de cada apéndice; el índice del principio va con menos sangría.
    inicio = {}
    for i, x in enumerate(lineas):
        if m := re.match(r"\s{30,}Apéndice (\d+)\s*$", x):
            inicio[int(m[1])] = i

    def apendice(n):
        fin = min([i for i in inicio.values() if i > inicio[n]], default=len(lineas))
        return lineas[inicio[n] + 1 : fin]

    def pares(n, clave):
        return [[m[1], m[2].strip().rstrip(".")] for x in apendice(n) if (m := re.match(rf"\s*({clave})\s{{2,}}(\S.*)$", x))]

    # Las aduanas, en orden de lectura: un nombre largo desplaza su clave en el texto con columnas.
    crudo = subprocess.run(["pdftotext", "-raw", PDF, "-"], capture_output=True, text=True, check=True).stdout
    crudo = crudo.replace("\f", "\n")
    crudo = crudo[crudo.index("Aduana Sección Denominación") : crudo.index("Régimen definitivo")]
    aduanas, sin_clave = [], []
    for x in (x.strip() for x in crudo.splitlines()):
        if m := re.match(r"(\d\d) (\d) (\D.*)$", x):
            aduanas.append([m[1] + m[2], m[3]])
        elif m := re.match(r"\d\d ([A-ZÁÉÍÓÚ].*)$", x):
            sin_clave.append(m[1].rstrip("."))
        elif aduanas and not aduanas[-1][1].endswith(".") and not RUIDO.search(x):
            aduanas[-1][1] += " " + x
    for a in aduanas:
        a[1] = a[1].rstrip(".")
    paises = []
    for x in apendice(4):
        if m := re.match(r"\s*(?:[A-Z]\w\s+)?([A-Z]{3})\s{2,}(\S.*)$", x):
            paises.append([m[1], m[2].strip()])
    datos = {
        "fuente": "SHCP, Anexo 22 de las RGCE para 2026, compilado con la Tercera Modificación",
        "url": "https://www.sat.gob.mx/minisitio/NormatividadRMFyRGCE/documentos2026/rgce/compiladas/CompiladoAnexo22_3raRMRGCE2026.pdf",
        "corte": "2026-11-23",
        "aduanas": aduanas,
        "aduanas_sin_clave": sin_clave,
        "transportes": pares(3, r"\d{1,2}"),
        "paises": paises,
        "unidades": pares(7, r"\d{1,2}"),
        "valoracion": [p for p in pares(11, r"\d") if p[0] != "0"],
        "pagos": pares(13, r"\d{1,2}"),
        "destinos": pares(15, r"\d{1,2}"),
        "regimenes": pares(16, r"[A-Z]{3}"),
    }
    for k, n in {"transportes": 13, "unidades": 22, "valoracion": 6, "pagos": 17, "destinos": 11, "regimenes": 10}.items():
        assert len(datos[k]) == n, f"{k}: {len(datos[k])}, se esperaban {n}"
    for k in ("aduanas", "paises"):
        claves = [p[0] for p in datos[k]]
        assert len(claves) == len(set(claves)) > 100, f"{k}: {len(claves)}, {len(set(claves))}"

    app = json.load(open(PAISES, encoding="utf-8"))
    faltan = []
    for p in app:
        nombre = plano(p["name"])
        halladas = [OTROS[p["code"]]] if p["code"] in OTROS else [c for c, n in paises if plano(re.split(r"\s*\(", n)[0]) == nombre or plano(n) == nombre]
        if len(halladas) == 1:
            p["saai"] = halladas[0]
        else:
            p.pop("saai", None)
            faltan.append((p["code"], p["name"], halladas))
    assert not faltan, faltan
    print(len(aduanas), "aduanas,", len(sin_clave), "sin clave en la fuente,", len(paises), "países")
    with open(SALIDA, "w", encoding="utf-8") as f:
        json.dump(datos, f, ensure_ascii=False, indent=1)
        f.write("\n")
    with open(PAISES, "w", encoding="utf-8") as f:
        json.dump(app, f, ensure_ascii=False, indent=2)


if __name__ == "__main__":
    main()
