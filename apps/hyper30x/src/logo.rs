//! The Hyper30X logo: a hexagon in a cyan-to-violet gradient around a dark
//! one, with an italic "H" and three speed lines. The launcher draws it from
//! these shapes; [`rgba`] rasterises it (no image library) for the window
//! icon and, from `build.rs`, the executable's icon.

/// A convex polygon in a 256 x 256 square.
pub type Polygon = &'static [(f32, f32)];

/// The gradient hexagon.
pub const OUTER: Polygon = &[
    (128.0, 4.0),
    (235.4, 66.0),
    (235.4, 190.0),
    (128.0, 252.0),
    (20.6, 190.0),
    (20.6, 66.0),
];

/// The dark hexagon inside it.
pub const INNER: Polygon = &[
    (128.0, 24.0),
    (218.1, 76.0),
    (218.1, 180.0),
    (128.0, 232.0),
    (37.9, 180.0),
    (37.9, 76.0),
];

/// The "H" (two slanted bars and the crossbar) and the speed lines.
pub const GLYPH: &[Polygon] = &[
    &[(92.0, 74.0), (118.0, 74.0), (110.0, 182.0), (84.0, 182.0)],
    &[(158.0, 74.0), (184.0, 74.0), (176.0, 182.0), (150.0, 182.0)],
    &[
        (108.0, 116.0),
        (164.0, 116.0),
        (162.0, 140.0),
        (106.0, 140.0),
    ],
    &[(56.0, 100.0), (84.0, 100.0), (83.0, 110.0), (55.0, 110.0)],
    &[(48.0, 123.0), (80.0, 123.0), (79.0, 133.0), (47.0, 133.0)],
    &[(56.0, 146.0), (76.0, 146.0), (75.0, 156.0), (55.0, 156.0)],
];

pub const CYAN: [u8; 3] = [0x00, 0xE5, 0xFF];
pub const VIOLET: [u8; 3] = [0x7C, 0x4D, 0xFF];
pub const DARK: [u8; 3] = [0x0B, 0x10, 0x1E];
const LIGHT_TOP: [u8; 3] = [0xFF, 0xFF, 0xFF];
const LIGHT_BOTTOM: [u8; 3] = [0xB3, 0xF5, 0xFF];

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8
    })
}

/// The outer hexagon's colour at a point: cyan at the top left, violet at
/// the bottom right.
pub fn ring(x: f32, y: f32) -> [u8; 3] {
    mix(CYAN, VIOLET, (x + y - 40.0) / 430.0)
}

/// The glyph's colour at a height: white at the top, pale cyan below.
pub fn light(y: f32) -> [u8; 3] {
    mix(LIGHT_TOP, LIGHT_BOTTOM, (y - 74.0) / 108.0)
}

/// Whether a point is inside a convex polygon (either winding).
pub fn inside(polygon: Polygon, x: f32, y: f32) -> bool {
    let mut sign = 0.0f32;
    for (i, &(ax, ay)) in polygon.iter().enumerate() {
        let (bx, by) = polygon[(i + 1) % polygon.len()];
        let cross = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
        if cross != 0.0 {
            if sign != 0.0 && cross.signum() != sign {
                return false;
            }
            sign = cross.signum();
        }
    }
    true
}

/// The logo's colour at a point of the 256 square, `None` outside it.
pub fn color_at(x: f32, y: f32) -> Option<[u8; 3]> {
    if !inside(OUTER, x, y) {
        return None;
    }
    if GLYPH.iter().any(|p| inside(p, x, y)) {
        return Some(light(y));
    }
    if inside(INNER, x, y) {
        return Some(DARK);
    }
    Some(ring(x, y))
}

/// The logo as `size` x `size` RGBA pixels (straight alpha), 4 x 4 samples
/// a pixel.
pub fn rgba(size: u32) -> Vec<u8> {
    const N: u32 = 4;
    let scale = 256.0 / size as f32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let (mut sum, mut hits) = ([0u32; 3], 0u32);
            for sy in 0..N {
                for sx in 0..N {
                    let x = (px as f32 + (sx as f32 + 0.5) / N as f32) * scale;
                    let y = (py as f32 + (sy as f32 + 0.5) / N as f32) * scale;
                    if let Some(c) = color_at(x, y) {
                        for (s, v) in sum.iter_mut().zip(c) {
                            *s += u32::from(v);
                        }
                        hits += 1;
                    }
                }
            }
            if hits == 0 {
                out.extend([0, 0, 0, 0]);
            } else {
                out.extend(sum.map(|s| (s / hits) as u8));
                out.push((hits * 255 / (N * N)) as u8);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_has_its_parts_where_they_belong() {
        assert_eq!(color_at(2.0, 2.0), None, "corner is transparent");
        assert_eq!(color_at(128.0, 14.0), Some(ring(128.0, 14.0)), "the ring");
        assert_eq!(color_at(128.0, 60.0), Some(DARK), "inside, above the H");
        assert_eq!(color_at(100.0, 128.0), Some(light(128.0)), "the H");
        let pixels = rgba(32);
        assert_eq!(pixels.len(), 32 * 32 * 4);
        assert_eq!(pixels[3], 0, "the top left pixel is clear");
        let centre = ((16 * 32 + 16) * 4) as usize;
        assert_eq!(pixels[centre + 3], 255, "the centre is solid");
    }
}
