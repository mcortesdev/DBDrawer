# Consumo de DBDrawer 1.0.1 antes de la migración

Medición del 16 de diciembre de 2026 en Windows 11 Pro, AMD Ryzen 7 250 con Radeon 780M, 16 procesadores lógicos y 29,7 GiB de memoria visible. Ejecutable instalado de producción 1.0.1, 8 086 528 bytes. Se inició una instancia y se dejó en Espacios de trabajo sin abrir documentos. Se incluyeron el proceso principal y todos sus descendientes. Al finalizar había seis procesos WebView2 y un proceso DBDrawer.

| Indicador | Media en reposo | Máximo observado en toda la sesión |
|---|---:|---:|
| Memoria privada comprometida | 239.97 MiB | 319.49 MiB |
| De ella, WebView2 | 230.86 MiB | 310.03 MiB |
| Suma de conjuntos de trabajo | 476.83 MiB | 538.66 MiB |

- CPU media en reposo sobre la capacidad total del equipo de 0.020 %. Se dividió el incremento de segundos de CPU (usuario y núcleo) por los segundos transcurridos y por 16.
- Primera ventana detectada por Windows a los 238 ms. No mide el primer dibujo completo ni el momento en que se puede interactuar.
- Una ejecución de 37.825 s, 30 lecturas de Win32_Process con pausas de un segundo más el coste de la consulta. La media usa las últimas 20 lecturas, desde 13.519 s. Se reconstruyó el árbol por PID y PID padre en cada lectura. MiB equivale a 1 048 576 bytes.
- La memoria privada no equivale a RAM residente. La suma de conjuntos de trabajo puede contar páginas compartidas varias veces. La GPU, el uso con diagramas grandes y el editor SQL no se midieron. No extrapolar a otros equipos ni comparar con binarios de depuración.

## Mediciones originales

| Muestra | ms | Procesos | Privada MiB | WebView2 MiB | Residente sumada MiB | CPU acumulada s |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 776 | 3 | 18.22 | 14 | 75.65 | 0.32812 |
| 2 | 2034 | 7 | 310.26 | 302.55 | 486.63 | 1.67188 |
| 3 | 3303 | 7 | 318.27 | 308.81 | 532.08 | 1.95312 |
| 4 | 4577 | 7 | 319.49 | 310.03 | 538.66 | 2.07812 |
| 5 | 5901 | 7 | 318.7 | 309.24 | 538.02 | 2.10938 |
| 6 | 7149 | 7 | 308.71 | 299.25 | 538.09 | 2.10938 |
| 7 | 8403 | 7 | 308.71 | 299.25 | 538.09 | 2.10938 |
| 8 | 9682 | 7 | 295 | 285.54 | 526.61 | 2.10938 |
| 9 | 10958 | 7 | 244.68 | 235.21 | 476.52 | 2.125 |
| 10 | 12218 | 7 | 244.59 | 235.12 | 476.44 | 2.125 |
| 11 | 13519 | 7 | 244.53 | 235.12 | 476.41 | 2.125 |
| 12 | 14863 | 7 | 244.53 | 235.12 | 476.41 | 2.125 |
| 13 | 16154 | 7 | 244.54 | 235.13 | 476.5 | 2.125 |
| 14 | 17419 | 7 | 244.54 | 235.13 | 476.5 | 2.125 |
| 15 | 18682 | 7 | 244.54 | 235.13 | 476.5 | 2.125 |
| 16 | 19967 | 7 | 244.57 | 235.16 | 476.61 | 2.125 |
| 17 | 21224 | 7 | 244.53 | 235.12 | 476.66 | 2.125 |
| 18 | 22536 | 7 | 244.53 | 235.12 | 476.66 | 2.125 |
| 19 | 23782 | 7 | 244.56 | 235.16 | 477.04 | 2.14062 |
| 20 | 25047 | 7 | 244.56 | 235.16 | 477.04 | 2.15625 |
| 21 | 26362 | 7 | 244.56 | 235.16 | 477.04 | 2.15625 |
| 22 | 27610 | 7 | 244.56 | 235.16 | 477.04 | 2.15625 |
| 23 | 28861 | 7 | 244.56 | 235.16 | 477.04 | 2.15625 |
| 24 | 30134 | 7 | 244.56 | 235.16 | 477.04 | 2.15625 |
| 25 | 31373 | 7 | 239.09 | 230.65 | 481.95 | 2.1875 |
| 26 | 32685 | 7 | 237.7 | 229.3 | 480.9 | 2.20312 |
| 27 | 33964 | 7 | 237.58 | 229.18 | 480.84 | 2.20312 |
| 28 | 35237 | 7 | 220.45 | 212.05 | 472.8 | 2.20312 |
| 29 | 36507 | 7 | 220.45 | 212.04 | 472.8 | 2.20312 |
| 30 | 37825 | 7 | 220.45 | 212.04 | 472.8 | 2.20312 |
