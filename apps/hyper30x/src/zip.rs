//! Reading a zip, which is how the mods and some of the makers' files come:
//! files stored or deflated, nothing encrypted and nothing over 4 GB, which
//! is all they use. A zip with a name that leads out of the folder it would
//! be taken out to is refused whole.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

/// A zip, open, and the files in it.
pub struct Zip {
    file: File,
    files: Vec<Entry>,
}

/// A file in a zip.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Its name, folders and all, with `/` between them.
    pub name: String,
    /// Its size once out.
    pub size: u64,
    packed: u64,
    /// Where its own header starts.
    at: u64,
    crc: u32,
    deflated: bool,
}

/// What is wrong with a zip.
#[derive(Debug)]
pub enum Broken {
    /// It is no zip, or its end is missing.
    NotAZip,
    /// This name in it leads out of the folder, or is no name.
    Name(String),
    /// This file is packed in a way [`Zip`] does not read.
    Unread(String),
    /// This file is not what the zip says.
    Damaged(String),
    Disk(io::Error),
}

impl From<io::Error> for Broken {
    fn from(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            Broken::NotAZip
        } else {
            Broken::Disk(error)
        }
    }
}

const END: usize = 22;
const CENTRAL: usize = 46;
const LOCAL: usize = 30;
/// Deflate makes nothing smaller than this many times.
const DEFLATE_LIMIT: u64 = 1032;

impl Zip {
    /// The zip in `file`: what is in it, as its own list says. Sizes are
    /// taken from there, since a file written as it was made has them after
    /// it and not before.
    pub fn open(mut file: File) -> Result<Self, Broken> {
        let length = file.seek(SeekFrom::End(0))?;
        let tail = length.min((END + usize::from(u16::MAX)) as u64);
        let mut end = vec![0; tail as usize];
        file.seek(SeekFrom::Start(length - tail))?;
        file.read_exact(&mut end)?;
        let at = (0..(end.len() + 1).saturating_sub(END))
            .rev()
            .find(|&i| {
                end[i..].starts_with(b"PK\x05\x06")
                    && i + END + usize::from(u16_at(&end, i + 20)) == end.len()
            })
            .ok_or(Broken::NotAZip)?;
        let count = u16_at(&end, at + 10);
        let (size, start) = (u32_at(&end, at + 12), u32_at(&end, at + 16));
        if count == u16::MAX
            || size == u32::MAX
            || start == u32::MAX
            || u64::from(start) + u64::from(size) > length
        {
            return Err(Broken::NotAZip);
        }
        let mut list = vec![0; size as usize];
        file.seek(SeekFrom::Start(u64::from(start)))?;
        file.read_exact(&mut list)?;

        let mut files = Vec::new();
        let mut i = 0;
        for _ in 0..count {
            let head = list
                .get(i..i + CENTRAL)
                .filter(|h| h.starts_with(b"PK\x01\x02"))
                .ok_or(Broken::NotAZip)?;
            let (name, extra, note) = (u16_at(head, 28), u16_at(head, 30), u16_at(head, 32));
            let bytes = list
                .get(i + CENTRAL..i + CENTRAL + usize::from(name))
                .ok_or(Broken::NotAZip)?;
            // The bar of Windows, from a tool of Windows, is the same bar.
            let name = String::from_utf8_lossy(bytes).replace('\\', "/");
            i += CENTRAL + bytes.len() + usize::from(extra) + usize::from(note);
            let folder = name.ends_with('/');
            if !stays_in(name.strip_suffix('/').unwrap_or(&name)) {
                return Err(Broken::Name(name));
            }
            if folder {
                continue;
            }
            let (flags, method) = (u16_at(head, 8), u16_at(head, 10));
            let (packed, size) = (u32_at(head, 20), u32_at(head, 24));
            let at = u32_at(head, 42);
            let encrypted = flags & 1 != 0;
            let over = packed == u32::MAX || size == u32::MAX || at == u32::MAX;
            if encrypted || over || !matches!(method, 0 | 8) {
                return Err(Broken::Unread(name));
            }
            files.push(Entry {
                name,
                size: size.into(),
                packed: packed.into(),
                at: at.into(),
                crc: u32_at(head, 16),
                deflated: method == 8,
            });
        }
        Ok(Self { file, files })
    }

    pub fn files(&self) -> &[Entry] {
        &self.files
    }

    /// The file `entry`, taken out and checked.
    pub fn read(&mut self, entry: &Entry) -> Result<Vec<u8>, Broken> {
        let damaged = || Broken::Damaged(entry.name.clone());
        let cut_short = |error: io::Error| match Broken::from(error) {
            Broken::NotAZip => damaged(),
            other => other,
        };
        let mut head = [0; LOCAL];
        self.file.seek(SeekFrom::Start(entry.at))?;
        self.file.read_exact(&mut head).map_err(cut_short)?;
        if !head.starts_with(b"PK\x03\x04")
            || entry.size > entry.packed.saturating_mul(DEFLATE_LIMIT)
        {
            return Err(damaged());
        }
        let skip = i64::from(u16_at(&head, 26)) + i64::from(u16_at(&head, 28));
        self.file.seek(SeekFrom::Current(skip))?;
        let mut packed = Vec::new();
        (&self.file).take(entry.packed).read_to_end(&mut packed)?;
        if packed.len() as u64 != entry.packed {
            return Err(damaged());
        }
        let out = if entry.deflated {
            let mut out = vec![0; entry.size as usize];
            let mut inflate = zlib_rs::Inflate::new(false, 15);
            let end = inflate.decompress(&packed, &mut out, zlib_rs::InflateFlush::Finish);
            if end != Ok(zlib_rs::Status::StreamEnd) || inflate.total_out() != entry.size {
                return Err(damaged());
            }
            out
        } else {
            packed
        };
        if out.len() as u64 != entry.size || zlib_rs::crc32::crc32(0, &out) != entry.crc {
            return Err(damaged());
        }
        Ok(out)
    }
}

/// Whether a file of this name, taken out into a folder, stays in it.
pub fn stays_in(name: &str) -> bool {
    !name.contains(['\\', ':', '\0'])
        && name
            .split('/')
            .all(|part| !part.is_empty() && !part.ends_with(['.', ' ']))
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A zip with `files` in it, each deflated if it says so.
    pub fn make(files: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data, deflated) in files {
            let packed = if *deflated {
                let mut deflate = zlib_rs::Deflate::new(6, false, 15);
                let mut packed = vec![0; zlib_rs::compress_bound(data.len()) + 16];
                let end = zlib_rs::DeflateFlush::Finish;
                deflate.compress(data, &mut packed, end).unwrap();
                packed.truncate(deflate.total_out() as usize);
                packed
            } else {
                data.to_vec()
            };
            let mut common = Vec::new();
            common.extend(20u16.to_le_bytes());
            common.extend(0u16.to_le_bytes());
            common.extend(if *deflated { 8u16 } else { 0 }.to_le_bytes());
            common.extend([0; 4]);
            common.extend(zlib_rs::crc32::crc32(0, data).to_le_bytes());
            common.extend((packed.len() as u32).to_le_bytes());
            common.extend((data.len() as u32).to_le_bytes());
            common.extend((name.len() as u16).to_le_bytes());
            common.extend(0u16.to_le_bytes());
            central.extend(b"PK\x01\x02\x14\x00");
            central.extend(&common);
            central.extend([0; 10]);
            central.extend((out.len() as u32).to_le_bytes());
            central.extend(name.as_bytes());
            out.extend(b"PK\x03\x04");
            out.extend(&common);
            out.extend(name.as_bytes());
            out.extend(packed);
        }
        let at = out.len() as u32;
        let count = files.len() as u16;
        out.extend(&central);
        out.extend(b"PK\x05\x06\x00\x00\x00\x00");
        out.extend(count.to_le_bytes());
        out.extend(count.to_le_bytes());
        out.extend((central.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out
    }

    fn open(bytes: &[u8]) -> Result<Zip, Broken> {
        let mut file = tempfile::tempfile().unwrap();
        std::io::Write::write_all(&mut file, bytes).unwrap();
        Zip::open(file)
    }

    #[test]
    fn files_stored_and_deflated_come_out_as_they_were() {
        let long = b"all work and no play ".repeat(4000);
        let bytes = make(&[
            ("mods/", b"", false),
            ("mods/a.txt", b"hello", false),
            ("mods/Kerosene/b.bin", &long, true),
            ("empty", b"", true),
        ]);
        let mut zip = open(&bytes).unwrap();
        let names: Vec<String> = zip.files().iter().map(|f| f.name.clone()).collect();
        // Folders are not files.
        assert_eq!(names, ["mods/a.txt", "mods/Kerosene/b.bin", "empty"]);
        let files = zip.files().to_vec();
        assert_eq!(zip.read(&files[0]).unwrap(), b"hello");
        assert_eq!(zip.read(&files[1]).unwrap(), long);
        assert_eq!(zip.read(&files[2]).unwrap(), b"");
    }

    #[test]
    fn folders_named_with_windows_bar_are_read_too() {
        // As the zip of 4PlayersCoop, made by an old tool of Windows.
        let zip = open(&make(&[("runtime\\shvi\\coop.ini", b"clones = 3", true)])).unwrap();
        assert_eq!(zip.files()[0].name, "runtime/shvi/coop.ini");
    }

    #[test]
    fn a_name_that_leads_out_refuses_the_whole_zip() {
        for name in [
            "../evil.dll",
            "mods/../../evil.dll",
            "/evil.dll",
            "C:/evil.dll",
            "mods/evil.dll:stream",
            "mods\\..\\evil.dll",
            "mods//evil.dll",
            "mods/./evil.dll",
        ] {
            let bytes = make(&[("fine.txt", b"x", false), (name, b"x", false)]);
            assert!(matches!(open(&bytes), Err(Broken::Name(_))), "{name}");
        }
    }

    #[test]
    fn a_damaged_zip_is_told_not_taken() {
        assert!(matches!(open(b""), Err(Broken::NotAZip)));
        assert!(matches!(open(&[0; 100]), Err(Broken::NotAZip)));
        let data = b"some text, some text, some text".repeat(9);
        let good = make(&[("a.txt", &data, true)]);
        // A byte changed in the file: its check fails, or it does not inflate.
        let mut bad = good.clone();
        bad[40] ^= 0x55;
        let mut zip = open(&bad).unwrap();
        let file = zip.files()[0].clone();
        assert!(zip.read(&file).is_err());
        // Cut short: no end.
        assert!(open(&good[..good.len() - 30]).is_err());
        // A size that is not the file's.
        let mut lying = good.clone();
        let central = good.len() - 22 - (46 + 5);
        lying[central + 24] = lying[central + 24].wrapping_add(1);
        let mut zip = open(&lying).unwrap();
        let file = zip.files()[0].clone();
        assert!(zip.read(&file).is_err());
    }
}
