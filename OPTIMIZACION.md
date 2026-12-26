# Optimización

Punto de partida: la 1.5.0 (`5ba9e34`), el 25/12/2026. Equipo de 12 hilos con Linux.
Los datos son inventados. No hay datos de uso reales: la app no tiene telemetría y la usa una persona.

Cómo se mide la app (mediana de varias veces):
`cargo test --release medidas -- --ignored --nocapture --test-threads=1`

Cómo se comprueba que nada cambió: `TASARIA_HUELLA=archivo` con esa misma prueba escribe todo lo que sale de los
catálogos (42 MB de texto). El archivo de antes y el de después deben ser iguales.

## Lista, por tiempo × veces que pasa

| # | Qué | Cuándo pasa | Antes | Después | Estado |
|---|---|---|---|---|---|
| 1 | Cambiar una línea y correr las pruebas | Muchas veces al día, al programar | 87 s (`--release`) | 21 s (`cargo test`) | Hecho |
| 2 | Guardar un cambio, con 300 operaciones (4.7 MB) | Cada vez que se deja de escribir; detiene la ventana | 156 ms | 48 ms | Hecho |
| 2 | Lo mismo con 10 y con 3,000 operaciones | | 4.8 y 2,336 ms | 1.2 y 821 ms | Hecho |
| 3 | Escribir una letra en el importador de Ajustes, con 300 operaciones | Cada tecla | 130 ms | 46 ms | Hecho |
| 4 | Abrir la app hasta el primer cuadro | Cada vez que se abre | 265 ms | 116 ms | Hecho |
| 4 | De eso, cargar los catálogos | | 156 ms | 6 ms | Hecho |
| 5 | Poner al día el tablero, con 300 y 3,000 operaciones | En cada guardado y al filtrar | 25 y 250 ms | 1 y 13 ms | Hecho |
| 6 | Exportar el CSV con 300 y 3,000 operaciones | Rara vez | 25 y 260 ms | 0.6 y 9 ms | Hecho |
| 7 | Tamaño del programa | Al descargar | 49.9 MB (17.2 comprimido) | 48.3 MB (17.5 comprimido) | Sin mejora |
| 8 | Portada, carga inicial en 4G | Cada visita | 841 KB | 303 KB | Hecho (pósteres diferidos, capturas de 1280 px) |
| 8 | Portada, bytes tras recorrerla en móvil 4G | Cada visita | 5,100 KB | 2,282 KB | Hecho |
| 8 | Los 14 videos de la portada | Al recorrer; cada tema baja la mitad | 18.0 MB | 10.2 MB | Hecho: H.264 CRF 24, similitud (SSIM) de 0.998 o más |
| 8 | Caché del navegador | Al volver a la página | 3 s para todo | Un año para archivos con huella en el nombre; un día para letras, capturas y videos | Hecho en el manifiesto de Amplify |
| 8 | Documentación | Cada visita | 206–233 KB | sin cambio | Sin mejora |

Medida final: mediana de tres pasadas de cada versión, alternadas y sin otros agentes trabajando.
El arranque se midió con el equipo libre y las dos versiones seguidas; la primera medida, de 417 ms, fue con carga.

## Probado y descartado

- **LTO:** el programa baja a 44.6 MB (16.7 comprimido), pero abre igual (114 contra 116 ms) y compilar desde cero pasa
  de unos 4 a más de 6 minutos.
- **Dependencias con `opt-level = 3` al programar:** las pruebas ahorran 1 s y la primera compilación pasa de 6 a 10 minutos.
- **Comprobar lo guardado solo comparando bytes:** era más rápido, pero dejaba de probar que el archivo se puede abrir.

## Memoria intermedia

`Almacen::visto` guarda los bytes cifrados del último archivo que escribió esta ventana. Caduca en cuanto el archivo del
disco es distinto en un solo byte: entonces se descifra como antes. Vive en la memoria de la app y no se comparte.

Ya es rápido y no se toca: buscar una fracción (0.05 a 2.4 ms), calcular (0.007 ms), abrir y pintar cualquier
pantalla (2 a 6 ms), abrir una operación (0.6 ms), exportar el pedimento (1 ms).

## Que nada cambió

- Huella de los catálogos (42 MB de texto): idéntica byte a byte.
- 122 capturas de la app, en claro, oscuro, angosto y con letra grande: 119 idénticas píxel a píxel. Las otras 3 son de la
  bitácora y solo cambia la hora en que se guardó.
- La 1.5.0 abre lo que escribe esta versión, y al revés.
- Un revisor que no escribió los cambios probó guardados al azar en una y dos ventanas, y 3.3 millones de consultas al
  catálogo contra la 1.5.0. Sin diferencias.

## Fallos que ya estaban en la 1.5.0

- **Arreglado, en su propio commit:** si se borraba `operaciones.json` con la app abierta, el siguiente guardado creaba
  un archivo solo con ese cambio y lo demás se perdía sin aviso.
- **Sin arreglar:** dos ventanas que guardan en el mismo instante usan el mismo archivo temporal y pueden pisarse. No se
  reprodujo; se vio al leer el código.

- **Arreglado:** en tema claro, la sección «Entrega» mostraba juntas la hoja clara y la oscura del pedimento.

## Pendiente

- Guardar con 3,000 operaciones todavía detiene la ventana 0.8 s.
- La captura del pedimento de 2x pesa 142 KB en un teléfono. La ganancia sería pequeña.
