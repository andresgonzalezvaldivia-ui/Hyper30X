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
