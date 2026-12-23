#!/usr/bin/env python3
"""Saca del PDF de la SE las fracciones que figuran con cuota compensatoria.

Uso, desde la raíz del proyecto:  python3 herramientas/extraer_listado_cuotas.py
Requiere `pdftotext` (poppler). Solo extrae claves; no toma importes.
"""
import json
import re
import subprocess

PDF = "datos/fuentes/Mercanc_as_sujetas_a_cuotas_compensatorias_06012026.pdf"
SALIDA = "datos/cuotas-listado.json"


def main():
    texto = subprocess.run(
        ["pdftotext", "-layout", PDF, "-"], capture_output=True, text=True, check=True
    ).stdout
    assert "06 de enero de 2026" in texto, "cambió el documento: revisa la fecha"
    fracciones = sorted(set(re.findall(r"\b\d{4}\.\d{2}\.\d{2}\b", texto)))
    assert len(fracciones) > 100, f"solo {len(fracciones)} fracciones"
    with open(SALIDA, "w", encoding="utf-8") as f:
        json.dump(
            {
                "fuente": "Secretaría de Economía, Mercancías sujetas a cuotas compensatorias",
                "fecha": "2026-01-06",
                "fracciones": fracciones,
            },
            f,
            ensure_ascii=False,
            indent=0,
        )
        f.write("\n")
    print(f"fracciones en el listado: {len(fracciones)}")


if __name__ == "__main__":
    main()
