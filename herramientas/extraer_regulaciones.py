#!/usr/bin/env python3
# /// script
# dependencies = ["pdfplumber"]
# ///
"""Saca de las Reglas de la Secretaría de Economía los permisos, avisos y NOM de importación.

Uso, desde la raíz del proyecto:  uv run herramientas/extraer_regulaciones.py [salida.json]

Lee los Anexos 2.2.1 y 2.4.1 del texto consolidado (02/04/2026) y aplica las modificaciones
del DOF hasta el 24/11/2026. No cubre los acuerdos de otras dependencias.
Cada fracción guarda [índice de la regulación, NICO sujetos (vacío = todos), acotación].
"""
import json
import re
import sys
from concurrent.futures import ProcessPoolExecutor

import pdfplumber

from dof import leer

PDF = "datos/fuentes/Reglas_SE_consolidadas_02ABR2026.pdf"
MOD = "datos/fuentes/DOF_{}_Reglas_SE_modificacion.html.gz"
SALIDA = "datos/regulaciones.json"
FRACCION = re.compile(r"^\d{4}\.\d\d\.\d\d$")
NICO = re.compile(r"^\d\d$")
RUIDO = re.compile(r"(?i)^(fracci[oó]n|numeral|anexo|p[aá]rrafo|inciso|tabla) (reformad|adicionad|derogad)[oa]s?,? ?DOF")

PERMISO, AVISO, NOM, ETIQUETA = "Permiso previo", "Aviso automático", "NOM", "NOM de información comercial"
DEFINITIVA = "Importación definitiva."
# (anexo, numeral, fracción) → (id, tipo, título, cuándo aplica). Lo que falta aquí es de exportación (también el numeral 4 del Anexo 2.4.1) o está derogado.
SECCIONES = {
    ("2.2.1", "1", "I"): ("p1", PERMISO, "Secretaría de Economía", DEFINITIVA),
    ("2.2.1", "1", "II"): ("p1b", PERMISO, "Secretaría de Economía",
                           "Importación definitiva o temporal, depósito fiscal y recinto fiscalizado."),
    ("2.2.1", "2", ""): ("p2", PERMISO, "Secretaría de Economía, Regla 8a.", "Autorización de la Regla 8a."),
    ("2.2.1", "3", ""): ("p3", PERMISO, "Secretaría de Economía",
                          "Solo al amparo de un acuerdo de alcance parcial con Argentina, Brasil, Cuba, Ecuador, Perú, Panamá o Paraguay."),
    ("2.2.1", "4", "I"): ("p4", PERMISO, "Secretaría de Economía", "Solo al amparo del tratado con Chile."),
    ("2.2.1", "4", "II"): ("p4b", PERMISO, "Secretaría de Economía", "Solo al amparo del tratado con Uruguay."),
    ("2.2.1", "5", ""): ("p5", PERMISO, "Secretaría de Economía, mercancía usada", "Solo mercancía usada, en importación definitiva."),
    ("2.2.1", "8", "II"): ("a8", AVISO, "Secretaría de Economía", DEFINITIVA),
    ("2.2.1", "8", "III"): ("a8b", AVISO, "Secretaría de Economía", DEFINITIVA),
    ("2.2.1", "8", "IV"): ("a8c", AVISO, "Secretaría de Economía",
                           "Importación definitiva o temporal, depósito fiscal y recinto fiscalizado."),
    ("2.2.1", "8 BIS", "I"): ("pa", "Permiso automático", "Secretaría de Economía, calzado",
                              "Importación definitiva con precio unitario menor al precio estimado."),
    ("2.4.1", "1", ""): ("n1", NOM, "", "Se cumple en el punto de entrada al país."),
    ("2.4.1", "2", ""): ("n2", NOM, "", "Se cumple en el punto de entrada al país, sin las excepciones de la regla 2.4.11."),
}


def completa(pg, tabla):
    """Al pie de página la última celda de Acotación queda sin borde y sale vacía: se lee por posición."""
    filas = tabla.extract()
    col = next((i for i, x in enumerate(filas[0]) if "Acotación" in (x or "")), None)
    if col is not None and len(filas) > 1 and not any(filas[-1][col:]):
        x0, _, x1, _ = tabla.rows[0].cells[col]
        _, y0, _, y1 = tabla.rows[-1].bbox
        filas[-1][col] = pg.crop((x0, y0, x1, y1)).extract_text() or ""
    return filas


def bloque(r):
    """Líneas y tablas de cada página, de arriba abajo."""
    salida = []
    with pdfplumber.open(PDF, pages=list(range(*r))) as pdf:
        for pg in pdf.pages:
            tablas = pg.find_tables()
            cajas = [t.bbox for t in tablas]
            fuera = pg.filter(
                lambda o: o.get("object_type") != "char"
                or not any(b[0] <= (o["x0"] + o["x1"]) / 2 <= b[2] and b[1] <= (o["top"] + o["bottom"]) / 2 <= b[3] for b in cajas)
            )
            partes = [(x["top"], "t", x["text"].strip()) for x in fuera.extract_text_lines()]
            partes += [(t.bbox[1], "c", completa(pg, t)) for t in tablas]
            salida.append((pg.page_number, [x[1:] for x in sorted(partes, key=lambda x: x[0])]))
    return salida


def paginas():
    rangos = [(i, min(i + 20, fin)) for ini, fin in ((183, 351), (481, 954)) for i in range(ini, fin, 20)]
    with ProcessPoolExecutor(8) as ex:
        return [p for b in ex.map(bloque, rangos) for p in b]


def una(t):
    """Une las líneas de una celda; un guion al final de línea parte una clave, no una palabra."""
    return re.sub(r"\s+", " ", re.sub(r"(?<=[-/])\n", "", t or "")).strip()


def leer_pdf(pgs):
    """{sección: {fracción: [nicos, acotación]}} y el título de cada sección."""
    datos, titulos, sueltas = {}, {}, []
    anexo = numeral = parte = ""
    actual = col = None
    ultimo_texto = ""
    for num, partes in pgs:
        for tipo, v in partes:
            if tipo == "t":
                if RUIDO.match(v):
                    continue
                if m := re.match(r"^ANEXO (\d\.\d\.\d+)$", v):
                    anexo, numeral, parte, actual = m[1], "", "", None
                elif m := re.match(r"^(\d+(?: BIS| TER)?)\s?\.\s?-\s?(.*)", v):
                    numeral, parte, actual = m[1], "", None
                    titulos[anexo, numeral, parte] = m[2]
                elif (m := re.match(r"^([IVX]+)\.\s?-?\s?(.*)", v)) and not (anexo == "2.2.1" and numeral in ("6", "11", "15")):
                    parte, actual = m[1], None
                    titulos[anexo, numeral, parte] = m[2]
                elif m := re.match(r"^(\d{4}\.\d\d\.\d\d) (.*)", v):
                    # Renglón que la detección de tablas dejó fuera, al inicio de página.
                    d = datos.setdefault((anexo, numeral, parte), {})
                    actual = d.setdefault(m[1], [[], ""])
                    if a := re.search(r"(Excepto|Únicamente):.*", m[2]):
                        actual[1] = a[0]
                        ultimo_texto = "acotación"
                    else:
                        ultimo_texto = "descripción"
                elif (m := re.match(r"^(\d\d) [A-ZÁÉÍÓÚ]", v)) and actual:
                    actual[0].append(m[1])
                    ultimo_texto = "descripción"
                elif actual and ultimo_texto == "acotación":
                    actual[1] += "\n" + v
                elif actual is None and (anexo, numeral, parte) in titulos and (anexo, numeral, parte) not in datos:
                    titulos[anexo, numeral, parte] += " " + v
                else:
                    sueltas.append((num, v))
                continue
            ultimo_texto = ""
            for fila in v:
                fila = [x or "" for x in fila]
                if any(x.startswith("Fracción") for x in fila) and any("Acotación" in x for x in fila):
                    col = next(i for i, x in enumerate(fila) if "Acotación" in x)
                    desc = next(i for i, x in enumerate(fila) if x.startswith("Descripción"))
                    ancho = len(fila)
                    continue
                if una("".join(fila)) in ("arancelaria", "/ NICO", "/NICO", "arancelaria/", "NICO", ""):
                    continue
                if len(fila) == 3:
                    acot, claves = fila[2], fila[:1]
                else:
                    assert len(fila) == ancho, (num, fila)
                    acot, claves = "\n".join(x for x in fila[col:] if x), fila[:desc]
                clave = una("".join(claves))
                sec = (anexo, numeral, parte)
                if FRACCION.match(clave):
                    actual = datos.setdefault(sec, {}).setdefault(clave, [[], ""])
                elif NICO.match(clave):
                    assert actual, (num, fila)
                    actual[0].append(clave)
                elif clave:
                    sueltas.append((num, fila))
                    continue
                if acot.strip():
                    if not actual:
                        sueltas.append((num, fila))
                    elif NICO.match(clave) and una(acot) in una(actual[1]):
                        pass  # el mismo texto repetido en cada NICO
                    else:
                        actual[1] += "\n" + acot
    return datos, titulos, sueltas


def normas(acotacion):
    """Parte una acotación en sus NOM: [(clave, texto)]. "…" pide conservar lo anterior."""
    trozos = re.split(r"(?:^|\s)(?=(?:NOM-[\dA-Z]|\.\.\.))", una(acotacion))
    r = []
    for t in (x.strip() for x in trozos):
        if not t:
            continue
        if t.startswith("..."):
            r.append(("...", ""))
        elif m := re.match(r"^(NOM-[\w/.-]*\w)\s*(.*)", t):
            r.append((m[1], m[2]))
        else:
            r.append(("", t))
    return r


def familia(nom):
    """NOM-004-ENER-2014 y NOM-004-ENER-2025 son la misma norma, de distinto año."""
    return re.sub(r"-\d{4}$", "", nom)


def modificar(seccion, archivo, etiquetas=None):
    """Aplica una modificación al numeral 1 (NOM) y, si se pide, a la fracción III del numeral 3."""
    destino, cambios = seccion, 0
    for tipo, v in leer(MOD.format(archivo)):
        if tipo == "t":
            if re.match(r"^III\. ", v):
                destino = etiquetas
            continue
        if not FRACCION.match(v[0].split("\n")[0]) or len(v) < 3:
            continue
        f, nuevas = v[0].split("\n")[0], normas(v[2])
        cambios += 1
        if destino is etiquetas:
            destino.setdefault(f, [[], ""])[1] = una(v[2])
            continue
        previas = normas(destino.get(f, [[], ""])[1])
        mias = [x for x in nuevas if x[0] != "..."]
        fam = {familia(x[0]) for x in mias}
        if len(mias) != len(nuevas):
            mias = [x for x in previas if familia(x[0]) not in fam] + mias
        nicos = [x for x in v[0].split("\n")[1:] if NICO.match(x)]
        destino[f] = [destino.get(f, [nicos, ""])[0], " ".join(f"{a} {b}".strip() for a, b in mias)]
    return cambios


def main():
    datos, titulos, sueltas = leer_pdf(paginas())
    anexo_nom = datos["2.4.1", "1", ""]
    assert modificar(anexo_nom, "20260529", datos["2.4.1", "3", "III"]) == 20
    anexo_nom.pop("8413.60.01")
    assert modificar(anexo_nom, "20260928") == 36

    reglas, fracciones = [], {}

    def regla(id, tipo, titulo, aplica, donde, fecha):
        reglas.append({"id": id, "tipo": tipo, "titulo": titulo, "aplica": aplica, "donde": donde, "fecha": fecha})
        return len(reglas) - 1

    def poner(i, f, nicos, texto):
        fracciones.setdefault(f, []).append([i, sorted(set(nicos)), una(texto)])

    for sec, filas in sorted(datos.items()):
        anexo, numeral, parte = sec
        donde = f"Anexo {anexo}, numeral {numeral}" + (f", fracción {parte}" if parte else "")
        if sec in SECCIONES:
            id, tipo, titulo, aplica = SECCIONES[sec]
            i = regla(id, tipo, titulo, aplica, donde,
                      "2026-09-28" if sec == ("2.4.1", "1", "") else "2026-04-02")
            for f, (nicos, texto) in filas.items():
                poner(i, f, nicos, texto)
        elif anexo == "2.4.1" and numeral == "3":
            t = una(titulos[sec])
            nom = re.search(r"NOM-\d+[\w/ -]*?-\d{4}", t.replace("- ", "-"))
            i = regla(f"e{parte}", ETIQUETA, nom[0].replace(" ", "") if nom else "", t, donde,
                      "2026-05-29" if parte == "III" else "2026-04-02")
            for f, (nicos, texto) in filas.items():
                poner(i, f, nicos, texto)

    # DOF 29/10/2026: numeral 1.- BIS. DOF 28/05/2026: numeral 8 TER, que espera a la Ventanilla Digital.
    i = regla("p1c", PERMISO, "Secretaría de Economía", "Operación específica de la partida 98.03.", "Anexo 2.2.1, numeral 1.- BIS", "2026-10-29")
    j = regla("az", PERMISO, "Secretaría de Economía, azúcar",
              "Importación definitiva. Rige desde que la Ventanilla Digital publique el trámite: confírmalo en snice.gob.mx.",
              "Anexo 2.2.1, numeral 8 TER", "2026-05-28")
    for k, archivo in ((i, "20261029"), (j, "20260528")):
        ultima = None
        for tipo, v in leer(MOD.format(archivo)):
            if tipo == "t" and v.startswith("1.- a 7 BIS"):
                break  # sigue el Anexo 2.2.2, que repite las fracciones
            if tipo == "f":
                c = v[0].split("\n")
                if FRACCION.match(c[0]):
                    ultima = [[x for x in c[1:] if NICO.match(x)], v[2] if len(v) > 2 else ""]
                    fracciones.setdefault(c[0], []).append([k, *ultima])
                    ultima = fracciones[c[0]][-1]
                elif NICO.match(c[0]) and ultima:
                    ultima[1].append(c[0])
    for filas in fracciones.values():
        for x in filas:
            x[2] = una(x[2])

    with open("datos/ligie.json", encoding="utf-8") as f:
        hoy = {(x["fraccion"], x["nico"]) for x in json.load(f)}
    vivas = {f for f, _ in hoy}
    muertas = sorted(set(fracciones) - vivas)
    # Un NICO que ya no existe no puede excluir a los demás: la regulación se muestra para todos.
    raros = 0
    for f, filas in fracciones.items():
        for x in filas:
            if f in vivas and any((f, n) not in hoy for n in x[1]):
                x[1], raros = [], raros + 1
    salida = sys.argv[1] if len(sys.argv) > 1 else SALIDA
    with open(salida, "w", encoding="utf-8") as f:
        json.dump({
            "fuente": "Acuerdo de Reglas y criterios de comercio exterior de la Secretaría de Economía (DOF 09/05/2022)",
            "fecha": "2026-11-24",
            "url": "https://www.snice.gob.mx",
            "reglas": reglas,
            "fracciones": {k: v for k, v in sorted(fracciones.items()) if k in vivas},
        }, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    for i, r in enumerate(reglas):
        print(r["id"], r["tipo"], "|", r["titulo"], "|", r["aplica"][:110], "|", sum(x[0] == i for v in fracciones.values() for x in v))
    print(len(fracciones), "fracciones;", len(muertas), "ya no existen:", muertas[:15], "; NICO retirados:", raros)
    print("texto suelto:", len(sueltas), *sueltas[:40], sep="\n  ")


if __name__ == "__main__":
    main()
