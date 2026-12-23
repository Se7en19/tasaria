#!/bin/sh
# Graba el recorrido de la app y saca los videos en bucle de la página.
# Si cambia el recorrido de src/captura.rs, revisa los segundos y recortes de abajo.
set -eu
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
TASARIA_VIDEO="$tmp/todo.mp4" cargo test --release captura::video

# bucle nombre inicio fin recorte pausa: el final se funde con el principio.
bucle() {
    fin=$(awk "BEGIN { print $3 - $2 + $5 }")
    corte=$(awk "BEGIN { print $fin - 1.2 }")
    ffmpeg -loglevel error -y -ss "$2" -to "$3" -i "$tmp/todo.mp4" -filter_complex \
        "[0:v]crop=$4,tpad=stop_mode=clone:stop_duration=$5,fps=30,settb=1/30,split[a][b];[a]trim=0.6:$fin,setpts=PTS-STARTPTS[x];[b]trim=0:0.6,setpts=PTS-STARTPTS[y];[x][y]xfade=duration=0.6:offset=$corte" \
        -an -c:v libx264 -preset slow -crf 22 -pix_fmt yuv420p -movflags +faststart "landing/video/$1.mp4"
    ffmpeg -loglevel error -y -i "landing/video/$1.mp4" -frames:v 1 -c:v libwebp -quality 82 "landing/video/$1.webp"
}
bucle recorrido 0 39 1920:1200:0:0 0
bucle liquidacion 8.6 18.6 612:972:1272:168 0
bucle tarifa 32.4 35.6 1030:640:384:174 1.6
bucle operaciones 27.4 32 810:504:386:358 0.6
# La cámara empieza sobre el botón Ajustes y pasa a la ventana (cuadros 54 a 74), para que se lea en el teléfono.
p='clip((on-54)/20,0,1)'
p="($p*$p*(3-2*$p))"
bucle archivos 39 47.3 "1756:1200:0:0,zoompan=z='2.389-0.845*$p':x='391*$p':y='698-487*$p':d=1:s=1138x778:fps=30" 0
# La portada muestra el último paso: es lo que se ve sin reproducir.
ffmpeg -loglevel error -y -sseof -1.5 -i landing/video/archivos.mp4 -frames:v 1 -c:v libwebp -quality 82 landing/video/archivos.webp
