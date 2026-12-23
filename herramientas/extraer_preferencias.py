#!/usr/bin/env python3
"""Saca de los acuerdos del DOF la tasa preferencial de cada tratado.

Uso, desde la raíz del proyecto:  python3 herramientas/extraer_preferencias.py

Los acuerdos exentan todo lo que no enumeran. Por eso el JSON solo guarda las fracciones
enumeradas y, aparte, las creadas después de la LIGIE del 07/06/2022: de esas no se sabe.
Cada renglón es [tasas, modalidad, condición]:
  tasas      lista por año desde 2026 (la última se mantiene), "G" = tasa general, "?" = otra forma de arancel
  modalidad  texto si solo cubre una parte de la fracción
  condición  texto si exige un requisito además del origen (cupo, declaración)
"""
import json
import re

from dof import leer

FUENTES = "datos/fuentes/"
SALIDA = "datos/preferencias.json"
DESDE = 2026
FRACCION = re.compile(r"^\d{4}\.\d\d\.\d\d$")
PUNTO = re.compile(r'^"?((?:Vig[eé]simo|D[eé]cimo|Primero|Segundo|Tercero|Cuarto|Quinto|Sexto|S[eé]ptimo|Octavo|Noveno)(?: \w+)?)\.- |^(ART[IÍ]CULO \d+)\. |^"?(AP[EÉ]NDICE [IVX]+)\b')
UE = (
    "Alemania|Austria|Bélgica|Bulgaria|Chipre|Croacia|Dinamarca|Eslovaquia|Eslovenia|España|Estonia|Finlandia|"
    "Francia|Grecia|Hungría|Irlanda|Italia|Letonia|Lituania|Luxemburgo|Malta|Países Bajos|Polonia|Portugal|"
    "República Checa|Rumania|San Marino|Suecia"
).split("|")
TIPAT = "Australia|Brunéi|Canadá|Chile|Japón|Malasia|Nueva Zelanda|Perú|Reino Unido|Singapur".split("|")
CUPO = "Con certificado de cupo de la Secretaría de Economía"


def tablas(archivo):
    """{punto: [(fracción, modalidad, tasas)]}"""
    puntos, punto, anios, modal, anterior = {}, "", [], False, None
    for tipo, v in leer(FUENTES + archivo):
        if tipo == "t":
            if m := PUNTO.match(v):
                punto, anios, modal, anterior = next(g for g in m.groups() if g), [], False, None
            continue
        plano = [re.sub(r"\s+", " ", x) for x in v]
        if plano[0].startswith("Fracción"):
            anios, modal, anterior = [], any("Modalidad" in x or "Observaciones" in x for x in plano), None
            # A veces la última columna de años se escribe en el primer renglón del encabezado.
            anios = [int(x[-4:]) for x in plano if x.startswith("A partir")]
            continue
        if re.match(r"^2022 ?/?1/?/?$", plano[0]):
            anios = [2022] + [int(x[-4:]) for x in plano[1:]] + anios
            continue
        if FRACCION.match(plano[0]):
            anterior = plano[0]
        elif plano[0] or not anterior:
            continue
        resto = plano[1:]
        if anios:
            tasas = resto[-len(anios):]
            assert len(tasas) == len(anios) and all(re.match(r"^\d", t) for t in tasas), (archivo, punto, plano, anios)
            if all(re.match(r"^\d+(\.\d+)?$", t) for t in tasas):
                tasas = [max((a, float(t)) for a, t in zip(anios, tasas) if a <= y)[1]
                         for y in range(DESDE, max(anios[-1], DESDE) + 1)]
            else:  # arancel mixto
                tasas = "?"
            extra = resto[1:-len(anios)]
        else:
            tasas, extra = None, resto[1:]
        puntos.setdefault(punto, []).append((anterior, extra[0] if modal and extra else "", tasas, extra[1:] if modal else extra))
    return puntos


def valor(celdas):
    """Arancel escrito en una sola celda."""
    t = celdas[0] if celdas else ""
    if t.startswith("EXCL"):
        return "G"
    if t.rstrip(".") == "Ex":
        return [0.0]
    if m := re.match(r"^(\d+(?:\.\d+)?)(?:% ad -valorem)?$", t):
        return [float(m[1])]
    return "?"


def corta(tasas):
    while isinstance(tasas, list) and len(tasas) > 1 and tasas[-1] == tasas[-2]:
        tasas = tasas[:-1]
    return tasas


def tmec():
    p = tablas("DOF_20220905_TMEC.html.gz")
    assert len(p["ARTÍCULO 4"]) == 91 and len(p["ARTÍCULO 5"]) == 49, {k: len(v) for k, v in p.items()}
    calificada = "Mercancía calificada de Estados Unidos (Anexo 3-B del T-MEC)"
    azucar = calificada + ", con la declaración del exportador que pide el artículo 5 del decreto"
    canada, eua = {}, {}
    for f, m, _, _ in p["ARTÍCULO 4"]:
        canada.setdefault(f, []).append(["G", m, ""])
        eua.setdefault(f, []).append([[0.0], m, calificada])
    for f, m, _, _ in p["ARTÍCULO 5"]:
        eua[f] = [[[0.0], m, azucar]]
        # El artículo 5 no dice qué pasa con el origen canadiense si el artículo 4 no la enumera.
        canada.setdefault(f, [["?", m, azucar]])
    return canada, eua


def ue():
    p = tablas("DOF_20220831_UE.html.gz")
    r = {}
    for f, m, _, _ in p["Cuarto"]:
        r.setdefault(f, []).append(["G", m, ""])
    for f, m, _, x in p["Séptimo"]:
        # Esta tabla no trae descripción: la modalidad ocupa su lugar.
        r.setdefault(f, []).append(["?", "Atún y barrilete", CUPO])
    for f, m, _, _ in p["Octavo"]:
        r.setdefault(f, []).append([[0.0], m, ""])
    for f, m, _, x in p["Décimo Primero"]:
        r.setdefault(f, []).append([valor(x), m, ""])
    for f, _, _, x in p["Décimo Tercero"]:
        r.setdefault(f, []).append([valor(x), "", ""])
    return r


def tipat():
    p = tablas("DOF_20220905_TIPAT.html.gz")
    n = tablas("DOF_20221212_TIPAT_modificacion.html.gz")
    p["APÉNDICE I"] = tablas("DOF_20260622_TIPAT_modificacion.html.gz")["APÉNDICE I"]
    assert len(p["APÉNDICE I"]) == 28 and len(p["APÉNDICE II"]) > 1870 and len(p["APÉNDICE III"]) == 79
    r, japon = {}, {}
    # Vigésimo Segundo a Vigésimo Cuarto dependen de un cupo: sin él rige el Apéndice I (tasa general).
    for punto in ("Cuarto", "Sexto", "Séptimo", "Octavo", "Décimo", "Décimo Primero", "Décimo Segundo", "Décimo Tercero",
                  "Décimo Cuarto", "Décimo Quinto", "Décimo Sexto", "Décimo Séptimo", "Vigésimo Primero",
                  "APÉNDICE I", "APÉNDICE II", "APÉNDICE III"):
        for f, m, t, x in p[punto]:
            v = [0.0] if punto == "Vigésimo Primero" else t or valor(x)
            r.setdefault(f, []).append([v, m, ""])
    for punto in ("Décimo Octavo", "Décimo Noveno", "Vigésimo"):
        for f, m, t, x in p[punto]:
            japon.setdefault(f, []).append([t or valor(x), m, ""])
    # Punto Vigésimo Séptimo (12/12/2022): exentas, salvo Malasia, que necesita cupo.
    malasia = {}
    for f, m, _, _ in n["Vigésimo Séptimo"]:
        r[f] = [[[0.0], "", ""]]
        malasia[f] = [["G", "", ""]]
    # El punto Vigésimo Primero exenta a todos menos a Japón.
    return r, japon, malasia, {x[0] for x in p["Vigésimo Primero"]}


def vietnam():
    p = tablas("DOF_20220831_TIPAT_Vietnam.html.gz")
    r = {}
    for punto, filas in p.items():
        if punto in ("Décimo Noveno", "Vigésimo", "Vigésimo Primero"):  # cupos
            continue
        for f, m, t, x in filas:
            r.setdefault(f, []).append([t or valor(x), m, ""])
    return r


def main():
    with open(FUENTES + "LIGIE_2022_original_fracciones.txt", encoding="utf-8") as f:
        antes = {x.strip() for x in f if FRACCION.match(x.strip())}
    with open("datos/ligie.json", encoding="utf-8") as f:
        hoy = {x["fraccion"] for x in json.load(f)}
    canada, eua = tmec()
    base, japon, malasia, sin_japon = tipat()

    def limpio(d):
        r = {}
        for f, filas in sorted(d.items()):
            vistas = []
            for t, m, c in filas:
                fila = [corta(t), m, c]
                if fila not in vistas:
                    vistas.append(fila)
            if f in hoy:
                r[f] = vistas
        return r

    def acuerdo(id, nombre, paises, dta, fuente, fecha, codigo, d):
        return {"id": id, "nombre": nombre, "paises": paises, "dta": dta, "fuente": fuente, "fecha": fecha,
                "url": f"https://dof.gob.mx/nota_detalle.php?codigo={codigo}", "fracciones": limpio(d)}

    t = "Tasa del T-MEC, DOF 05/09/2022"
    e = "Tasa de la Unión Europea, DOF 31/08/2022"
    p = "Tasa del TIPAT, DOF 05/09/2022, última modificación 22/06/2026"
    acuerdos = [
        acuerdo("tmec", "T-MEC", ["Canadá"], "exento", t, "2022-09-05", 5663487, canada),
        acuerdo("tmec", "T-MEC", ["Estados Unidos"], "exento", t, "2022-09-05", 5663487, eua),
        acuerdo("ue", "TLCUEM", UE, "minimo", e, "2022-08-31", 5663059, ue()),
        acuerdo("tipat", "TIPAT", [x for x in TIPAT if x not in ("Japón", "Malasia")], "minimo", p, "2026-06-22", 5663400, base),
        acuerdo("tipat", "TIPAT", ["Japón"], "minimo", p, "2026-06-22", 5663400,
                {**{f: v for f, v in base.items() if f not in sin_japon}, **japon}),
        acuerdo("tipat", "TIPAT", ["Malasia"], "minimo", p, "2026-06-22", 5663400, {**base, **malasia}),
        acuerdo("tipat", "TIPAT", ["Vietnam"], "minimo", "Tasa del TIPAT para Vietnam, DOF 31/08/2022", "2022-08-31", 5663061, vietnam()),
    ]
    nuevas = sorted(hoy - antes)
    with open(SALIDA, "w", encoding="utf-8") as f:
        json.dump({"desde": DESDE, "nuevas": nuevas, "acuerdos": acuerdos}, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print(len(nuevas), "fracciones posteriores a la LIGIE de 2022")
    for a in acuerdos:
        v = a["fracciones"].values()
        print(a["nombre"], a["paises"][0], len(v), "| simples", sum(len(x) == 1 and x[0][1:] == ["", ""] for x in v))


if __name__ == "__main__":
    main()
