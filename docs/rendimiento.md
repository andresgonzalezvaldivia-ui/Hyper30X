# Rendimiento medido en un PC de 32 GB con Radeon RX 6950 XT

Ryzen 9 5950X (dos chiplets de ocho núcleos), 32 GB de DDR4 a 2133 MHz,
Radeon RX 6950 XT de 16 GB, Windows 11. Versión con diagnósticos, el juego
preparado, modo de poca memoria (automático con menos de 64 GB), salida a
1920x1080, sin trazado de rayos. Cada prueba arranca el juego y lo deja
llegar solo a la partida (el prólogo); de cada una se toman los frames de la
partida (500 draws o más) del registro de la versión con diagnósticos.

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

## Para pasar de 30 FPS

El emulador no llega solo: cada frame le cuesta a la CPU unos 50-75 ms y 30
FPS son 33. Lo que queda está en el PC:

- **AMD Fluid Motion Frames** (AMD Software → Juegos → Gráficos): el driver
  genera un frame entre cada dos y duplica los FPS que se ven (12 → ~24). Los
  del juego no cambian, y con pocos se nota más retraso.
- **El perfil de la RAM** (DOCP, XMP o EXPO en la BIOS): con la RAM a 2133
  MHz cada copia de memoria y cada paso entre chiplets va más despacio; una
  DDR4 a 3600 MHz da casi el doble de ancho y lleva el enlace entre chiplets
  de 1067 a 1800 MHz.
- **Memoria libre**: en partida en Series X quedan 1-2 GB libres y Windows
  pagina; cerrar el navegador, los lanzadores y el fondo animado quita
  tirones.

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
