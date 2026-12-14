//! Pattern fills for print then cut layers: a repeating pattern drawn inside the layer's outline
//! and printed, like Design Space's Pattern fill. The pattern is made into the layer's printed
//! picture, so the canvas, the print mat and the saved SVG all use it as they would a photo.

use crate::geometry::Contour;
use egui::{pos2, Pos2};

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Default)]
pub enum PatternKind {
    #[default]
    Stripes,
    PolkaDots,
    Checks,
    Gingham,
    Plaid,
    Chevron,
    Waves,
    Hearts,
    Stars,
    Diamonds,
    /// A picture of the user's own, repeated.
    Picture,
}

impl PatternKind {
    pub const ALL: [PatternKind; 11] = [
        PatternKind::Stripes,
        PatternKind::PolkaDots,
        PatternKind::Checks,
        PatternKind::Gingham,
        PatternKind::Plaid,
        PatternKind::Chevron,
        PatternKind::Waves,
        PatternKind::Hearts,
        PatternKind::Stars,
        PatternKind::Diamonds,
        PatternKind::Picture,
    ];
    pub fn label(self) -> &'static str {
        match self {
            PatternKind::Stripes => "Stripes",
            PatternKind::PolkaDots => "Polka dots",
            PatternKind::Checks => "Checks",
            PatternKind::Gingham => "Gingham",
            PatternKind::Plaid => "Plaid",
            PatternKind::Chevron => "Chevron",
            PatternKind::Waves => "Waves",
            PatternKind::Hearts => "Hearts",
            PatternKind::Stars => "Stars",
            PatternKind::Diamonds => "Diamonds",
            PatternKind::Picture => "Your picture",
        }
    }
}

/// A layer's pattern: what repeats, in which two colours, how big one repeat is and its angle.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct PatternFill {
    pub kind: PatternKind,
    pub fg: [u8; 3],
    pub bg: [u8; 3],
    /// Size of one repeat, in inches.
    pub scale: f32,
    /// Turn of the pattern, in degrees.
    pub angle: f32,
    /// For [`PatternKind::Picture`]: the repeated picture, as base64 PNG.
    #[serde(default)]
    pub picture: Option<String>,
}

impl Default for PatternFill {
    fn default() -> Self {
        Self { kind: PatternKind::Stripes, fg: [0xe8, 0x4a, 0x6f], bg: [0xff, 0xf4, 0xe8], scale: 0.5, angle: 0.0, picture: None }
    }
}

/// A decoded picture for [`PatternKind::Picture`].
pub struct Tile {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

pub fn decode_tile(b64: &str) -> Option<Tile> {
    let img = image::load_from_memory(&crate::imaging::b64_decode(b64)).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    (w > 0 && h > 0).then(|| Tile { w, h, rgba: img.into_raw() })
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] as f32 * (1.0 - t) + b[k] as f32 * t)
}

/// The colour of the pattern at a point, in inches from the layer's top-left corner (alpha 0..1
/// is only below 1 for see-through pictures).
pub fn color_at(p: &PatternFill, tile: Option<&Tile>, x: f32, y: f32) -> [f32; 4] {
    let s = p.scale.max(0.02);
    let (sn, cs) = (-p.angle.to_radians()).sin_cos();
    let (rx, ry) = (x * cs - y * sn, x * sn + y * cs);
    let (tx, ty) = (rx / s, ry / s);
    let (fx, fy) = (tx - tx.floor(), ty - ty.floor());
    let (fg, bg) = (p.fg, p.bg);
    let pick = |on: bool| if on { mix(fg, bg, 0.0) } else { mix(fg, bg, 1.0) };
    let c = match p.kind {
        PatternKind::Stripes => pick(fx < 0.5),
        PatternKind::PolkaDots => {
            // two dots per repeat, in staggered rows
            let d1 = (fx - 0.25).powi(2) + (fy - 0.25).powi(2);
            let d2 = (fx - 0.75).powi(2) + (fy - 0.75).powi(2);
            pick(d1.min(d2) < 0.15f32.powi(2))
        }
        PatternKind::Checks => pick(((tx * 2.0).floor() as i64 + (ty * 2.0).floor() as i64).rem_euclid(2) == 0),
        PatternKind::Gingham => {
            let (a, b) = (fx < 0.5, fy < 0.5);
            mix(fg, bg, match (a, b) {
                (true, true) => 0.0,
                (false, false) => 1.0,
                _ => 0.5,
            })
        }
        PatternKind::Plaid => {
            // wide bands both ways, with thin lines between them
            let band = |f: f32| -> f32 { if f < 0.35 { 1.0 } else if (0.6..0.66).contains(&f) { 0.8 } else { 0.0 } };
            let ink = (band(fx) * 0.55 + band(fy) * 0.55).min(1.0);
            mix(fg, bg, 1.0 - ink)
        }
        PatternKind::Chevron => {
            let v = ty + (fx - 0.5).abs();
            pick(v - v.floor() < 0.5)
        }
        PatternKind::Waves => {
            let v = ty + 0.18 * (fx * std::f32::consts::TAU).sin();
            pick(v - v.floor() < 0.5)
        }
        PatternKind::Hearts => {
            // a heart in each repeat, every other row shifted half a repeat
            let shift = if (ty.floor() as i64).rem_euclid(2) == 1 { 0.5 } else { 0.0 };
            let hx = fx + shift;
            let hx = hx - hx.floor();
            let (u, v) = ((hx - 0.5) * 3.2, -(fy - 0.55) * 3.2);
            pick((u * u + v * v - 1.0).powi(3) - u * u * v.powi(3) <= 0.0)
        }
        PatternKind::Stars => {
            let shift = if (ty.floor() as i64).rem_euclid(2) == 1 { 0.5 } else { 0.0 };
            let sx = fx + shift;
            let (u, v) = (sx - sx.floor() - 0.5, fy - 0.5);
            let r = (u * u + v * v).sqrt();
            // five points: radius goes from 0.3 at a tip to 0.12 between tips
            let a = v.atan2(u) + std::f32::consts::FRAC_PI_2;
            let seg = std::f32::consts::TAU / 5.0;
            let k = ((a.rem_euclid(seg)) / seg - 0.5).abs() * 2.0; // 1 at a tip, 0 between
            pick(r < 0.12 + 0.18 * k)
        }
        PatternKind::Diamonds => pick((fx - 0.5).abs() + (fy - 0.5).abs() < 0.35),
        PatternKind::Picture => match tile {
            Some(t) => {
                // the picture fills one repeat, keeping its shape (scale is its width)
                let aspect = t.h as f32 / t.w as f32;
                let ty2 = ry / (s * aspect);
                let px = ((fx * t.w as f32) as usize).min(t.w - 1);
                let py = (((ty2 - ty2.floor()) * t.h as f32) as usize).min(t.h - 1);
                let i = (py * t.w + px) * 4;
                let a = t.rgba[i + 3] as f32 / 255.0;
                let px = [t.rgba[i] as f32, t.rgba[i + 1] as f32, t.rgba[i + 2] as f32];
                // see-through parts show the background colour
                let c = [0, 1, 2].map(|k| px[k] * a + bg[k] as f32 * (1.0 - a));
                c
            }
            None => pick(false),
        },
    };
    [c[0], c[1], c[2], 1.0]
}

/// Draw the pattern inside a layer's outlines (in its unit box, 0..1 each way) for a layer of
/// `size` inches, at about `dpi` dots per inch. Returns (width, height, RGBA), see-through
/// outside the outlines.
pub fn render(p: &PatternFill, unit: &[Contour], size: [f32; 2], dpi: f32) -> (usize, usize, Vec<u8>) {
    let max_side = 1800.0;
    let dpi = dpi.min(max_side / size[0].max(size[1]).max(0.01));
    let w = ((size[0] * dpi).ceil() as usize).max(1);
    let h = ((size[1] * dpi).ceil() as usize).max(1);
    let tile = if p.kind == PatternKind::Picture { p.picture.as_deref().and_then(decode_tile) } else { None };
    // coverage of the outline (even-odd), 2 x 2 samples per pixel
    const SS: usize = 2;
    let (ws, hs) = (w * SS, h * SS);
    let pts: Vec<Vec<Pos2>> = unit.iter().map(|c| c.iter().map(|q| pos2(q.x * ws as f32, q.y * hs as f32)).collect()).collect();
    let mut cov = vec![0u8; w * h];
    let mut xs: Vec<f32> = Vec::new();
    for y in 0..hs {
        let yc = y as f32 + 0.5;
        xs.clear();
        for c in &pts {
            let n = c.len();
            if n < 3 {
                continue;
            }
            for k in 0..n {
                let (a, b) = (c[k], c[(k + 1) % n]);
                if (a.y <= yc && b.y > yc) || (b.y <= yc && a.y > yc) {
                    xs.push(a.x + (yc - a.y) / (b.y - a.y) * (b.x - a.x));
                }
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for pair in xs.chunks(2) {
            if pair.len() == 2 {
                let x0 = (pair[0] - 0.5).ceil().max(0.0) as usize;
                let x1 = ((pair[1] - 0.5).ceil().max(0.0) as usize).min(ws);
                for x in x0..x1 {
                    cov[(y / SS) * w + x / SS] += 1;
                }
            }
        }
    }
    let mut out = vec![0u8; w * h * 4];
    let inch = |px: f32, len: usize, sz: f32| px / len as f32 * sz;
    for y in 0..h {
        for x in 0..w {
            let n = cov[y * w + x];
            if n == 0 {
                continue;
            }
            // average four samples of the pattern for smooth edges between its colours
            let mut acc = [0.0f32; 3];
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let c = color_at(p, tile.as_ref(), inch(x as f32 + dx, w, size[0]), inch(y as f32 + dy, h, size[1]));
                for k in 0..3 {
                    acc[k] += c[k] / 4.0;
                }
            }
            let i = (y * w + x) * 4;
            out[i] = acc[0].round() as u8;
            out[i + 1] = acc[1].round() as u8;
            out[i + 2] = acc[2].round() as u8;
            out[i + 3] = (n as u32 * 255 / (SS * SS) as u32) as u8;
        }
    }
    (w, h, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<Contour> {
        vec![vec![pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0), pos2(0.0, 0.0)]]
    }

    #[test]
    fn stripes_alternate_every_half_repeat() {
        let p = PatternFill { kind: PatternKind::Stripes, fg: [255, 0, 0], bg: [0, 0, 255], scale: 1.0, angle: 0.0, picture: None };
        assert_eq!(color_at(&p, None, 0.2, 0.5)[0], 255.0);
        assert_eq!(color_at(&p, None, 0.7, 0.5)[2], 255.0);
        assert_eq!(color_at(&p, None, 1.2, 0.5)[0], 255.0);
        // turned 90 degrees, stripes run the other way
        let p90 = PatternFill { angle: 90.0, ..p };
        assert_ne!(color_at(&p90, None, 0.5, 0.2), color_at(&p90, None, 0.5, 0.7));
    }

    #[test]
    fn render_is_see_through_outside_the_shape() {
        let p = PatternFill::default();
        // a triangle: the top-right corner is outside it
        let tri = vec![vec![pos2(0.0, 0.0), pos2(0.0, 1.0), pos2(1.0, 1.0), pos2(0.0, 0.0)]];
        let (w, h, px) = render(&p, &tri, [2.0, 2.0], 50.0);
        assert_eq!((w, h), (100, 100));
        assert_eq!(px[(5 * w + 95) * 4 + 3], 0, "top-right is outside");
        assert_eq!(px[(95 * w + 5) * 4 + 3], 255, "bottom-left is inside");
        let (_, _, sq) = render(&p, &square(), [1.0, 1.0], 40.0);
        assert!(sq.chunks(4).all(|c| c[3] > 0));
    }

    #[test]
    fn every_pattern_uses_both_colours() {
        let pic = {
            let png = crate::imaging::encode_png(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]);
            crate::imaging::b64_encode(&png)
        };
        for kind in PatternKind::ALL {
            let p = PatternFill { kind, fg: [255, 0, 0], bg: [0, 0, 255], scale: 0.5, angle: 0.0, picture: Some(pic.clone()) };
            let (_, _, px) = render(&p, &square(), [2.0, 2.0], 40.0);
            let red = px.chunks(4).filter(|c| c[0] > 200 && c[2] < 50).count();
            let blue = px.chunks(4).filter(|c| c[2] > 200 && c[0] < 50).count();
            assert!(red > 50 && blue > 50, "{kind:?}: red {red}, blue {blue}");
        }
    }

    #[test]
    fn huge_layers_are_capped() {
        let (w, h, _) = render(&PatternFill::default(), &square(), [24.0, 12.0], 150.0);
        assert!(w <= 1800 && h <= 900, "{w} x {h}");
    }
}
