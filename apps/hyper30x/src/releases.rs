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
