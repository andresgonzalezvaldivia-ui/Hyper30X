//! The interface's sounds: Ogg Vorbis files in `sonidos` beside the exe,
//! decoded once and played by a thread of their own through XAudio2, so a
//! press never waits for the sound card.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// A sound of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// The focus moved.
    Move,
    /// Something was chosen.
    Choose,
    /// Back, or something closed.
    Back,
    GuideOpen,
    GuideClose,
    /// A notice about the controller, its battery or the launcher.
    Notice,
    Milestone,
    Capture,
    Error,
    /// A game starts.
    Play,
    /// A game was prepared.
    Prepared,
}

impl Sound {
    /// Every sound, in the order they are declared (`sound as usize` is its
    /// place here).
    pub const ALL: [Sound; 11] = [
        Sound::Move,
        Sound::Choose,
        Sound::Back,
        Sound::GuideOpen,
        Sound::GuideClose,
        Sound::Notice,
        Sound::Milestone,
        Sound::Capture,
        Sound::Error,
        Sound::Play,
        Sound::Prepared,
    ];

    /// Its file in the sounds' folder.
    pub fn file(self) -> &'static str {
        match self {
            Sound::Move => "mover.ogg",
            Sound::Choose => "elegir.ogg",
            Sound::Back => "volver.ogg",
            Sound::GuideOpen => "abrir-guia.ogg",
            Sound::GuideClose => "cerrar-guia.ogg",
            Sound::Notice => "aviso.ogg",
            Sound::Milestone => "hito.ogg",
            Sound::Capture => "captura.ogg",
            Sound::Error => "error.ogg",
            Sound::Play => "jugar.ogg",
            Sound::Prepared => "preparado.ogg",
        }
    }
}

/// A decoded sound: 16-bit samples, the channels interleaved.
pub struct Pcm {
    pub channels: u16,
    pub rate: u32,
    pub samples: Vec<i16>,
}

/// An Ogg Vorbis file, decoded whole. Only what XAudio2 plays: 1 to 8
/// channels, 1 000 to 200 000 samples a second, and some sound in it.
pub fn decode(bytes: &[u8]) -> anyhow::Result<Pcm> {
    let mut reader = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(bytes))?;
    let channels = u16::from(reader.ident_hdr.audio_channels);
    let rate = reader.ident_hdr.audio_sample_rate;
    anyhow::ensure!(
        (1..=8).contains(&channels) && (1_000..=200_000).contains(&rate),
        "{channels} channels at {rate} Hz"
    );
    let mut samples = Vec::new();
    while let Some(packet) = reader.read_dec_packet_itl()? {
        samples.extend_from_slice(&packet);
    }
    anyhow::ensure!(!samples.is_empty(), "no sound in it");
    Ok(Pcm {
        channels,
        rate,
        samples,
    })
}

/// `sonidos` beside the exe.
pub fn folder() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("sonidos"))
}

/// How loud a sound plays at `volume` (0 to 100): heard as a square, so
/// the low half of the slider is not all the same.
pub fn gain(volume: u8) -> f32 {
    let v = f32::from(volume.min(100)) / 100.0;
    v * v
}

/// The least time between two [`Sound::Move`]s: holding a direction does
/// not make a buzz.
const MOVE_GAP: Duration = Duration::from_millis(60);

/// Whether [`Sound::Move`] may play at `now`, the last one having played at
/// `last`.
pub fn move_allowed(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= MOVE_GAP)
}

/// The most sounds playing at once; a press past them is not heard.
const MAX_VOICES: usize = 8;

/// The sounds: nothing starts until [`Sounds::wake`]; then a thread plays
/// what [`Sounds::play`] sends it.
pub struct Sounds {
    /// Where the files are; None for sounds that never play.
    dir: Option<PathBuf>,
    woken: bool,
    /// The thread's queue: None before waking, and once the thread ended.
    queue: Option<mpsc::Sender<(Sound, f32)>>,
    on: bool,
    volume: u8,
    last_move: Option<Instant>,
}

impl Sounds {
    /// Sounds read from `dir` once woken; on, at 70, until [`Sounds::set`].
    pub fn new(dir: Option<PathBuf>) -> Sounds {
        Sounds {
            dir,
            woken: false,
            queue: None,
            on: true,
            volume: 70,
            last_move: None,
        }
    }

    /// Sounds that never play (a window opened only to look at).
    pub fn silent() -> Sounds {
        Sounds::new(None)
    }

    /// Starts the thread, the first time only.
    pub fn wake(&mut self) {
        if std::mem::replace(&mut self.woken, true) {
            return;
        }
        if let Some(dir) = self.dir.clone() {
            self.queue = start(dir);
        }
    }

    pub fn set(&mut self, on: bool, volume: u8) {
        self.on = on;
        self.volume = volume;
    }

    /// Plays `sound`, if awake and on.
    pub fn play(&mut self, sound: Sound) {
        let gain = gain(self.volume);
        if !self.on || gain <= 0.0 {
            return;
        }
        let Some(queue) = &self.queue else {
            return;
        };
        if sound == Sound::Move {
            let now = Instant::now();
            if !move_allowed(self.last_move, now) {
                return;
            }
            self.last_move = Some(now);
        }
        if queue.send((sound, gain)).is_err() {
            // The thread ended (no sound card, no files): silent from now on.
            self.queue = None;
        }
    }
}

#[cfg(windows)]
fn start(dir: PathBuf) -> Option<mpsc::Sender<(Sound, f32)>> {
    let (queue, heard) = mpsc::channel();
    match std::thread::Builder::new()
        .name("sounds".into())
        .spawn(move || player::run(&dir, &heard))
    {
        Ok(_) => Some(queue),
        Err(e) => {
            tracing::warn!("no interface sounds: their thread did not start ({e})");
            None
        }
    }
}

#[cfg(not(windows))]
fn start(_dir: PathBuf) -> Option<mpsc::Sender<(Sound, f32)>> {
    None
}

/// The thread: XAudio2, one source voice per sound playing.
#[cfg(windows)]
mod player {
    use std::ffi::c_void;
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::Duration;

    use anyhow::Context as _;
    use windows::Win32::Media::Audio::XAudio2::{
        IXAudio2, IXAudio2MasteringVoice, IXAudio2SourceVoice, IXAudio2VoiceCallback,
        XAUDIO2_BUFFER, XAUDIO2_COMMIT_NOW, XAUDIO2_DEFAULT_CHANNELS, XAUDIO2_DEFAULT_FREQ_RATIO,
        XAUDIO2_DEFAULT_PROCESSOR, XAUDIO2_DEFAULT_SAMPLERATE, XAUDIO2_END_OF_STREAM,
        XAUDIO2_VOICE_NOSAMPLESPLAYED, XAUDIO2_VOICE_STATE,
    };
    use windows::Win32::Media::Audio::{AudioCategory_GameEffects, WAVE_FORMAT_PCM, WAVEFORMATEX};
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::core::{Interface as _, PCWSTR};

    use super::{MAX_VOICES, Pcm, Sound, decode};

    /// How long the engine runs with nothing to play before it stops.
    const IDLE: Duration = Duration::from_secs(2);

    pub(super) fn run(dir: &Path, heard: &mpsc::Receiver<(Sound, f32)>) {
        // SAFETY: a new thread joins the process's multithreaded apartment.
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        if let Err(e) = play_all(dir, heard) {
            tracing::warn!("no interface sounds: {e:#}");
        }
        if com {
            // SAFETY: the CoInitializeEx above, on this same thread.
            unsafe { CoUninitialize() };
        }
    }

    /// Reads the sounds, then plays each one heard until the queue closes.
    fn play_all(dir: &Path, heard: &mpsc::Receiver<(Sound, f32)>) -> anyhow::Result<()> {
        anyhow::ensure!(dir.is_dir(), "{} is not there", dir.display());
        let pcms: Vec<Option<Pcm>> = Sound::ALL.iter().map(|&s| load(dir, s)).collect();
        anyhow::ensure!(
            pcms.iter().any(Option::is_some),
            "none in {}",
            dir.display()
        );
        let engine = engine()?;
        let master = output(&engine)?;
        // Every voice plays from `pcms`, which outlives them all: the voices
        // are destroyed below, before the samples are dropped.
        let mut voices: Vec<IXAudio2SourceVoice> = Vec::new();
        let mut running = true;
        loop {
            // While it runs, the engine is looked at every IDLE: with
            // nothing left to play it stops, as a running engine keeps the
            // sound device busy (and that can keep Windows from sleeping).
            let next = if running {
                match heard.recv_timeout(IDLE) {
                    Ok(next) => Some(next),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match heard.recv() {
                    Ok(next) => Some(next),
                    Err(mpsc::RecvError) => break,
                }
            };
            voices.retain(|voice| {
                let mut state = XAUDIO2_VOICE_STATE::default();
                // SAFETY: a live voice of this engine.
                unsafe { voice.GetState(&mut state, XAUDIO2_VOICE_NOSAMPLESPLAYED) };
                let playing = state.BuffersQueued > 0;
                if !playing {
                    // SAFETY: done playing, destroyed once and left out of the list.
                    unsafe { voice.DestroyVoice() };
                }
                playing
            });
            let Some((sound, gain)) = next else {
                if voices.is_empty() {
                    // SAFETY: the engine is alive, and nothing plays.
                    unsafe { engine.StopEngine() };
                    running = false;
                }
                continue;
            };
            if !running {
                // SAFETY: the engine is alive (stopped while idle).
                if let Err(e) = unsafe { engine.StartEngine() } {
                    tracing::warn!("the sound engine did not start again: {e}");
                    continue;
                }
                running = true;
            }
            let Some(pcm) = &pcms[sound as usize] else {
                continue;
            };
            if voices.len() >= MAX_VOICES {
                continue;
            }
            match start_voice(&engine, pcm, gain) {
                Ok(voice) => voices.push(voice),
                Err(e) => tracing::warn!("sound {}: {e:#}", sound.file()),
            }
        }
        for voice in voices {
            // SAFETY: a voice of this engine, destroyed once.
            unsafe { voice.DestroyVoice() };
        }
        // SAFETY: no source voice is left to send to it.
        unsafe { master.DestroyVoice() };
        Ok(())
    }

    /// The output: the default device, for game effects.
    fn output(engine: &IXAudio2) -> anyhow::Result<IXAudio2MasteringVoice> {
        let mut master = None;
        // SAFETY: the engine is alive; no device name, no effects.
        unsafe {
            engine.CreateMasteringVoice(
                &mut master,
                XAUDIO2_DEFAULT_CHANNELS,
                XAUDIO2_DEFAULT_SAMPLERATE,
                0,
                PCWSTR::null(),
                None,
                AudioCategory_GameEffects,
            )
        }
        .context("the output voice")?;
        master.context("no output voice")
    }

    /// The sound in `dir`, or None (with a line in the log).
    fn load(dir: &Path, sound: Sound) -> Option<Pcm> {
        let path = dir.join(sound.file());
        match std::fs::read(&path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| decode(&bytes))
        {
            Ok(pcm) => Some(pcm),
            Err(e) => {
                tracing::warn!("sound {} left out: {e:#}", path.display());
                None
            }
        }
    }

    /// XAudio2's engine, made the way `xaudio2.h` makes it: the function is
    /// looked up in the system's DLL when it is needed. It is missing before
    /// Windows 10 1809, and an import would keep the exe (the launcher and
    /// the game) from starting there.
    fn engine() -> anyhow::Result<IXAudio2> {
        use windows_sys::Win32::System::LibraryLoader::{
            GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
        };
        type Found = unsafe extern "system" fn() -> isize;
        type WithVersion = unsafe extern "system" fn(*mut *mut c_void, u32, u32, u32) -> i32;
        type Plain = unsafe extern "system" fn(*mut *mut c_void, u32, u32) -> i32;
        for dll in ["xaudio2_9.dll", "xaudio2_8.dll"] {
            let name: Vec<u16> = dll.encode_utf16().chain([0]).collect();
            // SAFETY: a NUL-terminated name, looked for in System32 only; the
            // DLL stays loaded for the process.
            let module = unsafe {
                LoadLibraryExW(
                    name.as_ptr(),
                    std::ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            };
            if module.is_null() {
                continue;
            }
            let mut raw: *mut c_void = std::ptr::null_mut();
            // SAFETY: the functions as xaudio2.h declares them; `raw` is
            // where the new engine goes.
            let hr = unsafe {
                if let Some(create) =
                    GetProcAddress(module, c"XAudio2CreateWithVersionInfo".as_ptr().cast())
                {
                    std::mem::transmute::<Found, WithVersion>(create)(
                        &mut raw,
                        0,
                        XAUDIO2_DEFAULT_PROCESSOR,
                        0x0A00_0000,
                    )
                } else if let Some(create) =
                    GetProcAddress(module, c"XAudio2Create".as_ptr().cast())
                {
                    std::mem::transmute::<Found, Plain>(create)(
                        &mut raw,
                        0,
                        XAUDIO2_DEFAULT_PROCESSOR,
                    )
                } else {
                    continue;
                }
            };
            anyhow::ensure!(
                hr >= 0 && !raw.is_null(),
                "{dll} did not start (0x{hr:08X})"
            );
            // SAFETY: a new IXAudio2, whose one reference is now ours.
            return Ok(unsafe { IXAudio2::from_raw(raw) });
        }
        anyhow::bail!("no XAudio2 in this Windows")
    }

    /// A voice playing `pcm` once at `gain`.
    fn start_voice(engine: &IXAudio2, pcm: &Pcm, gain: f32) -> anyhow::Result<IXAudio2SourceVoice> {
        let block = pcm.channels * 2;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: pcm.channels,
            nSamplesPerSec: pcm.rate,
            nAvgBytesPerSec: pcm.rate * u32::from(block),
            nBlockAlign: block,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let buffer = XAUDIO2_BUFFER {
            Flags: XAUDIO2_END_OF_STREAM,
            AudioBytes: u32::try_from(pcm.samples.len() * 2)?,
            pAudioData: pcm.samples.as_ptr().cast(),
            ..Default::default()
        };
        let mut voice = None;
        // SAFETY: the format lives through the call (the engine copies it);
        // no callback, sends or effects.
        unsafe {
            engine.CreateSourceVoice(
                &mut voice,
                &format,
                0,
                XAUDIO2_DEFAULT_FREQ_RATIO,
                None::<&IXAudio2VoiceCallback>,
                None,
                None,
            )
        }?;
        let voice = voice.context("no voice")?;
        // SAFETY: the samples outlive the voice (see `play_all`).
        let started = unsafe {
            voice
                .SetVolume(gain, XAUDIO2_COMMIT_NOW)
                .and_then(|()| voice.SubmitSourceBuffer(&buffer, None))
                .and_then(|()| voice.Start(0, XAUDIO2_COMMIT_NOW))
        };
        if let Err(e) = started {
            // SAFETY: it never started; destroyed once.
            unsafe { voice.DestroyVoice() };
            return Err(e.into());
        }
        Ok(voice)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::{Duration, Instant};

        /// XAudio2 itself, heard as silence (zeros at gain 0): the engine,
        /// the output, a voice that plays to its end. Without a sound card
        /// (some CI machines) there is no output, and nothing to check.
        #[test]
        fn a_silent_sound_plays_through_xaudio2() {
            // SAFETY: this test's thread joins the multithreaded apartment,
            // as the sounds' thread does.
            let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            assert!(com.is_ok(), "{com:?}");
            let engine = engine().unwrap();
            let master = match output(&engine) {
                Ok(master) => master,
                Err(e) => {
                    eprintln!("no sound output here ({e:#}): not checked");
                    return;
                }
            };
            let pcm = Pcm {
                channels: 1,
                rate: 44_100,
                samples: vec![0; 441],
            };
            let play_to_the_end = || {
                let voice = start_voice(&engine, &pcm, 0.0).unwrap();
                let deadline = Instant::now() + Duration::from_secs(2);
                loop {
                    let mut state = XAUDIO2_VOICE_STATE::default();
                    // SAFETY: a live voice of this engine.
                    unsafe { voice.GetState(&mut state, XAUDIO2_VOICE_NOSAMPLESPLAYED) };
                    if state.BuffersQueued == 0 {
                        break;
                    }
                    assert!(Instant::now() < deadline, "10 ms of silence still playing");
                    std::thread::sleep(Duration::from_millis(5));
                }
                // SAFETY: done playing, destroyed once.
                unsafe { voice.DestroyVoice() };
            };
            play_to_the_end();
            // Stopped while idle, as the sounds' thread does, and started
            // again for the next sound.
            // SAFETY: the engine is alive, and nothing plays.
            unsafe { engine.StopEngine() };
            // SAFETY: the engine is alive.
            unsafe { engine.StartEngine() }.unwrap();
            play_to_the_end();
            // SAFETY: no voice is left to send to the output.
            unsafe { master.DestroyVoice() };
            eprintln!("played through XAudio2, before and after a stop");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn every_sound_has_its_own_file() {
        let names: std::collections::HashSet<_> = Sound::ALL.iter().map(|s| s.file()).collect();
        assert_eq!(names.len(), Sound::ALL.len());
        assert!(names.iter().all(|n| n.ends_with(".ogg")));
    }

    #[test]
    fn every_sound_is_at_its_place_in_all() {
        for (place, sound) in Sound::ALL.iter().enumerate() {
            assert_eq!(*sound as usize, place, "{sound:?}");
        }
    }

    #[test]
    fn move_plays_at_most_once_each_60_ms() {
        let t = Instant::now();
        assert!(move_allowed(None, t));
        assert!(!move_allowed(Some(t), t + Duration::from_millis(59)));
        assert!(move_allowed(Some(t), t + Duration::from_millis(60)));
    }

    #[test]
    fn the_volume_is_heard_as_a_square() {
        assert_eq!(gain(0), 0.0);
        assert_eq!(gain(100), 1.0);
        assert!((gain(70) - 0.49).abs() < 1e-6);
        assert_eq!(gain(250), 1.0);
    }

    #[test]
    fn a_broken_file_is_left_out() {
        assert!(decode(b"OggS not really").is_err());
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("mover.ogg"), b"garbage").unwrap();
        let mut sounds = Sounds::new(Some(dir.path().to_owned()));
        sounds.wake();
        sounds.play(Sound::Move);
    }

    #[test]
    fn a_missing_folder_is_silent() {
        let mut sounds = Sounds::new(Some("Z:\\no\\esta".into()));
        sounds.wake();
        sounds.play(Sound::Choose);
    }

    /// With the real pack (its folder in `HYPER30X_TEST_SOUNDS`): every sound decodes.
    #[test]
    fn a_real_pack_decodes() {
        let Some(dir) = std::env::var_os("HYPER30X_TEST_SOUNDS") else {
            return;
        };
        for s in Sound::ALL {
            let pcm =
                decode(&std::fs::read(std::path::Path::new(&dir).join(s.file())).unwrap()).unwrap();
            assert!(
                pcm.rate >= 22_050 && !pcm.samples.is_empty(),
                "{}",
                s.file()
            );
        }
    }
}
