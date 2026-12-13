# Rendimiento medido en un PC de 32 GB con Radeon RX 6950 XT

Ryzen 9 5950X (dos chiplets de ocho núcleos), 32 GB de DDR4 a 2133 MHz,
Radeon RX 6950 XT de 16 GB, Windows 11. Versión con diagnósticos, el juego
preparado, modo de poca memoria (automático con menos de 64 GB), salida a
1920x1080, sin trazado de rayos. Cada prueba arranca el juego y lo deja
llegar solo a la partida (el prólogo); de cada una se toman los frames de la
partida (500 draws o más) del registro de la versión con diagnósticos.

## Hyper AMD (1.5.0)

El motor nuevo, compilado para repartir, en el mismo PC: Series S a
1920x1080, sin límite de FPS, la misma partida. El juego se queda quieto en
la calle donde la partida empieza (6.200-6.400 draws), de 40 segundos a tres
minutos y medio; cada prueba arranca el juego de nuevo.

| Prueba | FPS (mediana) | El 5 % más lento | La tarjeta, ocupada |
|---|---|---|---|
| larp 1.3.1 para AMD, sin cambios | 27,2 | 40 ms | 83 % |
| Hyper AMD, sin los hilos extra | 32,3 | 33 ms | 89 % |
| con `LARP_SUBMIT_AHEAD=1` | 32,4 | 33 ms | 89 % |
| con `LARP_CORES=ccd` | 32,2 | 33 ms | 85 % |
| con `LARP_DEFER_LISTS=1` | 34,5 | 43 ms | 95 % |
| con las dos, cinco arranques | 38,7 · 33,8 · 35,9 · 36,9 · (con `LARP_CORES=ccd`) 35,9 | 29 · 44 · 43 · 44 · 43 ms | 93-99 % |

Sin los hilos extra los frames van parejos: es lo que el lanzador usa en
Hyper AMD. `LARP_DEFER_LISTS` y `LARP_SUBMIT_AHEAD` juntas dan más FPS, pero
solo un arranque de los cinco fue parejo entero; en los demás, a ratos un
frame llega unos 17 ms tarde y el siguiente recupera. Por eso son una
elección: **Hilos extra**, en Jugar.

Andando por la ciudad nueve minutos con las dos, el registro de fallos de la
tarjeta encendido y el PC compilando a la vez: mediana de 43 FPS (de 33 a 60
en ocho de cada diez tramos de cinco segundos), con una parada de 3 segundos
y otras de uno al llegar a sitios nuevos (el juego está en un disco duro). La
tarjeta no se cayó.

Lo de abajo es de **Hyper clásico**, en Series X y con diagnósticos: no es la
misma prueba y no se compara directamente.

## Series X

| Prueba | Mediana por frame | El 10 % más lento | FPS de media | Frames de más de 100 ms | de más de 250 ms |
|---|---|---|---|---|---|
| Rápido | 91 ms | 175 ms | 11,7 | 41 % | 5 % |
| Rápido, hilos en un chiplet (`HYPER30X_ONE_COMPLEX=1`) | 93 ms | 144 ms | 11,7 | 30 % | 4 % |
| **Ultra** | **85 ms** | **109 ms** | **13,0** | **14 %** | 3 % |

En los frames de 4.000 draws o más: rápido 8,6 FPS de media, con los hilos
en un chiplet 9,3, Ultra 10,5 (un 22 % más que el rápido). Ultra jugó seis
minutos sin cerrarse.

Con la 0.7.0 (Ultra y los hilos en un chiplet por defecto), en un tramo de la
partida más pesado (mediana de 4.000-6.000 draws):

| Prueba | Mediana por frame | El 10 % más lento | FPS de media | Preparar en la CPU | Frames de más de 250 ms |
|---|---|---|---|---|---|
| 0.7.0 tal cual | 85 ms | 149 ms | 10,8 | 65 ms | 7 % |
| Todo el proceso en un chiplet (`HYPER30X_ONE_COMPLEX=2`) | 86 ms | 200 ms | 12,5 | 66 ms | 8 % |
| **Buffers de 64 KB y más en la GPU** (`HYPER30X_CARD_BUFFERS_MIN_KB=64`) | **74 ms** | 173 ms | **12,7** | **50 ms** | **2 %** |

Los buffers pequeños en la GPU van por defecto desde la 0.8.0: lo que
escriben los shaders en ellos lo busca la GPU, y la CPU se ahorra las
instantáneas y las comparaciones (15 ms por frame). El proceso entero en un
chiplet no gana sobre los hilos del emulador en él: se queda en el 1.

En los frames más pesados (4.000 draws o más), desde la 0.6.0 (rápido, 8,6
FPS) a la 0.8.0 (Ultra, hilos en un chiplet y buffers en la GPU, 12,2 FPS):
un 42 % más.

Con la 0.8.0, más hilos para el paso de ranuras (`HYPER30X_VIEW_THREADS`) y
para las copias de vuelta (`HYPER30X_LAND_THREADS`), en el mismo tramo
(11 minutos, el juego llega solo a la partida):

| Prueba | Mediana por frame | El 10 % más lento | FPS de media | En los de 4.000 draws o más | Frames de más de 100 ms | de más de 250 ms |
|---|---|---|---|---|---|---|
| **Ranuras y copias con 8 hilos cada una** | **67 ms** | **96 ms** | **15,2** | **14,2 FPS** (mediana 69 ms, el 10 % más lento 74) | **5 %** | **0 %** |

Desde la 0.9.0 van por defecto con un cuarto de los hilos lógicos, de 4 a 8
(8 en un 5950X): de 12,2 a 14,2 FPS en los frames más pesados, un 16 % más, y
desde la 0.6.0 un 65 %. Preparar en la CPU sigue en 52 ms, la GPU en 6 y las
copias de vuelta en 23-24: el cuello sigue siendo el procesador con la
memoria.

## Dónde se va un frame pesado (1.0)

En los frames de unos 4.500 draws (65-72 ms) el camino que manda es el hilo
que prepara las entregas (`HYPER30X_ASYNC_SUBMIT`): trabaja unos 65 ms por
frame, los hilos del juego lo esperan unos 33 ms en cada present y la GPU
está parada la mitad del tiempo ("the card about 50% busy… idle behind
us"). Sus 65 ms:

| Parte | ms por frame |
|---|---|
| Refrescos de las copias (unos 17.500, el 95 % sin nada que copiar) | 18-20 |
| Copias en la memoria de la GPU | 12-13 |
| Copias y rellenos de las listas | 5-6 |
| Preguntas al write-watch | 6,7 |
| Bytes del juego bajo escrituras de vuelos | 3-4 |

Probado en partida con `HYPER30X_AB` (fases alternas de 20 s en la misma
escena, run ab1): ocho hilos para los refrescos en vez de seis
(`HYPER30X_WIDE_THREADS=8`) y las preguntas al write-watch repartidas en
hilos (`HYPER30X_ASK_SPREAD=1`). Ninguno salió del ruido: la escena cambia
mucho entre fases (de 470 a 2.800 draws) y con 1,5 GB de RAM libre el juego
se paraba a ratos. Quedan sin cambiar.

El perfilador de pilas (`HYPER30X_PROFILE`) cerró una partida a los 518 s:
su hilo, que suspende los demás para leer sus pilas, leyó una tabla de
Windows a medias. Para medir, mejor las líneas de cada 5 s del registro.

Lo siguiente con más pinta, por lo que midió el fork de fxceless sobre su
propio árbol: la pasada de texturas en un hilo suyo (+40 % allí; aquí son
6-8 ms del frame que hoy esperan los hilos del juego) y más sitio para los
vuelos antes de asentarlos (-11,5 ms de preparar allí).

## Para pasar de 30 FPS

El emulador no llega solo: cada frame le cuesta a la CPU unos 50-75 ms y 30
FPS son 33. Lo que queda está en el PC, y el setup (`Hyper30X Setup.exe`,
ver el README) hace lo que se puede hacer desde Windows:

- **AMD Fluid Motion Frames**: el driver genera un frame entre cada dos y
  duplica los FPS que se ven (14-15 → ~28-30). Los del juego no cambian, y
  con pocos se nota más retraso. Solo con el juego a pantalla completa
  (F11). El setup lo lee y lo enciende con ADLX, la biblioteca del driver;
  en este PC ya estaba encendido (`DrvFrameGenEnabled = 1` en el registro
  del driver, lo mismo que lee ADLX).
- **El perfil de la RAM** (DOCP, XMP o EXPO en la BIOS): esta es una
  G.Skill DDR4-4000 (F4-4000C18-16GTZN) a 2133 MHz, poco más de la mitad de
  su velocidad. En un Ryzen 5000 va mejor a 3600 con el FCLK a 1800 que a
  4000 (a 4000 casi ningún Ryzen 5000 lleva el FCLK a 2000, y su controlador
  de memoria pasa a medio ritmo, con más latencia):
  casi el doble de ancho y el enlace entre chiplets de 1067 a 1800 MHz, justo
  lo que frena preparar y copiar. El setup reinicia en la BIOS y da los
  pasos de la placa (ASUS ROG CROSSHAIR VIII FORMULA: Extreme Tweaker → Ai
  Overclock Tuner → D.O.C.P., Memory Frequency DDR4-3600MHz, FCLK Frequency
  1800MHz, F10). Es el cambio que más puede dar, y lo tiene que hacer quien
  está delante.
- **Memoria libre y virtual**: en partida en Series X quedaban menos de 1 GB
  de memoria comprometible (25 GB del juego con 32 de RAM y 23 de paginación
  automática en D:). El setup pone un archivo de paginación fijo de 48 GB (y
  hasta 64) en el disco con más sitio, y el lanzador cierra al jugar los
  lanzadores y detiene el fondo animado.

## Series S y trazado de rayos

| Prueba | Mediana por frame | El 10 % más lento | Frames de más de 250 ms |
|---|---|---|---|
| Series S, rápido | 96 ms | 374 ms | 16 % |
| Series S, rápido, con trazado de rayos | 128 ms | 217 ms | 8 % |

El trazado de rayos cuesta un tercio: la GPU pasa de 5 a 28 ms por frame.
Con el perfil Series S el juego usa FidelityFX para escalar la imagen, y en
las RX 6000 sus shaders van por una vía de respaldo; en Series X usa su
propio escalador.

## Dónde se va un frame

De unos 90 ms, unos 65 son de preparar los envíos en la CPU (copias de la
memoria del juego, del orden de 100 MB por frame, y buscar lo que escribieron
sus shaders), unos 25 de copiar de vuelta lo que escribió la GPU, y la GPU
trabaja unos 10. El cuello es el procesador y la memoria: con la RAM a 2133
MHz (el perfil DOCP/XMP apagado) cada copia y cada paso entre chiplets va más
despacio.

## Lo que hace falta

- El modo de poca memoria entero: sin su tope de 64 listas en el aire y el
  reciclado a los 4 envíos, la GPU se cae a los 16 s de partida.
- Series S a 1920x1080 como mucho: con más no arranca.
