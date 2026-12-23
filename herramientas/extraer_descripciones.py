# /// script
# requires-python = ">=3.11"
# dependencies = ["pdfplumber"]
# ///
"""Saca de la ley (PDF) los textos de partida, niveles con guion y subpartida.

Uso, desde la raíz del proyecto:  uv run herramientas/extraer_descripciones.py
Solo extrae textos. No toma tasas ni unidades.
"""
import json
import re
import unicodedata

import pdfplumber

PDF = "datos/fuentes/LIGIE_texto_vigente_reforma_29122025.pdf"
SALIDA = "datos/descripciones.json"

PARTIDA = re.compile(r"\d\d\.\d\d")
SUBPARTIDA = re.compile(r"\d{4}\.\d\d")
FRACCION = re.compile(r"\d{4}\.\d\d\.\d\d")
# Las notas al pie de un texto citan el DOF con fecha: "Fracción reformada DOF 29-12-2025".
NOTA = re.compile(r"\bDOF\s+\d\d-\d\d-\d{4}")


def limpia(texto):
    nota = NOTA.search(texto)
    if nota:
        # La nota empieza en el renglón que sigue al último punto o dos puntos.
        cierres = [m.start() for m in re.finditer(r"[.:][ \t]*\n", texto[: nota.start()])]
        if cierres:
            texto = texto[: cierres[-1] + 1]
    return " ".join(texto.split())


def filas_de_la_tabla():
    """Devuelve (clave, guiones, texto, hay_unidad) por renglón.

    El número de columnas cambia entre páginas; su posición horizontal no se cruza.
    """
    with pdfplumber.open(PDF) as pdf:
        for pagina in pdf.pages:
            # y_tolerance=5 deja los subíndices (Al2O3, B12) en su renglón.
            for tabla in pagina.find_tables():
                for fila, celdas in zip(tabla.rows, tabla.extract(y_tolerance=5)):
                    partes = [[], [], [], []]  # clave, guiones, descripción, unidad y tasas
                    for caja, celda in zip(fila.cells, celdas):
                        if caja and celda and celda.strip():
                            x = caja[0]
                            columna = 0 if x < 130 else 1 if x < 155 else 2 if x < 340 else 3
                            # Hay renglones con celdas superpuestas que repiten el texto.
                            if celda.strip() not in partes[columna]:
                                partes[columna].append(celda.strip())
                    clave, guiones, texto, resto = partes
                    yield "".join(clave), "".join(guiones).count("-"), "\n".join(texto), bool(resto)
            pagina.close()


def extraer():
    """Devuelve las entradas en orden: [clave, guiones, texto]."""
    entradas = []
    for clave, guiones, texto, hay_unidad in filas_de_la_tabla():
        es_clave = any(p.fullmatch(clave) for p in (PARTIDA, SUBPARTIDA, FRACCION))
        if es_clave or (not clave and guiones):
            entradas.append([clave, guiones, texto])
        elif not clave and not hay_unidad and texto and entradas:
            # Un texto que sigue en otro renglón o en otra página.
            entradas[-1][2] = f"{entradas[-1][2]}\n{texto}"
    return [[clave, guiones, limpia(texto)] for clave, guiones, texto in entradas]


def jerarquia(entradas):
    partidas, fracciones, propias = {}, {}, {}
    partida, niveles, subpartidas = None, [], set()
    for clave, guiones, texto in entradas:
        if clave and partida and clave[:2] < partida[:2]:
            break  # La tarifa va en orden: aquí empiezan los anexos de reformas.
        if PARTIDA.fullmatch(clave):
            partida, niveles = clave.replace(".", ""), []
            partidas[clave] = texto
        elif FRACCION.fullmatch(clave):
            # Si faltó el renglón de la subpartida, la fracción heredaría otro texto.
            assert clave[:7] in subpartidas, f"{clave} sin renglón de subpartida"
            # Si la partida de la clave no coincide, la lectura se desalineó.
            assert clave.startswith(partida or "?"), f"{clave} cayó en la partida {partida}"
            fracciones[clave] = [n for n in niveles if n]
            propias[clave] = texto
        else:
            if clave:
                subpartidas.add(clave)
            nivel = max(guiones, 1)
            niveles = niveles[: nivel - 1] + [""] * (nivel - 1 - len(niveles)) + [texto]
    return partidas, fracciones, propias


def sin_adornos(texto):
    plano = unicodedata.normalize("NFD", texto.lower())
    return "".join(c for c in plano if c.isalnum())


def main():
    with open("datos/ligie.json", encoding="utf-8") as f:
        registros = json.load(f)
    claves = {r["fraccion"] for r in registros}
    # Solo el NICO 00 repite el texto de la fracción; sirve para comprobar la lectura.
    catalogo = {r["fraccion"]: r["descripcion"] for r in registros if r["nico"] == "00"}

    partidas, fracciones, propias = jerarquia(extraer())

    sin_texto = sorted(claves - fracciones.keys())
    sin_partida = sorted({f"{c[:2]}.{c[2:4]}" for c in claves} - partidas.keys())
    assert not sin_texto, f"{len(sin_texto)} fracciones sin contexto: {sin_texto[:10]}"
    assert not sin_partida, f"partidas sin texto: {sin_partida[:10]}"
    assert all(partidas.values()), "hay partidas con texto vacío"

    salida = {
        "fuente": "Ley de los Impuestos Generales de Importación y de Exportación, "
                  "texto vigente (Cámara de Diputados)",
        "url": "https://www.diputados.gob.mx/LeyesBiblio/pdf/LIGIE_2022.pdf",
        "ultimaReforma": "2025-12-29",
        "descarga": "2026-12-22",
        "partidas": dict(sorted(partidas.items())),
        "fracciones": {c: fracciones[c] for c in sorted(claves)},
    }
    with open(SALIDA, "w", encoding="utf-8") as f:
        json.dump(salida, f, ensure_ascii=False, indent=0)
        f.write("\n")

    # Comprobación de alineación: la fracción del PDF contra la del catálogo (NICO 00).
    con_00 = {c: d for c, d in catalogo.items() if c in propias}
    # La ley puede traer pegada la unidad o un rótulo; solo importa si el inicio no coincide.
    distintas = [c for c, d in con_00.items()
                 if not sin_adornos(propias[c]).startswith(sin_adornos(d))]
    sin_cierre = {t for t in [*partidas.values(), *(n for f in fracciones.values() for n in f)]
                  if not t.endswith((".", ":"))}
    print(f"partidas: {len(partidas)}  fracciones con contexto: {len(salida['fracciones'])}")
    print(f"textos sin punto final: {len(sin_cierre)} {sorted(sin_cierre)[:5]}")
    print(f"descripciones comparadas: {len(con_00)}  distintas: {len(distintas)}")
    for c in distintas:
        print(f"  {c}\n    catálogo: {con_00[c][:100]}\n    ley:      {propias[c][:100]}")


if __name__ == "__main__":
    main()
