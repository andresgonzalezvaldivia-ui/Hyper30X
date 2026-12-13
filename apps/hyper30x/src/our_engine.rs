//! How far Hyper30X's own engines have come, for the Nuestro motor page: what
//! works, what is being tried and what is missing, each as it was checked
//! (docs/rendimiento.md has the trials). It is a list and not a score: the
//! scores of PortWatch (`crate::portwatch`) are the players', and none has
//! tried Hyper30X there yet.

/// How a thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It was seen working.
    Done,
    /// It is made, and not sure yet.
    Trying,
    Missing,
}

pub struct Item {
    pub name: &'static str,
    pub detail: &'static str,
    pub state: State,
}

pub struct Group {
    pub name: &'static str,
    pub items: &'static [Item],
}

const fn done(name: &'static str, detail: &'static str) -> Item {
    let state = State::Done;
    Item {
        name,
        detail,
        state,
    }
}

const fn trying(name: &'static str, detail: &'static str) -> Item {
    let state = State::Trying;
    Item {
        name,
        detail,
        state,
    }
}

const fn missing(name: &'static str, detail: &'static str) -> Item {
    let state = State::Missing;
    Item {
        name,
        detail,
        state,
    }
}

/// Everything, the engine first. Its first five are the steps every port is
/// followed by.
pub const GROUPS: [Group; 3] = [
    Group {
        name: "Hyper AMD",
        items: &[
            done("Arranca", "El programa del juego corre."),
            done("Primera imagen", "Los logos y la pantalla de carga."),
            done("Menú", "Se llega y responde."),
            done("En el mundo", "La partida carga y la ciudad se dibuja."),
            done(
                "Jugable",
                "Nueve minutos andando por la ciudad, en una RX 6950 XT.",
            ),
            done("30 FPS en la calle", "32 de mediana, en Series S a 1080p."),
            done(
                "Fluido",
                "Sin Hilos extra, un frame igual que el siguiente.",
            ),
            trying("Hilos extra", "De 34 a 39 FPS, pero a veces a tirones."),
            trying(
                "Que la gráfica no se cuelgue",
                "Pasó una vez en las pruebas. No se ha repetido y no sabemos por qué fue.",
            ),
            missing("Series X a 30 FPS", "Sin medir todavía."),
            missing(
                "La historia entera",
                "Nadie la ha terminado con este motor.",
            ),
        ],
    },
    Group {
        name: "Hyper NVIDIA",
        items: &[
            done("Compilado", "Arranca su programa y pasa sus pruebas."),
            missing(
                "Jugar en una GeForce",
                "Aún no lo hemos probado en ninguna.",
            ),
        ],
    },
    Group {
        name: "El lanzador",
        items: &[
            done(
                "Big Picture",
                "Todo con el mando, también encima del juego.",
            ),
            done("Diez motores", "Se cambia de uno a otro en Motor."),
            done(
                "Descargar mods",
                "Bajan de la página de su autor y se instalan solos.",
            ),
            trying(
                "Jugar con mods",
                "Se cargan varios a la vez; falta probarlos jugando.",
            ),
            trying("Cooperativo de 4", "Con su propio botón; falta probarlo."),
            trying("Entrar con Discord o Google", "Hecho; falta encenderlo."),
        ],
    },
];

/// How many things there are in each [`State`], in its order.
pub fn counts() -> [usize; 3] {
    let all = || GROUPS.iter().flat_map(|group| group.items);
    [State::Done, State::Trying, State::Missing]
        .map(|state| all().filter(|item| item.state == state).count())
}

/// Frames a second in one spot of the city, the same for all: a Ryzen 9
/// 5950X with an RX 6950 XT and 32 GB, Series S at 1080p, without a cap.
pub struct Measure {
    pub name: &'static str,
    /// The slowest and the fastest start, each one's median.
    pub fps: (f32, f32),
    pub ours: bool,
}

pub const MEASURED: [Measure; 3] = [
    Measure {
        name: "Hyper AMD con Hilos extra",
        fps: (34.0, 39.0),
        ours: true,
    },
    Measure {
        name: "Hyper AMD",
        fps: (32.0, 32.0),
        ours: true,
    },
    Measure {
        name: "larp 1.3.1, del que nace",
        fps: (27.0, 27.0),
        ours: false,
    },
];

/// The engine each of ours starts from, and its source: how PortWatch finds
/// its place in the race.
pub struct Base {
    pub ours: &'static str,
    pub from: &'static str,
    pub repo: &'static str,
}

pub const BASES: [Base; 2] = [
    Base {
        ours: "Hyper AMD",
        from: "larp, de LarpCity",
        repo: "larpcity/larp",
    },
    Base {
        ours: "Hyper NVIDIA",
        from: "vodka, de skuza",
        repo: "skuza-oss/vodka",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_counts_once() {
        let total: usize = GROUPS.iter().map(|group| group.items.len()).sum();
        assert_eq!(counts().iter().sum::<usize>(), total);
        assert!(counts().iter().all(|count| *count > 0));
    }

    /// The engine is told by the steps the site follows every port by.
    #[test]
    fn the_first_things_are_the_steps() {
        let steps = &crate::portwatch::STEPS[1..6];
        for (item, (name, _)) in GROUPS[0].items.iter().zip(steps) {
            assert_eq!(item.name, *name);
        }
    }

    #[test]
    fn what_is_measured_goes_from_the_fastest_down() {
        assert!(MEASURED.windows(2).all(|two| two[0].fps.0 > two[1].fps.0));
        assert!(MEASURED.iter().all(|one| one.fps.0 <= one.fps.1));
    }

    /// Nothing is told without its English.
    #[test]
    fn it_is_told_in_english_too() {
        use crate::gui::i18n::english;
        let items = GROUPS.iter().flat_map(|group| group.items);
        let texts = items.flat_map(|item| [item.name, item.detail]);
        let names = MEASURED.iter().map(|one| one.name);
        let names = names.chain(BASES.iter().map(|base| base.from));
        let same = ["Hyper AMD", "Big Picture"];
        for text in texts.chain(names).filter(|text| !same.contains(text)) {
            assert!(english(text).is_some(), "{text}");
        }
    }
}
