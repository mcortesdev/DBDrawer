# Consumo inicial de DBDrawer nativo en Windows

El [informe original de 1.0.1](consumo-1.0.1.md) se guardó antes de implementar el editor Rust, en el commit `a86cf22`. Las dos pruebas siguientes se hicieron el 16 de diciembre de 2026 en el mismo equipo, con el mismo método, sobre compilaciones optimizadas de desarrollo 2.0.0-dev.1 en Espacios de trabajo. La segunda se hizo después de corregir la disposición de la ventana y los iconos, antes de completar el resaltado SQL. Ambas usaron un proceso.

| Indicador | Tauri 1.0.1 | Rust, primera ejecución | Rust, segunda ejecución |
|---|---:|---:|---:|
| Memoria privada media en reposo, MiB | 239.97 | 144.15 | 135.88 |
| Máximo privado observado, MiB | 319.49 | 161.35 | 144.72 |
| Conjunto de trabajo sumado medio, MiB | 476.83 | 131.85 | 80.17 |
| CPU media en reposo | 0.020 % | 0.931 % | 0.000 % |
| Detección de ventana, ms | 238 | 731 | 765 |
| Tamaño del ejecutable, bytes | 8 086 528 | 10758144 | 10767360 |

La memoria privada media bajó un 43,4 % en la segunda medición respecto a la referencia. La ventana tardó más en aparecer en las dos ejecuciones nativas. La CPU varió mucho entre pruebas. El contador no avanzó entre las lecturas 11 y 30 en la segunda ejecución, lo que explica el cero a la precisión medida. No se aisló la causa de la variación. El tamaño excluye dependencias externas e instaladores.

La comparación usa 30 consultas de Win32_Process por ejecución y las últimas 20 para las medias, con pausas de un segundo. Para la CPU se usa la diferencia de tiempo acumulado entre las muestras 11 y 30 dividida entre el intervalo real y los 16 procesadores lógicos. El conjunto de trabajo puede duplicar páginas compartidas. La ventana detectada por el sistema aún puede estar dibujándose.

Las funciones de las versiones todavía difieren. Para evaluar la fluidez falta repetir con el mismo proyecto, medir la latencia al mover tablas, la edición de SQL y los tiempos de exportación. La prueba automatizada de 500 tablas comprueba geometría, sin medir fotogramas.

## Lecturas originales del proceso nativo

| Prueba | Muestra | ms | Privada MiB | Conjunto de trabajo MiB | CPU acumulada s |
|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 1139 | 48.42 | 37.57 | 0.25 |
| 1 | 2 | 2505 | 160.55 | 109.9 | 0.73438 |
| 1 | 3 | 3879 | 160.55 | 117.4 | 0.73438 |
| 1 | 4 | 5214 | 160.55 | 117.4 | 0.73438 |
| 1 | 5 | 6536 | 161.04 | 117.52 | 0.73438 |
| 1 | 6 | 7860 | 161.04 | 117.52 | 0.73438 |
| 1 | 7 | 9170 | 161.04 | 117.52 | 0.73438 |
| 1 | 8 | 10502 | 161.31 | 119.14 | 0.8125 |
| 1 | 9 | 11826 | 161.35 | 120.19 | 1.03125 |
| 1 | 10 | 13358 | 147.38 | 122.58 | 1.14062 |
| 1 | 11 | 14737 | 147.38 | 122.83 | 1.1875 |
| 1 | 12 | 16117 | 147.38 | 122.83 | 1.1875 |
| 1 | 13 | 17802 | 147.38 | 123.02 | 1.34375 |
| 1 | 14 | 19167 | 154.59 | 132.54 | 2.57812 |
| 1 | 15 | 20486 | 153.98 | 132.16 | 2.625 |
| 1 | 16 | 21780 | 141.3 | 131.12 | 2.89062 |
| 1 | 17 | 23104 | 141.3 | 131.37 | 3.07812 |
| 1 | 18 | 24459 | 141.3 | 131.64 | 3.35938 |
| 1 | 19 | 25765 | 141.3 | 131.84 | 3.48438 |
| 1 | 20 | 27068 | 143.66 | 136.12 | 4.39062 |
| 1 | 21 | 28389 | 143.67 | 136.14 | 4.45312 |
| 1 | 22 | 29695 | 142.14 | 133.46 | 4.57812 |
| 1 | 23 | 31004 | 142.2 | 133.82 | 4.78125 |
| 1 | 24 | 32291 | 142.2 | 133.95 | 4.89062 |
| 1 | 25 | 33577 | 142.19 | 134.01 | 4.95312 |
| 1 | 26 | 34890 | 142.19 | 134.01 | 4.95312 |
| 1 | 27 | 36188 | 142.19 | 134.01 | 4.95312 |
| 1 | 28 | 37472 | 142.19 | 134.01 | 4.95312 |
| 1 | 29 | 38755 | 142.19 | 134.01 | 4.95312 |
| 1 | 30 | 40017 | 142.19 | 134.01 | 4.95312 |
| 2 | 1 | 1304 | 144.25 | 88 | 0.4375 |
| 2 | 2 | 2583 | 144.25 | 88 | 0.4375 |
| 2 | 3 | 3843 | 144.25 | 88 | 0.4375 |
| 2 | 4 | 5067 | 144.25 | 88 | 0.4375 |
| 2 | 5 | 6319 | 144.72 | 88.1 | 0.4375 |
| 2 | 6 | 7533 | 144.72 | 88.1 | 0.4375 |
| 2 | 7 | 8755 | 144.72 | 88.1 | 0.4375 |
| 2 | 8 | 9986 | 144.72 | 88.1 | 0.4375 |
| 2 | 9 | 11214 | 144.72 | 88.1 | 0.4375 |
| 2 | 10 | 12429 | 144.72 | 88.1 | 0.4375 |
| 2 | 11 | 13649 | 144.72 | 88.1 | 0.4375 |
| 2 | 12 | 14862 | 144.72 | 88.1 | 0.4375 |
| 2 | 13 | 16074 | 144.72 | 88.1 | 0.4375 |
| 2 | 14 | 17289 | 144.72 | 88.1 | 0.4375 |
| 2 | 15 | 18508 | 133.67 | 78.18 | 0.4375 |
| 2 | 16 | 19736 | 133.67 | 78.18 | 0.4375 |
| 2 | 17 | 20967 | 133.67 | 78.18 | 0.4375 |
| 2 | 18 | 22187 | 133.67 | 78.18 | 0.4375 |
| 2 | 19 | 23404 | 133.67 | 78.18 | 0.4375 |
| 2 | 20 | 24641 | 133.67 | 78.18 | 0.4375 |
| 2 | 21 | 25898 | 133.67 | 78.18 | 0.4375 |
| 2 | 22 | 27136 | 133.67 | 78.18 | 0.4375 |
| 2 | 23 | 28368 | 133.67 | 78.18 | 0.4375 |
| 2 | 24 | 29606 | 133.67 | 78.18 | 0.4375 |
| 2 | 25 | 30838 | 133.67 | 78.19 | 0.4375 |
| 2 | 26 | 32058 | 133.67 | 78.19 | 0.4375 |
| 2 | 27 | 33288 | 133.67 | 78.19 | 0.4375 |
| 2 | 28 | 34511 | 133.67 | 78.19 | 0.4375 |
| 2 | 29 | 35740 | 133.67 | 78.19 | 0.4375 |
| 2 | 30 | 36965 | 133.67 | 78.19 | 0.4375 |
