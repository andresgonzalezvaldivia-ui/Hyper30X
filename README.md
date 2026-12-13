# Hyper30X

**Emulador de Xbox Series para Windows, optimizado para AMD (Ryzen y
Radeon).**

Hyper30X ejecuta un título de Xbox Series de forma nativa en Windows, a partir
de archivos que aporta el usuario. El código x86-64 del título corre tal cual
dentro del proceso; Hyper30X pone debajo la plataforma (cargador, servicios
del sistema, Direct3D 12 y un recompilador de shaders de la GPU de la consola
a DXIL). Ver [docs/architecture.md](docs/architecture.md).

**Este repositorio no contiene archivos, código ni recursos de ningún juego.**
Necesitas tu propia copia. No está afiliado ni respaldado por el
desarrollador o el editor del juego.

## Descargar

La última versión lista para usar está en
[Releases](https://github.com/andresgonzalezvaldivia-ui/Hyper30X/releases/latest):
descomprime el zip, abre `Hyper30X Setup.exe` para preparar el PC (ver
[Setup](#setup)) y después `Hyper30X.exe`. Los exe no están firmados, así que
Windows puede avisar al abrirlos la primera vez. Para compilarlo tú, ver
[Empezar](#empezar).

## Estado (2026-12-12, versión 1.5.0)

El motor recomendado es **Hyper AMD** (Radeon RX 6000 o más nueva) o **Hyper
NVIDIA** (GeForce RTX, sin probar en una): ver **Motor**, en
[Empezar](#empezar).

Medido en un Ryzen 9 5950X con una RX 6950 XT y 32 GB, Series S a 1080p, en la
misma calle: **32 FPS** con Hyper AMD y 27 con larp 1.3.1, del que nace; con
**Hilos extra**, de 34 a 39, a veces a tirones (ver
[docs/rendimiento.md](docs/rendimiento.md)).

Lo que sigue es de **Hyper clásico**, el motor de dentro de `Hyper30X.exe`.
Base: el fork para AMD de Belobug (ver [Créditos](#créditos)). Medido en su
equipo de pruebas (i9-12900K, 64 GB de RAM, Radeon RX 7900 XTX, sin trazado de
rayos):

| | |
|---|---|
| Calle de la ciudad, perfil Series S, parches del renderizador 1, 2, 5, 6 y 7 | ~45 ms por frame (~22 fps) |
| Perfil Series X, parches 1 y 2 | ~53 ms (~19 fps) |
| La misma escena sin los parches | 57-75 ms (13-17 fps) |
| Shaders que se traducen | todos los que usa el título (25.790 de 25.985; el resto son de geometría que no se usa) |
| Memoria | ~30 GB privados y 10,5 GB de VRAM: **se recomiendan 64 GB de RAM** por ahora |

Problemas conocidos:

- Árboles, señales y objetos lejanos parpadean en algunos sitios.
- La luz es demasiado fuerte o débil tras entrar en interiores hasta que pasa
  un rato; las habitaciones con poca luz directa salen oscuras sin trazado de
  rayos.
- Las texturas de lo que acaba de aparecer llegan tarde mientras el juego carga.
- La primera partida de una versión nueva da tirones mientras el driver crea
  pipelines: usa **Preparar el juego** antes.
- Con el perfil **Series S** el juego no arranca por encima de 1920x1080 (se
  cierra a los segundos con 0xC0000005 o 0x80000003: no le cabe la memoria
  de la imagen, como en la consola de verdad, que lo saca a 1080p). Hyper30X
  lo deja en 1920x1080 solo, aunque se pida más.
- Jugar mientras se prepara el juego (la caché de shaders a medio escribir)
  lo cerró al arrancar: el lanzador ya no deja hacerlo.

## Requisitos

- Windows 10/11 x64.
- CPU con AVX2 (Intel Haswell / AMD Zen o posterior).
- GPU Direct3D 12 con shader model 6.6 y mesh shaders (NVIDIA RTX 20 o
  posterior, AMD RX 6000 o posterior).
- 32 GB de RAM como mínimo (64 GB recomendados). Con menos de 64 GB el
  emulador va solo en **modo de poca memoria** (recicla antes las listas de
  comandos y copia de la memoria del juego solo lo que lee la GPU): sin él, en
  una RX 6950 XT con 32 GB la GPU se caía al empezar la partida (0x887A0005);
  ver [docs/cierre-al-empezar.md](docs/cierre-al-empezar.md).
  `HYPER30X_POCA_MEMORIA=0` lo apaga y `=1` lo enciende con más memoria. Si
  `crashes.log` da el error 1455 de Windows, cierra otros programas o aumenta
  el archivo de paginación.
- Rust (la versión fijada en `rust-toolchain.toml`) y las herramientas de
  compilación de MSVC para compilarlo.

## Empezar

```powershell
cargo build --release -p hyper30x
```

Abre `target\release\Hyper30X.exe` con doble clic y aparece el **lanzador**,
en su **ventana de escritorio** por defecto (en español o en inglés: **Config
→ Idioma**), o en **Big Picture**:

- **Big Picture**: a pantalla completa, para jugar con mando (el primero que
  esté conectado; el teclado y el ratón también valen), con la forma del
  inicio de una consola pero dibujado por Hyper30X: sin logos, iconos ni
  fuentes de Microsoft, y cada juego con su propio logo y su arte. **A** (o
  Enter) elige, **B** (o Esc) vuelve. Al jugar dice «Iniciando juego…» y
  «Entrando…» cuando sale la ventana del juego, que arranca sin consola (su
  registro queda en `ultima-partida.log`, junto a `crashes.log`). Al
  terminar vuelve al frente con lo que pasó. Ver [Big Picture](#big-picture).
  **Config → Abrir en Big Picture** elige cómo se abre;
  `Hyper30X.exe --big-picture` o `--escritorio` abre esa cara sin mirar los
  ajustes.

En la ventana de escritorio:

- **Jugar**:
  - Elige el exe del juego (se recuerda). Solo acepta juegos de Xbox: el exe
    tiene que estar en el `MicrosoftGame.config` de su carpeta.
  - **Rendimiento**: perfil rápido, ultra o seguro; más de 30 FPS, perfil
    Series S y trazado de rayos; y la GPU que se usará.
  - **Pantalla**: pantalla completa o ventana, y la resolución. La automática
    es la mayor resolución del juego que cabe en tu pantalla.
  - **Preparar el juego**: traduce todos los shaders y crea los pipelines que
    ya usaste, para que la carga no se atasque. Una vez al instalar o
    actualizar Hyper30X o el driver; tarda unos minutos.
  - **Estado del PC**: la memoria (el juego usa 30-46 GB) y a qué velocidad
    va, si AMD Fluid Motion Frames está encendido (con una Radeon), qué
    programas se cierran al jugar (y el botón **Abrir el setup**), el espacio
    libre en el disco del sistema (el driver de la GPU guarda ahí sus shaders)
    y si el juego está preparado con esta versión.
  - **JUGAR**: el juego arranca en su propia consola **Hyper30X** con todo el
    registro. Al terminar, la consola espera a que pulses Enter. Con el
    contador de FPS (**Config**), arriba a la izquierda salen los FPS, los ms
    por frame, la GPU, la VRAM, la CPU y la RAM; **F3** lo oculta y lo
    muestra.
  - **Si el juego se cierra**: el informe (código, qué significa, GPU, memoria,
    ajustes y la última entrada de `crashes.log`) se copia al portapapeles;
    **Copiar informe** lo vuelve a copiar y, tras un cierre de la GPU,
    **Reintentar en modo seguro** lo lanza con el perfil seguro.
- **Motor**: el emulador que corre el juego ([engines.rs](apps/hyper30x/src/engines.rs)):
  - **Hyper AMD** (el recomendado con una Radeon RX 6000 o más nueva): el
    larp 1.3.1 para AMD de [LarpCity](https://github.com/larpcity/larp) con
    mejoras posteriores de sus autores y nuestras. Carga los mods.
  - **Hyper NVIDIA** (el recomendado con una GeForce RTX; sin probar en una):
    el [vodka](https://github.com/skuza-oss/vodka) 0.6.3 de skuza con mejoras
    de larp que le faltaban. Carga los mods y necesita Direct3D 12 Agility,
    de Microsoft (se descarga en **Motor**, en Componentes).
  - **Hyper clásico**: el Hyper de antes de la 1.5.0, dentro de
    `Hyper30X.exe`: con sus perfiles, **Preparar** y el modo de poca memoria.
    En NVIDIA va sin los dos parches que leen la memoria del juego a través
    del bus (`HYPER30X_PORT_CONSTANTS` y `_CBV`), que ahí bajan a 3 FPS
    según VIctory-NVIDIA.
  - **Belobug**: la base tal cual (cd8dfc0, su última versión; su repositorio
    ya no está en GitHub), con los ajustes de su `scripts/play.ps1`.
  - **victory-amd** de [eikkapine](https://github.com/eikkapine/victory-amd)
    (v2026.11.30.7): Radeon RX 6000 o más nueva, con los ajustes que su
    lanzador elige por la VRAM, la RAM y los hilos (desde 8 GB y 16 GB).
  - **larp para AMD**, **larp para NVIDIA** (los 1.3.1 de
    [LarpCity](https://github.com/larpcity/larp)), **MiniXS** 2.1.2 de
    [Androtim](https://github.com/Androtim/MiniXS) (el que probar con 8 GB de
    VRAM o 16 GB de RAM) y **vodka** 0.6.3 de
    [skuza](https://github.com/skuza-oss/vodka) (solo GeForce RTX): como sus
    autores los publican. Cargan los mods.
  - **Darner** de [TrustNo1](https://codefloe.com/TrustNo1/Darner)
    (v2026.12.02.02), el sucesor de VIctory-NVIDIA, para las dos marcas: con
    una GeForce, DLSS y su generación de frames; en una Radeon va sin DLSS (en
    una RX 6950 XT con 32 GB, unos 17 FPS jugando). Menú F1.

  Todos menos Hyper clásico van en `motores\<motor>\`, con su licencia
  GPL-3.0 y dónde está su código (`FUENTE.txt`). Los de otros autores van sin
  cambios; los de Hyper AMD y Hyper NVIDIA están en las ramas
  `motor/hyper-amd` y `motor/hyper-nvidia` de este repositorio. Cada uno
  guarda su caché y sus partidas en `motores\<motor>` dentro de las carpetas
  de Hyper30X, aparte; los dos Hyper nuevos empiezan con una copia de la
  partida de Hyper clásico.

  Los motores de la familia de larp (los dos Hyper, larp, MiniXS y vodka)
  preparan el juego solos, en su pantalla de inicio: la primera vez puede
  tardar media hora; después, segundos. Con una SSD tarda menos.
- **Mods**: [Kerosene](https://github.com/ACDevkit/Kerosene),
  [VISE](https://github.com/letilav0/VISE) y
  [Menyoo](https://github.com/joeplenty/menyoo-dx12) se descargan de la página
  de su autor, se comprueban y quedan instalados para los motores que los
  cargan; se pueden usar varios a la vez, y apagar o quitar cada uno.
  [4PlayersCoop](https://github.com/vyksav/4PlayersCoop) trae su propio motor
  y se juega con su botón. Ninguno viene en el paquete.
- **Progreso**: cómo van los motores de PC según los jugadores que los prueban
  en [portwatch-vi.xyz](https://portwatch-vi.xyz/), al día cada 30 minutos:
  su nota, sus FPS, lo que se parecen a la consola y la memoria que piden.
- **Nuestro motor**: cómo va Hyper30X: lo que ya funciona, lo que está en
  pruebas, lo que falta y los FPS medidos. En Big Picture es la segunda
  pestaña de Progreso.
- **Discord**, arriba a la izquierda (y en el inicio de Big Picture): abre
  [el nuestro](https://discord.gg/h84PqsR6qZ) en tu navegador.
- **Teclas**: como el mando de Xbox. Arriba, el mando dibujado (se ilumina el
  control que miras o cambias); debajo, una fila por control (A, B, X, Y,
  gatillos, parachoques, cruceta, sticks, Vista y Menú) con la tecla o el
  botón del ratón que lo hace a pie, en vehículo y siempre (por defecto, las
  de GTA V en PC). Haz clic en una y pulsa la nueva; para un botón del ratón,
  haz clic con él encima. Clic derecho la devuelve a la de GTA V. Una tecla
  repetida se marca con el control con el que choca. También la sensibilidad
  y la inversión del ratón (el stick derecho).
- **Config**: el idioma (español o inglés), el contador de FPS, si juega el
  mando de Xbox (apagado: solo teclado y ratón; `HYPER30X_MANDO=0`), si se
  abre en Big Picture, y dónde están el archivo de ajustes, la caché y las
  partidas.
- **Versiones**: qué trae cada versión.

El logo de Hyper30X (un hexágono cian-violeta con una H en cursiva y tres
líneas de velocidad) es el icono del ejecutable y de la ventana; se dibuja
desde [logo.rs](apps/hyper30x/src/logo.rs).

### Big Picture

- **Inicio**: arriba tu perfil, los atajos (Mis juegos, Logros, Capturas,
  Buscar y Ajustes), la hora y la batería del mando; en medio la fila de
  juegos, el último jugado primero, con el arte del elegido de fondo; debajo
  **Añadir juego**, **Personalizar inicio**, **Preparar** el juego y
  **Controles y teclas**. **A** en un juego abre su página.
- **La página del juego**: su nombre y quién lo publica, su arte y tres
  tarjetas: **Tus números** (el tiempo jugado, las sesiones, la más larga y
  los hitos), **Tus capturas** (las cuatro últimas) y **Listo para jugar**
  (si está preparado con esta versión, el motor, el rendimiento y la
  consola). Debajo, **JUGAR**, **Preparar**, los **Logros** y las
  **Capturas** de ese juego, **Controles**, **Ajustes** (en Juego) y
  **Detalles** (su carpeta, su ID, cuándo se añadió y se jugó por última
  vez, abrir la carpeta y quitarlo de la lista). Las tarjetas también se
  eligen: abren sus Logros, sus Capturas y los Ajustes de Juego. Con
  **Ajustes → General → Al elegir un juego** en *Jugar directo*, **A** en
  un juego lo juega, como antes.
- **Preparar** (en la página del juego, en la tarjeta de Inicio o en las
  opciones de Mis juegos) abre encima una terminal con lo que va escribiendo
  la preparación (`preparacion.log`, en la carpeta de datos), una barra que
  corre mientras se traducen los shaders y se llena con los pipelines, el
  paso (1 de 2 o 2 de 2) y el tiempo. **B** la esconde y la preparación
  sigue: el botón Preparar y la tarjeta muestran el porcentaje, y **A** la
  vuelve a abrir. Al terminar se queda en verde, o con la última línea en
  rojo y el código del error, hasta que se cierra con **A** o **B**. Si
  prepara otra ventana de Hyper30X, el panel lo dice sin líneas.
- **La guía**: el botón central del mando, **F1** o, jugando, **Vista +
  Menú** mantenidos (el juego ve esos dos botones mientras los mantienes;
  cada manera se enciende o se cambia en Ajustes → Mando). Es un
  panel a la izquierda, también encima del juego, con el juego en marcha y
  su tiempo: volver al juego, Inicio, Mis juegos, capturar, el contador de
  FPS, cerrar el juego (**A** dos veces) y los recientes. **LB** y **RB**
  pasan a Perfil (la ventana de escritorio y salir), Logros, Capturas y
  Ajustes, que también se abren encima del juego. Mientras está abierta, el
  juego no recibe el mando, las teclas ni el ratón, ni el botón con el que
  la cierras.
- **Mis juegos**: la biblioteca, el historial de partidas, añadir un juego
  (su exe) y administrar (quitarlo de la biblioteca; del disco no se borra
  nada). **Buscar** encuentra un juego por su nombre con el teclado en
  pantalla.
- **Perfil**: tu nombre (hasta 15 letras, números o espacios) y tu imagen.
  Los juegos que corre Hyper ven tu nombre. **Personalizar inicio** cambia el
  color de acento y el fondo: el arte del juego, un color o una imagen tuya.
- **Logros**: hitos de Hyper30X, seis por juego que suman 100 puntos:
  primera partida (10), juego preparado (10), primera captura (10), diez
  horas (20), maratón de tres horas seguidas (20) y cincuenta horas (30).
- **Capturas**: **F12** (o la guía) guarda la pantalla del juego en PNG en
  `capturas\<juego>\`, dentro de la carpeta de datos. La página Capturas las
  muestra y las borra (a la papelera).
- **Avisos**, arriba a la derecha: hitos, capturas, el mando conectado o
  desconectado y la batería baja.
- **Sonidos**: al moverte, elegir, volver, abrir y cerrar la guía y jugar,
  y con los avisos, los hitos, las capturas, la preparación terminada y los
  errores, también con la guía y los avisos encima del juego. Son de Kenney
  (CC0, ver [Créditos](#créditos)) y van en `sonidos\` junto al exe; sin
  esa carpeta, o sin salida de audio, no suena nada. **Ajustes → Sonido**
  los apaga y cambia su volumen (al 70 % de inicio).
- **Ajustes**, por categorías: General (el idioma, abrir en Big Picture,
  qué hace **A** sobre un juego...), Juego (motor, rendimiento, resolución,
  Series S, preparar...), Pantalla, Mando (la guía y sus teclas), Perfil,
  Personalización, Almacenamiento (la caché por tipo, y vaciarla), Sistema
  (la versión, con su nombre en dorado) y Sonido (los sonidos de la
  interfaz y su volumen, de 10 en 10 con izquierda y derecha).
- Lo de Big Picture se guarda en `consola.toml`, en la carpeta de datos: el
  perfil, los juegos y su tiempo jugado, los hitos, las últimas 200
  sesiones, los sonidos y qué hace **A** sobre un juego. Si no se puede
  leer, queda como `consola.toml.roto` y se empieza otro.

**Game Bar de Windows**: Windows abre su Game Bar con el botón central del
mando. Para que abra la guía de Hyper30X, apaga en Configuración → Juegos →
Xbox Game Bar el interruptor que la abre con ese botón (**Ajustes → Mando →
Game Bar de Windows** lleva ahí). Con la Game Bar encendida, F1 y Vista +
Menú mantenidos siguen abriendo la guía.

**Los Hyper nuevos y los motores de otros autores** (larp, MiniXS, vodka,
Belobug, victory-amd y Darner): la guía se ve encima del juego, pero el juego también recibe lo que pulses
mientras está abierta y no sabe tu nombre; el contador de FPS es el suyo, con
su tecla. El F1 de Darner sigue siendo su menú: con ese motor, la
guía se abre con el mando (o con otra tecla elegida en Ajustes → Mando).

### Setup

`Hyper30X Setup.exe` (una copia de `Hyper30X.exe` con ese nombre; también
`Hyper30X.exe --setup` o **Abrir el setup** en Estado del PC) prepara el PC
para el juego, con la misma ventana que el lanzador, en cinco pasos:
bienvenida (qué puede hacer y qué tiene tu PC), **términos** que aceptar,
**mejoras** (lo recomendado para tu PC ya marcado), **aplicar** y listo.
Nada cambia sin **dos permisos**: el suyo (una pregunta con la lista de
cambios) y el de Windows (administrador). Puede:

- **Encender AMD Fluid Motion Frames** en el driver de AMD, con ADLX (la
  biblioteca de AMD que trae el driver, `amdadlx64.dll`).
  `Hyper30X afmf` dice si está encendido; `--on` y `--off` lo cambian.
- **Darte más memoria**: un archivo de paginación fijo de 1,5 veces la RAM
  (y hasta el doble) en el disco con más sitio, en vez del automático. Con
  32 GB, durante la partida quedaba menos de 1 GB libre, y lo que el juego
  pedía mientras Windows agrandaba el automático fallaba. Vale al reiniciar.
- **Cerrar programas al jugar**: el lanzador cierra al empezar la partida los
  lanzadores de juegos que elijas (Steam, Epic Games, EA, Battle.net, Ubisoft
  Connect, GOG Galaxy, CurseForge), como con su X o con su propia orden de
  salir (`steam -shutdown`), y Wallpaper Engine se detiene y vuelve al
  terminar. Solo esa lista ([programs.rs](apps/hyper30x/src/programs.rs)):
  nunca se fuerza ni se desinstala nada, y el navegador, Discord o un juego
  abiertos los cierras tú. Se guarda en `[lanzador].cerrar_al_jugar`.
- **Llevarte a la BIOS**: si la memoria va a su velocidad base (DDR4 a
  2133-2400), reinicia el PC directo en la BIOS (UEFI, 60 s después, con
  aviso y cancelable) y te da los pasos para tu placa. En una ASUS ROG:
  Extreme Tweaker → Ai Overclock Tuner → D.O.C.P.; con un Ryzen 3000 o 5000 y
  DDR4 de más de 3600, la memoria a 3600 y el FCLK a 1800. El setup no cambia
  nada dentro de la BIOS.

Lo que había antes queda en `setup-antes.txt`, junto a las partidas, y la
primera página del setup lo puede deshacer (con los mismos dos permisos).
`HYPER30X_SETUP_PRUEBA=1` lo prueba todo sin cambiar el PC: la paginación va
a `HKCU\Software\Hyper30X\Prueba`, AMD Fluid Motion Frames no se toca, no se
reinicia nada y Windows no pide permiso.

### Carpetas y configuración

- Caché (shaders traducidos, pipelines, imagen preparada del título):
  `%LOCALAPPDATA%\Hyper30X\cache`. Partidas, ajustes del título y
  `crashes.log`: `%LOCALAPPDATA%\Hyper30X\data`.
- Configuración opcional: `hyper30x.toml` en la carpeta actual, junto a
  `Hyper30X.exe` o en `%LOCALAPPDATA%\Hyper30X\` (copia
  [hyper30x.example.toml](hyper30x.example.toml)). Ahí se guardan también
  las teclas, el ratón, el perfil y la pantalla del lanzador. Por ejemplo,
  para tener la caché y las partidas en otro disco:

  ```toml
  [paths]
  cache_dir = 'D:\Hyper30X-data\cache'
  data_dir = 'D:\Hyper30X-data\data'
  ```

  Las variables `HYPER30X_GAME_DIR`, `HYPER30X_CACHE_DIR`, `HYPER30X_DATA_DIR`
  y `HYPER30X_CONFIG` mandan sobre el archivo.
- Ninguna ruta de datos puede estar dentro del código fuente (el marcador
  `.hyper30x-root`); ver [docs/asset-policy.md](docs/asset-policy.md).

## Controles

Con un mando XInput se usa el mando. El juego ve siempre **un solo mando**,
alimentado a la vez por el teclado, el ratón y cualquier mando conectado
(`HYPER30X_ONE_PAD=0` lo desactiva). El teclado y el ratón siguen el esquema
de **GTA V en PC**. Estas son las teclas por defecto de cada control del mando
de Xbox, que puedes cambiar en el lanzador (**Teclas**) o en `[teclas]` del
archivo de ajustes:

| Control del mando | A pie | Vehículo | Siempre |
|---|---|---|---|
| A | Shift izq. | Shift izq. | Enter |
| B | R | R | Retroceso |
| X | Espacio | | |
| Y | F | F | |
| LT (gatillo izquierdo) | Clic derecho | S | |
| RT (gatillo derecho) | Clic izquierdo | W | |
| LB (parachoques izquierdo) | | Clic derecho | Tab |
| RB (parachoques derecho) | Q | Espacio, clic izquierdo | |
| Cruceta ↑ / ↓ / ← / → | ↓ Z · → E | ← Q · → H | las flechas |
| Stick izquierdo | W A S D | A, D | |
| L3 / R3 | Ctrl izq. / C | E / C | R3: clic central |
| L3 + R3 | | | Bloq Mayús |
| Vista / Menú | | | V / Esc, P, M |
| Stick derecho | el ratón | el ratón | |

**F2** cambia el esquema a pie / vehículo y **Ctrl derecho** suelta el ratón;
no son del mando.

- **Ratón**: dentro del juego es la cámara; el cursor se oculta y no sale de
  la ventana. **Ctrl derecho** lo suelta y, al pulsarlo otra vez, lo vuelve a
  bloquear. Cambiar de ventana también lo suelta.
- **Pantalla**: **F11** o **Alt+Enter** cambian entre pantalla completa y
  ventana mientras juegas.
- Hyper30X no sabe si vas en un vehículo: **F** cambia de esquema al subir o
  bajar; si se desincroniza, **F2** cambia sin pulsar nada en el mando.
- `HYPER30X_MOUSE_SENS=1.5` y `HYPER30X_INVERT_Y=1` mandan sobre la
  sensibilidad y la inversión del lanzador.
- El juego sigue mostrando los iconos del mando de Xbox.
- **F1** abre la guía de Big Picture encima del juego y **F12** guarda una
  captura (se cambian en Big Picture → Ajustes → Mando).

## Rendimiento

- **Resolución**: el juego dibuja a 2/3 de su resolución de salida. Con la
  automática, una pantalla de 1280x720 ya no se dibuja a 3840x2160 para luego
  encogerse: unas 9 veces menos píxeles. `HYPER30X_OUTPUT=1920x1080` (u otra
  de 1280x720, 1664x936, 2560x1440, 3840x2160) la fija a mano.
- **Perfil rápido** (por defecto): los ajustes con los que se juega en la
  base (`HYPER30X_TEXTURE_NO_WAIT`, `HYPER30X_RELAY=2`, `HYPER30X_CARD_STEPS=2`
  y otros doce, ver [profile.rs](apps/hyper30x/src/profile.rs)) y sus vías más
  nuevas: `HYPER30X_THIN=1` (las llamadas de listas se apuntan y las ejecutan
  hilos nuestros), `HYPER30X_JOIN_PARTS=8` y `HYPER30X_UPLOAD_AHEAD=1`.
- **Perfil ultra**: el rápido y los parches del renderizador de la base
  (`HYPER30X_PORT_CONSTANTS`, `_DESCRIPTORS`, `_CBV`, `_GUARD` y `_JOURNAL`),
  que en su equipo bajan la calle de 57-75 ms por frame a unos 45. Están en
  pruebas: si ves fallos, vuelve al rápido.
- **Perfil seguro**: sin esas tres, y con `HYPER30X_UNDER_WIDE=0` y
  `HYPER30X_LAND_ECHO=0`. Es lo primero que probar si algo va mal. Elígelo en
  el lanzador, con `HYPER30X_PERFIL=seguro` o con `perfil = "seguro"` en
  `[rendimiento]`. Una variable que pongas tú manda sobre el perfil.
- **GPU**: se usa la de alto rendimiento con shader model 6.6 (en portátiles,
  la dedicada); `HYPER30X_D3D12_ADAPTER` elige otra por su número o parte de
  su nombre.

Otros interruptores:

| Variable | Qué hace |
|---|---|
| `HYPER30X_PORT_CONSTANTS=1`, `_DESCRIPTORS=1`, `_CBV=1`, `_GUARD=1`, `_JOURNAL=1` | parches del renderizador, apagados mientras se prueban (ver la tabla de Estado) |
| `--console series-s` | perfil Series S: salida 1080p, ~5 ms más rápido, imagen más suave |
| `HYPER30X_FRAME_INTERVAL_MS=16.667` | deja pasar de 30 fps (menús y vídeos a 60) |
| `HYPER30X_RENDER_SCALE=1.0` | escala de render del propio juego, de 0,5 a 1,0 (2/3 por defecto) |
| `HYPER30X_FSR_4K=quality` | FSR 4.1.2 a 3840x2160 (`balanced`, `performance`); necesita `[paths].fidelityfx_dir` con el `amd_fidelityfx_upscaler_dx12.dll` firmado de AMD |
| `HYPER30X_BVH_BUILDER=1` | luz indirecta con trazado de rayos: interiores iluminados, un tercio más lento |
| `HYPER30X_TEXTURE_STORE=1` | texturas convertidas guardadas entre partidas |
| `HYPER30X_PANEL=1` | panel en pantalla con fps, GPU, VRAM, CPU y RAM |

Cada interruptor `HYPER30X_*` se describe en un comentario donde se lee. Las
mediciones y sus razones están en [docs/findings.md](docs/findings.md).

## Línea de comandos

```
Hyper30X run <exe> [--execute] [--console series-x|series-s] [-- <argumentos del título>]
Hyper30X prepare <exe>          # shaders + pipelines antes de jugar
Hyper30X --setup                # el setup (o el exe con "Setup" en su nombre)
Hyper30X afmf [--on|--off]      # AMD Fluid Motion Frames en el driver
Hyper30X shaders [rutas...]     # todos los shaders a la caché
Hyper30X warm [--used]          # pipelines por adelantado (los que usaste)
Hyper30X config
Hyper30X inspect <exe|dll> [--imports] [--exports]
Hyper30X census [rutas...] [--missing] [--strict]
Hyper30X translate [rutas...] [--validate] [--pipelines] [--list] [--jobs N]
```

## Depuración

La versión release lleva los diagnósticos (la característica `diagnostics`,
por defecto desde la 0.5.0): con ellos un cierre de la GPU deja en
`crashes.log` la lista y el comando en que se paró y la dirección que falló
(`HYPER30X_D3D12_DRED=light`, lo pone el perfil). Sin ellos:

```powershell
cargo build --release -p hyper30x --no-default-features
cargo build --profile diag -p hyper30x   # target\diag\Hyper30X.exe, con más símbolos
```

| Variable | Efecto |
|----------|--------|
| `HYPER30X_LOG=<destino>=debug,...` | salida debug y trace |
| `HYPER30X_STACKS=20,60` | la pila de cada hilo en esos segundos |
| `HYPER30X_WATCH=<rva>,...` | registra un u32 del título cuando cambia |
| `HYPER30X_KEYS=30:Enter,35:X` | pulsa teclas en esos segundos, con o sin foco |
| `HYPER30X_CAPTURE=<dir>` | guarda frames presentados |
| `HYPER30X_D3D12_DEBUG=1` | capa de depuración del host (`HYPER30X_D3D12_GBV=1`: validación en GPU) |
| `HYPER30X_D3D12_DRED=1` | ante un fallo de GPU, la asignación afectada y los comandos en vuelo |
| `HYPER30X_PIPELINE_WAIT_MS=24` | baja la espera por frame de los pipelines en segundo plano |
| `HYPER30X_GPU_TIMING=1` | cada lista de un envío se ejecuta y se mide por separado |
| `HYPER30X_D3D12_WARP=1` | dispositivo en el adaptador de software (lento) |

Grabar y reproducir un frame: [docs/replay.md](docs/replay.md). Cada
compilación añade los fallos y los errores de GPU a `crashes.log`, en la
carpeta de datos.

## Créditos

Hyper30X es una versión modificada de software libre, hecha de trabajo de
mucha gente. La licencia GPL obliga a conservar estos avisos, y el historial de
git conserva el orden de los cambios, sus autores y sus fechas.

- **[VIctory](https://github.com/Marvisak/VIctory)**, de Marvisak y sus
  colaboradores: el cargador, los servicios del sistema, el back end de
  Direct3D 12 y el recompilador de shaders.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**: el fork
  del que parten los siguientes, con los pull requests que reúne.
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**:
  el renderizador portado (parches 1-7), las llamadas de listas en hilos
  propios, los envíos preparados aparte y la grabación y repetición de frames.
- **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**:
  la base de Hyper30X 0.4.0 (rama `a-publier`): arreglos para RX 9070 XT, el
  panel, las texturas subidas en el preludio de cada envío y el puente de FSR
  4.1.2; la idea de la luz ambiente y los hilos de pipelines, con trabajo de
  romainhedouin.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: arreglos de trazado
  de rayos, gradientes de cubos, texturas dispersas y el perfil del título con
  el puente de FidelityFX para PC.
- **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**.
- **[myokex/victory-amd](https://github.com/myokex/victory-amd)**: la
  protección sobre cada vista de una página (con Spexivus, joroyt y
  tightfall) y las lecturas en memoria del título de Joshua Odom.
- **Geckomacabre** y **cxy0072019-sketch**: la lectura de texturas de vuelta.
- Motores de la pestaña **Motor**, repartidos con su licencia (GPL-3.0) en
  `motores\`. Hyper AMD y Hyper NVIDIA llevan cambios, con sus autores y sus
  fechas en el historial de las ramas `motor/hyper-amd` y
  `motor/hyper-nvidia`; los demás, ninguno:
  - **[larpcity/larp](https://github.com/larpcity/larp)**, de LarpCity y sus
    colaboradores: la base de Hyper AMD (1.3.1 para AMD) y las mejoras
    posteriores que llevan los dos Hyper; y sus 1.3.1 tal cual.
  - **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** 0.6.3, de skuza,
    nacido de larp: la base de Hyper NVIDIA; y tal cual.
  - **[Androtim/MiniXS](https://github.com/Androtim/MiniXS)** 2.1.2, de
    Androtim, nacido de larp.
  - **Belobug**, de [Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)
    (cd8dfc0); como su repositorio ya no está, su código va en la rama
    `motor/belobug` de este.
  - **[eikkapine/victory-amd](https://github.com/eikkapine/victory-amd)**
    (v2026.11.30.7), con los ajustes de su lanzador (`release/VIctory.ps1`).
  - **[TrustNo1/Darner](https://codefloe.com/TrustNo1/Darner)**
    (v2026.12.02.02), con su propio `play`; su código también va en la rama
    `motor/darner` de este, y sus créditos en `motores\darner\CREDITS.md`.
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**,
  la versión anterior de Darner: la idea de dejar fuera de NVIDIA los parches
  que leen a través del bus (ffe92c57) es suya.
- Los sonidos de Big Picture, en la carpeta `sonidos\` junto al exe: los de
  *[Interface Sounds](https://kenney.nl/assets/interface-sounds)*, de
  [Kenney](https://www.kenney.nl) (CC0, dominio público); `sonidos\LICENCIA.txt`
  dice de qué archivo del pack sale cada uno.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only) se leyó para ver cómo
  se comporta el mismo título en otra capa; no hay código suyo aquí.
- Desarrollado con [Claude Code](https://claude.com/claude-code).

## Licencia

GPL-3.0-or-later. Ver [LICENSE](LICENSE); el único archivo que no cubre se
nombra en [docs/asset-policy.md](docs/asset-policy.md).
