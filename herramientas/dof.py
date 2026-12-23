"""Lee una nota del DOF (HTML, con o sin gzip) como párrafos y filas de tabla, en orden."""
import gzip
import re
from html.parser import HTMLParser


class _Nota(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.salida, self.texto, self.fila, self.celda, self.fuera = [], [], None, None, 0

    def parrafo(self):
        t = re.sub(r"\s+", " ", "".join(self.texto)).strip()
        self.texto = []
        if t:
            self.salida.append(("t", t))

    def handle_starttag(self, tag, attrs):
        if tag in ("style", "script"):
            self.fuera += 1
        elif tag == "tr":
            self.parrafo()
            # La página envuelve la nota en una tabla: lo que va antes de la primera tabla real es texto.
            for t in "".join(self.celda or []).split("\n"):
                self.texto = [t]
                self.parrafo()
            self.fila, self.celda = [], None
        elif tag in ("td", "th") and self.fila is not None:
            self.celda = []
        elif tag in ("p", "div", "br"):
            if self.celda is not None:
                self.celda.append("\n")
            else:
                self.parrafo()

    def handle_endtag(self, tag):
        if tag in ("style", "script"):
            self.fuera -= 1
        elif tag in ("td", "th") and self.celda is not None:
            lineas = (re.sub(r"\s+", " ", x).strip() for x in "".join(self.celda).split("\n"))
            self.fila.append("\n".join(x for x in lineas if x))
            self.celda = None
        elif tag == "tr" and self.fila is not None:
            if any(self.fila):
                self.salida.append(("f", self.fila))
            self.fila = None
        elif tag in ("p", "div") and self.celda is None:
            self.parrafo()

    def handle_data(self, dato):
        if self.fuera:
            return
        if self.celda is not None:
            self.celda.append(dato)
        elif self.fila is None:
            self.texto.append(dato)


def leer(ruta):
    """Devuelve [("t", párrafo) | ("f", celdas)]."""
    with (gzip.open if ruta.endswith(".gz") else open)(ruta, "rb") as f:
        crudo = f.read()
    try:
        texto = crudo.decode("utf-8")
    except UnicodeDecodeError:
        texto = crudo.decode("cp1252")
    nota = _Nota()
    nota.feed(texto)
    nota.parrafo()
    return nota.salida
