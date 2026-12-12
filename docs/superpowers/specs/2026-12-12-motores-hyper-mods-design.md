# Motores nuevos, Hyper combinado y pestaña Mods

Pedido (12-12-2026): larp, MiniXS y vodka en la pestaña Motores; Hyper AMD
combina los motores de AMD e Hyper NVIDIA los de NVIDIA; y una pestaña Mods
donde «Descargar» baja el mod y lo instala donde va.

Para qué: que el juego vaya mejor que hoy (Hyper da unos 13 FPS en la RX
6950 XT de desarrollo; Darner, 17; los larp para AMD, 25 a 30 en el mismo PC)
sin tener que salir del lanzador para cambiar de motor o poner un mod.

Sería un fracaso aunque funcionara: perder las teclas de GTA V o el teclado
como mando, perder las partidas, o ir peor que el larp para AMD solo.

## Formas de hacerlo

| Forma | A favor | En contra |
|---|---|---|
| Mezclar los tres de una vez | un solo motor | entre 144 y 200 archivos en conflicto por mezcla: nadie podría asegurar el resultado |
| Una base para las dos tarjetas (larp 1.3.1) y piezas de los otros | un solo código | en NVIDIA, vodka va un 20 % por delante de larp (medido por su autor en una RTX 3070), y trasplantar eso sin una NVIDIA donde probarlo es a ciegas |
| **Una base por tarjeta y las piezas que le faltan de los demás** | cada Hyper parte de lo mejor probado en su tarjeta | las piezas comunes se ponen dos veces |

Elegida la tercera. Hyper AMD parte de larp 1.3.1 para AMD; Hyper NVIDIA, de
vodka 0.6.3. La decisión es técnica y la tomé yo: el pedido solo dice qué
combinar.

## Motores

- Entradas nuevas: `larp-amd`, `larp-nvidia` (1.3.1, las dos versiones que
  publica LarpCity), `minixs` (2.1.2, las dos tarjetas) y `vodka` (0.6.3, solo
  NVIDIA RTX). Se compilan sin cambios de su código, como los de ahora, con su
  licencia, sus créditos y dónde está su código.
- `hyper-amd` e `hyper-nvidia` pasan a tener programa propio en `motores\`. El
  motor de dentro de `Hyper30X.exe` sigue como `hyper-clasico`: es el que se
  usa si falta el programa del otro.
- Partidas: los Hyper nuevos usan la carpeta de partidas de Hyper (el formato
  es el mismo). Los demás, la suya, como hasta ahora.
- Teclas: la familia larp trae la disposición de PC de GTA V. Si alguien
  cambió teclas en Teclas, el lanzador se las pasa al motor en su formato.
- Componentes de Microsoft, AMD y NVIDIA (Direct3D 12 Agility, FSR, DLSS,
  Streamline): no se reparten. La página Motor los baja de su dueño cuando
  alguien pulsa Descargar, y comprueba su huella SHA-256.

## Hyper AMD e Hyper NVIDIA

- Viven en su propio repositorio de trabajo, con la historia de los originales,
  y se publican en las ramas `motor/hyper-amd` y `motor/hyper-nvidia`. Así, una
  versión nueva de larp o de vodka se trae con `git merge`.
- Piezas para AMD: de MiniXS, lo de cierres, memoria y pipelines; de vodka, lo
  que no depende de la tarjeta; de Hyper, el reparto en los procesadores de dos
  bloques (el 5950X) y lo que el lanzador necesita.
- Piezas para NVIDIA: de larp y MiniXS, los arreglos que vodka no tiene.
- Una pieza entra solo si compila, pasa sus pruebas y, en AMD, no baja los FPS
  ni cierra el juego en el PC de desarrollo. Lo de NVIDIA no se puede probar
  aquí: se dice así en la página Motor y en las notas.

## Mods

- Catálogo con Kerosene, VISE, Menyoo DX12 y 4PlayersCoop: versión fija,
  dirección del archivo oficial, tamaño, SHA-256, qué archivos van a qué
  carpeta y con qué motores sirve.
- Descargar = bajar, comprobar la huella, sacar del zip solo lo que el catálogo
  dice y ponerlo en su sitio. Nunca se ejecuta el instalador del mod ni se
  escribe fuera de las carpetas de Hyper30X.
- Los mods van a `motores\mods`, que leen todos los de la familia larp; VISE va
  junto al programa de cada motor, como pide su autor. 4PlayersCoop trae su
  propio larp: se añade como un motor más.
- Kerosene y VISE enganchan lo mismo del juego y juntos lo cierran: activar uno
  desactiva el otro, y se dice.
- Quitar un mod borra solo lo que se instaló, y deja los ajustes del jugador.

## Orden

1. Motores nuevos en la pestaña. 2. Mods y componentes. 3. Hyper AMD e Hyper
NVIDIA. 4. Pruebas, paquete y notas de la 1.4.0.
