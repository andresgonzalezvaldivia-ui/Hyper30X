# El cierre al empezar la partida (0x887A0005)

Investigado el 2026-11-26 y 27 en un PC con Ryzen 9 5950X, 32 GB de RAM,
Radeon RX 6950 XT (16 GB, driver 32.0.21045.16010, octubre de 2026), Windows
11 y pantalla de 1280x960. Versión con diagnósticos (`HYPER30X_D3D12_DRED=light`).

## Qué pasa

El juego carga bien (logos, menús, pantallas de carga a 30 fps) y se cierra
en los primeros segundos de la partida, entre 260 y 530 s después de arrancar:
de 3 a 13 draws por frame se pasa a más de 3.000, con frames de 1 a 4 s, y el
proceso crece de unos 10 a 17-18 GB en pocos segundos. El código de salida es
0x887A0005 (dispositivo eliminado) y el motivo que da Direct3D es 0x887A0007,
`DXGI_ERROR_DEVICE_RESET`.

## Lo que lo arregla (0.5.1)

El modo de poca memoria, que el lanzador enciende solo con menos de 64 GB de
RAM (`LOW_MEMORY` en `apps/hyper30x/src/profile.rs`):

| Interruptor | Qué hace |
|---|---|
| `HYPER30X_RESIDENCY=1` | los presupuestos del fork afinado en PCs de 32 GB (codec-d/cool_fox): con poca RAM libre suelta la memoria ociosa y frena la precarga de texturas |
| `HYPER30X_BURY_LAG=4` | una lista que ya corrió se recicla 4 envíos después, no 64 |
| `HYPER30X_LATE_WAIT_LISTS=64` | 64 listas en el aire como mucho, no 256 |
| `HYPER30X_WINDOW_KB=256` y `HYPER30X_WINDOW_TAILS=1` | las ventanas de la memoria del juego que lee la GPU, en trozos de 256 KiB desde lo que se lee y no de 4 MiB enteros |

Con los cinco, el perfil rápido a 1920x1080 pasó del inicio de la partida y
jugó tres minutos (de 2.000 a 4.400 draws por frame) hasta que se cerró la
ventana a mano, donde con los ajustes de la base se caía la GPU en segundos
todas las veces. Va lento (de 0,5 a 20 fps al empezar), con 22 GB privados y
1,4-3 GB de RAM libres: falta ver cuáles de los cinco hacen falta y bajar el
resto. Solo `HYPER30X_RESIDENCY=1` no basta: se cerró a los 377 s. Tampoco el modo
sin el tope de listas y el reciclado (`HYPER30X_LATE_WAIT_LISTS=256`,
`HYPER30X_BURY_LAG=16`, con las ventanas de 256 KiB): Series S a 1920x1080
se cerró a los 16 s de partida. El tope de 64 listas cuesta unos 5 ms por
frame esperando a la GPU (de ~95), el precio de no cerrarse.

Con el modo entero, Series S a 1920x1080 sin trazado de rayos (0.6.1) jugó
cuatro minutos: mediana de 96 ms por frame (unos 10 fps), el 10 % más lento
por encima de 374 ms y un 16 % de frames de más de 250 ms, frente a 101 ms,
567 ms y 29 % con Series X. El cuello es el procesador: de 94 ms por frame,
78 son de preparar en la CPU (32 copiando 111 MB) y 42 de copiar de vuelta
48 MB; la GPU trabaja 5. Con trazado de rayos la mediana sube a 128 ms (la
GPU, a 28 ms por frame): un tercio más lento, como dicen los autores de la
base.

Lo que crece de golpe al empezar la partida, en 7 s (registro de memoria de
la versión con diagnósticos, cada 5 s): unas 350-500 listas de comandos
nuevas, con 1.100-1.700 vivas a la vez (unos 6,5 MB de memoria privada cada
una al crearlas), y unos 4.000 buffers compartidos con la GPU (2,8 GB),
la mayoría ventanas de 4 MiB de la memoria del juego.

## Lo que se sabe

- **Windows reinició la GPU por un TDR que no fue nuestro.** Con la capa de
  depuración de D3D12 (`HYPER30X_D3D12_DEBUG=1`) el motivo dice: «The hardware
  took an unreasonable amount of time to execute a command on a different
  Device Context, or the hardware crashed/hung. As a result, the TDR [...] has
  been triggered. The current Device Context was NOT executing commands when
  the hang occurred.»
- **Ninguna lista nuestra estaba en la GPU**: las migas de pan de DRED vienen
  vacías y no hay dirección de fallo de página. El hilo que envía estaba
  preparando el siguiente envío (26-47 listas) o entre dos envíos.
- **No es que se acabe la RAM, sino el golpe de memoria.** La capa de
  depuración dice además «Kernel memory failure», y en la prueba con el perfil
  Series S quedaban 4,6-6,4 GB de RAM disponibles al cerrarse (con el modo de
  poca memoria jugó con solo 1,4-3 GB libres); la memoria de vídeo nunca pasó
  de 6,3 de 15,5 GB.
- Windows no apunta un evento 4101 (TDR del adaptador entero) ni un
  LiveKernelEvent: fue un reinicio de un motor de la GPU.
- El mismo PC se apagó de golpe cuatro veces: el 2026-11-24, dos el
  2026-11-26 (16:31 y 18:43) y el 2026-11-27 hacia las 14:09. El último fue
  sin que el emulador escribiera nada en sus carpetas desde las 7:40. Windows
  lo apunta como Kernel-Power 41 sin código de pantalla azul, sin errores de
  hardware (WHEA) y sin volcado (`MEMORY.DMP` no existe y `Minidump` está
  vacío). El compilador de shaders de AMD (`amdxc64.dll`) se cayó además tres
  veces con la versión anterior del emulador.
- El equipo: placa ASUS ROG Crosshair VIII Formula con BIOS 3801 (julio de
  2021), RAM G.Skill DDR4-4000 (2 × 16 GB) a 2133 MHz (el perfil DOCP/XMP
  está apagado, así que la RAM no va forzada) y AMD Software 26.10.1, sin el
  ajuste automático de la GPU activo (`PP_AutoODActive = 0`) y con Radeon
  Anti-Lag encendido. El archivo de paginación solo está en D:.

## Pruebas

| Prueba | Resultado |
|---|---|
| Salida 1280x720, perfil rápido, 16 hilos de pipelines (la del lanzador 0.4.0) | se cierra a los 261 s |
| Igual con 4 hilos de pipelines (`HYPER30X_PIPELINE_WORKERS=4`) | se cierra a los 307 s, sin ningún pipeline compilándose |
| Salida 1920x1080 (la menor que probaron los autores de la base) | se cierra a los 315 s |
| 1920x1080, perfil seguro, sin la cola que mantiene despierta la GPU (`HYPER30X_CARD_AWAKE=0`) ni la cola de copia del relevo (`HYPER30X_RELAY_COPY=0`) | se cierra a los 385 s |
| Rápido a 1920x1080 con la capa de depuración | se cierra a los 430 s: TDR de otro contexto |
| Perfil Series S, 64 listas en vuelo (`HYPER30X_LATE_WAIT_LISTS=64`), sin listas ociosas (`HYPER30X_LIST_POOL=0`) | aguanta unos 20 s de partida y se cierra a los 532 s, con 5-6 GB de RAM libres |
| El usuario: perfil seguro, 3840x2160, pantalla completa | se cierra igual |
| Rápido a 1920x1080 con Wallpaper Engine en pausa (usaba el decodificador de vídeo de la GPU al 48 %) | se cierra a los 275 s |
| El usuario, juego preparado: rápido, 3840x2160, Series S, más de 30 fps y trazado de rayos | se cierra a los 488 s, tras pasar de 10,7 a 18 GB en 10 s |
| Rápido a 1920x1080 con `HYPER30X_RESIDENCY=1` | se cierra a los 377 s |
| Rápido a 1920x1080 con el modo de poca memoria entero (los cinco interruptores) | **juega tres minutos** desde los 254 s, hasta que se cierra la ventana a mano |

Antes del modo de poca memoria no lo cambiaban la resolución, los hilos de
pipelines, el perfil, nuestras colas aparte de la de dibujo ni el fondo
animado. La planificación de GPU
por hardware (HAGS) está apagada en esta tarjeta (el driver no la admite) y la
grabación de AMD (Instant Replay) también; DirectStorage se emula en la CPU.

## Si vuelve a pasar

Si con el modo de poca memoria la GPU se vuelve a caer, lo que queda está
fuera del emulador, en el sistema; lo decide el dueño del PC. Los dos
primeros son valores del registro de Windows: cada comando pide
el permiso de administrador él solo (Windows pregunta si permites los
cambios), y hace falta reiniciar después de aplicarlos y después de
deshacerlos. Una PowerShell normal no puede guardarlos: da el error «No se
permite el acceso al Registro solicitado».

1. Dar más tiempo a la GPU antes del TDR (si lo que tarda es lento pero no
   está colgado) y apagar los planos superpuestos de Windows (MPO), causa
   conocida de reinicios de la GPU con juegos en ventana o sin bordes:
   `TdrDelay = 10` y `TdrDdiDelay = 20` en
   `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers` y
   `OverlayTestMode = 5` en `HKLM\SOFTWARE\Microsoft\Windows\Dwm`.

   ```powershell
   Start-Process cmd -Verb RunAs -Wait -ArgumentList '/c reg add HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers /v TdrDelay /t REG_DWORD /d 10 /f && reg add HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers /v TdrDdiDelay /t REG_DWORD /d 20 /f && reg add HKLM\SOFTWARE\Microsoft\Windows\Dwm /v OverlayTestMode /t REG_DWORD /d 5 /f'
   ```

   Para deshacerlo:

   ```powershell
   Start-Process cmd -Verb RunAs -Wait -ArgumentList '/c reg delete HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers /v TdrDelay /f & reg delete HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers /v TdrDdiDelay /f & reg delete HKLM\SOFTWARE\Microsoft\Windows\Dwm /v OverlayTestMode /f'
   ```
2. Que Windows guarde el motivo del próximo apagón, con un archivo de volcado
   propio en D: (`DedicatedDumpFile`), ya que el de paginación no está en C:.
   Si fue una pantalla azul, el código sale después en el visor de eventos
   (evento 1001) y en `C:\Windows\Minidump`; si no sale nada, fue un corte de
   corriente o un cuelgue del hardware. Se deshace borrando los dos valores.

   ```powershell
   Start-Process cmd -Verb RunAs -Wait -ArgumentList '/c reg add HKLM\SYSTEM\CurrentControlSet\Control\CrashControl /v DedicatedDumpFile /t REG_SZ /d D:\volcado.sys /f && reg add HKLM\SYSTEM\CurrentControlSet\Control\CrashControl /v DumpFileSize /t REG_DWORD /d 1024 /f'
   ```
3. Quitar cualquier overclock o undervolt de la GPU (Adrenalin, Ajuste) y del
   procesador (PBO o Curve Optimizer en la BIOS), y vigilar la fuente: las
   gráficas de esta gama tienen picos de consumo muy cortos y altos, y un
   apagón de golpe puede venir de la alimentación.
4. Actualizar la BIOS de la placa: la 3801 es de julio de 2021 y ASUS sacó
   después varias versiones con arreglos de estabilidad para los Ryzen 5000.
5. Pasar el diagnóstico de memoria de Windows (`mdsched.exe`: reinicia el PC y
   tarda unos 20 minutos); la RAM no se ha probado nunca.
6. Reinstalar el driver de AMD limpio (o el anterior al de octubre de 2026), o
   capturar el cuelgue con Radeon GPU Detective de AMD, que dice qué cola y qué
   comando se colgaron aunque no sean nuestros.
7. Avisar a los autores de la base: lo prueban en RX 7900 XTX (RDNA 3) y
   RX 9070 XT (RDNA 4), no en RDNA 2.

Cuando el PC sea estable, encender el perfil DOCP de la RAM (es de 4000 MHz y
va a 2133) daría bastante velocidad al emulador, que depende mucho del
procesador.
