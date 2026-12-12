//! Signing in with Discord or Google, as their own pages do it for a
//! program on the PC (OAuth 2.0 with PKCE, RFC 7636 and 8252): the player's
//! browser opens the maker's page, which sends back a code to an address of
//! this PC that only this program hears, and the code gives the account's
//! name. No password goes through Hyper30X, and all it keeps is which
//! account it was: the maker, its number and its name.
//!
//! The two applications it signs in through belong to whoever builds
//! Hyper30X (`cuentas.toml` at the top of the source, as
//! `cuentas.example.toml` tells). Built without them there is nobody to
//! ask, and nobody is asked.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fetch::{self, Failed, Sha256};

/// The port the browser comes back to. Discord takes only the address its
/// application names, port and all.
const PORT: u16 = 47_830;
/// The page of it.
const PAGE: &str = "/cuenta";
/// How long the player has to sign in.
const PATIENCE: Duration = Duration::from_secs(5 * 60);
/// The most an answer of theirs is let to be.
const LIMIT: usize = 1 << 20;

/// Who is asked who the player is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Maker {
    Discord,
    Google,
}

impl Maker {
    pub fn name(self) -> &'static str {
        match self {
            Maker::Discord => "Discord",
            Maker::Google => "Google",
        }
    }
}

/// An application of a maker's, and its maker's pages.
#[derive(Clone, Debug)]
pub struct Door {
    pub maker: Maker,
    client: String,
    /// Google gives its desktop applications one, which it does not take for
    /// a secret; Discord needs none.
    secret: Option<String>,
    authorize: String,
    token: String,
    me: String,
}

impl Door {
    pub fn new(maker: Maker, client: &str, secret: Option<&str>) -> Self {
        let (authorize, token, me) = match maker {
            Maker::Discord => (
                "https://discord.com/oauth2/authorize",
                "https://discord.com/api/oauth2/token",
                "https://discord.com/api/users/@me",
            ),
            Maker::Google => (
                "https://accounts.google.com/o/oauth2/v2/auth",
                "https://oauth2.googleapis.com/token",
                "https://openidconnect.googleapis.com/v1/userinfo",
            ),
        };
        Self {
            maker,
            client: client.trim().to_owned(),
            secret: secret.map(|secret| secret.trim().to_owned()),
            authorize: authorize.to_owned(),
            token: token.to_owned(),
            me: me.to_owned(),
        }
    }

    /// What is asked for: the account's name and number, not its e-mail.
    fn scope(&self) -> &'static str {
        match self.maker {
            Maker::Discord => "identify",
            Maker::Google => "openid profile",
        }
    }

    /// The maker's page the browser opens.
    fn page(&self, back: &str, state: &str, verifier: &str) -> String {
        let fields = form(&[
            ("response_type", "code"),
            ("client_id", &self.client),
            ("scope", self.scope()),
            ("redirect_uri", back),
            ("state", state),
            ("code_challenge", &challenge(verifier)),
            ("code_challenge_method", "S256"),
        ]);
        format!("{}?{fields}", self.authorize)
    }

    /// Whose the code is.
    fn whose(&self, code: &str, back: &str, verifier: &str) -> Result<Account, Refused> {
        let mut fields = vec![
            ("grant_type", "authorization_code"),
            ("client_id", self.client.as_str()),
            ("code", code),
            ("redirect_uri", back),
            ("code_verifier", verifier),
        ];
        if let Some(secret) = &self.secret {
            fields.push(("client_secret", secret));
        }
        let answer = json(&fetch::post(&self.token, &form(&fields), LIMIT)?)?;
        let token = answer["access_token"].as_str().ok_or(Refused::Odd)?;
        let me = json(&fetch::text_for(&self.me, token, LIMIT)?)?;
        let text = |key: &str| me[key].as_str().filter(|text| !text.trim().is_empty());
        let (id, name) = match self.maker {
            Maker::Discord => (text("id"), text("global_name").or(text("username"))),
            Maker::Google => (text("sub"), text("name").or(text("given_name"))),
        };
        Ok(Account {
            maker: self.maker,
            id: id.ok_or(Refused::Odd)?.to_owned(),
            // As long as a name is let to be on the screen.
            name: name.unwrap_or("Jugador").trim().chars().take(40).collect(),
        })
    }
}

fn json(text: &str) -> Result<Value, Refused> {
    serde_json::from_str(text).map_err(|_| Refused::Odd)
}

/// The applications this copy was built with.
pub fn doors() -> Vec<Door> {
    doors_of(
        option_env!("HYPER30X_DISCORD"),
        option_env!("HYPER30X_GOOGLE"),
        option_env!("HYPER30X_GOOGLE_SECRETO"),
    )
}

fn doors_of(discord: Option<&str>, google: Option<&str>, secret: Option<&str>) -> Vec<Door> {
    let full = |id: &&str| !id.trim().is_empty();
    let doors = [
        discord
            .filter(full)
            .map(|id| Door::new(Maker::Discord, id, None)),
        google
            .filter(full)
            .map(|id| Door::new(Maker::Google, id, secret.filter(full))),
    ];
    doors.into_iter().flatten().collect()
}

/// The account the player signed in with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    #[serde(rename = "con")]
    pub maker: Maker,
    #[serde(rename = "numero")]
    pub id: String,
    #[serde(rename = "nombre")]
    pub name: String,
}

impl Account {
    fn file(data_dir: &Path) -> PathBuf {
        data_dir.join("cuenta.toml")
    }

    /// The one kept, if there is one.
    pub fn load(data_dir: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(Self::file(data_dir)).ok()?;
        let account: Self = toml::from_str(&text).ok()?;
        (!account.id.is_empty()).then_some(account)
    }

    pub fn save(&self, data_dir: &Path) -> std::io::Result<()> {
        let text = toml::to_string(self).map_err(std::io::Error::other)?;
        std::fs::create_dir_all(data_dir)?;
        std::fs::write(Self::file(data_dir), text)
    }

    /// Signs out.
    pub fn forget(data_dir: &Path) -> std::io::Result<()> {
        match std::fs::remove_file(Self::file(data_dir)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            done => done,
        }
    }
}

/// Whether the game may start from the command line: the launcher is where
/// the player signs in.
pub fn let_in() -> anyhow::Result<()> {
    if !doors().is_empty() {
        let data_dir = hyper30x_core::Config::load()?.data_dir;
        anyhow::ensure!(
            Account::load(&data_dir).is_some(),
            "abre Hyper30X y entra con Discord o con Google"
        );
    }
    Ok(())
}

/// Why nobody came in.
#[derive(Debug)]
pub enum Refused {
    /// The player said no on the maker's page.
    Declined,
    /// They did not say anything in [`PATIENCE`].
    Late,
    /// They went back on it in Hyper30X.
    Cancelled,
    /// Another program hears [`PORT`].
    Busy,
    /// The browser did not open.
    NoBrowser,
    /// The maker's answer is not as it should be.
    Odd,
    Fetch(Failed),
}

impl From<Failed> for Refused {
    fn from(failed: Failed) -> Self {
        Refused::Fetch(failed)
    }
}

/// A signing in that goes on.
pub struct Entry {
    stopped: Arc<AtomicBool>,
    thread: JoinHandle<Result<Account, Refused>>,
}

impl Entry {
    /// Opens the page of `door` in the player's browser, and hears what it
    /// answers in a thread of its own.
    pub fn start(door: Door) -> Self {
        Self::with(door, PORT, PATIENCE, browse)
    }

    fn with(
        door: Door,
        port: u16,
        patience: Duration,
        open: impl Fn(&str) -> bool + Send + 'static,
    ) -> Self {
        let stopped = Arc::new(AtomicBool::new(false));
        let theirs = stopped.clone();
        Self {
            stopped,
            thread: std::thread::spawn(move || enter(&door, port, patience, &open, &theirs)),
        }
    }

    pub fn cancel(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    /// How it ended, once it has.
    pub fn poll(entry: &mut Option<Self>) -> Option<Result<Account, Refused>> {
        if !entry.as_ref()?.thread.is_finished() {
            return None;
        }
        let ended = entry.take()?.thread.join();
        Some(ended.unwrap_or(Err(Refused::Odd)))
    }
}

fn enter(
    door: &Door,
    port: u16,
    patience: Duration,
    open: &dyn Fn(&str) -> bool,
    stopped: &AtomicBool,
) -> Result<Account, Refused> {
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|_| Refused::Busy)?;
    let port = listener.local_addr().map_err(|_| Refused::Busy)?.port();
    listener.set_nonblocking(true).map_err(|_| Refused::Busy)?;
    let back = format!("http://127.0.0.1:{port}{PAGE}");
    let (state, verifier) = (unguessable(), unguessable());
    if !open(&door.page(&back, &state, &verifier)) {
        return Err(Refused::NoBrowser);
    }
    let start = Instant::now();
    loop {
        if stopped.load(Ordering::Relaxed) {
            return Err(Refused::Cancelled);
        }
        if start.elapsed() > patience {
            return Err(Refused::Late);
        }
        let Ok((stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        match hear(stream, &state) {
            Heard::Nothing => {}
            Heard::No => return Err(Refused::Declined),
            Heard::Code(code) => return door.whose(&code, &back, &verifier),
        }
    }
}

/// What a call to our page was.
#[derive(Debug, PartialEq)]
enum Heard {
    /// Not the maker's answer: the browser after an icon, or anyone else.
    Nothing,
    No,
    Code(String),
}

/// Hears one call, and shows the player a page.
fn hear(mut stream: TcpStream, state: &str) -> Heard {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
    let mut asked = [0; 8192];
    let mut size = 0;
    // The first line is all that counts.
    while !asked[..size].contains(&b'\n') && size < asked.len() {
        match stream.read(&mut asked[size..]) {
            Ok(read) if read > 0 => size += read,
            _ => break,
        }
    }
    let line = String::from_utf8_lossy(&asked[..size]);
    let heard = answer(line.lines().next().unwrap_or_default(), state);
    let (status, text) = match heard {
        Heard::Nothing => ("404 Not Found", ""),
        Heard::No => ("200 OK", "No has entrado. Puedes cerrar esta página."),
        Heard::Code(_) => ("200 OK", "Listo. Cierra esta página y vuelve a Hyper30X."),
    };
    let text = crate::gui::i18n::tr(text);
    let page = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>Hyper30X</title>\
         <body style=\"background:#121316;color:#e8eaee;font:20px 'Segoe UI',sans-serif;\
         display:grid;place-items:center;height:90vh\">{text}</body>"
    );
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    heard
}

/// What the line `GET /cuenta?… HTTP/1.1` says. Without the `state` this
/// signing in gave, it is not its answer, whoever sent it.
fn answer(line: &str, state: &str) -> Heard {
    let Some(query) = line
        .strip_prefix("GET ")
        .and_then(|rest| rest.split(' ').next())
        .and_then(|path| path.strip_prefix(PAGE))
        .and_then(|rest| rest.strip_prefix('?'))
    else {
        return Heard::Nothing;
    };
    let field = |name: &str| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| unescaped(value))
    };
    if field("state").as_deref() != Some(state) {
        return Heard::Nothing;
    }
    match field("code") {
        Some(code) if !code.is_empty() => Heard::Code(code),
        _ => Heard::No,
    }
}

/// `fields` as a form writes them.
fn form(fields: &[(&str, &str)]) -> String {
    let fields: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{name}={}", escaped(value)))
        .collect();
    fields.join("&")
}

fn escaped(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect()
}

fn unescaped(text: &str) -> String {
    let mut out = Vec::new();
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        out.push(match byte {
            b'+' => b' ',
            b'%' => {
                let pair = [bytes.next(), bytes.next()];
                let hex = |byte: Option<u8>| char::from(byte?).to_digit(16);
                match (hex(pair[0]), hex(pair[1])) {
                    (Some(high), Some(low)) => (high * 16 + low) as u8,
                    _ => b'?',
                }
            }
            byte => byte,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// PKCE's mark of `verifier`: only who has the verifier can use the code.
fn challenge(verifier: &str) -> String {
    let mut hash = Sha256::new();
    hash.add(verifier.as_bytes());
    base64url(&hash.bytes())
}

/// Base64 for addresses, without its filling (RFC 4648, 5).
fn base64url(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for three in bytes.chunks(3) {
        let at = |i: usize| u32::from(three.get(i).copied().unwrap_or(0));
        let bits = (at(0) << 16) | (at(1) << 8) | at(2);
        for i in 0..=three.len() {
            let letter = (bits >> (18 - 6 * i)) & 63;
            out.push(char::from(LETTERS[letter as usize]));
        }
    }
    out
}

/// 32 bytes of Windows' own randomness, as text.
#[cfg(windows)]
fn unguessable() -> String {
    use windows_sys::Win32::Security::Cryptography::{
        BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
    };
    let mut bytes = [0u8; 32];
    // SAFETY: a buffer with its length, and no algorithm but Windows' own.
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    assert_eq!(status, 0, "the randomness of Windows");
    base64url(&bytes)
}

#[cfg(not(windows))]
fn unguessable() -> String {
    unreachable!("the launcher is for Windows")
}

/// Opens `page` in the player's browser.
#[cfg(windows)]
fn browse(page: &str) -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_sys::w;
    let page: Vec<u16> = page.encode_utf16().chain([0]).collect();
    // SAFETY: texts that end in a zero and outlive the call.
    let done = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            w!("open"),
            page.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Above 32 it went well.
    done as usize > 32
}

#[cfg(not(windows))]
fn browse(_: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::mpsc::channel;

    /// A maker for this test alone: its answers one after another, and what
    /// it was asked.
    fn maker(answers: Vec<String>) -> (String, std::sync::mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (tell, asked) = channel();
        std::thread::spawn(move || {
            for answer in answers {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_millis(200)))
                    .unwrap();
                let (mut all, mut part) = (Vec::new(), [0; 4096]);
                while let Ok(read) = stream.read(&mut part) {
                    if read == 0 {
                        break;
                    }
                    all.extend_from_slice(&part[..read]);
                }
                let _ = tell.send(String::from_utf8(all).unwrap());
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                    answer.len()
                );
            }
        });
        (address, asked)
    }

    fn door(maker: Maker, address: &str) -> Door {
        Door {
            authorize: format!("{address}/authorize"),
            token: format!("{address}/token"),
            me: format!("{address}/me"),
            ..Door::new(maker, "1234", None)
        }
    }

    /// A field of the page the browser is sent to.
    fn field(page: &str, name: &str) -> String {
        let query = page.split_once('?').unwrap().1;
        let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
        unescaped(pairs.find(|(key, _)| *key == name).unwrap().1)
    }

    /// Opens `address`, as the browser does.
    fn visit(address: &str) {
        let (host, path) = address
            .strip_prefix("http://")
            .and_then(|rest| rest.split_once('/'))
            .unwrap();
        // The door may be closed by then: it has its answer.
        let Ok(mut stream) = TcpStream::connect(host) else {
            return;
        };
        let _ = write!(stream, "GET /{path} HTTP/1.1\r\nHost: {host}\r\n\r\n");
        let _ = stream.read_to_string(&mut String::new());
    }

    fn end(entry: Entry) -> Result<Account, Refused> {
        let mut entry = Some(entry);
        let start = Instant::now();
        loop {
            if let Some(ended) = Entry::poll(&mut entry) {
                return ended;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "it never ended");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// An entry whose player answers the page with each of `say(state)`,
    /// and the pages opened.
    fn entry(
        door: Door,
        say: impl Fn(&str) -> Vec<String> + Send + Sync + 'static,
    ) -> (Entry, Arc<Mutex<Vec<String>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let pages = seen.clone();
        let open = move |page: &str| {
            pages.lock().unwrap().push(page.to_owned());
            let back = field(page, "redirect_uri");
            let queries = say(&field(page, "state"));
            std::thread::spawn(move || {
                for query in queries {
                    visit(&format!("{back}?{query}"));
                }
            });
            true
        };
        (Entry::with(door, 0, PATIENCE, open), seen)
    }

    #[test]
    fn discord_says_who_the_player_is() {
        let (address, asked) = maker(vec![
            r#"{"access_token": "abc", "token_type": "Bearer"}"#.into(),
            r#"{"id": "99", "username": "ana_", "global_name": "Ana"}"#.into(),
        ]);
        let (entry, pages) = entry(door(Maker::Discord, &address), |state| {
            vec![format!("code=c%2Fd&state={state}")]
        });
        let account = end(entry).unwrap();
        assert_eq!(
            (account.maker, account.id.as_str(), account.name.as_str()),
            (Maker::Discord, "99", "Ana")
        );
        let page = pages.lock().unwrap()[0].clone();
        assert_eq!(field(&page, "scope"), "identify");
        assert_eq!(field(&page, "code_challenge_method"), "S256");
        // The code goes with the verifier of the mark the page was given.
        let token = asked.recv().unwrap();
        assert!(token.starts_with("POST /token "), "{token}");
        assert!(token.contains("application/x-www-form-urlencoded"));
        let body = format!("?{}", token.split("\r\n\r\n").nth(1).unwrap());
        assert_eq!(field(&body, "code"), "c/d");
        assert_eq!(field(&body, "client_id"), "1234");
        assert_eq!(field(&body, "redirect_uri"), field(&page, "redirect_uri"));
        assert_eq!(
            challenge(&field(&body, "code_verifier")),
            field(&page, "code_challenge")
        );
        assert!(!body.contains("client_secret"));
        let me = asked.recv().unwrap();
        assert!(me.starts_with("GET /me "), "{me}");
        assert!(me.contains("Authorization: Bearer abc\r\n"), "{me}");
    }

    #[test]
    fn google_does_too() {
        let (address, _asked) = maker(vec![
            r#"{"access_token": "abc"}"#.into(),
            r#"{"sub": "7", "name": "Ana P"}"#.into(),
        ]);
        let (entry, pages) = entry(door(Maker::Google, &address), |state| {
            vec![format!("state={state}&code=x&scope=openid")]
        });
        let account = end(entry).unwrap();
        assert_eq!((account.id.as_str(), account.name.as_str()), ("7", "Ana P"));
        assert_eq!(field(&pages.lock().unwrap()[0], "scope"), "openid profile");
    }

    #[test]
    fn an_answer_that_is_not_to_this_signing_in_is_not_heard() {
        let (address, _asked) = maker(vec![
            r#"{"access_token": "abc"}"#.into(),
            r#"{"id": "1", "username": "ana"}"#.into(),
        ]);
        let (entry, _) = entry(door(Maker::Discord, &address), |state| {
            vec![
                "code=robado&state=otro".into(),
                "code=robado".into(),
                format!("code=bueno&state={state}"),
            ]
        });
        // Without a name to show, the account's own.
        assert_eq!(end(entry).unwrap().name, "ana");
    }

    #[test]
    fn a_no_is_a_no() {
        let (entry, _) = entry(door(Maker::Discord, "http://127.0.0.1:9"), |state| {
            vec![format!("error=access_denied&state={state}")]
        });
        assert!(matches!(end(entry), Err(Refused::Declined)));
    }

    #[test]
    fn it_can_be_cancelled_and_does_not_wait_for_ever() {
        let door = || door(Maker::Discord, "http://127.0.0.1:9");
        let (waiting, _) = entry(door(), |_| vec![]);
        waiting.cancel();
        assert!(matches!(end(waiting), Err(Refused::Cancelled)));
        let late = Entry::with(door(), 0, Duration::ZERO, |_| true);
        assert!(matches!(end(late), Err(Refused::Late)));
        let closed = Entry::with(door(), 0, PATIENCE, |_| false);
        assert!(matches!(end(closed), Err(Refused::NoBrowser)));
        // Another program at the door.
        let taken = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = taken.local_addr().unwrap().port();
        let busy = Entry::with(door(), port, PATIENCE, |_| true);
        assert!(matches!(end(busy), Err(Refused::Busy)));
    }

    #[test]
    fn answers_that_are_not_as_they_should_let_nobody_in() {
        for answers in [
            vec!["<html>".to_owned()],
            vec![r#"{"error": "invalid_grant"}"#.to_owned()],
            vec![r#"{"access_token": "a"}"#.to_owned(), "{}".to_owned()],
        ] {
            let (address, _asked) = maker(answers);
            let (entry, _) = entry(door(Maker::Discord, &address), |state| {
                vec![format!("code=x&state={state}")]
            });
            assert!(matches!(end(entry), Err(Refused::Odd)));
        }
    }

    #[test]
    fn the_account_is_kept_and_forgotten() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Account::load(dir.path()), None);
        let account = Account {
            maker: Maker::Discord,
            id: "99".into(),
            name: "Ana \"la\" primera".into(),
        };
        account.save(dir.path()).unwrap();
        assert_eq!(Account::load(dir.path()), Some(account));
        Account::forget(dir.path()).unwrap();
        Account::forget(dir.path()).unwrap();
        assert_eq!(Account::load(dir.path()), None);
        std::fs::write(Account::file(dir.path()), "con = \"nadie\"").unwrap();
        assert_eq!(Account::load(dir.path()), None);
    }

    #[test]
    fn only_the_makers_it_was_built_with_are_asked() {
        let of = |discord, google| -> Vec<Maker> {
            let doors = doors_of(discord, google, Some(""));
            assert!(doors.iter().all(|door| door.secret.is_none()));
            doors.iter().map(|door| door.maker).collect()
        };
        assert!(of(None, None).is_empty());
        assert!(of(Some(""), Some(" ")).is_empty());
        assert_eq!(of(None, Some("a")), [Maker::Google]);
        assert_eq!(of(Some("a"), Some("b")), [Maker::Discord, Maker::Google]);
    }

    #[test]
    fn the_marks_are_the_standards_own() {
        // RFC 7636, appendix B.
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let (one, other) = (unguessable(), unguessable());
        assert_eq!(one.len(), 43);
        assert_ne!(one, other);
        assert_eq!(unescaped(&escaped("ñ a&b=c/%")), "ñ a&b=c/%");
        assert_eq!(unescaped("a+b%zz%4"), "a b??");
    }
}
