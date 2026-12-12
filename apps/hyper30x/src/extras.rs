//! What is not Hyper30X's and comes from its author's own page when the
//! player asks for it: the mods (the Mods page) and the files of Microsoft,
//! AMD and NVIDIA the engines can use (the Motor page). Each is one version,
//! known by its SHA-256 and looked at with these engines. Only the files
//! named here are taken out of it, and none of its own installers is run.
//!
//! What was put in is kept in a list beside it (`instalado\<id>.txt`), so
//! that taking it out takes that and no more: the settings the player
//! changed, what a mod saved and the player's other mods stay.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::engines::{self, Cards};
use crate::fetch::{self, Failed, Progress};
use crate::zip::{Broken, Zip};

/// A mod, or a kit of some maker's files.
pub struct Extra {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub author: &'static str,
    pub license: &'static str,
    /// Its author's page.
    pub page: &'static str,
    /// What it is, in Spanish (the launcher translates it).
    pub about: &'static str,
    /// The cards it is for.
    cards: Cards,
    /// The engine it is, if it is one: the Motor page starts it.
    pub engine: Option<&'static str>,
    pub sources: &'static [Source],
    /// What is changed in its files as they are put in.
    tunes: &'static [Tune],
    /// The programs that load by being there: with `.off` after their name
    /// they do not.
    switches: &'static [&'static str],
    /// The mods it crashes with: turning it on turns them off.
    pub clashes: &'static [&'static str],
}

/// A file of an author's page.
pub struct Source {
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    inside: Inside,
}

/// Where what it brings goes: names under the folder it is put in, `*/`
/// being the folder of each engine that loads mods.
enum Inside {
    /// The file itself, with this name.
    File(&'static str),
    Zip {
        /// What the names in it start with.
        top: &'static str,
        /// What is taken (a file, or a folder, ending in `/`) and where to.
        parts: &'static [(&'static str, &'static str)],
        /// What is left, of what `parts` takes: what starts like this.
        but: &'static [&'static str],
    },
}

/// A change to a text file of its as it is put in: `from` becomes `to`, for
/// a launcher in Spanish and in English. Nothing in `from`: a file of its
/// own with that text.
struct Tune {
    file: &'static str,
    from: &'static str,
    to: [&'static str; 2],
}

/// Why one could not be put in.
#[derive(Debug)]
pub enum Error {
    Fetch(Failed),
    Zip(Broken),
    Disk(io::Error),
}

impl From<Failed> for Error {
    fn from(error: Failed) -> Self {
        Error::Fetch(error)
    }
}

impl From<Broken> for Error {
    fn from(error: Broken) -> Self {
        Error::Zip(error)
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Disk(error)
    }
}

pub const MODS: &[Extra] = &[
    Extra {
        id: "kerosene",
        name: "Kerosene",
        version: "0.11.0-alpha",
        author: "ACDevkit",
        license: "MIT",
        page: "https://github.com/ACDevkit/Kerosene",
        about: "Menú para el modo historia, en español: personaje y ropa, coches, armas, policía, clima y teletransporte. Se abre con F4 o con RB + cruceta a la izquierda.",
        cards: Cards::Any,
        engine: None,
        sources: &[Source {
            url: "https://github.com/ACDevkit/Kerosene/releases/download/v0.11.0-alpha/Kerosene-0.11.0-alpha-larp.zip",
            size: 5_883_760,
            sha256: "62445e2197a55662655d963144290cd380a122e01d7e3689a072107523ceb257",
            inside: Inside::Zip {
                top: "",
                parts: &[
                    ("mods/ViceHook.dll", "mods/ViceHook.dll"),
                    ("mods/Kerosene.asi", "mods/Kerosene.asi"),
                    ("mods/Kerosene/", "mods/Kerosene/"),
                    ("licenses/", "mods/Kerosene/licenses/"),
                ],
                // Its own updater, which looks for other copies in the PC.
                but: &["mods/Kerosene/update.bat", "mods/Kerosene/updater/"],
            },
        }],
        tunes: &[Tune {
            file: "mods/Kerosene/settings.ini",
            from: "",
            to: ["language=es-MX\n", "language=en-US\n"],
        }],
        switches: &["mods/ViceHook.dll", "mods/Kerosene.asi"],
        clashes: &["vise"],
    },
    Extra {
        id: "menyoo",
        name: "Menyoo DX12",
        version: "4.1.2",
        author: "joeplenty",
        license: "Solo uso personal",
        page: "https://github.com/joeplenty/menyoo-dx12",
        about: "Menú de trucos con creador de escenas, scripts y cooperativo por internet con otros que lo tengan. Se abre con Supr o con RB + cruceta abajo (su tecla, F7, la usan los motores).",
        cards: Cards::Any,
        engine: None,
        sources: &[Source {
            url: "https://github.com/joeplenty/menyoo-dx12/releases/download/v4.1.2/Menyoo-DX12-v4.1.2-Windows-x64.zip",
            size: 21_398_851,
            sha256: "1237c805772b56f3b908639fd8084500b2fb50bf5f17e438350ba553b1187af7",
            inside: Inside::Zip {
                top: "Menyoo-DX12-v4.1.2-Windows-x64/",
                parts: &[
                    ("dxgi.dll", "mods/MenyooDX12.dll"),
                    ("menyooStuff/", "mods/menyooStuff/"),
                    ("LICENSE", "mods/menyooStuff/LICENSE.txt"),
                ],
                but: &[],
            },
        }],
        tunes: &[
            Tune {
                file: "mods/menyooStuff/menyooConfig.ini",
                from: "open_key = 118",
                to: [
                    "open_key = 46\nlanguage = es-ES",
                    "open_key = 46\nlanguage = en-US",
                ],
            },
            Tune {
                file: "mods/menyooStuff/menyooConfig.ini",
                from: "[controls]",
                to: [
                    "[ui]\nlanguage = es-ES\n\n[controls]",
                    "[ui]\nlanguage = en-US\n\n[controls]",
                ],
            },
        ],
        switches: &["mods/MenyooDX12.dll"],
        clashes: &["vise"],
    },
    Extra {
        id: "vise",
        name: "VISE",
        version: "0.4.0",
        author: "letilav0",
        license: "MIT",
        page: "https://github.com/letilav0/VISE",
        about: "Cargador de scripts (Luau y .asi) con su propio menú de trucos. Se abre con F4 o Insert. Choca con Kerosene y con Menyoo: al encender uno se apagan los otros.",
        cards: Cards::Any,
        engine: None,
        sources: &[Source {
            url: "https://github.com/letilav0/VISE/releases/download/v0.4.0/VISE-Runner-Bundle-0.4.0-windows-x64.zip",
            size: 4_385_860,
            sha256: "63ff34f61f2b126630fc43480197d867b86408a5a78d6c2753c1d1d8a7e20e6e",
            inside: Inside::Zip {
                top: "VISE-Runner-Bundle-0.4.0-windows-x64/",
                parts: &[("", "*/")],
                but: &["Install-VISE.cmd", "tools/"],
            },
        }],
        tunes: &[],
        switches: &["*/xinput1_4.dll"],
        clashes: &["kerosene", "menyoo"],
    },
    Extra {
        id: "coop",
        name: "4PlayersCoop",
        version: "1.0.0",
        author: "vyksav",
        license: "GPL-3.0",
        page: "https://github.com/vyksav/4PlayersCoop",
        about: "Hasta 4 jugadores en la misma pantalla, cada uno con su mando. Trae su propio motor (un larp anterior), que se elige en Motor; su menú se abre con F8 o RB + cruceta a la izquierda.",
        cards: Cards::Nvidia,
        engine: Some("coop"),
        sources: &[Source {
            url: "https://github.com/vyksav/4PlayersCoop/releases/download/v1.0.0/4PlayersCoop-v1.0-Release.zip",
            size: 7_602_358,
            sha256: "b5e856f71f276f67bab1482add2f449691a02cd49becbb84961dd038f38576bf",
            inside: Inside::Zip {
                top: "",
                parts: &[("", "coop/")],
                but: &["Play-Coop.cmd", "scripts/"],
            },
        }],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
    Extra {
        id: "coop-amd",
        name: "4PlayersCoop",
        version: "1.1.0-amd-test.1",
        author: "vyksav",
        license: "GPL-3.0",
        page: "https://github.com/vyksav/4PlayersCoop",
        about: "Hasta 4 jugadores en la misma pantalla, cada uno con su mando. Trae su propio motor, que se elige en Motor; su menú se abre con F8 o RB + cruceta a la izquierda. Es la versión de prueba para AMD: a un jugador con una RX 9070 XT se le quedó el PC en negro la primera vez que entró y tuvo que reiniciarlo; la segunda fue bien.",
        cards: Cards::Amd,
        engine: Some("coop"),
        sources: &[Source {
            url: "https://github.com/vyksav/4PlayersCoop/releases/download/v1.1.0-amd-test.1/4PlayersCoop-amd-4.6-test-Windows-x64.zip",
            size: 12_058_948,
            sha256: "b9438599fa71ac0fb31c90243178a033f110b50134cd06d08d69ab51a6314a05",
            inside: Inside::Zip {
                top: "",
                // Laid out as the other one: its program beside its shaders.
                parts: &[
                    ("bin/larp-coop-amd.exe", "coop/larp-coop.exe"),
                    (
                        "bin/shader-replace-coop-amd/",
                        "coop/shader-replace-coop-amd/",
                    ),
                    ("runtime-coop-amd/", "coop/runtime/"),
                    ("LICENSE", "coop/LICENSE"),
                    ("README.md", "coop/README.md"),
                    ("THIRD_PARTY_NOTICES.md", "coop/THIRD_PARTY_NOTICES.md"),
                    ("licenses/", "coop/licenses/"),
                ],
                but: &[],
            },
        }],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
];

/// What the engines can use of the makers of the cards, which is not free
/// to give away with them.
pub const KITS: &[Extra] = &[
    Extra {
        id: "dlss",
        name: "NVIDIA DLSS",
        version: "310.9.16",
        author: "NVIDIA",
        license: "NVIDIA",
        page: "https://github.com/NVIDIA/DLSS",
        about: "El escalado, los cuadros generados y la reconstrucción de rayos de NVIDIA. Solo para GeForce RTX.",
        cards: Cards::Nvidia,
        engine: None,
        sources: &[
            Source {
                url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlss.dll",
                size: 58_956_912,
                sha256: "d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e",
                inside: Inside::File("dlss/nvngx_dlss.dll"),
            },
            Source {
                url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlssd.dll",
                size: 48_343_664,
                sha256: "b49435ae346f227feafe7bbe937d88277ea0ee7323975ec06488f377fdb46cee",
                inside: Inside::File("dlss/nvngx_dlssd.dll"),
            },
            Source {
                url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlssg.dll",
                size: 7_506_544,
                sha256: "8d59d49b36410dd6b62fef2503a5871d347415bd85d943fa0848563a95dd50c7",
                inside: Inside::File("dlss/nvngx_dlssg.dll"),
            },
            Source {
                url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/LICENSE.txt",
                size: 26_620,
                sha256: "d4216e39ebef5f9b50a6712ebb37beeb5379862a67733a9999c651f21592aaf0",
                inside: Inside::File("dlss/LICENSE.txt"),
            },
        ],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
    Extra {
        id: "fsr",
        name: "AMD FSR",
        version: "2.4.0",
        author: "AMD",
        license: "AMD",
        page: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK",
        about: "El escalado y los cuadros generados de AMD: dibuja el juego más pequeño y lo amplía, para ganar FPS. Vale para cualquier tarjeta.",
        cards: Cards::Any,
        engine: None,
        sources: &[
            Source {
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_loader_dx12.dll",
                size: 39_184,
                sha256: "e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb",
                inside: Inside::File("fsr/amd_fidelityfx_loader_dx12.dll"),
            },
            Source {
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_upscaler_dx12.dll",
                size: 57_664_272,
                sha256: "aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace",
                inside: Inside::File("fsr/amd_fidelityfx_upscaler_dx12.dll"),
            },
            Source {
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_framegeneration_dx12.dll",
                size: 29_679_376,
                sha256: "e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6",
                inside: Inside::File("fsr/amd_fidelityfx_framegeneration_dx12.dll"),
            },
            Source {
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/docs/license.md",
                size: 65_770,
                sha256: "32357259b965d6a8001e9e508ba60eda6034027c5923a7d226ffbaff813c2bfb",
                inside: Inside::File("fsr/LICENSE.md"),
            },
        ],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
    Extra {
        id: "d3d12",
        name: "Direct3D 12 Agility",
        version: "1.620.2",
        author: "Microsoft",
        license: "Microsoft",
        page: "https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2",
        about: "El Direct3D 12 más nuevo, con el que sus autores prueban larp, MiniXS y vodka. vodka no arranca sin él.",
        cards: Cards::Any,
        engine: None,
        sources: &[Source {
            url: "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg",
            size: 35_006_223,
            sha256: "70489669c2bbeaf318b62d72b0ac3e753d521387bfc848c9763791c4e920bfcc",
            inside: Inside::Zip {
                top: "",
                parts: &[
                    ("build/native/bin/x64/D3D12Core.dll", "D3D12/D3D12Core.dll"),
                    ("LICENSE.txt", "D3D12/LICENSE.txt"),
                    ("LICENSE-CODE.txt", "D3D12/LICENSE-CODE.txt"),
                ],
                but: &[],
            },
        }],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
    Extra {
        id: "streamline",
        name: "NVIDIA Streamline",
        version: "2.14.16",
        author: "NVIDIA",
        license: "NVIDIA",
        page: "https://github.com/NVIDIA-RTX/Streamline",
        about: "Reflex y los cuadros generados de DLSS en MiniXS y vodka, con menos retraso. Solo para GeForce RTX 40 o más nueva.",
        cards: Cards::Nvidia,
        engine: None,
        sources: &[Source {
            url: "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip",
            size: 276_016_170,
            sha256: "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b",
            inside: Inside::Zip {
                top: "",
                parts: &[
                    ("bin/x64/sl.interposer.dll", "streamline/sl.interposer.dll"),
                    ("bin/x64/sl.common.dll", "streamline/sl.common.dll"),
                    ("bin/x64/sl.dlss_g.dll", "streamline/sl.dlss_g.dll"),
                    ("bin/x64/sl.reflex.dll", "streamline/sl.reflex.dll"),
                    ("bin/x64/sl.pcl.dll", "streamline/sl.pcl.dll"),
                    ("bin/x64/nvngx_dlssg.dll", "streamline/nvngx_dlssg.dll"),
                    ("license.txt", "streamline/license.txt"),
                    ("3rd-party-licenses.md", "streamline/3rd-party-licenses.md"),
                    (
                        "bin/x64/nvngx_dlss.license.txt",
                        "streamline/nvngx_dlss.license.txt",
                    ),
                    (
                        "bin/x64/reflex.license.txt",
                        "streamline/reflex.license.txt",
                    ),
                ],
                but: &[],
            },
        }],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
    Extra {
        id: "xess",
        name: "Intel XeSS",
        version: "3.0.2",
        author: "Intel",
        license: "Intel",
        page: "https://github.com/intel/xess",
        about: "El escalado y los cuadros generados de Intel, que también van en AMD. Los usan MiniXS y vodka.",
        cards: Cards::Any,
        engine: None,
        sources: &[Source {
            url: "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip",
            size: 76_839_749,
            sha256: "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990",
            inside: Inside::Zip {
                top: "",
                parts: &[
                    ("bin/libxess.dll", "xess/libxess.dll"),
                    ("bin/libxess_fg.dll", "xess/libxess_fg.dll"),
                    ("bin/libxell.dll", "xess/libxell.dll"),
                    ("LICENSE.txt", "xess/LICENSE.txt"),
                ],
                but: &[],
            },
        }],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
    Extra {
        id: "sdl3",
        name: "SDL3",
        version: "3.4.20",
        author: "Sam Lantinga",
        license: "zlib",
        page: "https://github.com/libsdl-org/SDL",
        about: "Para jugar con mandos de PlayStation y de Switch en larp, MiniXS y vodka.",
        cards: Cards::Any,
        engine: None,
        sources: &[Source {
            url: "https://github.com/libsdl-org/SDL/releases/download/release-3.4.20/SDL3-3.4.20-win32-x64.zip",
            size: 1_166_032,
            sha256: "368bed8b24e44ad9ea372990814f2343fcfb9e468abb7f8f4a3bc146c7304752",
            inside: Inside::Zip {
                top: "",
                parts: &[
                    ("SDL3.dll", "sdl3/SDL3.dll"),
                    ("LICENSE.txt", "sdl3/LICENSE.txt"),
                ],
                but: &[],
            },
        }],
        tunes: &[],
        switches: &[],
        clashes: &[],
    },
];

/// The one named `id`.
pub fn by_id(id: &str) -> Option<&'static Extra> {
    MODS.iter().chain(KITS).find(|extra| extra.id == id)
}

/// The ones of `list` for the PC's card.
pub fn offered(
    list: &'static [Extra],
    vendor: Option<u32>,
) -> impl Iterator<Item = &'static Extra> {
    let card = engines::cards_of(vendor);
    list.iter()
        .filter(move |extra| extra.cards == Cards::Any || extra.cards == card)
}

impl Source {
    /// Its name as it is downloaded.
    pub fn file_name(&self) -> &'static str {
        self.url.rsplit('/').next().unwrap_or(self.url)
    }
}

impl Extra {
    /// Whether it can be here and not load.
    pub fn has_switch(&self) -> bool {
        !self.switches.is_empty()
    }

    /// What it is to download.
    pub fn size(&self) -> u64 {
        self.sources.iter().map(|source| source.size).sum()
    }
}

/// How one that is in is.
#[derive(Clone)]
pub struct Installed {
    pub version: String,
    /// It loads with the game.
    pub on: bool,
    /// It is the version named here, and in every engine it goes into.
    pub current: bool,
}

/// Takes the files of `extra` off its author's page to `folder`; where they
/// are. The ones already there stay.
pub fn download(extra: &Extra, folder: &Path, progress: &Progress) -> Result<Vec<PathBuf>, Failed> {
    extra
        .sources
        .iter()
        .map(|source| {
            let target = folder.join(source.file_name());
            fetch::fetch(source.url, source.sha256, &target, progress)?;
            Ok(target)
        })
        .collect()
}

/// Whether `extra` is in `base`, whole, and how.
pub fn installed(extra: &Extra, base: &Path) -> Option<Installed> {
    let list = List::read(extra, base)?;
    let mut programs = list.files.keys().filter(|name| program(name));
    let here = |name: &String| base.join(name).is_file() || off(base, name).is_file();
    if list.version == UNFINISHED || !programs.all(here) {
        return None;
    }
    let on =
        extra.switches.is_empty() || list.switches(extra).any(|name| base.join(name).is_file());
    let everywhere = extra
        .switches
        .iter()
        .flat_map(|name| each(name, base))
        .all(|name| here(&name));
    let current = everywhere && list.version == extra.version;
    Some(Installed {
        version: list.version,
        on,
        current,
    })
}

/// The files `name` stands for: `*/` is the folder of each engine in `base`
/// that loads mods.
fn each(name: &str, base: &Path) -> Vec<String> {
    let Some(rest) = name.strip_prefix("*/") else {
        return vec![name.to_owned()];
    };
    let modded = engines::ENGINES
        .iter()
        .filter(|e| e.mods && base.join(e.id).is_dir());
    modded
        .map(|engine| format!("{}/{rest}", engine.id))
        .collect()
}

/// Puts `extra`, downloaded to `files` (in the order of its sources), in
/// `base`, over the version there if there is one, and turns it on (one
/// that was off stays off). A file the player changed stays as it is.
pub fn install(extra: &Extra, files: &[PathBuf], base: &Path, spanish: bool) -> Result<(), Error> {
    let pieces = pieces(extra, files, base, spanish)?;
    let before = List::read(extra, base).unwrap_or_default();
    let stays_off = installed(extra, base).is_some_and(|state| !state.on);
    let mut after = List {
        version: UNFINISHED.to_owned(),
        files: before.files.clone(),
    };
    for piece in &pieces {
        let mark = mark(&piece.bytes);
        after
            .files
            .extend(piece.to.iter().map(|name| (name.clone(), mark.clone())));
    }
    // First, of all there may be: stopped half way, it can be gone on with.
    after.write(extra, base)?;
    for piece in &pieces {
        for name in &piece.to {
            let loads = extra.switches.iter().any(|switch| is(switch, name));
            let path = if stays_off && loads {
                off(base, name)
            } else {
                base.join(name)
            };
            put(&path, &piece.bytes, program(name), before.files.get(name))?;
        }
    }
    let new = |name: &String| pieces.iter().any(|piece| piece.to.contains(name));
    for (name, mark) in before.files.iter().filter(|(name, _)| !new(name)) {
        take(base, name, mark)?;
        after.files.remove(name);
    }
    after.version = extra.version.to_owned();
    after.write(extra, base)?;
    if !stays_off {
        turn_clashes_off(extra, base)?;
    }
    Ok(())
}

/// Takes `extra` out of `base`: what was put in, but for what the player
/// changed (a program goes all the same: it would still load).
pub fn remove(extra: &Extra, base: &Path) -> io::Result<()> {
    let Some(list) = List::read(extra, base) else {
        return Ok(());
    };
    for (name, mark) in &list.files {
        take(base, name, mark)?;
    }
    let path = List::path(extra, base);
    fs::remove_file(&path)?;
    prune(&path, base);
    Ok(())
}

/// Turns `extra` on or off. On, the ones it crashes with go off.
pub fn turn(extra: &Extra, on: bool, base: &Path) -> io::Result<()> {
    if on {
        turn_clashes_off(extra, base)?;
    }
    let Some(list) = List::read(extra, base) else {
        return Ok(());
    };
    for name in list.switches(extra) {
        let (live, off) = (base.join(name), off(base, name));
        let (from, to) = if on { (off, live) } else { (live, off) };
        if from.is_file() {
            if on {
                put_aside(&to)?;
            }
            fs::rename(from, to)?;
        }
    }
    Ok(())
}

fn turn_clashes_off(extra: &Extra, base: &Path) -> io::Result<()> {
    extra
        .clashes
        .iter()
        .filter_map(|id| by_id(id))
        .try_for_each(|other| turn(other, false, base))
}

/// What is to be put in: bytes, and the names they go to.
struct Piece {
    to: Vec<String>,
    bytes: Vec<u8>,
}

/// Every piece of `extra`, from its `files`. One that lacks a part it
/// should have is not what it is taken for: nothing of it is.
fn pieces(
    extra: &Extra,
    files: &[PathBuf],
    base: &Path,
    spanish: bool,
) -> Result<Vec<Piece>, Error> {
    let mut pieces = Vec::new();
    for (source, file) in extra.sources.iter().zip(files) {
        match source.inside {
            Inside::File(to) => pieces.push(Piece {
                to: each(to, base),
                bytes: fs::read(file)?,
            }),
            Inside::Zip { top, parts, but } => {
                let mut zip = Zip::open(File::open(file)?)?;
                let mut missing: Vec<&str> = parts.iter().map(|(from, _)| *from).collect();
                for entry in zip.files().to_vec() {
                    let Some(name) = entry.name.strip_prefix(top) else {
                        continue;
                    };
                    if but.iter().any(|left| name.starts_with(left)) {
                        continue;
                    }
                    let Some((from, to)) = parts.iter().find_map(|(from, to)| {
                        let folder = from.is_empty() || from.ends_with('/');
                        let rest = if folder {
                            name.strip_prefix(from)?
                        } else {
                            (name == *from).then_some("")?
                        };
                        Some((*from, format!("{to}{rest}")))
                    }) else {
                        continue;
                    };
                    missing.retain(|other| *other != from);
                    pieces.push(Piece {
                        to: each(&to, base),
                        bytes: zip.read(&entry)?,
                    });
                }
                if let Some(name) = missing.first() {
                    return Err(Broken::Unread((*name).to_owned()).into());
                }
            }
        }
    }
    for Tune { file, from, to } in extra.tunes {
        let to = if spanish { to[0] } else { to[1] };
        if from.is_empty() {
            pieces.push(Piece {
                to: each(file, base),
                bytes: to.as_bytes().to_vec(),
            });
        } else if let Some(piece) = pieces
            .iter_mut()
            .find(|piece| piece.to.iter().any(|name| name == file))
        {
            piece.bytes = String::from_utf8_lossy(&piece.bytes)
                .replacen(from, to, 1)
                .into_bytes();
        }
    }
    Ok(pieces)
}

/// The version of a list whose files are not all in.
const UNFINISHED: &str = "?";

/// What was put in: the version, and each file with its mark.
#[derive(Default)]
struct List {
    version: String,
    files: BTreeMap<String, String>,
}

impl List {
    fn path(extra: &Extra, base: &Path) -> PathBuf {
        base.join("instalado").join(format!("{}.txt", extra.id))
    }

    fn read(extra: &Extra, base: &Path) -> Option<Self> {
        let text = fs::read_to_string(Self::path(extra, base)).ok()?;
        let mut lines = text.lines();
        let version = lines.next()?.to_owned();
        // A name that leads elsewhere is not ours, whoever wrote it there.
        let files = lines
            .filter_map(|line| line.split_once(' '))
            .filter(|(_, name)| crate::zip::stays_in(name))
            .map(|(mark, name)| (name.to_owned(), mark.to_owned()))
            .collect();
        Some(Self { version, files })
    }

    fn write(&self, extra: &Extra, base: &Path) -> io::Result<()> {
        let mut text = format!("{}\n", self.version);
        for (name, mark) in &self.files {
            text.push_str(&format!("{mark} {name}\n"));
        }
        let path = Self::path(extra, base);
        fs::create_dir_all(path.parent().unwrap_or(base))?;
        fs::write(path, text)
    }

    /// The files of it that turn `extra` on by being there.
    fn switches(&self, extra: &Extra) -> impl Iterator<Item = &String> {
        self.files
            .keys()
            .filter(|name| extra.switches.iter().any(|switch| is(switch, name)))
    }
}

/// Whether `name` is the file `pattern` names, `*/` being any folder.
fn is(pattern: &str, name: &str) -> bool {
    match pattern.strip_prefix("*/") {
        Some(rest) => name.split_once('/').is_some_and(|(_, after)| after == rest),
        None => name == pattern,
    }
}

/// The file that stands for `name` while it is off.
fn off(base: &Path, name: &str) -> PathBuf {
    base.join(format!("{name}.off"))
}

/// Whether it is a program, which loads or runs, and not a text or a picture.
fn program(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [".dll", ".asi", ".exe"]
        .iter()
        .any(|end| name.ends_with(end))
}

/// What tells the bytes of a file from others.
fn mark(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// Writes `bytes` at `path`. `known` is the mark of what was put there
/// before: of something else, a text is the player's and stays, and a
/// program of the player's is put aside.
fn put(path: &Path, bytes: &[u8], program: bool, known: Option<&String>) -> io::Result<()> {
    if let Ok(there) = fs::read(path) {
        let ours = known.is_some_and(|known| *known == mark(&there));
        if there == bytes || !ours && !program {
            return Ok(());
        }
        if known.is_none() {
            put_aside(path)?;
        }
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let done = fs::write(&partial, bytes).and_then(|()| fs::rename(&partial, path));
    if done.is_err() {
        let _ = fs::remove_file(&partial);
    }
    done
}

/// Gives the file at `path`, if there is one, a name of its own:
/// `<name>.antes`, or the first of `.antes2`, `.antes3`... that is free.
fn put_aside(path: &Path) -> io::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let mut number = 1;
    loop {
        let mut aside = path.as_os_str().to_owned();
        aside.push(if number == 1 {
            ".antes".to_owned()
        } else {
            format!(".antes{number}")
        });
        if !Path::new(&aside).exists() {
            return fs::rename(path, aside);
        }
        number += 1;
    }
}

/// Deletes the file `name`, on or off, unless the player changed it and it
/// is no program, and the folders that leaves empty.
fn take(base: &Path, name: &str, mark_then: &str) -> io::Result<()> {
    for path in [base.join(name), off(base, name)] {
        let Ok(there) = fs::read(&path) else { continue };
        if program(name) || mark(&there) == mark_then {
            fs::remove_file(&path)?;
            prune(&path, base);
        }
    }
    Ok(())
}

/// Deletes the folders `path` was in, up to `base`, while they are empty.
fn prune(path: &Path, base: &Path) {
    let mut folder = path.parent();
    while let Some(empty) = folder.filter(|folder| *folder != base && folder.starts_with(base)) {
        if fs::remove_dir(empty).is_err() {
            break;
        }
        folder = empty.parent();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zip::tests::make;

    /// A `motores` folder with these engines in it, and a zip of `files`.
    struct Place {
        dir: tempfile::TempDir,
    }

    impl Place {
        fn with(engines: &[&str]) -> Self {
            let dir = tempfile::tempdir().unwrap();
            for engine in engines {
                std::fs::create_dir_all(dir.path().join("motores").join(engine)).unwrap();
            }
            Self { dir }
        }

        fn base(&self) -> PathBuf {
            self.dir.path().join("motores")
        }

        fn zip(&self, files: &[(&str, &[u8])]) -> PathBuf {
            let files: Vec<_> = files.iter().map(|(n, d)| (*n, *d, true)).collect();
            let path = self.dir.path().join("it.zip");
            std::fs::write(&path, make(&files)).unwrap();
            path
        }

        fn install(&self, id: &str, files: &[(&str, &[u8])]) -> Result<(), Error> {
            let zip = self.zip(files);
            install(by_id(id).unwrap(), &[zip], &self.base(), true)
        }

        fn write(&self, name: &str, text: &str) {
            let path = self.base().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }

        fn read(&self, name: &str) -> String {
            std::fs::read_to_string(self.base().join(name))
                .unwrap_or_else(|e| panic!("{name}: {e}"))
        }

        /// Every file under `motores`, but the lists of what is installed.
        fn files(&self) -> Vec<String> {
            let mut found = Vec::new();
            for entry in walkdir::WalkDir::new(self.base()).sort_by_file_name() {
                let entry = entry.unwrap();
                let name = entry.path().strip_prefix(self.base()).unwrap();
                let name = name.to_string_lossy().replace('\\', "/");
                if entry.file_type().is_file() && !name.starts_with("instalado/") {
                    found.push(name);
                }
            }
            found
        }
    }

    const KEROSENE: &[(&str, &[u8])] = &[
        ("install.bat", b"no"),
        ("bin/xinput1_4.dll", b"no"),
        ("sdl3/SDL3.dll", b"no"),
        ("mods/", b""),
        ("mods/ViceHook.dll", b"hook"),
        ("mods/Kerosene.asi", b"menu"),
        ("mods/Kerosene/update.bat", b"no"),
        ("mods/Kerosene/updater/install.bat", b"no"),
        ("mods/Kerosene/locales/es-MX.ini", b"hola"),
        ("licenses/Kerosene-LICENSE.txt", b"MIT"),
    ];

    const VISE: &[(&str, &[u8])] = &[
        (
            "VISE-Runner-Bundle-0.4.0-windows-x64/Install-VISE.cmd",
            b"no",
        ),
        (
            "VISE-Runner-Bundle-0.4.0-windows-x64/tools/vise-manage.py",
            b"no",
        ),
        (
            "VISE-Runner-Bundle-0.4.0-windows-x64/xinput1_4.dll",
            b"proxy",
        ),
        (
            "VISE-Runner-Bundle-0.4.0-windows-x64/vise_core.dll",
            b"core",
        ),
        (
            "VISE-Runner-Bundle-0.4.0-windows-x64/vise.ini",
            b"tick_hz = 60",
        ),
        (
            "VISE-Runner-Bundle-0.4.0-windows-x64/plugins/vise-menu.asi",
            b"menu",
        ),
    ];

    const MENYOO: &[(&str, &[u8])] = &[
        ("Menyoo-DX12-v4.1.2-Windows-x64/Install-Menyoo.cmd", b"no"),
        ("Menyoo-DX12-v4.1.2-Windows-x64/menyoo-preview.exe", b"no"),
        ("Menyoo-DX12-v4.1.2-Windows-x64/bins/both/dxgi.dll", b"no"),
        ("Menyoo-DX12-v4.1.2-Windows-x64/dxgi.dll", b"menyoo"),
        ("Menyoo-DX12-v4.1.2-Windows-x64/LICENSE", b"personal use"),
        (
            "Menyoo-DX12-v4.1.2-Windows-x64/menyooStuff/menyooConfig.ini",
            b"[settings]\nopen_key = 118\n[controls]\n",
        ),
    ];

    #[test]
    fn the_catalogue_names_one_file_of_each_author() {
        let mut ids = std::collections::HashSet::new();
        for extra in MODS.iter().chain(KITS) {
            assert!(ids.insert(extra.id), "{}", extra.id);
            assert!(extra.page.starts_with("https://"), "{}", extra.id);
            assert!(!extra.sources.is_empty(), "{}", extra.id);
            for source in extra.sources {
                assert!(source.url.starts_with("https://"), "{}", source.url);
                assert_eq!(source.sha256.len(), 64, "{}", source.url);
                let small = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
                assert!(source.sha256.chars().all(small), "{}", source.url);
                assert!(source.size > 0, "{}", source.url);
            }
            // Two that clash say so of each other.
            for other in extra.clashes {
                assert!(
                    by_id(other).unwrap().clashes.contains(&extra.id),
                    "{} {other}",
                    extra.id
                );
            }
        }
    }

    #[test]
    fn one_made_for_each_engine_is_wanted_in_a_new_one_too() {
        let vise: &[(&str, &[u8])] = &[(
            "VISE-Runner-Bundle-0.4.0-windows-x64/xinput1_4.dll",
            b"vise",
        )];
        let place = Place::with(&["larp-amd"]);
        place.install("vise", vise).unwrap();
        let state = installed(by_id("vise").unwrap(), &place.base()).unwrap();
        assert!(state.on && state.current);
        // An engine that came later, with a newer Hyper30X.
        std::fs::create_dir_all(place.base().join("vodka")).unwrap();
        let state = installed(by_id("vise").unwrap(), &place.base()).unwrap();
        assert!(state.on && !state.current);
        place.install("vise", vise).unwrap();
        assert!(
            installed(by_id("vise").unwrap(), &place.base())
                .unwrap()
                .current
        );
    }

    #[test]
    fn an_older_version_is_not_current() {
        let place = Place::with(&["larp-amd"]);
        place
            .install(
                "vise",
                &[(
                    "VISE-Runner-Bundle-0.4.0-windows-x64/xinput1_4.dll",
                    b"vise",
                )],
            )
            .unwrap();
        let list = place.base().join("instalado/vise.txt");
        let text = std::fs::read_to_string(&list).unwrap();
        std::fs::write(&list, text.replacen("0.4.0", "0.3.0", 1)).unwrap();
        let state = installed(by_id("vise").unwrap(), &place.base()).unwrap();
        assert_eq!(state.version, "0.3.0");
        assert!(!state.current);
    }

    #[test]
    fn each_card_is_offered_its_own() {
        use hyper30x_gpu::adapter::{AMD, NVIDIA};
        let of = |list: &'static [Extra], vendor| -> Vec<&str> {
            offered(list, vendor).map(|extra| extra.id).collect()
        };
        assert_eq!(
            of(MODS, Some(AMD)),
            ["kerosene", "menyoo", "vise", "coop-amd"]
        );
        assert_eq!(
            of(MODS, Some(NVIDIA)),
            ["kerosene", "menyoo", "vise", "coop"]
        );
        assert_eq!(of(KITS, Some(AMD)), ["fsr", "d3d12", "xess", "sdl3"]);
        assert_eq!(
            of(KITS, Some(NVIDIA)),
            ["dlss", "fsr", "d3d12", "streamline", "xess", "sdl3"]
        );
        // A card that is not known counts as AMD's, as for the engines.
        assert_eq!(of(KITS, None), of(KITS, Some(AMD)));
    }

    #[test]
    fn the_coop_is_an_engine_whatever_the_card() {
        let of_amd: &[(&str, &[u8])] = &[
            ("Play-Coop-AMD.cmd", b"no"),
            ("scripts/launch-coop.ps1", b"no"),
            ("bin/larp-coop-amd.exe", b"engine"),
            ("bin/shader-replace-coop-amd/00.compute.dxil", b"shader"),
            ("runtime-coop-amd/shvi/shvi_core.dll", b"hook"),
            ("runtime-coop-amd/shvi/plugins/story_probe.asi", b"coop"),
            ("LICENSE", b"GPL"),
            ("README.md", b"read"),
            ("THIRD_PARTY_NOTICES.md", b"thanks"),
            ("licenses/LARP-GPL-3.0.txt", b"GPL"),
        ];
        let place = Place::with(&["larp-amd"]);
        place.install("coop-amd", of_amd).unwrap();
        assert_eq!(
            place.files(),
            [
                "coop/LICENSE",
                "coop/README.md",
                "coop/THIRD_PARTY_NOTICES.md",
                "coop/larp-coop.exe",
                "coop/licenses/LARP-GPL-3.0.txt",
                "coop/runtime/shvi/plugins/story_probe.asi",
                "coop/runtime/shvi/shvi_core.dll",
                "coop/shader-replace-coop-amd/00.compute.dxil",
            ]
        );
        // The program the Motor page starts.
        for id in ["coop", "coop-amd"] {
            let engine = engines::by_id(by_id(id).unwrap().engine.unwrap()).unwrap();
            assert_eq!((engine.id, engine.program), ("coop", "larp-coop.exe"));
        }
    }

    #[test]
    fn kerosene_goes_where_every_engine_of_larps_reads_it() {
        let place = Place::with(&["larp-amd", "vodka"]);
        place.install("kerosene", KEROSENE).unwrap();
        assert_eq!(
            place.files(),
            [
                "mods/Kerosene/licenses/Kerosene-LICENSE.txt",
                "mods/Kerosene/locales/es-MX.ini",
                "mods/Kerosene/settings.ini",
                "mods/Kerosene.asi",
                "mods/ViceHook.dll",
            ]
        );
        assert_eq!(place.read("mods/Kerosene.asi"), "menu");
        // In the launcher's language.
        assert_eq!(place.read("mods/Kerosene/settings.ini"), "language=es-MX\n");
    }

    #[test]
    fn vise_goes_beside_the_program_of_each_engine_of_larps() {
        // Not Darner, and no folder is made for the ones that are not here.
        let place = Place::with(&["larp-amd", "minixs", "darner"]);
        place.install("vise", VISE).unwrap();
        assert_eq!(
            place.files(),
            [
                "larp-amd/plugins/vise-menu.asi",
                "larp-amd/vise.ini",
                "larp-amd/vise_core.dll",
                "larp-amd/xinput1_4.dll",
                "minixs/plugins/vise-menu.asi",
                "minixs/vise.ini",
                "minixs/vise_core.dll",
                "minixs/xinput1_4.dll",
            ]
        );
    }

    #[test]
    fn menyoo_opens_with_a_key_no_engine_has() {
        // F7, its own, is larp's first person.
        let place = Place::with(&["larp-amd"]);
        place.install("menyoo", MENYOO).unwrap();
        assert_eq!(
            place.files(),
            [
                "mods/MenyooDX12.dll",
                "mods/menyooStuff/LICENSE.txt",
                "mods/menyooStuff/menyooConfig.ini"
            ]
        );
        assert_eq!(place.read("mods/MenyooDX12.dll"), "menyoo");
        assert_eq!(
            place.read("mods/menyooStuff/menyooConfig.ini"),
            "[settings]\nopen_key = 46\nlanguage = es-ES\n[ui]\nlanguage = es-ES\n\n[controls]\n"
        );
    }

    #[test]
    fn a_mod_that_is_not_as_expected_puts_nothing_in() {
        let place = Place::with(&["larp-amd"]);
        let without: Vec<_> = KEROSENE
            .iter()
            .copied()
            .filter(|f| f.0 != "mods/ViceHook.dll")
            .collect();
        assert!(matches!(
            place.install("kerosene", &without),
            Err(Error::Zip(_))
        ));
        assert!(place.files().is_empty());
        assert!(installed(by_id("kerosene").unwrap(), &place.base()).is_none());
    }

    #[test]
    fn what_is_in_is_told_with_its_version() {
        let place = Place::with(&["larp-amd"]);
        let kerosene = by_id("kerosene").unwrap();
        assert!(installed(kerosene, &place.base()).is_none());
        place.install("kerosene", KEROSENE).unwrap();
        let state = installed(kerosene, &place.base()).unwrap();
        assert!(state.on);
        assert_eq!(state.version, kerosene.version);
        // Taken out by hand.
        std::fs::remove_file(place.base().join("mods/ViceHook.dll")).unwrap();
        assert!(installed(kerosene, &place.base()).is_none());
    }

    #[test]
    fn taking_it_out_leaves_the_rest() {
        let place = Place::with(&["larp-amd"]);
        place.write("mods/Otro.asi", "another mod");
        place.install("kerosene", KEROSENE).unwrap();
        // What the mod wrote as it ran, and what the player changed.
        place.write("mods/Kerosene/outfits/one.ini", "saved");
        place.write(
            "mods/Kerosene/settings.ini",
            "language=es-MX\nmenu_key=F3\n",
        );
        remove(by_id("kerosene").unwrap(), &place.base()).unwrap();
        assert_eq!(
            place.files(),
            [
                "mods/Kerosene/outfits/one.ini",
                "mods/Kerosene/settings.ini",
                "mods/Otro.asi"
            ]
        );
        assert!(installed(by_id("kerosene").unwrap(), &place.base()).is_none());
        // Nothing else of it: not even its empty folders.
        assert!(!place.base().join("mods/Kerosene/locales").exists());
        // In again: the player's settings are there.
        place.install("kerosene", KEROSENE).unwrap();
        assert!(
            place
                .read("mods/Kerosene/settings.ini")
                .contains("menu_key=F3")
        );
        // A program the player put over ours goes too: it would still load.
        place.write("mods/Kerosene.asi", "a newer one");
        remove(by_id("kerosene").unwrap(), &place.base()).unwrap();
        assert!(!place.base().join("mods/Kerosene.asi").exists());
    }

    #[test]
    fn a_new_version_takes_the_place_of_the_old() {
        let place = Place::with(&["larp-amd"]);
        place.install("vise", VISE).unwrap();
        place.write("larp-amd/vise.ini", "tick_hz = 30");
        let newer: Vec<(&str, &[u8])> = VISE
            .iter()
            .map(|&(name, data)| match name.rsplit('/').next().unwrap() {
                "vise_core.dll" => (name, &b"core 2"[..]),
                "vise.ini" => (name, &b"tick_hz = 120"[..]),
                "vise-menu.asi" => (
                    "VISE-Runner-Bundle-0.4.0-windows-x64/plugins/vise-menu2.asi",
                    data,
                ),
                _ => (name, data),
            })
            .collect();
        place.install("vise", &newer).unwrap();
        assert_eq!(place.read("larp-amd/vise_core.dll"), "core 2");
        // The player's own settings stay, and what it no longer has goes.
        assert_eq!(place.read("larp-amd/vise.ini"), "tick_hz = 30");
        assert_eq!(
            place.files(),
            [
                "larp-amd/plugins/vise-menu2.asi",
                "larp-amd/vise.ini",
                "larp-amd/vise_core.dll",
                "larp-amd/xinput1_4.dll",
            ]
        );
    }

    #[test]
    fn off_it_is_there_and_not_loaded() {
        let place = Place::with(&["larp-amd", "vodka"]);
        place.install("vise", VISE).unwrap();
        let vise = by_id("vise").unwrap();
        turn(vise, false, &place.base()).unwrap();
        assert!(!installed(vise, &place.base()).unwrap().on);
        for engine in ["larp-amd", "vodka"] {
            assert!(!place.base().join(engine).join("xinput1_4.dll").exists());
            assert_eq!(place.read(&format!("{engine}/xinput1_4.dll.off")), "proxy");
        }
        // Once more changes nothing.
        turn(vise, false, &place.base()).unwrap();
        turn(vise, true, &place.base()).unwrap();
        assert!(installed(vise, &place.base()).unwrap().on);
        assert_eq!(place.read("larp-amd/xinput1_4.dll"), "proxy");
        // Off, it is taken out whole.
        turn(vise, false, &place.base()).unwrap();
        remove(vise, &place.base()).unwrap();
        assert!(place.files().is_empty(), "{:?}", place.files());
    }

    #[test]
    fn two_that_crash_together_are_never_on_together() {
        // Kerosene and VISE hook the same function of the game.
        let place = Place::with(&["larp-amd"]);
        let (kerosene, vise) = (by_id("kerosene").unwrap(), by_id("vise").unwrap());
        place.install("kerosene", KEROSENE).unwrap();
        place.install("vise", VISE).unwrap();
        let on = |extra| installed(extra, &place.base()).unwrap().on;
        assert!(on(vise) && !on(kerosene));
        turn(kerosene, true, &place.base()).unwrap();
        assert!(on(kerosene) && !on(vise));
        // Kerosene and Menyoo do live together.
        place.install("menyoo", MENYOO).unwrap();
        assert!(on(by_id("menyoo").unwrap()) && on(kerosene));
    }

    #[test]
    fn a_program_of_the_players_is_put_aside_not_lost() {
        let place = Place::with(&["larp-amd"]);
        place.write("larp-amd/xinput1_4.dll", "the player's own");
        place.install("vise", VISE).unwrap();
        assert_eq!(place.read("larp-amd/xinput1_4.dll"), "proxy");
        assert_eq!(
            place.read("larp-amd/xinput1_4.dll.antes"),
            "the player's own"
        );
    }

    #[test]
    fn a_kit_of_loose_files_goes_to_its_folder() {
        let place = Place::with(&[]);
        let fsr = by_id("fsr").unwrap();
        let files: Vec<PathBuf> = (0..fsr.sources.len())
            .map(|i| {
                let path = place.dir.path().join(format!("part{i}"));
                std::fs::write(&path, format!("part {i}")).unwrap();
                path
            })
            .collect();
        install(fsr, &files, &place.base(), true).unwrap();
        assert!(
            place
                .files()
                .contains(&"fsr/amd_fidelityfx_loader_dx12.dll".to_owned())
        );
        assert_eq!(installed(fsr, &place.base()).unwrap().version, fsr.version);
    }

    /// The whole way, as the Mods page goes it: off its author's page and in.
    #[test]
    #[ignore = "downloads Kerosene (6 MB) off its author's page"]
    fn a_mod_comes_off_its_authors_page() {
        let extra = by_id("kerosene").unwrap();
        let place = Place::with(&["larp-amd"]);
        let progress = Progress::default();
        let folder = place.dir.path().join("descargas").join(extra.id);
        let files = download(extra, &folder, &progress).unwrap();
        assert_eq!(progress.done(), extra.size());
        install(extra, &files, &place.base(), true).unwrap();
        assert!(installed(extra, &place.base()).unwrap().on);
        assert!(place.base().join("mods/ViceHook.dll").is_file());
    }

    /// Every mod and kit of the catalogue, from a folder with their files
    /// (`HYPER30X_TEST_EXTRAS`), named as they are downloaded.
    #[test]
    #[ignore = "needs the authors' files"]
    fn the_real_files_go_where_they_should() {
        let folder =
            PathBuf::from(std::env::var_os("HYPER30X_TEST_EXTRAS").expect("HYPER30X_TEST_EXTRAS"));
        for extra in MODS.iter().chain(KITS) {
            let files: Vec<PathBuf> = extra
                .sources
                .iter()
                .map(|s| folder.join(s.file_name()))
                .collect();
            if !files.iter().all(|f| f.is_file()) {
                println!("-- {}: not there", extra.id);
                continue;
            }
            let place = Place::with(&["larp-amd", "vodka"]);
            let progress = Progress::default();
            // Already there and right: nothing is asked of the internet.
            let same = download(extra, &folder, &progress).unwrap();
            assert_eq!(same, files);
            let size: u64 = extra.sources.iter().map(|s| s.size).sum();
            assert_eq!(progress.done(), size, "{}", extra.id);
            install(extra, &files, &place.base(), true).unwrap();
            println!(
                "-- {} {}",
                extra.id,
                installed(extra, &place.base()).unwrap().version
            );
            for file in place.files() {
                println!("   {file}");
            }
            remove(extra, &place.base()).unwrap();
            assert!(place.files().is_empty(), "{:?}", place.files());
        }
    }
}
