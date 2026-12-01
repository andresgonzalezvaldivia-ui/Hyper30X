//! The games' own pictures (their logo, their 1920x1080 picture) and the
//! player's, read from where they are when shown: decoded and made smaller
//! in a thread of their own, then turned into textures.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui;

/// The largest a logo is kept.
pub const LOGO: (u32, u32) = (512, 512);
/// The largest a capture's thumbnail is kept.
pub const THUMB: (u32, u32) = (320, 320);

/// `size` made to fit in `max`, its shape kept, never enlarged.
pub fn fit(size: (u32, u32), max: (u32, u32)) -> (u32, u32) {
    let (w, h) = size;
    if w == 0 || h == 0 {
        return size;
    }
    let scale = (f64::from(max.0) / f64::from(w))
        .min(f64::from(max.1) / f64::from(h))
        .min(1.0);
    let side = |n: u32| ((f64::from(n) * scale).round() as u32).max(1);
    (side(w), side(h))
}

/// The picture at `path`, made to fit in `max`.
pub fn decode(path: &Path, max: (u32, u32)) -> anyhow::Result<egui::ColorImage> {
    let picture = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()?;
    let (w, h) = fit((picture.width(), picture.height()), max);
    let picture = if (w, h) == (picture.width(), picture.height()) {
        picture
    } else {
        picture.resize_exact(w, h, image::imageops::FilterType::Triangle)
    };
    let rgba = picture.to_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

/// A picture asked for: being read, ready, or unreadable.
enum Slot {
    Loading,
    Ready(egui::TextureHandle),
    Failed,
}

/// A picture and the size it was asked at.
type Key = (PathBuf, (u32, u32));

/// The pictures asked for, read by a thread of their own.
pub struct Art {
    ctx: egui::Context,
    slots: HashMap<Key, Slot>,
    ask: Sender<Key>,
    done: Receiver<(Key, Option<egui::ColorImage>)>,
}

impl Art {
    pub fn new(ctx: &egui::Context) -> Self {
        let (ask, asked) = channel::<Key>();
        let (give, done) = channel();
        let repaint = ctx.clone();
        let _ = std::thread::Builder::new()
            .name("hyper30x-arte".into())
            .spawn(move || {
                for key in asked {
                    let picture = decode(&key.0, key.1).ok();
                    if give.send((key, picture)).is_err() {
                        break;
                    }
                    repaint.request_repaint();
                }
            });
        Art {
            ctx: ctx.clone(),
            slots: HashMap::new(),
            ask,
            done,
        }
    }

    /// Takes what the thread has read.
    fn receive(&mut self) {
        while let Ok((key, picture)) = self.done.try_recv() {
            let slot = match picture {
                Some(picture) => Slot::Ready(self.ctx.load_texture(
                    key.0.to_string_lossy(),
                    picture,
                    egui::TextureOptions::LINEAR,
                )),
                None => Slot::Failed,
            };
            self.slots.insert(key, slot);
        }
    }

    /// The picture at `path` fitted in `max`: asked for the first time,
    /// `None` until it is read (or when it cannot be).
    pub fn get(&mut self, path: &Path, max: (u32, u32)) -> Option<egui::TextureHandle> {
        self.receive();
        let key = (path.to_owned(), max);
        match self.slots.get(&key) {
            Some(Slot::Ready(texture)) => Some(texture.clone()),
            Some(_) => None,
            None => {
                let _ = self.ask.send(key.clone());
                self.slots.insert(key, Slot::Loading);
                None
            }
        }
    }

    /// Lets the picture at `path` go (its textures too).
    pub fn forget(&mut self, path: &Path) {
        self.slots.retain(|(p, _), _| p != path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_1920x1080_splash_fits_a_1280x720_screen() {
        assert_eq!(fit((1920, 1080), (1280, 720)), (1280, 720));
        assert_eq!(fit((1920, 1080), (1000, 1000)), (1000, 563));
    }

    #[test]
    fn small_images_are_not_enlarged() {
        assert_eq!(fit((100, 100), (512, 512)), (100, 100));
    }

    #[test]
    fn a_png_on_disk_becomes_a_scaled_image() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("logo.png");
        image::RgbaImage::from_pixel(64, 32, image::Rgba([10, 20, 30, 255]))
            .save(&path)
            .unwrap();
        let picture = decode(&path, (32, 32)).unwrap();
        assert_eq!(picture.size, [32, 16]);
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(decode(&dir.path().join("nada.png"), LOGO).is_err());
    }
}
