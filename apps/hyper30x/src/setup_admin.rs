//! What the setup does as administrator, in a process of its own that
//! Windows asks the user's leave for (`Hyper30X --setup-admin`, the second
//! leave after the setup's own): AMD Fluid Motion Frames, the paging files,
//! and the restart into the firmware's setup. It shows nothing; what it did
//! goes to a file the setup names, one line each, `ok <what> <detail>` or
//! `error <what> <why>`, and its exit code is 0 when all of it went well.
//!
//! In a trial (`HYPER30X_SETUP_PRUEBA=1`) it starts without asking
//! (`open`, not `runas`), leaves AMD Fluid Motion Frames as it is, and
//! `crate::pc` keeps the paging files in a key of the user's own and
//! restarts nothing.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::pc;

/// What the setup asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The file to write what was done to.
    pub result: PathBuf,
    /// AMD Fluid Motion Frames on or off.
    pub afmf: Option<bool>,
    /// The paging files Windows starts with from the next start.
    pub paging_files: Option<Vec<String>>,
    /// A restart into the firmware's setup in so many seconds.
    pub firmware_in: Option<u32>,
}

impl Asked {
    /// Its arguments after `--setup-admin`.
    pub fn to_args(&self) -> Vec<String> {
        let mut args = vec!["--result".to_owned(), self.result.display().to_string()];
        if let Some(on) = self.afmf {
            args.extend([
                "--afmf".to_owned(),
                if on { "on" } else { "off" }.to_owned(),
            ]);
        }
        if let Some(entries) = &self.paging_files {
            args.extend(["--paging-files".to_owned(), entries.join("|")]);
        }
        if let Some(seconds) = self.firmware_in {
            args.extend(["--firmware".to_owned(), seconds.to_string()]);
        }
        args
    }

    /// From its arguments after `--setup-admin`.
    pub fn from_args(args: &[OsString]) -> Result<Self, String> {
        let mut asked = Asked::default();
        let mut args = args.iter().map(|a| a.to_string_lossy().into_owned());
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("falta el valor de {flag}"))
            };
            match flag.as_str() {
                "--result" => asked.result = PathBuf::from(value()?),
                "--afmf" => {
                    asked.afmf = Some(match value()?.as_str() {
                        "on" => true,
                        "off" => false,
                        other => return Err(format!("--afmf {other}")),
                    })
                }
                "--paging-files" => {
                    let entries: Vec<String> =
                        value()?.split('|').map(|e| e.trim().to_owned()).collect();
                    if entries.is_empty() || !entries.iter().all(|e| pc::valid_entry(e)) {
                        return Err(format!("--paging-files {entries:?}"));
                    }
                    asked.paging_files = Some(entries);
                }
                "--firmware" => {
                    let seconds = value()?;
                    asked.firmware_in = Some(
                        seconds
                            .parse()
                            .ok()
                            .filter(|s| (5..=600).contains(s))
                            .ok_or_else(|| format!("--firmware {seconds}"))?,
                    );
                }
                other => return Err(format!("no sé qué es {other}")),
            }
        }
        if asked.result.as_os_str().is_empty() {
            return Err("falta --result".to_owned());
        }
        Ok(asked)
    }
}

/// One thing done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    /// `afmf`, `paging-files`, `firmware`.
    pub what: String,
    pub ok: bool,
    pub detail: String,
}

impl Done {
    fn line(&self) -> String {
        format!(
            "{} {} {}",
            if self.ok { "ok" } else { "error" },
            self.what,
            self.detail.replace(['\r', '\n'], " ")
        )
    }

    fn parse(line: &str) -> Option<Self> {
        let mut words = line.splitn(3, ' ');
        let ok = match words.next()? {
            "ok" => true,
            "error" => false,
            _ => return None,
        };
        Some(Done {
            what: words.next()?.to_owned(),
            ok,
            detail: words.next().unwrap_or("").to_owned(),
        })
    }
}

/// What the result file at `path` says was done.
pub fn read_result(path: &Path) -> Vec<Done> {
    std::fs::read_to_string(path)
        .map(|text| text.lines().filter_map(Done::parse).collect())
        .unwrap_or_default()
}

/// The administrator's process: does what `args` ask, writes what it did,
/// and gives the exit code.
pub fn main(args: &[OsString]) -> i32 {
    let asked = match Asked::from_args(args) {
        Ok(asked) => asked,
        Err(_) => return 2,
    };
    let done = run(&asked);
    let text: String = done.iter().map(|d| d.line() + "\n").collect();
    let written = std::fs::write(&asked.result, text).is_ok();
    i32::from(!(written && done.iter().all(|d| d.ok)))
}

/// Does what was asked, the restart last; what is done goes to the result
/// file as soon as it is, so that a process stopped halfway still tells.
pub fn run(asked: &Asked) -> Vec<Done> {
    let mut done = Vec::new();
    let mut note = |what: &str, outcome: Result<String, String>| {
        done.push(match outcome {
            Ok(detail) => Done {
                what: what.to_owned(),
                ok: true,
                detail,
            },
            Err(detail) => Done {
                what: what.to_owned(),
                ok: false,
                detail,
            },
        });
        let text: String = done.iter().map(|d| d.line() + "\n").collect();
        let _ = std::fs::write(&asked.result, text);
    };
    if let Some(on) = asked.afmf {
        let outcome = if pc::trial() {
            Ok("prueba: sin cambiar".to_owned())
        } else {
            match crate::amd::set_afmf(on) {
                Ok(now) if (now == crate::amd::Afmf::On) == on => Ok(now.label().to_owned()),
                Ok(now) => Err(format!("quedó {}", now.label())),
                Err(e) => Err(e),
            }
        };
        note("afmf", outcome);
    }
    if let Some(entries) = &asked.paging_files {
        let outcome = pc::set_paging_files(entries).and_then(|()| {
            // What Windows will read, as it reads it.
            let now = pc::paging_files()?;
            if now == *entries {
                Ok(now.join("|"))
            } else {
                Err(format!("quedó {}", now.join("|")))
            }
        });
        note("paging-files", outcome);
    }
    if let Some(seconds) = asked.firmware_in {
        let outcome = if pc::uefi() {
            pc::restart_into_firmware(seconds).map(|()| seconds.to_string())
        } else {
            Err("el PC no arranca con UEFI: entra en la BIOS a mano al encender".to_owned())
        };
        note("firmware", outcome);
    }
    done
}

/// How starting the administrator's process went.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It ran: what it did, and its exit code.
    Ran(Vec<Done>, u32),
    /// The user said no to Windows.
    Refused,
    Failed(String),
}

/// One argument as `CommandLineToArgvW` reads it back.
pub fn quote(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.to_owned();
    }
    let mut out = String::from('"');
    let mut slashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.extend(std::iter::repeat_n('\\', slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.extend(std::iter::repeat_n('\\', slashes));
                out.push(c);
                slashes = 0;
            }
        }
    }
    out.extend(std::iter::repeat_n('\\', slashes * 2));
    out.push('"');
    out
}

/// Starts this exe as administrator with `asked` (Windows asks the user:
/// the second leave; `window`, the setup's, owns that question) and waits
/// for it. In a trial it starts without asking.
#[cfg(windows)]
pub fn start(asked: &Asked, window: isize) -> Outcome {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError};
    use windows_sys::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx,
    };
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, INFINITE, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    let Ok(exe) = std::env::current_exe() else {
        return Outcome::Failed("no sé dónde está Hyper30X.exe".to_owned());
    };
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let parameters: Vec<String> = std::iter::once("--setup-admin".to_owned())
        .chain(asked.to_args())
        .map(|a| quote(&a))
        .collect();
    let parameters = wide(&parameters.join(" "));
    let file = wide(&exe.display().to_string());
    let verb = wide(if pc::trial() { "open" } else { "runas" });
    let _ = std::fs::remove_file(&asked.result);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: window as _,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        nShow: SW_HIDE as i32,
        ..Default::default()
    };
    // SAFETY: COM for the shell on this thread; every string the call reads
    // lives through it; the process handle it gives is waited on and closed.
    unsafe {
        CoInitializeEx(
            std::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as _,
        );
        if ShellExecuteExW(&mut info) == 0 {
            let error = GetLastError();
            return if error == ERROR_CANCELLED {
                Outcome::Refused
            } else {
                Outcome::Failed(format!("Windows no lo pudo abrir (error {error})"))
            };
        }
        if info.hProcess.is_null() {
            return Outcome::Failed("Windows no dio el proceso".to_owned());
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 0u32;
        GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        Outcome::Ran(read_result(&asked.result), code)
    }
}

#[cfg(not(windows))]
pub fn start(_: &Asked, _: isize) -> Outcome {
    Outcome::Failed("solo en Windows".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_asked_goes_through_the_command_line() {
        let asked = Asked {
            result: PathBuf::from(r"C:\Users\Una Persona\AppData\Local\Hyper30X\data\r.txt"),
            afmf: Some(true),
            paging_files: Some(vec![pc::entry('D', 49152, 65536)]),
            firmware_in: Some(60),
        };
        let args: Vec<OsString> = asked.to_args().into_iter().map(OsString::from).collect();
        assert_eq!(Asked::from_args(&args), Ok(asked.clone()));
        // Undoing: two paging files and AFMF off.
        let undo = Asked {
            afmf: Some(false),
            paging_files: Some(vec![pc::AUTOMATIC.to_owned(), pc::entry('C', 0, 0)]),
            firmware_in: None,
            ..asked
        };
        let args: Vec<OsString> = undo.to_args().into_iter().map(OsString::from).collect();
        assert_eq!(Asked::from_args(&args), Ok(undo));
        // Anything else is refused.
        let refused = |list: &[&str]| {
            Asked::from_args(&list.iter().map(OsString::from).collect::<Vec<_>>()).is_err()
        };
        assert!(refused(&[]));
        assert!(refused(&["--result", "r.txt", "--afmf", "maybe"]));
        assert!(refused(&[
            "--result",
            "r.txt",
            "--paging-files",
            r"D:\x.sys 1 2"
        ]));
        assert!(refused(&["--result", "r.txt", "--firmware", "0"]));
        assert!(refused(&["--result", "r.txt", "--other"]));
        assert!(refused(&["--result"]));
    }

    #[test]
    fn arguments_are_quoted_as_windows_reads_them() {
        assert_eq!(quote("--afmf"), "--afmf");
        assert_eq!(quote(r"C:\a b\c.txt"), r#""C:\a b\c.txt""#);
        assert_eq!(quote(r"D:\pagefile.sys 1 2"), r#""D:\pagefile.sys 1 2""#);
        assert_eq!(quote(r"a b\"), r#""a b\\""#);
        assert_eq!(quote(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(quote(""), r#""""#);
    }

    #[test]
    fn the_result_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("r.txt");
        let done = [
            Done {
                what: "afmf".into(),
                ok: true,
                detail: "encendido".into(),
            },
            Done {
                what: "paging-files".into(),
                ok: false,
                detail: "hace falta ser administrador".into(),
            },
        ];
        let text: String = done.iter().map(|d| d.line() + "\n").collect();
        std::fs::write(&path, text).unwrap();
        assert_eq!(read_result(&path), done);
        assert!(read_result(&dir.path().join("none.txt")).is_empty());
    }
}
