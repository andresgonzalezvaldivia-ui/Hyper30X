//! What each version brought, shown by the launcher (`Versiones`). The
//! newest comes first and is the version being built.

pub struct Release {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub notes: &'static [&'static str],
}

pub const RELEASES: &[Release] = &[
    Release {
        version: "1.5.0",
        date: "2026-12-12",
        title: "Los Hyper nuevos, mods, progreso y tu cuenta",
        notes: &[
            "Hyper AMD, nuevo: parte del larp 1.3.1 para AMD de LarpCity, con decenas de mejoras posteriores de sus autores y nuestras. Trae las teclas de PC de GTA V y carga los mods. Es el recomendado con una Radeon RX 6000 o más nueva.",
            "Medido en un Ryzen 9 5950X con una RX 6950 XT y 32 GB, Series S a 1080p sin límite de FPS, en la misma calle: 32 FPS con Hyper AMD, 27 con larp 1.3.1, y más parejos. Hilos extra, en Jugar, da de 34 a 39, pero a veces a tirones: va apagado.",
            "Si el driver de AMD pierde los shaders que tenía guardados (el disco de Windows lleno, o su caché borrada), Hyper AMD los rehace en la pantalla de inicio en vez de pararse dos segundos por cada uno jugando.",
            "Hyper NVIDIA, nuevo: parte del vodka 0.6.3 de skuza, con mejoras de larp que le faltaban. Necesita Direct3D 12 Agility, de Microsoft, que se descarga en Motor, en Componentes. Sin probar en una NVIDIA.",
            "El Hyper de antes sigue dentro del programa como Hyper clásico, con sus perfiles, Preparar y el modo de poca memoria. Los Hyper nuevos empiezan con una copia de la partida que tenías ahí, que no se toca; desde entonces cada motor guarda la suya.",
            "Los Hyper nuevos preparan el juego solos, en su pantalla de inicio: la primera vez puede tardar media hora; las siguientes, segundos. Una versión nueva de Hyper AMD ya no obliga a repetirlo si no cambia cómo se hacen los shaders.",
            "En Motor, también como sus autores los publican: larp 1.3.1 para AMD y para NVIDIA, MiniXS 2.1.2 (el que probar con 8 GB de VRAM o 16 GB de RAM) y vodka 0.6.3.",
            "Mods, nueva, en el escritorio y en Big Picture: Kerosene, VISE y Menyoo se descargan de la página de su autor, se comprueban y quedan instalados; se pueden usar varios a la vez y apagar o quitar cada uno.",
            "4PlayersCoop se juega con su propio botón, en Mods: trae su motor, así que ya no se elige en Motor.",
            "Un motor que falta o está dañado se dice antes de arrancar, no con un error de Windows.",
            "Progreso, nueva, en el escritorio y en Big Picture: cómo van los motores de PC según los jugadores que los prueban en portwatch-vi.xyz, al día cada 30 minutos.",
            "Nuestro motor, nueva: lo que ya funciona de Hyper30X, lo que está en pruebas, lo que falta y los FPS medidos. En Big Picture es la segunda pestaña de Progreso.",
            "Discord, arriba a la izquierda y en el inicio de Big Picture: abre el de Hyper30X en tu navegador.",
            "Cuenta: el lanzador ya sabe entrar con Discord o con Google (solo guardaría tu nombre y tu número de usuario, en tu PC), pero en este paquete todavía no lo pide.",
            "Darner, de TrustNo1, en Motor: el sucesor de VIctory-NVIDIA, para AMD y para NVIDIA (en una RX 6950 XT con 32 GB dio unos 17 FPS jugando). Ocupa el sitio de VIctory-NVIDIA: si lo tenías elegido, ahora arranca Darner. Su F1 sigue siendo su menú.",
        ],
    },
    Release {
        version: "1.3.0",
        date: "2026-12-02",
        title: "Gold Edition",
        notes: &[
            "La página del juego, nueva: A sobre un juego en Inicio, Mis juegos o Buscar abre su página, como en una consola. Su nombre y quién lo publica, su arte y tres tarjetas: Tus números (el tiempo jugado, las sesiones, la más larga y los hitos), Tus capturas (las cuatro últimas) y Listo para jugar (si está preparado, el motor, el rendimiento y la consola). Debajo, JUGAR, Preparar, los Logros y las Capturas de ese juego, Controles, Ajustes y Detalles (su carpeta, su ID, cuándo se añadió y se jugó, abrir la carpeta y quitarlo de la lista).",
            "Preparar con su terminal: al preparar un juego se abre encima una terminal con lo que va escribiendo la preparación, una barra que corre mientras se traducen los shaders y se llena con los pipelines, el paso y el tiempo. B la esconde y la preparación sigue; el botón Preparar y la tarjeta de Inicio muestran el porcentaje, y A la vuelve a abrir. Al terminar se queda en verde, o con el error en rojo, hasta que la cierras.",
            "La preparación dice en español su paso (1 de 2, los shaders; 2 de 2, los pipelines) y cómo va, en líneas que la terminal lee y que la consola clásica también muestra.",
            "Animaciones: el marco del foco ya no desaparece y aparece, viaja de un sitio a otro, también en la guía y en las preguntas; lo enfocado crece y se hunde al pulsar A; las páginas entran deslizándose (por la izquierda al volver), la guía entra por la izquierda y los avisos bajan desde arriba.",
            "Sonidos de la interfaz: al moverte, elegir, volver, abrir y cerrar la guía y jugar, y con los avisos, los hitos, las capturas, la preparación terminada y los errores, también encima del juego. Son del pack Interface Sounds de Kenney (CC0), en la carpeta sonidos junto al exe. Ajustes → Sonido los apaga y cambia su volumen (al 70 % de inicio).",
            "Ajustes → General → Al elegir un juego: abrir su página (lo nuevo) o jugar directo, como en la 1.2.0.",
            "Ajustes → Sistema dice la versión con su nombre, Gold Edition, en dorado.",
        ],
    },
    Release {
        version: "1.2.0",
        date: "2026-12-01",
        title: "Big Picture estilo consola",
        notes: &[
            "Big Picture, nuevo: un inicio como el de una consola, dibujado por Hyper30X (sin logos, iconos ni fuentes de Microsoft). Arriba tu perfil, los atajos y la hora; en medio la fila de juegos, cada uno con su logo y su arte de fondo; debajo Añadir juego, Personalizar inicio, Preparar y Controles y teclas.",
            "La guía, también encima del juego: con el botón central del mando, con F1 o, jugando, manteniendo Vista + Menú. Volver al juego, Inicio, Mis juegos, capturar, el contador de FPS, cerrar el juego (A dos veces) y los recientes; LB y RB cambian de pestaña. Mientras está abierta, el juego no recibe el mando ni las teclas.",
            "Páginas nuevas: Mis juegos (biblioteca, historial, añadir y administrar), Buscar con teclado en pantalla, Perfil (nombre, imagen y color; los juegos con Hyper ven tu nombre), Logros, Capturas y Ajustes por categorías.",
            "Hitos de Hyper30X en lugar de logros: seis por juego que suman 100 puntos (primera partida, juego preparado, primera captura, diez horas, maratón de tres horas seguidas y cincuenta horas), cada uno con su aviso.",
            "Capturas: F12 o la guía guardan la pantalla del juego en PNG, en capturas\\<juego> dentro de la carpeta de datos; se ven en Capturas y se borran a la papelera.",
            "Avisos arriba a la derecha: hitos, capturas, el mando conectado o desconectado y la batería baja.",
            "Lo de Big Picture va aparte, en consola.toml: el perfil, los juegos con su tiempo jugado, los hitos y las últimas 200 sesiones.",
            "Windows abre su Game Bar con el botón central: Ajustes → Mando lleva a apagarlo para que abra la guía.",
            "Con los motores de otros autores la guía se ve, pero el juego también recibe lo que pulses y no sabe tu nombre; el F1 de VIctory-NVIDIA sigue siendo su menú.",
        ],
    },
    Release {
        version: "1.1.0",
        date: "2026-11-30",
        title: "Motores, Config con idioma, contador de FPS y mando opcional",
        notes: &[
            "Motor, nueva: elige el emulador que corre el juego. Hyper AMD (el de siempre), Hyper NVIDIA (sin los parches que en NVIDIA leen la memoria a través del bus), Belobug (la base tal cual, su última versión, con su modo de poca memoria por debajo de 64 GB), victory-amd de eikkapine (ajustes según la VRAM y la RAM, desde 8 GB y 16 GB) y VIctory-NVIDIA de trustno1-coder (DLSS en GeForce; en una Radeon se cerró al empezar la partida). Cada uno guarda su caché y sus partidas en su carpeta.",
            "Probado en un Ryzen 9 5950X con una RX 6950 XT y 32 GB: Belobug llega a la partida a 14 FPS (sin su modo de poca memoria la GPU se cae al empezar, 0x887A0005), victory-amd arranca y traduce sus shaders, Hyper como siempre.",
            "Config, nueva: el idioma (español o inglés), abrir en Big Picture, el contador de FPS y el mando de Xbox.",
            "Hyper30X se abre en la ventana de escritorio, no en Big Picture (se puede volver a pedir en Config).",
            "Contador de FPS al empezar: FPS, ms por frame, GPU, VRAM, CPU y RAM arriba a la izquierda; F3 lo oculta y lo muestra.",
            "El mando de Xbox es opcional: apagado en Config, el juego solo atiende al teclado y al ratón.",
            "En tarjetas de 12 GB o menos (RX 7600, RX 6600...), los buffers del juego van a la VRAM como en Belobug, desde 16 MB: desde la 0.8.0 se ponían desde 64 KB en todas, lo medido en una de 16 GB.",
            "Estado del PC ya no avisa de la resolución en una pantalla de menos de 1920x1080 si ya está en Automática.",
        ],
    },
    Release {
        version: "1.0.0",
        date: "2026-11-30",
        title: "Ultra V2: las teclas como el mando de Xbox, y más estable",
        notes: &[
            "Teclas, nueva: el mando de Xbox dibujado, que ilumina el control que miras o cambias, y una fila por control (A, B, X, Y, gatillos, parachoques, cruceta, sticks, Vista y Menú) con sus teclas a pie, en vehículo y siempre. Una tecla repetida se marca y dice con qué control choca.",
            "La consola del juego muestra las teclas igual: por control del mando, las tuyas.",
            "Si el PC no llega al mínimo (32 GB de RAM, unos 10 GB en la tarjeta), Estado del PC lo dice y el informe de cierre también, para saber de un vistazo por qué se cierra en el PC de otro.",
            "Las partidas guardadas ya no fallan enteras si una versión vieja no se puede borrar (el antivirus o una copia de seguridad la tenían abierta): la más nueva vale igual y la vieja se borra después. Del fork de fxceless.",
            "Un pipeline que falla al construirse ya no deja esperando para siempre a quien lo pidió, y los dibujos de una entrega partida devuelven sus huecos de descriptores (con HYPER30X_CUT_WAITS=0 se acababan y se perdían dibujos). Del fork de fxceless.",
            "Estado del PC avisa si el setup cambió la memoria virtual y falta reiniciar Windows para que valga, y si la resolución elegida es más grande que la pantalla (cuesta FPS y no se ve mejor).",
            "Para ir fluido en un PC como el de pruebas (Ryzen 9 5950X, RX 6950 XT, 32 GB): reiniciar tras el setup, la RAM a su velocidad con D.O.C.P. (3600 con FCLK 1800), la resolución en Automática, AMD Fluid Motion Frames a pantalla completa, y Roblox o el navegador cerrados al jugar (con 1-2 GB libres el juego se para a ratos).",
            "Medido y descartado por ahora: ocho hilos para los refrescos en vez de seis (HYPER30X_WIDE_THREADS lo cambia) y las preguntas al write-watch repartidas en hilos: nada que saliera del ruido de la escena.",
            "Sin avisos de clippy: las comprobaciones de GitHub pueden salir en verde.",
        ],
    },
    Release {
        version: "0.9.0",
        date: "2026-11-27",
        title: "Setup, AMD Fluid Motion Frames y un 16 % más de FPS",
        notes: &[
            "Hyper30X Setup.exe prepara el PC para el juego, con la misma ventana que el lanzador: términos que aceptar, las mejoras recomendadas ya marcadas, y nada cambia sin dos permisos (el suyo y el de Windows). Guarda lo de antes y lo puede deshacer.",
            "AMD Fluid Motion Frames: el setup lo lee y lo enciende en el driver con ADLX, la biblioteca de AMD; Estado del PC dice si está encendido. Hyper30X afmf lo dice desde la consola.",
            "Más memoria: un archivo de paginación fijo de 1,5 veces la RAM en el disco con más sitio (48 GB con 32 GB de RAM). En partida quedaba menos de 1 GB por comprometer, y lo que el juego pedía mientras Windows agrandaba el automático fallaba.",
            "Al empezar la partida, el lanzador cierra los lanzadores de juegos que elijas en el setup (Steam, Epic Games, EA...) como con su X, y Wallpaper Engine se detiene y vuelve al terminar. Nunca fuerza ni desinstala nada.",
            "Si la RAM va a su velocidad base, el setup reinicia directo en la BIOS con los pasos para tu placa: en una ASUS ROG, D.O.C.P., y con un Ryzen 5000 y DDR4 de más de 3600, a 3600 con el FCLK a 1800. Es la mejora que más puede dar; la BIOS la cambias tú.",
            "Más hilos para el paso de ranuras y las copias de vuelta, según el procesador (8 en un 5950X). Medido en Series X a 1080p: de 12,7 a 15,2 FPS de media, de 12,2 a 14,2 en las escenas más pesadas, y sin frames de más de 250 ms.",
        ],
    },
    Release {
        version: "0.8.0",
        date: "2026-11-27",
        title: "Un 18 % más de FPS: los buffers pequeños en la GPU",
        notes: &[
            "Las copias de los buffers del juego de 64 KB y más van a la memoria de la GPU, no solo las de 4 MB y más: lo que escriben sus shaders lo busca la GPU y no la CPU. Medido (Ryzen 9 5950X, RX 6950 XT, Series X a 1080p, Ultra): la CPU prepara cada frame en 50 ms en vez de 65, de 10,8 a 12,7 FPS de media y de un 7 % a un 2 % de tirones de más de 250 ms.",
            "Desde la 0.6.0, en las escenas más pesadas: de 8,6 a 12,2 FPS (un 42 % más).",
            "Estado del PC dice a qué velocidad va la RAM y, si va a la base de su tipo (DDR4 a 2133-2400, DDR5 a 4800), que se active su perfil DOCP, XMP o EXPO en la BIOS: el emulador va limitado por la memoria.",
            "Con una Radeon, Estado del PC recuerda AMD Fluid Motion Frames (en AMD Software): el driver genera un frame entre cada dos y duplica los FPS que se ven.",
        ],
    },
    Release {
        version: "0.7.0",
        date: "2026-11-27",
        title: "Más FPS: Ultra, Series X y Ryzen de dos chiplets",
        notes: &[
            "Medido en partida (Ryzen 9 5950X, RX 6950 XT, 32 GB, Series X a 1080p): el perfil Ultra sube de 11,7 a 13 FPS de media, un 22 % en los frames más pesados, y baja los frames de más de 100 ms del 41 % al 14 %. Ahora es el recomendado.",
            "En los Ryzen de dos chiplets iguales (5900X, 5950X, 7950X, 9950X...) los hilos del emulador que se pasan el trabajo de cada frame van en el mismo chiplet: el 10 % más lento de los frames, de 175 a 144 ms.",
            "Los ajustes recomendados pasan a Series X: así el juego usa su propio escalador y no FidelityFX, que en las RX 6000 va por una vía de respaldo y emborrona al moverse.",
        ],
    },
    Release {
        version: "0.6.2",
        date: "2026-11-27",
        title: "Sin estelas al moverse",
        notes: &[
            "Desenfoque de movimiento apagado por defecto, y en los ajustes recomendados: con los FPS de un PC cada frame se mueve mucho y el del juego dejaba estelas detrás de todo lo que se movía.",
            "El lanzador lo escribe en los ajustes del propio juego (settings.xml en su almacenamiento) antes de arrancar; el original queda al lado, en settings.xml.original. En Pantalla se puede volver a encender.",
        ],
    },
    Release {
        version: "0.6.1",
        date: "2026-11-27",
        title: "Arranca siempre con Series S y ajustes recomendados",
        notes: &[
            "Con el perfil Series S la resolución queda en 1920x1080 como mucho: con más, el juego se cerraba a los segundos de arrancar (0xC0000005 o 0x80000003). La consola de verdad lo saca a 1080p.",
            "Ajustes recomendados para este PC: un botón en Jugar (y el recuadro Optimizar en Big Picture) pone el perfil rápido, la resolución de tu pantalla, Series S con menos de 64 GB y sin trazado de rayos.",
            "Medido en una RX 6950 XT con 32 GB: 96 ms por frame con los recomendados, 128 con trazado de rayos, y la mitad de tirones grandes que con Series X.",
            "Aviso cuando la resolución es mucho más grande que la pantalla: cuesta más y no se ve mejor.",
            "Comprobado que el modo de poca memoria necesita su tope de 64 listas: sin él vuelve el cierre al empezar la partida.",
        ],
    },
    Release {
        version: "0.6.0",
        date: "2026-11-27",
        title: "Big Picture y lanzador nuevo",
        notes: &[
            "Big Picture: el lanzador a pantalla completa para jugar con mando (A elige, B vuelve), con animación de entrada. Se abre así por defecto; Ajustes lo cambia.",
            "Al pulsar Jugar en Big Picture: «Iniciando juego…», «Entrando…» cuando sale la ventana del juego, y el juego. Arranca sin consola; su registro queda en ultima-partida.log junto a crashes.log.",
            "Al terminar el juego, Big Picture vuelve al frente con lo que pasó, y si se cerró, con el informe y el reintento en modo seguro.",
            "Ventana de escritorio rediseñada: más sobria, con la letra de Windows (Segoe UI), interruptores y secciones.",
            "Hyper30X.exe --big-picture o --escritorio abre esa cara sin mirar los ajustes.",
            "Mientras se prepara el juego, también desde otra ventana o una que se cerró, no deja jugar: jugar con la caché a medio escribir cerró el juego al arrancar (0xC0000005).",
        ],
    },
    Release {
        version: "0.5.1",
        date: "2026-11-27",
        title: "Ya no se cierra al empezar la partida",
        notes: &[
            "Modo de poca memoria, solo con menos de 64 GB de RAM: recicla antes las listas de comandos y copia de la memoria del juego solo lo que lee la GPU.",
            "Con él el juego pasa del inicio de la partida en una RX 6950 XT con 32 GB, donde antes la GPU se caía siempre (0x887A0005).",
            "HYPER30X_POCA_MEMORIA=0 lo apaga; =1 lo enciende también con más memoria.",
        ],
    },
    Release {
        version: "0.5.0",
        date: "2026-11-26",
        title: "Menos cierres y lanzador más completo",
        notes: &[
            "Si el juego se cierra, el informe del cierre se copia al portapapeles (código, GPU, ajustes y registro).",
            "Tras un cierre de la GPU, un botón lo vuelve a lanzar en el perfil seguro.",
            "Nuevo perfil Ultra: el rápido y los parches del renderizador de la base.",
            "Opciones avanzadas: más de 30 FPS, perfil Series S y trazado de rayos.",
            "Tarjeta «Estado del PC»: memoria, espacio en el disco del sistema y si el juego está preparado.",
            "Resolución automática de 1920x1080 como mínimo, la menor que prueban los autores de la base.",
            "Versión con diagnósticos: un cierre de la GPU dice en crashes.log qué comando lo provocó.",
            "Investigado el cierre 0x887A0005 al empezar la partida en RX 6950 XT: Windows reinicia la GPU (TDR) sin que el emulador tenga trabajo en ella; qué probar en docs/cierre-al-empezar.md.",
        ],
    },
    Release {
        version: "0.4.0",
        date: "2026-11-26",
        title: "Nueva base para AMD y arranque más rápido",
        notes: &[
            "Nueva base: el fork AMD de Belobug (renderizado portado, texturas sin parpadeo, FSR 4).",
            "Resolución automática: el juego dibuja a la de tu pantalla en vez de a 4K.",
            "Pantalla completa al jugar; F11 o Alt+Enter la cambian.",
            "El cursor se oculta dentro del juego; Ctrl derecho suelta y bloquea el ratón.",
            "Preparar el juego: traduce todos los shaders y crea los pipelines antes de jugar.",
            "Perfiles rápido y seguro con los ajustes con los que se juega en la base.",
        ],
    },
    Release {
        version: "0.3.0",
        date: "2026-11-26",
        title: "Lanzador con interfaz",
        notes: &[
            "Ventana de inicio: elegir el exe del juego, perfil, GPU y botón JUGAR.",
            "Solo acepta juegos de Xbox: el exe tiene que estar en el MicrosoftGame.config de su carpeta.",
            "El juego arranca en su propia consola Hyper30X con todo el registro.",
            "Editor de teclas: cambia cualquier tecla del esquema de GTA V, también botones del ratón.",
            "Sensibilidad e inversión del ratón desde el lanzador.",
            "Logo propio, también como icono del ejecutable.",
        ],
    },
    Release {
        version: "0.2.0",
        date: "2026-11-26",
        title: "Nombre propio y rendimiento",
        notes: &[
            "Todo el proyecto se llama Hyper30X: crates, interruptores, carpetas y textos.",
            "Usa la GPU dedicada (NVIDIA y AMD) en equipos con dos gráficas.",
            "Perfil rápido por defecto con las mejoras de velocidad medidas; perfil seguro opcional.",
            "Compilación con LTO completo y para CPUs x86-64-v3 (AVX2).",
            "Más teclas de GTA V: habilidad especial, radar, cámara cinemática, impulso.",
        ],
    },
    Release {
        version: "0.1.0",
        date: "2026-11-26",
        title: "Primera versión",
        notes: &[
            "Teclado y ratón con el esquema de GTA V en PC, a pie y en vehículo.",
            "Consola Hyper30X con todo el registro de la ejecución.",
            "Ventana para seleccionar el exe del juego.",
        ],
    },
];

#[cfg(test)]
mod tests {
    #[test]
    fn the_newest_release_is_this_build() {
        assert_eq!(super::RELEASES[0].version, env!("CARGO_PKG_VERSION"));
    }
}
