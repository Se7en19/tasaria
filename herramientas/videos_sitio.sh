#!/bin/sh
# Graba el recorrido de la app y saca los videos en bucle de la página, en oscuro (nombre) y en claro (nombre-claro).
# tarifa y operaciones llevan barra lateral y título; en celular, landing/estilo.css los recorta a 1030:640:384:174 y 810:504:386:358.
# Si cambia el recorrido de src/captura.rs, revisa los segundos y recortes de abajo.
set -eu
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
# La grabación mide 3840 × 2400. Cada video sale al doble de lo que la página muestra en una pantalla normal.
# bucle nombre inicio fin recorte pausa: el final se funde con el principio.
bucle() {
    fin=$(awk "BEGIN { print $3 - $2 + $5 }")
    corte=$(awk "BEGIN { print $fin - 1.2 }")
    ffmpeg -loglevel error -y -ss "$2" -to "$3" -i "$tmp/$tema.mp4" -filter_complex \
        "[0:v]crop=$4,tpad=stop_mode=clone:stop_duration=$5,fps=30,settb=1/30,split[a][b];[a]trim=0.6:$fin,setpts=PTS-STARTPTS[x];[b]trim=0:0.6,setpts=PTS-STARTPTS[y];[x][y]xfade=duration=0.6:offset=$corte" \
        -an -c:v libx264 -preset slow -crf 19 -pix_fmt yuv420p -movflags +faststart "landing/video/$1$sufijo.mp4"
    ffmpeg -loglevel error -y -i "landing/video/$1$sufijo.mp4" -frames:v 1 -c:v libwebp -quality 90 "landing/video/$1$sufijo.webp"
}

# Los dos temas se graban a la vez.
# Las marcas que imprime (faltante, pedimento, generar) son los segundos de sus recortes.
cargo test --release --no-run
TASARIA_TEMA=oscuro TASARIA_VIDEO="$tmp/oscuro.mp4" cargo test --release captura::video -- --nocapture &
oscuro=$!
TASARIA_TEMA=claro TASARIA_VIDEO="$tmp/claro.mp4" cargo test --release captura::video -- --nocapture
wait "$oscuro"

for tema in oscuro claro; do
sufijo=""
[ "$tema" = claro ] && sufijo="-claro"
bucle recorrido 0 39 "3840:2400:0:0,scale=2196:1372:flags=lanczos" 0
bucle liquidacion 8.6 18.6 "1224:1944:2544:336,scale=836:1328:flags=lanczos" 0
bucle tarifa 32.4 35.6 "2848:1780:0:0,scale=1424:890:flags=lanczos" 1.6
bucle operaciones 27.4 32 "2760:1816:0:0,scale=1380:908:flags=lanczos" 0.6
# La cámara empieza sobre el botón Ajustes y pasa a la ventana (cuadros 54 a 74), para que se lea en el teléfono.
p='clip((on-54)/20,0,1)'
p="($p*$p*(3-2*$p))"
bucle archivos 39 47.3 "3512:2400:0:0,zoompan=z='2.389-0.845*$p':x='782*$p':y='1396-974*$p':d=1:s=1506x1030:fps=30" 0
# La portada muestra el último paso: es lo que se ve sin reproducir.
ffmpeg -loglevel error -y -sseof -1.5 -i "landing/video/archivos$sufijo".mp4 -frames:v 1 -c:v libwebp -quality 90 "landing/video/archivos$sufijo".webp
# Un dato faltante se completa y el total deja de ser parcial.
bucle faltante 47.5 59.05 "1224:1944:2544:336,scale=836:1328:flags=lanczos" 0
bucle pedimento 59.12 77.7 "3840:2400:0:0,scale=2388:1492:flags=lanczos" 0
for v in faltante:-2.5 pedimento:-2; do
    ffmpeg -loglevel error -y -sseof "${v#*:}" -i "landing/video/${v%:*}$sufijo.mp4" -frames:v 1 -c:v libwebp -quality 90 "landing/video/${v%:*}$sufijo.webp"
done
done

# Primera hoja del borrador que generó el recorrido. El PDF de la app siempre es blanco, para imprimirlo.
# La versión oscura es solo para la página: se invierte, y el aviso cambia antes para quedar en coral.
python3 -I - "$tmp/claro.mp4.pdf" "$tmp/oscura.pdf" <<'PY'
import sys
pdf = open(sys.argv[1], "rb").read()
aviso = b"0.66 0.22 0.06 rg"
assert aviso in pdf, "cambió el color del aviso en src/pdf.rs"
open(sys.argv[2], "wb").write(pdf.replace(aviso, b"0.00 0.37 0.51 rg"))
PY
# Dos anchos: el que se ve en la página y el doble, para pantallas densas y para abrirla completa.
hoja() {
    for ancho in 600:pedimento-hoja-$1 1200:pedimento-hoja-$1-2x; do
        pdftoppm -scale-to-x "${ancho%:*}" -scale-to-y -1 -f 1 -l 1 -singlefile -png "$tmp/$2" "$tmp/hoja"
        ffmpeg -loglevel error -y -i "$tmp/hoja.png" -vf "$3" -c:v libwebp -quality 92 "landing/capturas/${ancho#*:}.webp"
    done
}
hoja claro claro.mp4.pdf null
c='242-224*val/255'
hoja oscuro oscura.pdf "format=gbrp,lutrgb=r=$c:g=$c:b=$c"
