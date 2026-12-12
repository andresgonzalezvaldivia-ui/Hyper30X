//! Taking a file off the internet, with Windows' own web client: to a file
//! beside where it goes, its SHA-256 worked out as it comes, and put in its
//! place only when that is the one asked for. What is taken is only ever a
//! file the launcher names itself, from its author's own page.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// How a download goes, and the way to stop it from another thread.
#[derive(Default)]
pub struct Progress {
    done: AtomicU64,
    stopped: AtomicBool,
}

impl Progress {
    /// The bytes here so far.
    pub fn done(&self) -> u64 {
        self.done.load(Ordering::Relaxed)
    }

    /// Stops it: it ends in [`Failed::Stopped`].
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }

    fn add(&self, bytes: usize) {
        self.done.fetch_add(bytes as u64, Ordering::Relaxed);
    }
}

/// Why a file did not come.
#[derive(Debug)]
pub enum Failed {
    /// The connection: Windows' error.
    Net(u32),
    /// The page answered this instead of giving the file.
    Page(u32),
    /// What came is not the file asked for.
    Changed,
    Stopped,
    Disk(io::Error),
}

impl From<io::Error> for Failed {
    fn from(error: io::Error) -> Self {
        Failed::Disk(error)
    }
}

/// Takes the file at `url`, whose SHA-256 is `sha256`, to `target`, whose
/// folder is made. One already there is left as it is. Nothing is left
/// when it fails.
pub fn fetch(url: &str, sha256: &str, target: &Path, progress: &Progress) -> Result<(), Failed> {
    if let Some(size) = already(sha256, target) {
        progress.add(size);
        return Ok(());
    }
    if let Some(folder) = target.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut partial = target.as_os_str().to_owned();
    partial.push(".partial");
    let partial = Path::new(&partial);
    let result =
        take(url, sha256, partial, progress).and_then(|()| Ok(std::fs::rename(partial, target)?));
    if result.is_err() {
        let _ = std::fs::remove_file(partial);
    }
    result
}

/// The page at `url`, as text, if it is no longer than `limit` bytes.
pub fn text(url: &str, limit: usize) -> Result<String, Failed> {
    whole(url, &Asked::default(), limit)
}

/// The same, shown only to the bearer of `token`.
pub fn text_for(url: &str, token: &str, limit: usize) -> Result<String, Failed> {
    let head = format!("Authorization: Bearer {token}\r\n");
    whole(url, &Asked { head, form: None }, limit)
}

/// What the page at `url` answers to a form.
pub fn post(url: &str, form: &str, limit: usize) -> Result<String, Failed> {
    let asked = Asked {
        head: "Content-Type: application/x-www-form-urlencoded\r\nAccept: application/json\r\n"
            .to_owned(),
        form: Some(form),
    };
    whole(url, &asked, limit)
}

fn whole(url: &str, asked: &Asked, limit: usize) -> Result<String, Failed> {
    let mut page = Vec::new();
    ask(url, asked, |bytes| {
        page.extend_from_slice(bytes);
        if page.len() > limit {
            return Err(Failed::Changed);
        }
        Ok(())
    })?;
    String::from_utf8(page).map_err(|_| Failed::Changed)
}

/// The size of the file at `target`, if it is the one asked for.
fn already(sha256: &str, target: &Path) -> Option<usize> {
    let mut file = File::open(target).ok()?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    let mut size = 0;
    loop {
        match file.read(&mut buffer).ok()? {
            0 => break,
            read => {
                hash.add(&buffer[..read]);
                size += read;
            }
        }
    }
    (hash.hex() == sha256).then_some(size)
}

fn take(url: &str, sha256: &str, partial: &Path, progress: &Progress) -> Result<(), Failed> {
    let mut file = File::create(partial)?;
    let mut hash = Sha256::new();
    ask(url, &Asked::default(), |bytes| {
        if progress.is_stopped() {
            return Err(Failed::Stopped);
        }
        file.write_all(bytes)?;
        hash.add(bytes);
        progress.add(bytes.len());
        Ok(())
    })?;
    if hash.hex() == sha256 {
        Ok(())
    } else {
        Err(Failed::Changed)
    }
}

/// What a page is asked with.
#[derive(Default)]
struct Asked<'a> {
    /// Lines for its head, each with its end. A page asked with any is not
    /// followed elsewhere: they are for that server alone.
    head: String,
    /// The form it is sent, if it is one.
    form: Option<&'a str>,
}

/// Gives `each` the bytes of the page at `url`, as they come.
#[cfg(windows)]
fn ask(
    url: &str,
    asked: &Asked,
    mut each: impl FnMut(&[u8]) -> Result<(), Failed>,
) -> Result<(), Failed> {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Networking::WinHttp::*;
    use windows_sys::w;

    /// A handle of the web client, closed when done with.
    struct Handle(*mut c_void);
    impl Handle {
        fn new(handle: *mut c_void) -> Result<Self, Failed> {
            if handle.is_null() {
                Err(last())
            } else {
                Ok(Self(handle))
            }
        }
    }
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: opened by this function and closed once.
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
    fn last() -> Failed {
        // SAFETY: a plain query.
        Failed::Net(unsafe { GetLastError() })
    }
    fn well(done: i32) -> Result<(), Failed> {
        if done == 0 { Err(last()) } else { Ok(()) }
    }
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();

    let bad = || Failed::Net(ERROR_WINHTTP_INVALID_URL);
    let (scheme, rest) = url.split_once("://").ok_or_else(bad)?;
    let (host, path) = rest.split_once('/').ok_or_else(bad)?;
    let secure = scheme == "https";
    let (host, port) = match host.split_once(':') {
        Some((host, port)) => (host, port.parse().map_err(|_| bad())?),
        None => (host, if secure { 443 } else { 80 }),
    };
    let (host, path) = (wide(host), wide(&format!("/{path}")));
    let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };

    // SAFETY: every text ends in a zero and outlives its call, every buffer
    // is given with its length, and the handles are closed after their
    // children (dropped in the opposite order they are made).
    unsafe {
        let proxy = WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY;
        let session = Handle::new(WinHttpOpen(w!("launcher/1.0"), proxy, null(), null(), 0))?;
        well(WinHttpSetTimeouts(
            session.0, 15_000, 15_000, 30_000, 30_000,
        ))?;
        let server = Handle::new(WinHttpConnect(session.0, host.as_ptr(), port, 0))?;
        let page = Handle::new(WinHttpOpenRequest(
            server.0,
            if asked.form.is_some() {
                w!("POST")
            } else {
                w!("GET")
            },
            path.as_ptr(),
            null(),
            null(),
            null(),
            flags,
        ))?;
        let head = wide(&asked.head);
        if !asked.head.is_empty() {
            let never = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
            well(WinHttpSetOption(
                page.0,
                WINHTTP_OPTION_REDIRECT_POLICY,
                (&raw const never).cast(),
                4,
            ))?;
            well(WinHttpAddRequestHeaders(
                page.0,
                head.as_ptr(),
                u32::MAX,
                WINHTTP_ADDREQ_FLAG_ADD,
            ))?;
        }
        let form = asked.form.unwrap_or_default();
        let size = form.len() as u32;
        well(WinHttpSendRequest(
            page.0,
            null(),
            0,
            form.as_ptr().cast(),
            size,
            size,
            0,
        ))?;
        well(WinHttpReceiveResponse(page.0, null_mut()))?;
        let number = |what: u32| {
            let (mut value, mut size) = (0u32, 4u32);
            let what = what | WINHTTP_QUERY_FLAG_NUMBER;
            let there = WinHttpQueryHeaders(
                page.0,
                what,
                null(),
                (&raw mut value).cast(),
                &mut size,
                null_mut(),
            );
            (there != 0).then_some(value)
        };
        match number(WINHTTP_QUERY_STATUS_CODE) {
            Some(200) => {}
            other => return Err(Failed::Page(other.unwrap_or(0))),
        }
        let mut buffer = vec![0u8; 1 << 16];
        let mut left = number(WINHTTP_QUERY_CONTENT_LENGTH);
        loop {
            let mut read = 0u32;
            well(WinHttpReadData(
                page.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
            ))?;
            if read == 0 {
                break;
            }
            left = left.map(|left| left.saturating_sub(read));
            each(&buffer[..read as usize])?;
        }
        if left.is_some_and(|left| left > 0) {
            return Err(Failed::Net(ERROR_WINHTTP_CONNECTION_ERROR));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn ask(_: &str, _: &Asked, _: impl FnMut(&[u8]) -> Result<(), Failed>) -> Result<(), Failed> {
    Err(Failed::Net(0))
}

/// Windows' own SHA-256.
#[cfg(windows)]
pub struct Sha256(windows_sys::Win32::Security::Cryptography::BCRYPT_HASH_HANDLE);

#[cfg(windows)]
impl Sha256 {
    pub fn new() -> Self {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::Security::Cryptography::{
            BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash,
        };
        let mut hash = null_mut();
        // SAFETY: the algorithm's own handle of Windows 10 on; Windows
        // keeps the memory of the hash.
        let status = unsafe {
            BCryptCreateHash(
                BCRYPT_SHA256_ALG_HANDLE,
                &mut hash,
                null_mut(),
                0,
                null(),
                0,
                0,
            )
        };
        assert_eq!(status, 0, "SHA-256 of Windows");
        Self(hash)
    }

    pub fn add(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(1 << 30) {
            // SAFETY: a live hash and a buffer with its length.
            let status = unsafe {
                windows_sys::Win32::Security::Cryptography::BCryptHashData(
                    self.0,
                    part.as_ptr(),
                    part.len() as u32,
                    0,
                )
            };
            assert_eq!(status, 0, "SHA-256 of Windows");
        }
    }

    /// The fingerprint, in the small letters it is published in.
    pub fn hex(self) -> String {
        let bytes = self.bytes();
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// The fingerprint.
    pub fn bytes(self) -> [u8; 32] {
        let mut out = [0u8; 32];
        // SAFETY: a live hash, finished once, and a buffer of its size.
        let status = unsafe {
            windows_sys::Win32::Security::Cryptography::BCryptFinishHash(
                self.0,
                out.as_mut_ptr(),
                32,
                0,
            )
        };
        assert_eq!(status, 0, "SHA-256 of Windows");
        out
    }
}

#[cfg(windows)]
impl Drop for Sha256 {
    fn drop(&mut self) {
        // SAFETY: made by `new` and destroyed once.
        unsafe { windows_sys::Win32::Security::Cryptography::BCryptDestroyHash(self.0) };
    }
}

/// Elsewhere nothing is downloaded, and nothing is what it should be.
#[cfg(not(windows))]
pub struct Sha256;

#[cfg(not(windows))]
impl Sha256 {
    pub fn new() -> Self {
        Self
    }

    pub fn add(&mut self, _: &[u8]) {}

    pub fn hex(self) -> String {
        String::new()
    }

    pub fn bytes(self) -> [u8; 32] {
        [0; 32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    /// A web server for this test alone, which gives `answers` one after
    /// another; its address.
    fn serve(answers: Vec<Vec<u8>>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for answer in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut asked = [0; 2048];
                let _ = stream.read(&mut asked);
                let _ = stream.write_all(&answer);
            }
        });
        address
    }

    fn page(status: &str, body: &[u8]) -> Vec<u8> {
        let length = body.len();
        let head =
            format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n");
        [head.as_bytes(), body].concat()
    }

    /// What `fetch` does with a server that gives `answers`, and the folder
    /// it was told to leave the file in (as `file.bin`).
    fn taken(answers: Vec<Vec<u8>>, sha256: &str) -> (Result<(), Failed>, tempfile::TempDir, u64) {
        let dir = tempfile::tempdir().unwrap();
        let progress = Progress::default();
        let url = format!("{}/file.bin", serve(answers));
        let target = dir.path().join("sub").join("file.bin");
        let result = fetch(&url, sha256, &target, &progress);
        (result, dir, progress.done())
    }

    fn left(dir: &tempfile::TempDir) -> Vec<String> {
        let files = std::fs::read_dir(dir.path().join("sub"))
            .into_iter()
            .flatten();
        files
            .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_page_is_read_as_text_up_to_a_size() {
        let of = |answer: Vec<u8>, limit| text(&format!("{}/x", serve(vec![answer])), limit);
        let hello = || page("200 OK", "¡hola!".as_bytes());
        assert_eq!(of(hello(), 100).unwrap(), "¡hola!");
        assert!(matches!(of(hello(), 3), Err(Failed::Changed)));
        let not_text = page("200 OK", &[0xFF, 0xFE, 0x00]);
        assert!(matches!(of(not_text, 100), Err(Failed::Changed)));
        let gone = page("404 Not Found", b"");
        assert!(matches!(of(gone, 100), Err(Failed::Page(404))));
    }

    #[test]
    fn the_fingerprint_is_sha_256() {
        let of = |bytes: &[u8]| {
            let mut hash = Sha256::new();
            hash.add(bytes);
            hash.hex()
        };
        assert_eq!(of(b"hello"), HELLO);
        assert_eq!(
            of(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn a_file_comes_whole_to_its_place() {
        let (result, dir, done) = taken(vec![page("200 OK", b"hello")], HELLO);
        result.unwrap();
        assert_eq!(done, 5);
        assert_eq!(left(&dir), ["file.bin"]);
        assert_eq!(
            std::fs::read(dir.path().join("sub/file.bin")).unwrap(),
            b"hello"
        );
    }

    #[test]
    fn a_page_that_sends_elsewhere_is_followed() {
        // As a release's file on GitHub, which is kept on another server.
        let there = serve(vec![page("200 OK", b"hello")]);
        let moved = format!(
            "HTTP/1.1 302 Found\r\nLocation: {there}/x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let (result, dir, _) = taken(vec![moved.into_bytes()], HELLO);
        result.unwrap();
        assert_eq!(left(&dir), ["file.bin"]);
    }

    #[test]
    fn what_is_not_the_file_asked_for_is_thrown_away() {
        let (result, dir, _) = taken(vec![page("200 OK", b"hullo")], HELLO);
        assert!(matches!(result, Err(Failed::Changed)), "{result:?}");
        assert!(left(&dir).is_empty());
    }

    #[test]
    fn a_page_that_is_not_there_is_told() {
        let (result, dir, _) = taken(vec![page("404 Not Found", b"nothing here")], HELLO);
        assert!(matches!(result, Err(Failed::Page(404))), "{result:?}");
        assert!(left(&dir).is_empty());
    }

    #[test]
    fn a_connection_that_breaks_leaves_nothing() {
        let whole = page("200 OK", b"hello");
        let (result, dir, _) = taken(vec![whole[..whole.len() - 2].to_vec()], HELLO);
        assert!(matches!(result, Err(Failed::Net(_))), "{result:?}");
        assert!(left(&dir).is_empty());
        // Nobody listening.
        let target = dir.path().join("sub").join("file.bin");
        let result = fetch(
            "http://127.0.0.1:9/file.bin",
            HELLO,
            &target,
            &Progress::default(),
        );
        assert!(matches!(result, Err(Failed::Net(_))), "{result:?}");
    }

    #[test]
    fn a_download_stopped_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let progress = Progress::default();
        progress.stop();
        let url = format!("{}/file.bin", serve(vec![page("200 OK", b"hello")]));
        let target = dir.path().join("sub").join("file.bin");
        let result = fetch(&url, HELLO, &target, &progress);
        assert!(matches!(result, Err(Failed::Stopped)), "{result:?}");
        assert!(left(&dir).is_empty());
    }

    #[test]
    fn a_file_already_there_is_not_taken_again() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("file.bin");
        std::fs::write(&target, b"hello").unwrap();
        // No server: it would fail if it asked.
        let progress = Progress::default();
        fetch("http://127.0.0.1:9/file.bin", HELLO, &target, &progress).unwrap();
        assert_eq!(progress.done(), 5);
    }
}
