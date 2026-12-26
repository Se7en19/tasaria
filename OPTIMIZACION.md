# Optimización

Punto de partida: la 1.5.0 (`5ba9e34`), el 25/12/2026. Equipo de 12 hilos con Linux.
Los datos son inventados. No hay datos de uso reales: la app no tiene telemetría y la usa una persona.

Cómo se mide la app (mediana de varias veces):
`cargo test --release medidas -- --ignored --nocapture --test-threads=1`

Cómo se comprueba que nada cambió: `TASARIA_HUELLA=archivo` con esa misma prueba escribe todo lo que sale de los
catálogos (42 MB de texto). El archivo de antes y el de después deben ser iguales.

## Lista, por tiempo × veces que pasa

| # | Qué | Cuándo pasa | Hoy | Estado |
|---|---|---|---|---|
| 1 | Cambiar una línea y correr las pruebas | Muchas veces al día, al programar | 87 s (`--release`), 166 s (sin él) | Pendiente |
| 2 | Guardar un cambio, con 300 operaciones (4.7 MB) | Cada vez que se deja de escribir; detiene la ventana | 161 ms | Pendiente |
| 2 | Lo mismo con 10 y con 3,000 operaciones | | 4.8 ms y 2,994 ms | Pendiente |
| 3 | Escribir una letra en el importador de Ajustes, con 300 operaciones | Cada tecla | 134 ms | Pendiente |
| 4 | Abrir la app hasta el primer cuadro | Cada vez que se abre | 417 ms, de ellos 240 del catálogo | Pendiente |
| 5 | Poner al día el tablero, con 300 y 3,000 operaciones | En cada guardado y al filtrar | 27 y 275 ms | Pendiente |
| 6 | Exportar el CSV con 300 y 3,000 operaciones | Rara vez | 29 y 321 ms | Pendiente |
| 7 | Tamaño del programa | Al descargar y al abrir en frío | 49.9 MB | Pendiente |
| 8 | Sitio web y documentación | Cada visita | Por medir | Pendiente |

Ya es rápido y no se toca: buscar una fracción (0.05 a 2.4 ms), calcular (0.007 ms), abrir y pintar cualquier
pantalla (2 a 6 ms), abrir una operación (0.6 ms), exportar el pedimento (1 ms).
