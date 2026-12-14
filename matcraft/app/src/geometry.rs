//! Shapes, outlines and simple SVG reading/writing. All sizes are in inches.

use egui::{pos2, Pos2, Vec2};

/// One closed or open outline made of straight segments (curves are flattened).
pub type Contour = Vec<Pos2>;

/// What the machine does with a layer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Operation {
    Cut,
    Draw,
    Score,
    Engrave,
    Deboss,
    Wave,
    Perforate,
    /// Print then cut: the design is printed with its fill, then its outline is cut.
    Print,
    /// Shown on the canvas only; never sent to the machine.
    Guide,
}

impl Operation {
    pub const ALL: [Operation; 9] = [
        Operation::Cut,
        Operation::Draw,
        Operation::Score,
        Operation::Engrave,
        Operation::Deboss,
        Operation::Wave,
        Operation::Perforate,
        Operation::Print,
        Operation::Guide,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Operation::Cut => "Cut",
            Operation::Draw => "Draw",
            Operation::Score => "Score",
            Operation::Engrave => "Engrave",
            Operation::Deboss => "Deboss",
            Operation::Wave => "Wave",
            Operation::Perforate => "Perforate",
            Operation::Print => "Print then cut",
            Operation::Guide => "Guide",
        }
    }
    /// Operations drawn as filled shapes on the canvas.
    pub fn filled(self) -> bool {
        matches!(self, Operation::Cut | Operation::Print | Operation::Wave | Operation::Perforate)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShapeKind {
    Square,
    Circle,
    Triangle,
    Star,
    Heart,
    Hexagon,
    Pentagon,
    Octagon,
    Diamond,
    Rectangle,
    RoundedSquare,
    Oval,
    Plus,
    HalfCircle,
    Shield,
    Line,
}

impl ShapeKind {
    pub const ALL: [ShapeKind; 16] = [
        ShapeKind::Square,
        ShapeKind::Circle,
        ShapeKind::Triangle,
        ShapeKind::Star,
        ShapeKind::Heart,
        ShapeKind::Hexagon,
        ShapeKind::Pentagon,
        ShapeKind::Octagon,
        ShapeKind::Diamond,
        ShapeKind::Rectangle,
        ShapeKind::RoundedSquare,
        ShapeKind::Oval,
        ShapeKind::Plus,
        ShapeKind::HalfCircle,
        ShapeKind::Shield,
        ShapeKind::Line,
    ];

    /// The size a new shape starts at, in inches.
    pub fn default_size(self) -> Vec2 {
        match self {
            ShapeKind::Rectangle | ShapeKind::Oval => egui::vec2(3.0, 1.5),
            ShapeKind::HalfCircle => egui::vec2(1.0, 2.0),
            ShapeKind::Shield => egui::vec2(1.6, 2.0),
            ShapeKind::Line => egui::vec2(3.0, 0.0001),
            _ => egui::vec2(2.0, 2.0),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            ShapeKind::Square => "Square",
            ShapeKind::Circle => "Circle",
            ShapeKind::Triangle => "Triangle",
            ShapeKind::Star => "Star",
            ShapeKind::Heart => "Heart",
            ShapeKind::Hexagon => "Hexagon",
            ShapeKind::Pentagon => "Pentagon",
            ShapeKind::Octagon => "Octagon",
            ShapeKind::Diamond => "Diamond",
            ShapeKind::Rectangle => "Rectangle",
            ShapeKind::RoundedSquare => "Rounded square",
            ShapeKind::Oval => "Oval",
            ShapeKind::Plus => "Plus",
            ShapeKind::HalfCircle => "Half circle",
            ShapeKind::Shield => "Shield",
            ShapeKind::Line => "Score line",
        }
    }

    /// Outline in a unit box (0..1 on both axes, y down).
    pub fn unit_contours(self) -> Vec<Contour> {
        match self {
            ShapeKind::Square => vec![vec![pos2(0., 0.), pos2(1., 0.), pos2(1., 1.), pos2(0., 1.), pos2(0., 0.)]],
            ShapeKind::Circle => vec![regular(64, 0.0)],
            ShapeKind::Triangle => vec![vec![pos2(0.5, 0.), pos2(1., 1.), pos2(0., 1.), pos2(0.5, 0.)]],
            ShapeKind::Hexagon => vec![regular(6, 0.0)],
            ShapeKind::Pentagon => vec![regular(5, 0.0)],
            ShapeKind::Octagon => vec![regular(8, std::f32::consts::PI / 8.0)],
            ShapeKind::Diamond => vec![vec![pos2(0.5, 0.), pos2(1., 0.5), pos2(0.5, 1.), pos2(0., 0.5), pos2(0.5, 0.)]],
            ShapeKind::Rectangle => vec![vec![pos2(0., 0.), pos2(1., 0.), pos2(1., 1.), pos2(0., 1.), pos2(0., 0.)]],
            ShapeKind::Oval => vec![regular(64, 0.0)],
            ShapeKind::RoundedSquare => {
                // corners of radius 0.15
                let r = 0.15;
                let mut c = Vec::new();
                for (cx, cy, a0) in [(1.0 - r, r, -90.0f32), (1.0 - r, 1.0 - r, 0.0), (r, 1.0 - r, 90.0), (r, r, 180.0)] {
                    for k in 0..=8 {
                        let a = (a0 + k as f32 * 90.0 / 8.0).to_radians();
                        c.push(pos2(cx + r * a.cos(), cy + r * a.sin()));
                    }
                }
                c.push(c[0]);
                vec![c]
            }
            ShapeKind::Plus => {
                let (a, b) = (0.34, 0.66);
                vec![vec![
                    pos2(a, 0.), pos2(b, 0.), pos2(b, a), pos2(1., a), pos2(1., b), pos2(b, b), pos2(b, 1.), pos2(a, 1.), pos2(a, b), pos2(0., b),
                    pos2(0., a), pos2(a, a), pos2(a, 0.),
                ]]
            }
            ShapeKind::HalfCircle => {
                // the right half of a circle, flat side on the left
                let mut c: Contour = (0..=32)
                    .map(|k| {
                        let a = (-90.0 + k as f32 * 180.0 / 32.0f32).to_radians();
                        pos2(a.cos(), 0.5 + 0.5 * a.sin())
                    })
                    .collect();
                c.push(c[0]);
                vec![c]
            }
            ShapeKind::Shield => {
                // flat top, straight sides, rounded bottom
                let mut c = vec![pos2(0., 0.), pos2(1., 0.), pos2(1., 0.55)];
                for k in 1..=16 {
                    let a = (k as f32 * 180.0 / 16.0f32).to_radians();
                    c.push(pos2(0.5 + 0.5 * a.cos(), 0.55 + 0.45 * a.sin()));
                }
                c.push(pos2(0., 0.));
                vec![c]
            }
            ShapeKind::Star => {
                let mut c = Vec::new();
                for i in 0..=10 {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let r = if i % 2 == 0 { 0.5 } else { 0.2 };
                    c.push(pos2(0.5 + r * a.cos(), 0.52 + r * a.sin()));
                }
                vec![c]
            }
            ShapeKind::Heart => {
                let mut c = Vec::new();
                for i in 0..=96 {
                    let t = i as f32 / 96.0 * std::f32::consts::TAU;
                    let x = 16.0 * t.sin().powi(3);
                    let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                    c.push(pos2(0.5 + x / 34.0, 0.45 - y / 34.0));
                }
                vec![c]
            }
            ShapeKind::Line => vec![vec![pos2(0., 0.5), pos2(1., 0.5)]],
        }
    }
}

fn regular(n: usize, phase: f32) -> Contour {
    (0..=n)
        .map(|i| {
            let a = phase - std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32;
            pos2(0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin())
        })
        .collect()
}

/// Normalise contours into the unit box; returns (unit contours, natural size).
pub fn normalise(contours: &[Contour]) -> (Vec<Contour>, Vec2) {
    let (min, max) = bounds(contours.iter().flatten().copied());
    let size = (max - min).max(Vec2::splat(1e-4));
    let unit = contours
        .iter()
        .map(|c| c.iter().map(|p| pos2((p.x - min.x) / size.x, (p.y - min.y) / size.y)).collect())
        .collect();
    (unit, size)
}

pub fn bounds(points: impl Iterator<Item = Pos2>) -> (Pos2, Pos2) {
    let mut min = pos2(f32::MAX, f32::MAX);
    let mut max = pos2(f32::MIN, f32::MIN);
    let mut any = false;
    for p in points {
        any = true;
        min = min.min(p);
        max = max.max(p);
    }
    if !any {
        return (Pos2::ZERO, Pos2::ZERO);
    }
    (min, max)
}

/// Flatten a cubic Bézier into points (excluding the start point).
pub fn cubic(out: &mut Contour, p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, steps: usize) {
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let u = 1.0 - t;
        let p = p0.to_vec2() * (u * u * u)
            + p1.to_vec2() * (3.0 * u * u * t)
            + p2.to_vec2() * (3.0 * u * t * t)
            + p3.to_vec2() * (t * t * t);
        out.push(p.to_pos2());
    }
}

pub fn quad(out: &mut Contour, p0: Pos2, p1: Pos2, p2: Pos2, steps: usize) {
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let u = 1.0 - t;
        let p = p0.to_vec2() * (u * u) + p1.to_vec2() * (2.0 * u * t) + p2.to_vec2() * (t * t);
        out.push(p.to_pos2());
    }
}

// ---------------------------------------------------------------- SVG reading

/// Target chord error when flattening curves, in SVG user units. `parse_svg` overrides this with a
/// value derived from the document scale so the error lands near 0.004 in on the mat.
const DEFAULT_CURVE_TOL: f32 = 0.2;

/// A 2-D affine transform written as the SVG `matrix(a b c d e f)`:
/// `x' = a·x + c·y + e`, `y' = b·x + d·y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aff {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl Aff {
    pub const ID: Aff = Aff { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    pub fn apply(&self, p: Pos2) -> Pos2 {
        pos2(self.a * p.x + self.c * p.y + self.e, self.b * p.x + self.d * p.y + self.f)
    }

    /// `self ∘ rhs`: apply `rhs` first, then `self`.
    pub fn then(&self, rhs: &Aff) -> Aff {
        Aff {
            a: self.a * rhs.a + self.c * rhs.b,
            b: self.b * rhs.a + self.d * rhs.b,
            c: self.a * rhs.c + self.c * rhs.d,
            d: self.b * rhs.c + self.d * rhs.d,
            e: self.a * rhs.e + self.c * rhs.f + self.e,
            f: self.b * rhs.e + self.d * rhs.f + self.f,
        }
    }

    fn translate(x: f32, y: f32) -> Aff {
        Aff { e: x, f: y, ..Aff::ID }
    }
    fn scale(x: f32, y: f32) -> Aff {
        Aff { a: x, d: y, ..Aff::ID }
    }
    fn rotate_deg(deg: f32) -> Aff {
        let (s, c) = deg.to_radians().sin_cos();
        Aff { a: c, b: s, c: -s, d: c, ..Aff::ID }
    }
}

/// Parse an SVG `transform` attribute (a list of `matrix/translate/scale/rotate/skewX/skewY`)
/// into a single affine, applied left-to-right as SVG specifies.
pub fn parse_transform(s: &str) -> Aff {
    let mut m = Aff::ID;
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        // read a name
        while i < b.len() && !(b[i] as char).is_ascii_alphabetic() {
            i += 1;
        }
        let name_start = i;
        while i < b.len() && (b[i] as char).is_ascii_alphabetic() {
            i += 1;
        }
        if name_start == i {
            break;
        }
        let name = &s[name_start..i];
        // read the parenthesised argument list
        while i < b.len() && b[i] != b'(' {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let args_start = i + 1;
        while i < b.len() && b[i] != b')' {
            i += 1;
        }
        let args: Vec<f32> = s[args_start..i.min(s.len())]
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|t| t.trim().parse().ok())
            .collect();
        i += 1; // past ')'
        let g = |n: usize| args.get(n).copied().unwrap_or(0.0);
        let op = match name {
            "matrix" if args.len() >= 6 => Aff { a: g(0), b: g(1), c: g(2), d: g(3), e: g(4), f: g(5) },
            "translate" => Aff::translate(g(0), *args.get(1).unwrap_or(&0.0)),
            "scale" => Aff::scale(g(0), *args.get(1).unwrap_or(&g(0))),
            "rotate" if args.len() >= 3 => {
                // rotate around (cx, cy)
                Aff::translate(g(1), g(2)).then(&Aff::rotate_deg(g(0))).then(&Aff::translate(-g(1), -g(2)))
            }
            "rotate" => Aff::rotate_deg(g(0)),
            "skewX" => Aff { c: g(0).to_radians().tan(), ..Aff::ID },
            "skewY" => Aff { b: g(0).to_radians().tan(), ..Aff::ID },
            _ => Aff::ID,
        };
        m = m.then(&op);
    }
    m
}

/// Flatten a cubic Bézier into `out` (excluding the start point) by adaptive subdivision until the
/// chord error is within `tol`. Points are in the same space as the control points.
/// Flatten a cubic Bézier into `out` (excluding the start point) to a chord tolerance `tol`,
/// in whatever units the points are given. Used by the pen tool to turn drawn curves into cut-ready
/// polylines (the cut protocol has no curve record).
pub fn flatten_cubic_pub(out: &mut Contour, p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, tol: f32) {
    flatten_cubic_tol(out, p0, p1, p2, p3, tol, 0);
}

fn flatten_cubic_tol(out: &mut Contour, p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, tol: f32, depth: u8) {
    // Error estimate: how far the control points sit off the p0→p3 chord.
    let d = p3 - p0;
    let denom = d.x * d.x + d.y * d.y;
    let off = |p: Pos2| -> f32 {
        if denom < 1e-12 {
            (p - p0).length()
        } else {
            let t = ((p.x - p0.x) * d.x + (p.y - p0.y) * d.y) / denom;
            let proj = p0 + d * t;
            (p - proj).length()
        }
    };
    if depth >= 18 || off(p1).max(off(p2)) <= tol {
        out.push(p3);
        return;
    }
    // de Casteljau split at t = 0.5
    let p01 = p0.lerp(p1, 0.5);
    let p12 = p1.lerp(p2, 0.5);
    let p23 = p2.lerp(p3, 0.5);
    let p012 = p01.lerp(p12, 0.5);
    let p123 = p12.lerp(p23, 0.5);
    let mid = p012.lerp(p123, 0.5);
    flatten_cubic_tol(out, p0, p01, p012, mid, tol, depth + 1);
    flatten_cubic_tol(out, mid, p123, p23, p3, tol, depth + 1);
}

fn flatten_quad_tol(out: &mut Contour, p0: Pos2, c: Pos2, p2: Pos2, tol: f32) {
    // Raise to a cubic, then flatten.
    let c1 = p0 + (c - p0) * (2.0 / 3.0);
    let c2 = p2 + (c - p2) * (2.0 / 3.0);
    flatten_cubic_tol(out, p0, c1, c2, p2, tol, 0);
}

/// One SVG elliptical arc (endpoint form) → a list of cubic Bézier control triples
/// `(c1, c2, end)`, each ≤90°, in the same (untransformed) space as `p0`/`p1`.
#[allow(clippy::too_many_arguments)]
fn arc_to_cubics(p0: Pos2, mut rx: f32, mut ry: f32, x_deg: f32, large: bool, sweep: bool, p1: Pos2) -> Vec<(Pos2, Pos2, Pos2)> {
    if (p0 - p1).length() < 1e-9 {
        return Vec::new();
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-9 || ry < 1e-9 {
        return vec![(p0, p1, p1)]; // degenerate: a straight line
    }
    let phi = x_deg.to_radians();
    let (sp, cp) = phi.sin_cos();
    let dx = (p0.x - p1.x) / 2.0;
    let dy = (p0.y - p1.y) / 2.0;
    let x1p = cp * dx + sp * dy;
    let y1p = -sp * dx + cp * dy;
    // Scale radii up if they are too small to span the endpoints.
    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = (rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p).max(0.0);
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let mut co = if den > 0.0 { (num / den).sqrt() } else { 0.0 };
    if large == sweep {
        co = -co;
    }
    let cxp = co * rx * y1p / ry;
    let cyp = -co * ry * x1p / rx;
    let cx = cp * cxp - sp * cyp + (p0.x + p1.x) / 2.0;
    let cy = sp * cxp + cp * cyp + (p0.y + p1.y) / 2.0;
    let ang = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 {
        let dot = ux * vx + uy * vy;
        let len = ((ux * ux + uy * uy) * (vx * vx + vy * vy)).sqrt();
        let mut a = (dot / len.max(1e-12)).clamp(-1.0, 1.0).acos();
        if ux * vy - uy * vx < 0.0 {
            a = -a;
        }
        a
    };
    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = ang(1.0, 0.0, ux, uy);
    let mut dtheta = ang(ux, uy, vx, vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= std::f32::consts::TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += std::f32::consts::TAU;
    }
    let segs = (dtheta.abs() / (std::f32::consts::FRAC_PI_2)).ceil().max(1.0) as usize;
    let delta = dtheta / segs as f32;
    let t = 4.0 / 3.0 * (delta / 4.0).tan();
    // Point and tangent of the arc at parameter angle `a`.
    let ept = |a: f32| -> Pos2 {
        let (sa, ca) = a.sin_cos();
        pos2(cx + rx * cp * ca - ry * sp * sa, cy + rx * sp * ca + ry * cp * sa)
    };
    let der = |a: f32| -> Vec2 {
        let (sa, ca) = a.sin_cos();
        Vec2::new(-rx * cp * sa - ry * sp * ca, -rx * sp * sa + ry * cp * ca)
    };
    let mut out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a0 = theta1 + delta * i as f32;
        let a1 = a0 + delta;
        let s0 = ept(a0);
        let s1 = ept(a1);
        let c1 = s0 + der(a0) * t;
        let c2 = s1 - der(a1) * t;
        out.push((c1, c2, s1));
    }
    out
}

/// Parse an SVG path `d` attribute into flattened contours, with an affine `m` applied and curves
/// flattened to `tol` (both in SVG user units; `tol` is measured after `m`).
pub fn parse_path_d_tf(d: &str, m: &Aff, tol: f32) -> Vec<Contour> {
    let mut out: Vec<Contour> = Vec::new();
    let mut cur: Contour = Vec::new();
    let b = d.as_bytes();
    let mut i = 0usize;
    // Pen state is kept in LOCAL (untransformed) user space; points are mapped by `m` on push.
    let mut pen = Pos2::ZERO;
    let mut start = Pos2::ZERO;
    let mut last_c: Option<Pos2> = None; // last cubic control (local)
    let mut last_q: Option<Pos2> = None; // last quadratic control (local)
    let mut cmd = b' ';

    let skip_sep = |b: &[u8], i: &mut usize| {
        while *i < b.len() && (b[*i] == b',' || (b[*i] as char).is_whitespace()) {
            *i += 1;
        }
    };
    let read_num = |b: &[u8], i: &mut usize| -> Option<f32> {
        // skip separators
        while *i < b.len() && (b[*i] == b',' || (b[*i] as char).is_whitespace()) {
            *i += 1;
        }
        let s = *i;
        if *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
            *i += 1;
        }
        let mut seen_dot = false;
        let mut any = false;
        while *i < b.len() {
            let ch = b[*i] as char;
            if ch.is_ascii_digit() {
                *i += 1;
                any = true;
            } else if ch == '.' && !seen_dot {
                seen_dot = true;
                *i += 1;
            } else if (ch == 'e' || ch == 'E') && any {
                *i += 1;
                if *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
                    *i += 1;
                }
            } else {
                break;
            }
        }
        if !any {
            return None;
        }
        std::str::from_utf8(&b[s..*i]).ok()?.parse().ok()
    };
    // A flag is a single '0' or '1' (SVG arc flags may be written with no separator).
    let read_flag = |b: &[u8], i: &mut usize| -> Option<bool> {
        while *i < b.len() && (b[*i] == b',' || (b[*i] as char).is_whitespace()) {
            *i += 1;
        }
        if *i < b.len() && (b[*i] == b'0' || b[*i] == b'1') {
            let f = b[*i] == b'1';
            *i += 1;
            Some(f)
        } else {
            None
        }
    };

    loop {
        skip_sep(b, &mut i);
        if i >= b.len() {
            break;
        }
        let ch = b[i] as char;
        if ch.is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                if !cur.is_empty() {
                    cur.push(m.apply(start));
                    out.push(std::mem::take(&mut cur));
                }
                pen = start;
                last_c = None;
                last_q = None;
                continue;
            }
        } else if cmd == b' ' || cmd == b'Z' || cmd == b'z' {
            break; // numbers with no active drawing command
        }
        let rel = (cmd as char).is_ascii_lowercase();
        let base = if rel { pen.to_vec2() } else { Vec2::ZERO };
        match (cmd as char).to_ascii_uppercase() {
            'M' => {
                let (Some(x), Some(y)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                if cur.len() > 1 {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
                pen = pos2(x, y) + base;
                start = pen;
                cur.push(m.apply(pen));
                cmd = if rel { b'l' } else { b'L' };
                last_c = None;
                last_q = None;
            }
            'L' => {
                let (Some(x), Some(y)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                pen = pos2(x, y) + base;
                cur.push(m.apply(pen));
                last_c = None;
                last_q = None;
            }
            'H' => {
                let Some(x) = read_num(b, &mut i) else { break };
                pen.x = if rel { pen.x + x } else { x };
                cur.push(m.apply(pen));
                last_c = None;
                last_q = None;
            }
            'V' => {
                let Some(y) = read_num(b, &mut i) else { break };
                pen.y = if rel { pen.y + y } else { y };
                cur.push(m.apply(pen));
                last_c = None;
                last_q = None;
            }
            'C' | 'S' => {
                let is_s = (cmd as char).to_ascii_uppercase() == 'S';
                let p1 = if is_s {
                    last_c.map(|c| pen + (pen - c)).unwrap_or(pen)
                } else {
                    let (Some(x), Some(y)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                    pos2(x, y) + base
                };
                let (Some(x2), Some(y2)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                let (Some(x3), Some(y3)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                let p2 = pos2(x2, y2) + base;
                let p3 = pos2(x3, y3) + base;
                if cur.is_empty() {
                    cur.push(m.apply(pen));
                }
                flatten_cubic_tol(&mut cur, m.apply(pen), m.apply(p1), m.apply(p2), m.apply(p3), tol, 0);
                last_c = Some(p2);
                last_q = None;
                pen = p3;
            }
            'Q' | 'T' => {
                let is_t = (cmd as char).to_ascii_uppercase() == 'T';
                let c = if is_t {
                    last_q.map(|q| pen + (pen - q)).unwrap_or(pen)
                } else {
                    let (Some(x), Some(y)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                    pos2(x, y) + base
                };
                let (Some(x2), Some(y2)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                let p2 = pos2(x2, y2) + base;
                if cur.is_empty() {
                    cur.push(m.apply(pen));
                }
                flatten_quad_tol(&mut cur, m.apply(pen), m.apply(c), m.apply(p2), tol);
                last_q = Some(c);
                last_c = None;
                pen = p2;
            }
            'A' => {
                let (Some(rx), Some(ry)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                let Some(xrot) = read_num(b, &mut i) else { break };
                let (Some(large), Some(sweep)) = (read_flag(b, &mut i), read_flag(b, &mut i)) else { break };
                let (Some(x), Some(y)) = (read_num(b, &mut i), read_num(b, &mut i)) else { break };
                let end = pos2(x, y) + base;
                if cur.is_empty() {
                    cur.push(m.apply(pen));
                }
                for (c1, c2, e) in arc_to_cubics(pen, rx, ry, xrot, large, sweep, end) {
                    flatten_cubic_tol(&mut cur, m.apply(pen), m.apply(c1), m.apply(c2), m.apply(e), tol, 0);
                    pen = e;
                }
                pen = end;
                last_c = None;
                last_q = None;
            }
            _ => {
                // Unknown command: stop to avoid an infinite loop.
                break;
            }
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// Parse an SVG path `d` attribute into flattened contours (in SVG user units).
pub fn parse_path_d(d: &str) -> Vec<Contour> {
    parse_path_d_tf(d, &Aff::ID, DEFAULT_CURVE_TOL)
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut search = 0;
    while let Some(pos) = tag[search..].find(name) {
        let at = search + pos;
        let before_ok = at == 0 || tag.as_bytes()[at - 1].is_ascii_whitespace();
        let rest = &tag[at + name.len()..];
        let rest_trim = rest.trim_start();
        if before_ok && rest_trim.starts_with('=') {
            let after = rest_trim[1..].trim_start();
            let q = after.chars().next()?;
            if q == '"' || q == '\'' {
                let end = after[1..].find(q)?;
                return Some(&after[1..1 + end]);
            }
        }
        search = at + name.len();
    }
    None
}

fn num_attr(tag: &str, name: &str) -> f32 {
    attr(tag, name)
        .map(|v| v.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%'))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0.0)
}

/// How many inches one SVG user unit is, from the root element's width and viewBox.
/// Plain numbers and px count as 96 per inch (the CSS rule).
pub fn svg_inches_per_unit(text: &str) -> Option<f32> {
    let start = text.find("<svg")?;
    let tag = &text[start..start + text[start..].find('>')?];
    let to_in = |v: &str| -> Option<f32> {
        let v = v.trim();
        let num_end = v.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == 'e' || c == 'E')).unwrap_or(v.len());
        let n: f32 = v[..num_end].parse().ok()?;
        let unit = v[num_end..].trim();
        Some(match unit {
            "mm" => n / 25.4,
            "cm" => n / 2.54,
            "in" => n,
            "pt" => n / 72.0,
            "pc" => n / 6.0,
            "" | "px" => n / 96.0,
            _ => return None, // percentages and the like say nothing about real size
        })
    };
    let width_in = attr(tag, "width").and_then(to_in);
    let vb_w = attr(tag, "viewBox").and_then(|vb| {
        let v: Vec<f32> = vb.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|s| s.parse().ok()).collect();
        v.get(2).copied()
    });
    match (width_in, vb_w) {
        (Some(w), Some(vw)) if vw > 0.0 => Some(w / vw),
        (Some(w), None) => {
            let raw: f32 = attr(tag, "width")?.trim_end_matches(|c: char| c.is_ascii_alphabetic()).trim().parse().ok()?;
            if raw > 0.0 {
                Some(w / raw)
            } else {
                None
            }
        }
        (None, _) => Some(1.0 / 96.0),
        _ => None,
    }
}

/// The outline of a rectangle with optional corner radii (SVG `rect`), as one closed contour.
/// Corners are sampled as outward-bulging quarter ellipses, clockwise in the SVG y-down frame.
fn rect_contour(x: f32, y: f32, w: f32, h: f32, mut rx: f32, mut ry: f32, tol: f32) -> Contour {
    rx = rx.clamp(0.0, w / 2.0);
    ry = ry.clamp(0.0, h / 2.0);
    if rx <= 1e-6 || ry <= 1e-6 {
        return vec![pos2(x, y), pos2(x + w, y), pos2(x + w, y + h), pos2(x, y + h), pos2(x, y)];
    }
    // Points per quarter, scaled to the radius and tolerance.
    let n = ((rx.max(ry) / tol.max(1e-4)).sqrt() as usize).clamp(4, 48);
    let quarter = |c: &mut Contour, cx: f32, cy: f32, a0: f32, a1: f32| {
        for i in 1..=n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            c.push(pos2(cx + rx * a.cos(), cy + ry * a.sin()));
        }
    };
    use std::f32::consts::PI;
    let mut c: Contour = vec![pos2(x + rx, y)]; // start on the top edge
    c.push(pos2(x + w - rx, y));
    quarter(&mut c, x + w - rx, y + ry, 1.5 * PI, 2.0 * PI); // top-right
    c.push(pos2(x + w, y + h - ry));
    quarter(&mut c, x + w - rx, y + h - ry, 0.0, 0.5 * PI); // bottom-right
    c.push(pos2(x + rx, y + h));
    quarter(&mut c, x + rx, y + h - ry, 0.5 * PI, PI); // bottom-left
    c.push(pos2(x, y + ry));
    quarter(&mut c, x + rx, y + ry, PI, 1.5 * PI); // top-left
    c
}

/// Resolve a CSS/SVG colour string (`#rgb`, `#rrggbb`, a handful of named colours, `rgb(...)`) to
/// an RGB triple. `none`, `transparent`, unknown names and `url(...)` paints return `None`.
pub fn css_color(s: &str) -> Option<[u8; 3]> {
    let s = s.trim();
    let hex = |h: &str| -> Option<[u8; 3]> {
        match h.len() {
            3 => {
                let v: Vec<u8> = h.chars().filter_map(|c| c.to_digit(16).map(|d| (d * 17) as u8)).collect();
                (v.len() == 3).then(|| [v[0], v[1], v[2]])
            }
            6 => {
                let n = u32::from_str_radix(h, 16).ok()?;
                Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
            }
            _ => None,
        }
    };
    if let Some(h) = s.strip_prefix('#') {
        return hex(h);
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<u8> = inner.split(',').filter_map(|t| t.trim().trim_end_matches('%').parse().ok()).collect();
        if v.len() == 3 {
            return Some([v[0], v[1], v[2]]);
        }
    }
    match s.to_ascii_lowercase().as_str() {
        "none" | "transparent" => None,
        "black" => Some([0, 0, 0]),
        "white" => Some([255, 255, 255]),
        "red" => Some([255, 0, 0]),
        "green" => Some([0, 128, 0]),
        "lime" => Some([0, 255, 0]),
        "blue" => Some([0, 0, 255]),
        "yellow" => Some([255, 255, 0]),
        "cyan" | "aqua" => Some([0, 255, 255]),
        "magenta" | "fuchsia" => Some([255, 0, 255]),
        "gray" | "grey" => Some([128, 128, 128]),
        "orange" => Some([255, 165, 0]),
        "purple" => Some([128, 0, 128]),
        "brown" => Some([165, 42, 42]),
        "pink" => Some([255, 192, 203]),
        _ => None,
    }
}

/// A parsed XML element: the raw text of its opening tag (for `attr`/`style_prop` lookups), its
/// lower-cased name, and its children. Text nodes are dropped (SVG geometry lives in attributes);
/// `<style>` CSS is pulled from the source separately by [`collect_css`].
struct El {
    tag: String,
    name: String,
    children: Vec<El>,
}

/// Build a shallow XML tree from an SVG document. Comments, doctypes and processing instructions are
/// skipped; mismatched or missing close tags are tolerated (unclosed elements are flushed at EOF).
fn parse_xml(text: &str) -> Vec<El> {
    let mut roots: Vec<El> = Vec::new();
    let mut stack: Vec<El> = Vec::new();
    let push = |stack: &mut Vec<El>, roots: &mut Vec<El>, el: El| match stack.last_mut() {
        Some(parent) => parent.children.push(el),
        None => roots.push(el),
    };
    let mut rest = text;
    while let Some(lt) = rest.find('<') {
        rest = &rest[lt + 1..];
        // Skip comments wholesale so a `>` inside them is not mistaken for a tag end.
        if let Some(after) = rest.strip_prefix("!--") {
            rest = after.find("-->").map(|e| &after[e + 3..]).unwrap_or("");
            continue;
        }
        let Some(gt) = rest.find('>') else { break };
        let tag = &rest[..gt];
        rest = &rest[gt + 1..];
        if tag.starts_with('!') || tag.starts_with('?') {
            continue;
        }
        if let Some(close) = tag.strip_prefix('/') {
            let want: String = close.trim().chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
            // Pop up to and including the matching open element (tolerate stray closers).
            if let Some(depth) = stack.iter().rposition(|e| e.name == want) {
                while stack.len() > depth {
                    let done = stack.pop().unwrap();
                    push(&mut stack, &mut roots, done);
                }
            }
            continue;
        }
        let name: String =
            tag.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        let self_closing = tag.trim_end().ends_with('/');
        let el = El { tag: tag.trim_end().trim_end_matches('/').trim_end().to_string(), name, children: Vec::new() };
        if self_closing {
            push(&mut stack, &mut roots, el);
        } else {
            stack.push(el);
        }
    }
    while let Some(done) = stack.pop() {
        push(&mut stack, &mut roots, done);
    }
    roots
}

/// A simple CSS rule from a `<style>` block: one selector plus optional fill/stroke paints.
struct CssRule {
    sel: CssSel,
    fill: Option<String>,
    stroke: Option<String>,
    /// Specificity (id > class > element) so the most specific match wins; document order breaks ties.
    spec: u8,
}

enum CssSel {
    Id(String),
    Class(String),
    Tag(String),
    All,
}

/// Pull every `<style>…</style>` block out of the source and parse simple selectors
/// (`tag`, `.class`, `#id`, `*`, comma lists) with `fill`/`stroke` declarations.
fn collect_css(text: &str) -> Vec<CssRule> {
    let mut rules = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("<style") {
        rest = &rest[open..];
        let Some(gt) = rest.find('>') else { break };
        rest = &rest[gt + 1..];
        let Some(end) = rest.find("</style") else { break };
        let css = &rest[..end];
        rest = &rest[end..];
        // Strip /* comments */.
        let mut body = String::new();
        let mut c = css;
        while let Some(s) = c.find("/*") {
            body.push_str(&c[..s]);
            c = c[s + 2..].find("*/").map(|e| &c[s + 2 + e + 2..]).unwrap_or("");
        }
        body.push_str(c);
        // Each rule is `selectors { decls }`.
        let mut b = body.as_str();
        while let Some(brace) = b.find('{') {
            let selectors = b[..brace].trim();
            let after = &b[brace + 1..];
            let Some(close) = after.find('}') else { break };
            let decls = &after[..close];
            b = &after[close + 1..];
            let (mut fill, mut stroke) = (None, None);
            for decl in decls.split(';') {
                let mut kv = decl.splitn(2, ':');
                match (kv.next().map(str::trim), kv.next().map(str::trim)) {
                    (Some("fill"), Some(v)) => fill = Some(v.to_string()),
                    (Some("stroke"), Some(v)) => stroke = Some(v.to_string()),
                    _ => {}
                }
            }
            if fill.is_none() && stroke.is_none() {
                continue;
            }
            for sel in selectors.split(',') {
                let sel = sel.trim();
                if sel.is_empty() {
                    continue;
                }
                // Only the last simple token of a compound/descendant selector is honoured.
                let token = sel.split(|c: char| c.is_whitespace() || c == '>').last().unwrap_or(sel);
                let (css_sel, spec) = if token == "*" {
                    (CssSel::All, 0)
                } else if let Some(id) = token.strip_prefix('#') {
                    (CssSel::Id(id.to_string()), 3)
                } else if let Some(cl) = token.strip_prefix('.') {
                    (CssSel::Class(cl.trim_start_matches('.').to_string()), 2)
                } else {
                    (CssSel::Tag(token.to_ascii_lowercase()), 1)
                };
                rules.push(CssRule { sel: css_sel, fill: fill.clone(), stroke: stroke.clone(), spec });
            }
        }
    }
    rules
}

/// Does an element's `class` attribute contain `name`?
fn has_class(tag: &str, name: &str) -> bool {
    attr(tag, "class").map(|c| c.split_whitespace().any(|c| c == name)).unwrap_or(false)
}

/// Walker state and output for [`parse_svg_layers`]: resolves `<use>`/`<defs>`/`<symbol>`
/// references, applies `<style>` rules and clip paths, and groups contours by colour.
struct SvgReader<'a> {
    ids: std::collections::HashMap<String, &'a El>,
    css: Vec<CssRule>,
    tol: f32,
    groups: Vec<([u8; 3], Vec<Contour>)>,
    index: std::collections::HashMap<[u8; 3], usize>,
    depth: u32,
}

/// What a `fill`/`stroke` value resolves to: a concrete colour, an explicit "no paint" (`none`,
/// or a `url()` that names nothing), or absent (so the inherited colour applies).
enum Paint {
    Color([u8; 3]),
    None,
    Absent,
}

impl<'a> SvgReader<'a> {
    fn push_group(&mut self, color: [u8; 3], cs: Vec<Contour>) {
        let cs: Vec<Contour> = cs.into_iter().filter(|c| c.len() > 1).collect();
        if cs.is_empty() {
            return;
        }
        let slot = *self.index.entry(color).or_insert_with(|| {
            self.groups.push((color, Vec::new()));
            self.groups.len() - 1
        });
        self.groups[slot].1.extend(cs);
    }

    /// The CSS declaration (fill or stroke, by `want_fill`) with the highest specificity that matches
    /// this element, document order breaking ties.
    fn css_value(&self, tag: &str, want_fill: bool) -> Option<&str> {
        let mut best: Option<(u8, &str)> = None;
        for r in &self.css {
            let v = if want_fill { &r.fill } else { &r.stroke };
            let Some(v) = v else { continue };
            let hit = match &r.sel {
                CssSel::All => true,
                CssSel::Id(id) => attr(tag, "id") == Some(id.as_str()),
                CssSel::Class(cl) => has_class(tag, cl),
                CssSel::Tag(t) => tag.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().eq_ignore_ascii_case(t),
            };
            if hit && best.map(|(s, _)| r.spec >= s).unwrap_or(true) {
                best = Some((r.spec, v));
            }
        }
        best.map(|(_, v)| v)
    }

    /// Resolve a paint string, following `url(#id)` to a gradient's first stop colour.
    fn paint(&self, v: &str) -> Paint {
        let v = v.trim();
        if v.eq_ignore_ascii_case("none") || v.eq_ignore_ascii_case("transparent") {
            return Paint::None;
        }
        if let Some(rest) = v.strip_prefix("url(") {
            let id = rest.trim_start_matches(['#', ' ']).split([')', ' ', '#']).next().unwrap_or("");
            return match self.gradient_stop(id) {
                Some(c) => Paint::Color(c),
                None => Paint::None,
            };
        }
        match css_color(v) {
            Some(c) => Paint::Color(c),
            None => Paint::Absent,
        }
    }

    /// The first `<stop>` colour of a gradient (or pattern) by id — a solid-fill approximation of a
    /// gradient, so colour-layer separation stays sensible rather than defaulting to black.
    fn gradient_stop(&self, id: &str) -> Option<[u8; 3]> {
        let el = self.ids.get(id)?;
        fn first_stop<'b>(el: &'b El) -> Option<&'b El> {
            for c in &el.children {
                if c.name == "stop" {
                    return Some(c);
                }
                if let Some(s) = first_stop(c) {
                    return Some(s);
                }
            }
            None
        }
        // A gradient may inherit its stops via xlink:href from another gradient.
        let stop = first_stop(el).or_else(|| {
            let href = attr(&el.tag, "href").or_else(|| attr(&el.tag, "xlink:href"))?;
            let rid = href.trim_start_matches('#');
            first_stop(self.ids.get(rid)?)
        })?;
        let col = attr(&stop.tag, "stop-color").or_else(|| style_prop(&stop.tag, "stop-color"))?;
        css_color(col)
    }

    /// Resolve a property (fill or stroke) by CSS precedence: inline `style` > stylesheet >
    /// presentation attribute, falling back to the inherited value.
    fn resolve(&self, tag: &str, key: &str, inherited: Option<[u8; 3]>) -> Option<[u8; 3]> {
        let want_fill = key == "fill";
        let raw = style_prop(tag, key)
            .or_else(|| self.css_value(tag, want_fill))
            .or_else(|| attr(tag, key));
        match raw {
            Some(v) => match self.paint(v) {
                Paint::Color(c) => Some(c),
                Paint::None => None,
                Paint::Absent => inherited,
            },
            None => inherited,
        }
    }

    /// Geometry of a leaf element (path/rect/circle/ellipse/polygon/polyline/line) mapped by `m`.
    fn leaf_contours(&self, el: &El, m: &Aff) -> Vec<Contour> {
        let tag = el.tag.as_str();
        let map = |c: Contour| -> Contour { c.into_iter().map(|p| m.apply(p)).collect() };
        match el.name.as_str() {
            "path" => attr(tag, "d").map(|d| parse_path_d_tf(d, m, self.tol)).unwrap_or_default(),
            "rect" => {
                let (x, y, w, h) = (num_attr(tag, "x"), num_attr(tag, "y"), num_attr(tag, "width"), num_attr(tag, "height"));
                let (mut rx, mut ry) = (num_attr(tag, "rx"), num_attr(tag, "ry"));
                if attr(tag, "rx").is_some() && attr(tag, "ry").is_none() {
                    ry = rx;
                }
                if attr(tag, "ry").is_some() && attr(tag, "rx").is_none() {
                    rx = ry;
                }
                if w > 0.0 && h > 0.0 {
                    vec![map(rect_contour(x, y, w, h, rx, ry, self.tol))]
                } else {
                    Vec::new()
                }
            }
            "circle" | "ellipse" => {
                let (cx, cy) = (num_attr(tag, "cx"), num_attr(tag, "cy"));
                let (rx, ry) = if el.name == "circle" {
                    let r = num_attr(tag, "r");
                    (r, r)
                } else {
                    (num_attr(tag, "rx"), num_attr(tag, "ry"))
                };
                if rx > 0.0 && ry > 0.0 {
                    vec![map((0..=64)
                        .map(|i| {
                            let a = i as f32 / 64.0 * std::f32::consts::TAU;
                            pos2(cx + rx * a.cos(), cy + ry * a.sin())
                        })
                        .collect())]
                } else {
                    Vec::new()
                }
            }
            "polygon" | "polyline" => {
                let Some(pts) = attr(tag, "points") else { return Vec::new() };
                let v: Vec<f32> = pts.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|s| s.parse().ok()).collect();
                let mut c: Contour = v.chunks(2).filter(|p| p.len() == 2).map(|p| pos2(p[0], p[1])).collect();
                if el.name == "polygon" {
                    if let Some(f) = c.first().copied() {
                        c.push(f);
                    }
                }
                if c.len() > 1 {
                    vec![map(c)]
                } else {
                    Vec::new()
                }
            }
            "line" => vec![map(vec![pos2(num_attr(tag, "x1"), num_attr(tag, "y1")), pos2(num_attr(tag, "x2"), num_attr(tag, "y2"))])],
            _ => Vec::new(),
        }
    }

    /// The clip region named by a `clip-path="url(#id)"` value: the union of the clipPath's child
    /// geometry, mapped by `m` (userSpaceOnUse). Returns `None` if the id names nothing usable.
    fn clip_region(&self, clip_attr: &str, m: &Aff) -> Option<Vec<Contour>> {
        let rest = clip_attr.trim().strip_prefix("url(")?;
        let id = rest.trim_start_matches(['#', ' ']).split([')', ' ', '#']).next().unwrap_or("");
        let el = self.ids.get(id)?;
        if el.name != "clippath" {
            return None;
        }
        let cm = m.then(&attr(&el.tag, "transform").map(parse_transform).unwrap_or(Aff::ID));
        let mut cs: Vec<Contour> = Vec::new();
        for child in &el.children {
            let child_m = cm.then(&attr(&child.tag, "transform").map(parse_transform).unwrap_or(Aff::ID));
            cs.extend(self.leaf_contours(child, &child_m));
        }
        (!cs.is_empty()).then_some(cs)
    }

    /// Recursively render an element and its subtree.
    fn render(&mut self, el: &El, parent_m: Aff, inherited_fill: Option<[u8; 3]>, clip: Option<&[Contour]>) {
        self.depth += 1;
        if self.depth > 64 {
            self.depth -= 1;
            return; // guard against a self-referential <use> cycle
        }
        let tag = el.tag.as_str();
        let m = parent_m.then(&attr(tag, "transform").map(parse_transform).unwrap_or(Aff::ID));
        let fill = self.resolve(tag, "fill", inherited_fill);
        // A clip-path on this element narrows the region for it and its subtree.
        let own_clip = attr(tag, "clip-path").and_then(|c| self.clip_region(c, &m));
        let clip_here: Option<Vec<Contour>> = match (clip, own_clip) {
            (Some(outer), Some(inner)) => Some(clip_intersect(outer, &inner, self.tol)),
            (Some(outer), None) => Some(outer.to_vec()),
            (None, Some(inner)) => Some(inner),
            (None, None) => None,
        };
        let clip_ref = clip_here.as_deref();

        match el.name.as_str() {
            "g" | "a" | "svg" | "switch" => {
                for c in &el.children {
                    self.render(c, m, fill, clip_ref);
                }
            }
            // Definitions and non-geometry: only rendered when referenced.
            "defs" | "symbol" | "clippath" | "mask" | "pattern" | "marker" | "lineargradient"
            | "radialgradient" | "style" | "title" | "desc" | "metadata" | "filter" => {}
            "use" => {
                let href = attr(tag, "href").or_else(|| attr(tag, "xlink:href"));
                if let Some(target) = href.and_then(|h| self.ids.get(h.trim_start_matches('#')).copied()) {
                    // The <use> offset x/y is an extra translation, applied after the use's own transform.
                    let um = m.then(&Aff::translate(num_attr(tag, "x"), num_attr(tag, "y")));
                    // A referenced <symbol>/<svg> renders its children; anything else renders itself.
                    if matches!(target.name.as_str(), "symbol" | "svg") {
                        for c in &target.children {
                            self.render(c, um, fill, clip_ref);
                        }
                    } else {
                        self.render(target, um, fill, clip_ref);
                    }
                }
            }
            "path" | "rect" | "circle" | "ellipse" | "polygon" | "polyline" | "line" => {
                let stroke = self.resolve(tag, "stroke", None);
                let color = fill.or(stroke).unwrap_or([0, 0, 0]);
                let mut cs = self.leaf_contours(el, &m);
                if let Some(region) = clip_ref {
                    cs = clip_intersect(&cs, region, self.tol);
                }
                self.push_group(color, cs);
            }
            _ => {
                // Unknown container: recurse so wrapped geometry is not lost.
                for c in &el.children {
                    self.render(c, m, fill, clip_ref);
                }
            }
        }
        self.depth -= 1;
    }
}

/// Intersect subject contours with a clip region, treating every contour as a closed polygon
/// (open stroke paths are closed for the clip). The region is the union of its contours.
///
/// A boolean intersection leaves hair-thin sliver polygons wherever a subject edge runs almost
/// along a clip edge; those are numerical noise, not geometry, so rings whose mean width
/// (`2·area / perimeter`) falls below the flattening tolerance `tol` are dropped rather than
/// emitted as spurious cut outlines.
fn clip_intersect(subject: &[Contour], region: &[Contour], tol: f32) -> Vec<Contour> {
    use geo::BooleanOps;
    let subj = to_multi(subject);
    let clip = to_multi(region);
    if subj.0.is_empty() || clip.0.is_empty() {
        return Vec::new();
    }
    from_multi(&subj.intersection(&clip))
        .into_iter()
        .filter(|c| !is_sliver(c, tol))
        .collect()
}

/// True when a closed ring is thinner, on average, than `tol`: its mean width `2·area / perimeter`
/// is below the flattening tolerance, so it is edge-coincidence noise from a clip intersection.
fn is_sliver(c: &[Pos2], tol: f32) -> bool {
    if c.len() < 3 {
        return true;
    }
    let mut area2 = 0.0f32; // twice the signed area (shoelace)
    let mut perim = 0.0f32;
    for i in 0..c.len() {
        let a = c[i];
        let b = c[(i + 1) % c.len()];
        area2 += a.x * b.y - b.x * a.y;
        perim += (b - a).length();
    }
    if perim <= f32::EPSILON {
        return true;
    }
    let area = area2.abs() * 0.5;
    (2.0 * area / perim) < tol
}

/// Read an SVG document into cut outlines grouped by fill colour (Design-Space style), each group a
/// `(colour, contours)` pair in first-seen order. Paths (all command types incl. arcs), rect (with
/// `rx`/`ry` rounding), circle, ellipse, polygon, polyline and line are honoured, as are per-element
/// and nested `<g>` `transform` and `fill` attributes, `<defs>`/`<symbol>` + `<use href>` instancing,
/// `<style>` class/id/element selectors, and `clip-path` (closed-region intersection). A gradient or
/// pattern fill is approximated by its first stop colour. Elements with no fill fall back to their
/// stroke colour, then black. Curves are flattened to a tolerance derived from the document scale.
pub fn parse_svg_layers(text: &str) -> Vec<([u8; 3], Vec<Contour>)> {
    let ipu = svg_inches_per_unit(text).unwrap_or(1.0 / 96.0).max(1e-6);
    let tol = (0.004 / ipu).clamp(1e-3, 50.0);
    let roots = parse_xml(text);
    // Index every element that carries an id, for <use>/clip-path/gradient references.
    let mut ids: std::collections::HashMap<String, &El> = std::collections::HashMap::new();
    fn index_ids<'a>(el: &'a El, ids: &mut std::collections::HashMap<String, &'a El>) {
        if let Some(id) = attr(&el.tag, "id") {
            ids.entry(id.to_string()).or_insert(el);
        }
        for c in &el.children {
            index_ids(c, ids);
        }
    }
    for r in &roots {
        index_ids(r, &mut ids);
    }
    let mut reader = SvgReader {
        ids,
        css: collect_css(text),
        tol,
        groups: Vec::new(),
        index: std::collections::HashMap::new(),
        depth: 0,
    };
    for r in &roots {
        reader.render(r, Aff::ID, None, None);
    }
    reader.groups
}

/// A single property from an element's `style="k:v;…"` attribute (e.g. `fill`, `stroke`).
fn style_prop<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let style = attr(tag, "style")?;
    for decl in style.split(';') {
        let mut kv = decl.splitn(2, ':');
        if kv.next().map(|k| k.trim()) == Some(key) {
            return kv.next().map(|v| v.trim());
        }
    }
    None
}

/// Read the outlines of an SVG document (all layers flattened, colour ignored). See
/// [`parse_svg_layers`] for the per-colour grouping used on import.
pub fn parse_svg(text: &str) -> Vec<Contour> {
    parse_svg_layers(text).into_iter().flat_map(|(_, cs)| cs).collect()
}

/// One contour as SVG path data, in the given unit scale.
pub fn contour_to_d(c: &Contour, scale: f32) -> String {
    let mut s = String::new();
    for (i, p) in c.iter().enumerate() {
        s.push_str(if i == 0 { "M" } else { " L" });
        s.push_str(&format!("{:.3} {:.3}", p.x * scale, p.y * scale));
    }
    if c.len() > 2 && c.first().map(|f| (*f - *c.last().unwrap()).length() < 1e-4).unwrap_or(false) {
        s.push_str(" Z");
    }
    s
}

// ---------------------------------------------------------------- Text outlines

/// The pen strokes of a single-line glyph, in font units with y down (SVG's own axes), from an
/// OpenType SVG table whose paths are unfilled strokes. None for ordinary (outline) glyphs.
fn single_line_glyph(face: &ttf_parser::Face, gid: ttf_parser::GlyphId) -> Option<Vec<Contour>> {
    let svg = face.glyph_svg_image(gid)?;
    if svg.data.starts_with(&[0x1f, 0x8b]) {
        return None; // gzip-compressed SVG documents aren't read
    }
    let doc = std::str::from_utf8(svg.data).ok()?;
    if !(doc.contains("fill:none") || doc.contains("fill=\"none\"")) {
        return None;
    }
    // when one SVG document holds several glyphs, take the element with this glyph's id
    let id = format!("id=\"glyph{}\"", gid.0);
    let scope = match doc.find(&id) {
        Some(at) if svg.glyphs_range().start() != svg.glyphs_range().end() => &doc[at..],
        _ => doc,
    };
    let mut out = Vec::new();
    let mut rest = scope;
    while let Some(at) = rest.find(" d=\"") {
        let tail = &rest[at + 4..];
        let Some(end) = tail.find('"') else { break };
        out.extend(parse_path_d_tf(&tail[..end], &Aff::ID, 1.0).into_iter().filter(|c| c.len() > 1));
        rest = &tail[end..];
        if svg.glyphs_range().start() != svg.glyphs_range().end() && rest.starts_with("\"/></g>") {
            break;
        }
    }
    Some(out)
}

struct OutlineSink {
    contours: Vec<Contour>,
    cur: Contour,
    pen: Pos2,
    origin_x: f32,
    scale: f32,
}

impl OutlineSink {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.origin_x + x * self.scale, -y * self.scale)
    }
}

impl ttf_parser::OutlineBuilder for OutlineSink {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.cur.len() > 1 {
            self.contours.push(std::mem::take(&mut self.cur));
        }
        self.cur.clear();
        self.pen = self.p(x, y);
        self.cur.push(self.pen);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.pen = self.p(x, y);
        self.cur.push(self.pen);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (c, e) = (self.p(x1, y1), self.p(x, y));
        quad(&mut self.cur, self.pen, c, e, 8);
        self.pen = e;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (c1, c2, e) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        cubic(&mut self.cur, self.pen, c1, c2, e, 10);
        self.pen = e;
    }
    fn close(&mut self) {
        if let Some(f) = self.cur.first().copied() {
            self.cur.push(f);
        }
        if self.cur.len() > 1 {
            self.contours.push(std::mem::take(&mut self.cur));
        }
    }
}

/// Turn text into cut-ready outlines using the built-in typeface. Height of a capital ≈ 1 unit.
#[allow(dead_code)]
pub fn text_contours(text: &str) -> Vec<Contour> {
    layout_text(text, epaint_default_fonts::UBUNTU_LIGHT, 0, &TextOpts::default()).into_iter().flatten().collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// How a piece of text is laid out (the controls of the text bar).
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TextOpts {
    /// Font family name from the computer, or empty for the built-in typeface.
    pub font: String,
    pub bold: bool,
    pub italic: bool,
    /// Extra space between letters, in fractions of the capital height.
    pub letter_spacing: f32,
    /// Distance between lines, as a multiple of the font's normal line height.
    pub line_spacing: f32,
    pub align: TextAlign,
    /// Bend along an arc: degrees of arc the first line spans (positive bends up, negative down).
    pub curve: f32,
}

impl Default for TextOpts {
    fn default() -> Self {
        Self { font: String::new(), bold: false, italic: false, letter_spacing: 0.0, line_spacing: 1.0, align: TextAlign::Left, curve: 0.0 }
    }
}

/// The lines of a text: split on new lines, keeping empty ones (so a caret can sit on them).
pub fn text_lines(text: &str) -> Vec<&str> {
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect()
}

/// Lay out text into outlines, one group of contours per letter (spaces give none).
/// A capital letter is 1 unit tall; y grows downward; the first line's baseline is at y = 0.
pub fn layout_text(text: &str, font_data: &[u8], face_index: u32, o: &TextOpts) -> Vec<Vec<Contour>> {
    layout_text_full(text, font_data, face_index, o).0
}

/// Like [`layout_text`], and also where the typing cursor goes before each character (and after
/// the last): one (top, bottom) pair per character position, counting new lines as characters.
pub fn layout_text_full(text: &str, font_data: &[u8], face_index: u32, o: &TextOpts) -> (Vec<Vec<Contour>>, Vec<(Pos2, Pos2)>) {
    let face = match ttf_parser::Face::parse(font_data, face_index) {
        Ok(f) => f,
        Err(_) => match ttf_parser::Face::parse(epaint_default_fonts::UBUNTU_LIGHT, 0) {
            Ok(f) => f,
            Err(_) => return (Vec::new(), Vec::new()),
        },
    };
    let cap = face.capital_height().filter(|c| *c > 0).unwrap_or((face.units_per_em() as f32 * 0.7) as i16) as f32;
    let scale = 1.0 / cap.max(1.0);
    let line_h = (face.height() as f32 * scale).max(1.2) * o.line_spacing.max(0.1);
    let slant = if o.italic && !face.is_italic() { 0.2 } else { 0.0 };
    let descent = (-(face.descender() as f32) * scale).clamp(0.15, 0.4);

    let mut letters: Vec<(usize, Vec<Contour>)> = Vec::new(); // (line index, contours)
    let mut carets: Vec<(usize, f32)> = Vec::new(); // (line index, x)
    let mut line_widths: Vec<f32> = Vec::new();
    for (li, line) in text_lines(text).into_iter().enumerate() {
        let mut x = 0.0f32;
        let mut prev: Option<ttf_parser::GlyphId> = None;
        for ch in line.chars() {
            let Some(gid) = face.glyph_index(ch) else {
                carets.push((li, x));
                x += 0.5 + o.letter_spacing;
                continue;
            };
            if let (Some(p), Some(kern)) = (prev, face.tables().kern) {
                for sub in kern.subtables {
                    if let Some(k) = sub.glyphs_kerning(p, gid) {
                        x += k as f32 * scale;
                        break;
                    }
                }
            }
            carets.push((li, x));
            let strokes = single_line_glyph(&face, gid);
            let single = strokes.is_some();
            let mut glyph = match strokes {
                // a writing font: the glyph's pen strokes, one open line each
                Some(strokes) => strokes.into_iter().map(|c| c.into_iter().map(|p| pos2(x + p.x * scale, p.y * scale)).collect()).collect(),
                None => {
                    let mut sink = OutlineSink { contours: Vec::new(), cur: Vec::new(), pen: Pos2::ZERO, origin_x: x, scale };
                    let _ = face.outline_glyph(gid, &mut sink);
                    if sink.cur.len() > 1 {
                        let c = std::mem::take(&mut sink.cur);
                        sink.contours.push(c);
                    }
                    sink.contours
                }
            };
            if slant != 0.0 {
                for c in &mut glyph {
                    for p in c.iter_mut() {
                        p.x -= p.y * slant;
                    }
                }
            }
            if o.bold && face.weight().to_number() < 600 && !single {
                glyph = offset_contours(&glyph, 0.025);
            }
            for c in &mut glyph {
                for p in c.iter_mut() {
                    p.y += li as f32 * line_h;
                }
            }
            if !glyph.is_empty() {
                letters.push((li, glyph));
            }
            x += face.glyph_hor_advance(gid).unwrap_or(500) as f32 * scale + o.letter_spacing;
            prev = Some(gid);
        }
        let end = if line.is_empty() { 0.0 } else { (x - o.letter_spacing).max(0.0) };
        carets.push((li, end)); // after the last character (the new line's position)
        line_widths.push(end);
    }
    // alignment within the widest line
    let widest = line_widths.iter().cloned().fold(0.0f32, f32::max);
    let shift_of = |li: usize| match o.align {
        TextAlign::Left => 0.0,
        TextAlign::Center => (widest - line_widths[li]) / 2.0,
        TextAlign::Right => widest - line_widths[li],
    };
    for (li, g) in &mut letters {
        let shift = shift_of(*li);
        for c in g.iter_mut() {
            for p in c.iter_mut() {
                p.x += shift;
            }
        }
    }
    let mut caret_pts: Vec<(Pos2, Pos2)> = carets
        .iter()
        .map(|&(li, x)| {
            let base = li as f32 * line_h;
            let xx = x + shift_of(li);
            // slanted like the letters when the italic is made by slanting
            (pos2(xx + 1.05 * slant, base - 1.05), pos2(xx - descent * slant, base + descent))
        })
        .collect();
    // bend along an arc
    if o.curve.abs() > 0.5 && widest > 0.0 {
        let angle = o.curve.to_radians();
        let r = widest / angle; // signed radius; centre sits below the text for positive curves
        let cx = widest / 2.0;
        let bend = |p: Pos2| {
            let phi = (p.x - cx) / r;
            let dist = r - p.y;
            pos2(cx + phi.sin() * dist, r - phi.cos() * dist)
        };
        for (_, g) in &mut letters {
            for c in g.iter_mut() {
                for p in c.iter_mut() {
                    *p = bend(*p);
                }
            }
        }
        for (a, b) in caret_pts.iter_mut() {
            *a = bend(*a);
            *b = bend(*b);
        }
    }
    (letters.into_iter().map(|(_, g)| g).collect(), caret_pts)
}

// ---------------------------------------------------------------- shape tools (weld, slice, offset)

fn to_multi(contours: &[Contour]) -> geo::MultiPolygon<f64> {
    use geo::{Coord, LineString, Polygon};
    geo::MultiPolygon(
        contours
            .iter()
            .filter(|c| c.len() >= 3)
            .map(|c| {
                let mut pts: Vec<Coord<f64>> = c.iter().map(|p| Coord { x: p.x as f64, y: p.y as f64 }).collect();
                if pts.first() != pts.last() {
                    pts.push(pts[0]);
                }
                Polygon::new(LineString(pts), vec![])
            })
            .collect(),
    )
}

fn from_multi(m: &geo::MultiPolygon<f64>) -> Vec<Contour> {
    let mut out = Vec::new();
    for poly in &m.0 {
        for ring in std::iter::once(poly.exterior()).chain(poly.interiors().iter()) {
            let c: Contour = ring.0.iter().map(|p| pos2(p.x as f32, p.y as f32)).collect();
            if c.len() >= 3 {
                out.push(c);
            }
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Combine {
    Unite,
    Subtract,
    Intersect,
    Exclude,
}

/// Combine outlines (each list read with the even-odd rule, so holes stay holes).
pub fn combine(a: &[Contour], b: &[Contour], how: Combine) -> Vec<Contour> {
    use geo::BooleanOps;
    let (ma, mb) = (to_multi(a), to_multi(b));
    let r = match how {
        Combine::Unite => ma.union(&mb),
        Combine::Subtract => ma.difference(&mb),
        Combine::Intersect => ma.intersection(&mb),
        Combine::Exclude => ma.xor(&mb),
    };
    from_multi(&r)
}

/// Weld: merge everything into one outline with the overlaps removed.
pub fn weld(parts: &[Vec<Contour>]) -> Vec<Contour> {
    let mut acc: Vec<Contour> = Vec::new();
    for p in parts {
        acc = if acc.is_empty() { combine(p, &[], Combine::Unite) } else { combine(&acc, p, Combine::Unite) };
    }
    acc
}

/// Slice two shapes into the pieces they make: A without B, the overlap, B without A.
pub fn slice(a: &[Contour], b: &[Contour]) -> [Vec<Contour>; 3] {
    [combine(a, b, Combine::Subtract), combine(a, b, Combine::Intersect), combine(b, a, Combine::Subtract)]
}

/// Grow (positive) or shrink (negative) outlines by a distance, with rounded corners.
pub fn offset_contours(contours: &[Contour], distance: f32) -> Vec<Contour> {
    offset_contours_styled(contours, distance, false)
}

/// Like [`offset_contours`], with sharp (mitred) corners when `sharp` is set, as Design Space's
/// "Sharp" offset corner option. Very spiky corners (under ~15 degrees) are clipped so a thin point
/// can't shoot far out.
pub fn offset_contours_styled(contours: &[Contour], distance: f32, sharp: bool) -> Vec<Contour> {
    use geo::algorithm::buffer::{Buffer, BufferStyle, LineJoin};
    if contours.is_empty() {
        return Vec::new();
    }
    // tidy overlapping parts first so the offset follows the visible outline
    let clean = to_multi(&combine(contours, &[], Combine::Unite));
    if sharp {
        let style = BufferStyle::new(distance as f64).line_join(LineJoin::Miter(0.26));
        from_multi(&clean.buffer_with_style(style))
    } else {
        from_multi(&clean.buffer(distance as f64))
    }
}

/// How a shape is bent by [`warp`] (Design Space's Warp tool).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WarpStyle {
    /// Bend the whole shape into an arch (negative amount: a valley).
    Arch,
    /// Swell the middle (negative amount: pinch it).
    Bulge,
    /// One full wave from left to right.
    Wave,
}

/// Bend outlines inside the box `area` (design inches). `amount` runs -1..1; at 1 an arch rises by
/// half the box height, a bulge doubles the middle height and a wave swings by half the height.
/// Long straight edges are split first so they bend smoothly instead of staying straight.
pub fn warp(contours: &[Contour], area: (Pos2, Pos2), style: WarpStyle, amount: f32) -> Vec<Contour> {
    let (min, max) = area;
    let (w, h) = ((max.x - min.x).max(1e-4), (max.y - min.y).max(1e-4));
    let cy = (min.y + max.y) / 2.0;
    let step = w.min(h) / 60.0;
    let bend = |p: Pos2| -> Pos2 {
        let t = ((p.x - min.x) / w).clamp(0.0, 1.0);
        match style {
            WarpStyle::Arch => pos2(p.x, p.y - amount * 0.5 * h * 4.0 * t * (1.0 - t)),
            WarpStyle::Bulge => pos2(p.x, cy + (p.y - cy) * (1.0 + amount * (std::f32::consts::PI * t).sin())),
            WarpStyle::Wave => pos2(p.x, p.y - amount * 0.5 * h * (std::f32::consts::TAU * t).sin()),
        }
    };
    contours
        .iter()
        .map(|c| {
            let mut dense: Contour = Vec::with_capacity(c.len() * 2);
            for (k, &a) in c.iter().enumerate() {
                dense.push(a);
                // closed outlines repeat their first point at the end, so open lines stay open
                if let Some(&b) = c.get(k + 1) {
                    let n = ((b - a).length() / step).floor() as usize;
                    for j in 1..n.min(400) {
                        dense.push(a + (b - a) * (j as f32 / n as f32));
                    }
                }
            }
            dense.into_iter().map(bend).collect()
        })
        .collect()
}

/// Douglas-Peucker simplification of an open or closed polyline.
pub fn simplify(c: &Contour, eps: f32) -> Contour {
    if c.len() < 3 {
        return c.clone();
    }
    let mut keep = vec![false; c.len()];
    keep[0] = true;
    keep[c.len() - 1] = true;
    let mut stack = vec![(0usize, c.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (pa, pb) = (c[a], c[b]);
        let d = pb - pa;
        let len = d.length().max(1e-9);
        let mut best = (0.0f32, 0usize);
        for i in a + 1..b {
            let v = c[i] - pa;
            let dist = if len < 1e-6 { v.length() } else { (v.x * d.y - v.y * d.x).abs() / len };
            if dist > best.0 {
                best = (dist, i);
            }
        }
        if best.0 > eps {
            keep[best.1] = true;
            stack.push((a, best.1));
            stack.push((best.1, b));
        }
    }
    c.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

/// Mark which vertices are genuine corners: the turn there is sharper than `corner_dot`
/// (the cosine of the turn angle — smaller means a sharper turn). Open-polyline endpoints always
/// count as corners.
fn corner_flags(pts: &[Pos2], corner_dot: f32, closed: bool) -> Vec<bool> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            if !closed && (i == 0 || i == n - 1) {
                return true;
            }
            let prev = pts[(i + n - 1) % n];
            let next = pts[(i + 1) % n];
            let p = pts[i];
            let (e0, e1) = (p - prev, next - p);
            let (l0, l1) = (e0.length(), e1.length());
            if l0 < 1e-6 || l1 < 1e-6 {
                return false;
            }
            (e0 / l0).dot(e1 / l1) < corner_dot
        })
        .collect()
}

/// Round a contour's gentle bends with corner-preserving Chaikin corner-cutting, leaving vertices
/// whose turn is sharper than `corner_dot` crisp (teeth, letter corners). `iterations` of 1–3 look
/// best; each roughly doubles the point count along rounded stretches. Works on open or closed
/// contours (a closed one is detected by its repeated first/last point).
pub fn smooth_contour(c: &Contour, iterations: usize, corner_dot: f32) -> Contour {
    if c.len() < 5 || iterations == 0 {
        return c.clone();
    }
    let closed = c.first().zip(c.last()).map(|(a, b)| (*a - *b).length() < 1e-4).unwrap_or(false);
    let mut pts: Vec<Pos2> = if closed { c[..c.len() - 1].to_vec() } else { c.clone() };
    let mut sharp = corner_flags(&pts, corner_dot, closed);
    for _ in 0..iterations {
        let n = pts.len();
        if n < 4 {
            break;
        }
        let mut np: Vec<Pos2> = Vec::with_capacity(n * 2);
        let mut ns: Vec<bool> = Vec::with_capacity(n * 2);
        for i in 0..n {
            let a = pts[i];
            // For an open contour the final point has no following edge: keep it and stop.
            if !closed && i == n - 1 {
                np.push(a);
                ns.push(true);
                break;
            }
            let b = pts[(i + 1) % n];
            if sharp[i] {
                np.push(a); // keep the corner itself
                ns.push(true);
                np.push(a.lerp(b, 0.75)); // then cut toward the next vertex
                ns.push(false);
            } else {
                np.push(a.lerp(b, 0.25));
                ns.push(false);
                np.push(a.lerp(b, 0.75));
                ns.push(false);
            }
        }
        pts = np;
        sharp = ns;
    }
    if closed {
        pts.push(pts[0]);
    }
    pts
}

// ---------------------------------------------------------------- DXF reading

/// Read lines, polylines, circles, arcs and spline control points from a DXF drawing.
pub fn parse_dxf(text: &str) -> Vec<Contour> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).collect();
    let mut pairs: Vec<(i32, &str)> = Vec::new();
    let mut i = 0;
    while i + 1 < lines.len() {
        if let Ok(code) = lines[i].parse::<i32>() {
            pairs.push((code, lines[i + 1]));
        }
        i += 2;
    }
    let mut out: Vec<Contour> = Vec::new();
    let mut k = 0;
    let num = |s: &str| s.parse::<f32>().unwrap_or(0.0);
    let mut poly: Option<(Contour, bool)> = None; // old-style POLYLINE ... VERTEX ... SEQEND
    while k < pairs.len() {
        if pairs[k].0 != 0 {
            k += 1;
            continue;
        }
        let kind = pairs[k].1;
        let mut j = k + 1;
        let mut fields: Vec<(i32, &str)> = Vec::new();
        while j < pairs.len() && pairs[j].0 != 0 {
            fields.push(pairs[j]);
            j += 1;
        }
        let get = |c: i32| fields.iter().find(|f| f.0 == c).map(|f| num(f.1));
        match kind {
            "LINE" => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (get(10), get(20), get(11), get(21)) {
                    out.push(vec![pos2(x1, -y1), pos2(x2, -y2)]);
                }
            }
            "LWPOLYLINE" | "SPLINE" => {
                let mut c: Contour = Vec::new();
                let mut x = None;
                for f in &fields {
                    match f.0 {
                        10 => x = Some(num(f.1)),
                        20 => {
                            if let Some(xv) = x.take() {
                                c.push(pos2(xv, -num(f.1)));
                            }
                        }
                        _ => {}
                    }
                }
                let closed = get(70).map(|f| (f as i32) & 1 == 1).unwrap_or(false);
                if closed {
                    if let Some(f) = c.first().copied() {
                        c.push(f);
                    }
                }
                if c.len() > 1 {
                    out.push(c);
                }
            }
            "CIRCLE" | "ARC" => {
                if let (Some(cx), Some(cy), Some(r)) = (get(10), get(20), get(40)) {
                    let (a0, a1) = if kind == "ARC" {
                        let s = get(50).unwrap_or(0.0);
                        let mut e = get(51).unwrap_or(360.0);
                        if e < s {
                            e += 360.0;
                        }
                        (s, e)
                    } else {
                        (0.0, 360.0)
                    };
                    let steps = (((a1 - a0) / 6.0).ceil() as usize).max(4);
                    out.push(
                        (0..=steps)
                            .map(|n| {
                                let a = (a0 + (a1 - a0) * n as f32 / steps as f32).to_radians();
                                pos2(cx + r * a.cos(), -(cy + r * a.sin()))
                            })
                            .collect(),
                    );
                }
            }
            "POLYLINE" => {
                let closed = get(70).map(|f| (f as i32) & 1 == 1).unwrap_or(false);
                poly = Some((Vec::new(), closed));
            }
            "VERTEX" => {
                if let (Some((c, _)), Some(x), Some(y)) = (poly.as_mut(), get(10), get(20)) {
                    c.push(pos2(x, -y));
                }
            }
            "SEQEND" => {
                if let Some((mut c, closed)) = poly.take() {
                    if closed {
                        if let Some(f) = c.first().copied() {
                            c.push(f);
                        }
                    }
                    if c.len() > 1 {
                        out.push(c);
                    }
                }
            }
            _ => {}
        }
        k = j;
    }
    out
}

// ---------------------------------------------------------------- engraving fills

/// The fill patterns of the original's "Vector Fill" tool (mstoker-vector-fill).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Default)]
pub enum FillPattern {
    #[default]
    HorizontalLines,
    VerticalLines,
    Grid,
    ForwardSlash,
    BackwardSlash,
    CrossHatch,
    Concentric,
}

impl FillPattern {
    pub const ALL: [FillPattern; 7] = [
        FillPattern::HorizontalLines,
        FillPattern::VerticalLines,
        FillPattern::Grid,
        FillPattern::ForwardSlash,
        FillPattern::BackwardSlash,
        FillPattern::CrossHatch,
        FillPattern::Concentric,
    ];
    pub fn label(self) -> &'static str {
        match self {
            FillPattern::HorizontalLines => "Horizontal lines",
            FillPattern::VerticalLines => "Vertical lines",
            FillPattern::Grid => "Grid",
            FillPattern::ForwardSlash => "Forward slash",
            FillPattern::BackwardSlash => "Backward slash",
            FillPattern::CrossHatch => "Cross-hatch",
            FillPattern::Concentric => "Concentric",
        }
    }
    /// Line angles in degrees (empty for concentric).
    fn angles(self) -> &'static [f32] {
        match self {
            FillPattern::HorizontalLines => &[0.0],
            FillPattern::VerticalLines => &[90.0],
            FillPattern::Grid => &[0.0, 90.0],
            FillPattern::ForwardSlash => &[-45.0],
            FillPattern::BackwardSlash => &[45.0],
            FillPattern::CrossHatch => &[45.0, -45.0],
            FillPattern::Concentric => &[],
        }
    }
}

/// Fill outlines with engraving lines: parallel lines at `spacing` (in the outlines' units) for
/// the line patterns, or rings stepping inward for concentric. `inset` keeps that much clear
/// inside the edges (the "kerf"). `even_odd` picks the fill rule (holes stay empty with either
/// for ordinary artwork; they differ only where outlines overlap themselves).
/// Lines run back and forth so the tool travels as little as possible.
pub fn hatch(contours: &[Contour], pattern: FillPattern, spacing: f32, inset: f32, even_odd: bool) -> Vec<Contour> {
    let spacing = spacing.max(0.005);
    let closed: Vec<Contour> = contours.iter().filter(|c| c.len() >= 3).cloned().collect();
    if closed.is_empty() {
        return Vec::new();
    }
    // tidy overlaps first so the fill follows what's visible
    let base = if even_odd { closed.clone() } else { combine(&closed, &[], Combine::Unite) };
    let area = if inset > 0.0 { offset_contours(&base, -inset) } else { base };
    if area.is_empty() {
        return Vec::new();
    }
    if pattern == FillPattern::Concentric {
        let mut out = Vec::new();
        let mut ring = area.clone();
        for _ in 0..2000 {
            if ring.is_empty() {
                break;
            }
            out.extend(ring.iter().cloned());
            ring = offset_contours(&ring, -spacing);
        }
        return out;
    }
    let mut out = Vec::new();
    for &deg in pattern.angles() {
        let (s, c) = (-deg).to_radians().sin_cos();
        let rot = |p: Pos2| pos2(p.x * c - p.y * s, p.x * s + p.y * c);
        let (s2, c2) = deg.to_radians().sin_cos();
        let back = |p: Pos2| pos2(p.x * c2 - p.y * s2, p.x * s2 + p.y * c2);
        let turned: Vec<Contour> = area.iter().map(|ct| ct.iter().map(|p| rot(*p)).collect()).collect();
        let (min, max) = bounds(turned.iter().flatten().copied());
        let mut y = min.y + spacing / 2.0;
        let mut row = 0usize;
        let mut xs: Vec<f32> = Vec::new();
        while y < max.y && row < 20000 {
            xs.clear();
            for ct in &turned {
                let n = ct.len();
                for k in 0..n {
                    let a = ct[k];
                    let b = ct[(k + 1) % n];
                    if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                        xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
                    }
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mut segs: Vec<Contour> = xs
                .chunks(2)
                .filter(|p| p.len() == 2 && p[1] - p[0] > 1e-6)
                .map(|p| vec![back(pos2(p[0], y)), back(pos2(p[1], y))])
                .collect();
            if row % 2 == 1 {
                segs.reverse();
                for sgm in segs.iter_mut() {
                    sgm.reverse();
                }
            }
            out.extend(segs);
            y += spacing;
            row += 1;
        }
    }
    out
}

// ---------------------------------------------------------------- tracing pictures

/// Trace the edges of a filled mask (true = keep) into closed outlines, in pixel units.
/// Marching squares, then simplified.
pub fn trace_mask(mask: &[bool], w: usize, h: usize, simplify_px: f32) -> Vec<Contour> {
    use std::collections::HashMap;
    let at = |x: i64, y: i64| -> bool { x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && mask[y as usize * w + x as usize] };
    // points live on cell-edge midpoints, stored doubled so they stay integers
    let mut next: HashMap<(i64, i64), Vec<(i64, i64)>> = HashMap::new();
    let mut add = |a: (i64, i64), b: (i64, i64)| next.entry(a).or_default().push(b);
    for y in -1..h as i64 {
        for x in -1..w as i64 {
            let tl = at(x, y);
            let tr = at(x + 1, y);
            let br = at(x + 1, y + 1);
            let bl = at(x, y + 1);
            let case = (tl as u8) << 3 | (tr as u8) << 2 | (br as u8) << 1 | bl as u8;
            let top = (2 * x + 1, 2 * y);
            let right = (2 * x + 2, 2 * y + 1);
            let bottom = (2 * x + 1, 2 * y + 2);
            let left = (2 * x, 2 * y + 1);
            // segments are oriented so the kept side is on the left
            match case {
                0 | 15 => {}
                1 => add(left, bottom),
                2 => add(bottom, right),
                3 => add(left, right),
                4 => add(right, top),
                5 => {
                    add(left, top);
                    add(right, bottom);
                }
                6 => add(bottom, top),
                7 => add(left, top),
                8 => add(top, left),
                9 => add(top, bottom),
                10 => {
                    add(top, right);
                    add(bottom, left);
                }
                11 => add(top, right),
                12 => add(right, left),
                13 => add(right, bottom),
                14 => add(bottom, left),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    let starts: Vec<(i64, i64)> = next.keys().copied().collect();
    for s in starts {
        loop {
            let Some(first) = next.get_mut(&s).and_then(|v| v.pop()) else { break };
            let mut c: Contour = vec![pos2(s.0 as f32 / 2.0, s.1 as f32 / 2.0)];
            let mut cur = first;
            let mut guard = 0;
            while cur != s && guard < 4_000_000 {
                guard += 1;
                c.push(pos2(cur.0 as f32 / 2.0, cur.1 as f32 / 2.0));
                match next.get_mut(&cur).and_then(|v| v.pop()) {
                    Some(n) => cur = n,
                    None => break,
                }
            }
            c.push(c[0]);
            if c.len() > 4 {
                let s = simplify(&c, simplify_px);
                if s.len() >= 4 {
                    out.push(s);
                }
            }
        }
    }
    // drop specks
    out.retain(|c| {
        let (a, b) = bounds(c.iter().copied());
        (b - a).length() > simplify_px * 3.0
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_parsing() {
        let c = parse_path_d("M0 0 L10 0 L10 10 Z m 20 0 h5 v5 z");
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].len(), 4);
    }
    #[test]
    fn svg_shapes() {
        let c = parse_svg("<svg><rect x='1' y='1' width='2' height='3'/><circle cx=\"5\" cy=\"5\" r=\"1\"/></svg>");
        assert_eq!(c.len(), 2);
    }

    fn bb(c: &[Contour]) -> (Pos2, Pos2) {
        bounds(c.iter().flatten().copied())
    }
    fn near(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn arc_makes_a_round_circle() {
        // A full circle written as two 180° arcs, radius 28 centred at (48,48).
        let c = parse_path_d("M20 48 a28 28 0 1 0 56 0 a28 28 0 1 0 -56 0 Z");
        assert_eq!(c.len(), 1);
        let (min, max) = bb(&c);
        assert!(near(min.x, 20.0, 0.5) && near(max.x, 76.0, 0.5), "x span {min:?}..{max:?}");
        assert!(near(min.y, 20.0, 0.5) && near(max.y, 76.0, 0.5), "y span {min:?}..{max:?}");
        // every flattened point sits near radius 28 from the centre (it's a real arc, not a chord)
        for p in c[0].iter() {
            let r = ((p.x - 48.0).powi(2) + (p.y - 48.0).powi(2)).sqrt();
            assert!(near(r, 28.0, 0.5), "point {p:?} off the circle: r={r}");
        }
    }

    #[test]
    fn compact_arc_flags_parse() {
        // Flags packed with no separators: large=0, sweep=1 written "01".
        let c = parse_path_d("M0 0 A5 5 0 01 10 0");
        assert!(!c.is_empty());
        let (min, max) = bb(&c);
        assert!(near(min.x, 0.0, 0.2) && near(max.x, 10.0, 0.2), "{min:?}..{max:?}");
        // sweep=1 is the positive-angle (clockwise, y-down) direction: this semicircle bulges up.
        assert!(near(min.y, -5.0, 0.3), "bulge {min:?}");
    }

    #[test]
    fn transform_translate_and_scale() {
        let m = parse_transform("translate(10,20) scale(2,3)");
        // (1,1) → scale → (2,3) → translate → (12,23)
        assert_eq!(m.apply(pos2(1.0, 1.0)), pos2(12.0, 23.0));
        let c = parse_path_d_tf("M0 0 L1 1", &m, DEFAULT_CURVE_TOL);
        assert_eq!(c[0][0], pos2(10.0, 20.0));
        assert_eq!(c[0][1], pos2(12.0, 23.0));
    }

    #[test]
    fn transform_rotate_about_point() {
        let m = parse_transform("rotate(90 10 10)");
        // rotating (20,10) by 90° about (10,10) → (10,20)
        let p = m.apply(pos2(20.0, 10.0));
        assert!(near(p.x, 10.0, 1e-3) && near(p.y, 20.0, 1e-3), "{p:?}");
    }

    #[test]
    fn nested_groups_apply_transforms() {
        // Inner rect at local (-40..40, -20..20), scaled x1.2, rotated 30°, translated to (100,100).
        let svg = "<svg viewBox='0 0 200 200'><g transform='translate(100,100)'>\
            <g transform='rotate(30)'><rect x='-40' y='-20' width='80' height='40' transform='scale(1.2,1)'/></g>\
            </g></svg>";
        let c = parse_svg(svg);
        assert_eq!(c.len(), 1);
        let (min, max) = bb(&c);
        let ctr = pos2((min.x + max.x) / 2.0, (min.y + max.y) / 2.0);
        // Centre of the rect stays the group origin (100,100) through rotation/scale about it.
        assert!(near(ctr.x, 100.0, 1.0) && near(ctr.y, 100.0, 1.0), "centre {ctr:?}");
        // A 96x40 box rotated 30° spans ~96·cos30+40·sin30 = 103.1 in x.
        assert!(near(max.x - min.x, 103.1, 2.0), "width {}", max.x - min.x);
    }

    #[test]
    fn rounded_rect_has_no_sharp_corner() {
        let svg = "<svg viewBox='0 0 100 100'><rect x='0' y='0' width='60' height='40' rx='10' ry='10'/></svg>";
        let c = parse_svg(svg);
        assert_eq!(c.len(), 1);
        let (min, max) = bb(&c);
        assert!(near(min.x, 0.0, 0.1) && near(max.x, 60.0, 0.1) && near(max.y, 40.0, 0.1));
        // The true rectangle corner (0,0) is cut away: no point sits in the 0..3 square corner.
        assert!(!c[0].iter().any(|p| p.x < 3.0 && p.y < 3.0), "corner not rounded");
        // Many points (arcs), not just 4.
        assert!(c[0].len() > 12);
    }

    #[test]
    fn layers_split_by_fill_colour() {
        let svg = "<svg viewBox='0 0 100 100'>\
            <rect x='0' y='0' width='10' height='10' fill='#ff0000'/>\
            <circle cx='50' cy='50' r='5' fill='red'/>\
            <rect x='20' y='20' width='10' height='10' fill='blue'/>\
            <path d='M0 0 L5 0' stroke='#00ff00' fill='none'/></svg>";
        let layers = parse_svg_layers(svg);
        assert_eq!(layers.len(), 3, "red (merged), blue, green-stroke");
        let red = layers.iter().find(|(c, _)| *c == [255, 0, 0]).expect("red layer");
        assert_eq!(red.1.len(), 2, "both red shapes merge into one layer");
        assert!(layers.iter().any(|(c, _)| *c == [0, 0, 255]), "blue");
        // fill:none with a stroke falls back to the stroke colour
        assert!(layers.iter().any(|(c, _)| *c == [0, 255, 0]), "green stroke");
        // parse_svg still returns every contour flattened
        assert_eq!(parse_svg(svg).len(), 4);
    }

    #[test]
    fn group_fill_is_inherited() {
        let svg = "<svg viewBox='0 0 50 50'><g fill='#112233'>\
            <rect x='0' y='0' width='5' height='5'/><rect x='6' y='0' width='5' height='5' fill='#445566'/>\
            </g></svg>";
        let l = parse_svg_layers(svg);
        assert_eq!(l.len(), 2);
        assert!(l.iter().any(|(c, _)| *c == [0x11, 0x22, 0x33]), "inherited group fill");
        assert!(l.iter().any(|(c, _)| *c == [0x44, 0x55, 0x66]), "own fill overrides group");
    }

    #[test]
    fn use_instances_a_defined_shape() {
        // A rect defined in <defs> is placed twice via <use> at different offsets.
        let svg = "<svg viewBox='0 0 100 100'>\
            <defs><rect id='box' x='0' y='0' width='10' height='10' fill='red'/></defs>\
            <use href='#box' x='0' y='0'/>\
            <use href='#box' x='40' y='20'/></svg>";
        let layers = parse_svg_layers(svg);
        // Both instances are red and merge into one layer, with two contours.
        assert_eq!(layers.len(), 1, "one colour");
        assert_eq!(layers[0].0, [255, 0, 0]);
        assert_eq!(layers[0].1.len(), 2, "two placed instances");
        // The defs template itself is not drawn directly (only via use): two boxes, not three.
        let (min, max) = bb(&layers[0].1);
        assert!(near(min.x, 0.0, 0.1) && near(max.x, 50.0, 0.1) && near(max.y, 30.0, 0.1), "spans both uses: {min:?} {max:?}");
    }

    #[test]
    fn use_of_symbol_renders_children() {
        let svg = "<svg viewBox='0 0 100 100'>\
            <symbol id='star'><circle cx='5' cy='5' r='5' fill='#003366'/></symbol>\
            <use href='#star' x='20' y='20'/></svg>";
        let layers = parse_svg_layers(svg);
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].0, [0x00, 0x33, 0x66]);
        let (min, max) = bb(&layers[0].1);
        // circle centre 5,5 + use offset 20,20 → centred near 25,25.
        assert!(near((min.x + max.x) / 2.0, 25.0, 0.5) && near((min.y + max.y) / 2.0, 25.0, 0.5), "{min:?} {max:?}");
    }

    #[test]
    fn css_style_block_applies_fills() {
        // Fills come from a <style> block: by class, by id, and by element selector.
        let svg = "<svg viewBox='0 0 100 100'><style>\
            .a { fill: #ff0000; } #special { fill: rgb(0,0,255); } rect { fill: #00ff00; }\
            </style>\
            <rect class='a' x='0' y='0' width='5' height='5'/>\
            <rect id='special' x='10' y='0' width='5' height='5'/>\
            <circle cx='50' cy='50' r='4'/></svg>";
        let layers = parse_svg_layers(svg);
        // class 'a' wins over the element rule on the first rect; id wins on the second; the circle
        // has no matching rule so falls back to black.
        assert!(layers.iter().any(|(c, _)| *c == [255, 0, 0]), "class rule");
        assert!(layers.iter().any(|(c, _)| *c == [0, 0, 255]), "id rule beats class/element");
        assert!(layers.iter().any(|(c, _)| *c == [0, 0, 0]), "circle unmatched → black");
    }

    #[test]
    fn clip_path_intersects_geometry() {
        // A 0..10 square clipped to a 0..5 square keeps only the overlap.
        let svg = "<svg viewBox='0 0 20 20'>\
            <clipPath id='c'><rect x='0' y='0' width='5' height='5'/></clipPath>\
            <rect x='0' y='0' width='10' height='10' fill='red' clip-path='url(#c)'/></svg>";
        let layers = parse_svg_layers(svg);
        assert_eq!(layers.len(), 1);
        let (min, max) = bb(&layers[0].1);
        assert!(near(min.x, 0.0, 0.2) && near(min.y, 0.0, 0.2), "clip min {min:?}");
        assert!(near(max.x, 5.0, 0.2) && near(max.y, 5.0, 0.2), "clipped to 0..5: {max:?}");
    }

    #[test]
    fn clip_slivers_are_dropped() {
        // A clip whose edge runs exactly along the subject's edge leaves a hair-thin sliver along
        // the seam; it must not survive as a spurious outline. The real overlap is kept.
        let subject = vec![vec![
            pos2(0.0, 0.0),
            pos2(10.0, 0.0),
            pos2(10.0, 10.0),
            pos2(0.0, 10.0),
        ]];
        // Clip region = the real overlap (0..5 square) plus a 10-long, 0.0005-thin strip hugging the
        // top edge. The strip intersects the subject only as a sliver.
        let region = vec![
            vec![pos2(0.0, 0.0), pos2(5.0, 0.0), pos2(5.0, 5.0), pos2(0.0, 5.0)],
            vec![
                pos2(0.0, 9.9995),
                pos2(10.0, 9.9995),
                pos2(10.0, 10.0),
                pos2(0.0, 10.0),
            ],
        ];
        let kept = clip_intersect(&subject, &region, 0.01);
        // Only the 5×5 overlap remains; the 0.0005-thin strip is filtered out.
        assert_eq!(kept.len(), 1, "sliver strip dropped, overlap kept: {kept:?}");
        let (min, max) = bb(&kept);
        assert!(near(max.x, 5.0, 0.2) && near(max.y, 5.0, 0.2), "overlap bounds {min:?}..{max:?}");
        // The helper itself: a thin ring is a sliver, a fat one is not.
        assert!(is_sliver(&[pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 0.0005), pos2(0.0, 0.0005)], 0.01));
        assert!(!is_sliver(&[pos2(0.0, 0.0), pos2(5.0, 0.0), pos2(5.0, 5.0), pos2(0.0, 5.0)], 0.01));
    }

    #[test]
    fn gradient_fill_uses_first_stop_colour() {
        // A url(#grad) fill resolves to the gradient's first stop, not black.
        let svg = "<svg viewBox='0 0 10 10'>\
            <defs><linearGradient id='grad'>\
            <stop offset='0' stop-color='#ff8800'/><stop offset='1' stop-color='#0000ff'/>\
            </linearGradient></defs>\
            <rect x='0' y='0' width='10' height='10' fill='url(#grad)'/></svg>";
        let layers = parse_svg_layers(svg);
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].0, [0xff, 0x88, 0x00], "dominant/first stop colour");
    }

    #[test]
    fn defs_are_not_drawn_directly() {
        // Geometry inside <defs> only appears when referenced; here nothing references it.
        let svg = "<svg viewBox='0 0 10 10'><defs><rect id='x' x='0' y='0' width='5' height='5' fill='red'/></defs></svg>";
        assert!(parse_svg_layers(svg).is_empty(), "unreferenced defs produce no cut geometry");
    }

    #[test]
    fn css_colours_parse() {
        assert_eq!(css_color("#f00"), Some([255, 0, 0]));
        assert_eq!(css_color("#00ff00"), Some([0, 255, 0]));
        assert_eq!(css_color("rgb(10, 20, 30)"), Some([10, 20, 30]));
        assert_eq!(css_color("blue"), Some([0, 0, 255]));
        assert_eq!(css_color("none"), None);
    }

    #[test]
    fn smoothing_rounds_but_keeps_corners() {
        // A closed square: 90° corners (dot 0 < 0.35) must survive and the box stays put.
        let sq = vec![pos2(0., 0.), pos2(10., 0.), pos2(10., 10.), pos2(0., 10.), pos2(0., 0.)];
        let s = smooth_contour(&sq, 2, 0.35);
        let (min, max) = bounds(s.iter().copied());
        assert!(near(min.x, 0., 0.2) && near(min.y, 0., 0.2) && near(max.x, 10., 0.2) && near(max.y, 10., 0.2));
        for corner in [pos2(0., 0.), pos2(10., 0.), pos2(10., 10.), pos2(0., 10.)] {
            assert!(s.iter().any(|p| (*p - corner).length() < 0.1), "corner {corner:?} lost");
        }
        // An octagon (gentle 45° bends, dot 0.707 ≥ 0.35) gets rounded → more points, pulled inside.
        let oct: Contour = (0..=8).map(|i| {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            pos2(a.cos(), a.sin())
        }).collect();
        let so = smooth_contour(&oct, 2, 0.35);
        assert!(so.len() > oct.len(), "octagon not subdivided: {}", so.len());
        assert!(so.iter().all(|p| p.to_vec2().length() < 1.001), "rounding should stay inside the ring");
    }

    #[test]
    fn flatten_tolerance_scales_with_size() {
        // A large cubic should get more points than a tiny one at the same tolerance.
        let big = parse_path_d_tf("M0 0 C0 100 100 100 100 0", &Aff::ID, 0.1);
        let small = parse_path_d_tf("M0 0 C0 1 1 1 1 0", &Aff::ID, 0.1);
        assert!(big[0].len() > small[0].len(), "big {} small {}", big[0].len(), small[0].len());
    }
    #[test]
    fn text_has_outlines() {
        assert!(!text_contours("Hi").is_empty());
        let curved = layout_text("Hello", epaint_default_fonts::UBUNTU_LIGHT, 0, &TextOpts { curve: 90.0, ..Default::default() });
        assert_eq!(curved.len(), 5);
        // one caret position per character plus the end, counting the new line
        let (_, carets) = layout_text_full("Hi\nyo", epaint_default_fonts::UBUNTU_LIGHT, 0, &TextOpts::default());
        assert_eq!(carets.len(), 6);
        assert!(carets[1].0.x > carets[0].0.x);
        assert!(carets[3].0.y > carets[2].0.y); // second line sits lower
        let (_, empty) = layout_text_full("a\n", epaint_default_fonts::UBUNTU_LIGHT, 0, &TextOpts::default());
        assert_eq!(empty.len(), 3);
    }
    #[test]
    fn weld_two_squares() {
        let a = vec![vec![pos2(0., 0.), pos2(2., 0.), pos2(2., 2.), pos2(0., 2.), pos2(0., 0.)]];
        let b = vec![vec![pos2(1., 1.), pos2(3., 1.), pos2(3., 3.), pos2(1., 3.), pos2(1., 1.)]];
        let w = weld(&[a.clone(), b.clone()]);
        assert_eq!(w.len(), 1);
        let [left, mid, right] = slice(&a, &b);
        assert!(!left.is_empty() && !mid.is_empty() && !right.is_empty());
        assert!(!offset_contours(&a, 0.25).is_empty());
        // single-line font: ZnikoSL lays out as open pen strokes ("l" is one line, not an outline)
        let zn = include_bytes!("../fonts/ZnikoSL-SVGinOT-8.ttf");
        let letters = layout_text("lo", zn, 0, &TextOpts::default());
        assert_eq!(letters.len(), 2);
        let l = &letters[0];
        assert!(l.iter().all(|c| c.first() != c.last()), "l should be an open stroke");
        let (a, b) = bounds(l.iter().flatten().copied());
        assert!(b.y - a.y > 0.9 && b.x - a.x < 0.5, "l is a tall narrow stroke: {a:?} {b:?}");
        // and the regular outline path still works for other fonts
        assert!(layout_text("lo", epaint_default_fonts::UBUNTU_LIGHT, 0, &TextOpts::default())[0].iter().all(|c| c.first() == c.last()));
        // warp: an arch lifts the middle of a bar and leaves its ends; long edges get split to bend
        let bar = vec![vec![pos2(0.0, 1.0), pos2(4.0, 1.0), pos2(4.0, 2.0), pos2(0.0, 2.0), pos2(0.0, 1.0)]];
        let area = (pos2(0.0, 1.0), pos2(4.0, 2.0));
        let arched = warp(&bar, area, WarpStyle::Arch, 1.0);
        assert!(arched[0].len() > 20);
        let top_mid = arched[0].iter().filter(|p| (p.x - 2.0).abs() < 0.05).map(|p| p.y).fold(f32::MAX, f32::min);
        assert!((top_mid - 0.5).abs() < 0.02, "arch top at {top_mid}");
        assert!(arched[0].iter().any(|p| p.x == 0.0 && p.y == 1.0));
        // bulge and wave keep the ends in place too
        for st in [WarpStyle::Bulge, WarpStyle::Wave] {
            let out = warp(&bar, area, st, 0.5);
            assert!(out[0].iter().any(|p| p.x == 0.0 && p.y == 1.0));
        }
        // sharp corners: a grown square keeps square corners (its corner reaches the full diagonal)
        let sq = vec![vec![pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)]];
        let far = |cs: &[Contour]| cs.iter().flatten().map(|p| p.x.max(p.y)).fold(0.0f32, f32::max);
        let corner = |cs: &[Contour]| cs.iter().flatten().any(|p| (p.x - 1.25).abs() < 1e-3 && (p.y - 1.25).abs() < 1e-3);
        assert!(corner(&offset_contours_styled(&sq, 0.25, true)));
        assert!(!corner(&offset_contours_styled(&sq, 0.25, false)));
        assert!((far(&offset_contours_styled(&sq, 0.25, true)) - 1.25).abs() < 1e-3);
    }
    #[test]
    fn trace_square_mask() {
        let (w, h) = (20, 20);
        let mut m = vec![false; w * h];
        for y in 5..15 {
            for x in 5..15 {
                m[y * w + x] = true;
            }
        }
        let c = trace_mask(&m, w, h, 0.5);
        assert_eq!(c.len(), 1);
    }
    #[test]
    fn engrave_fills() {
        // a 1 x 1 square with a 0.5 x 0.5 hole
        let outer = vec![pos2(0., 0.), pos2(1., 0.), pos2(1., 1.), pos2(0., 1.), pos2(0., 0.)];
        let hole = vec![pos2(0.25, 0.25), pos2(0.75, 0.25), pos2(0.75, 0.75), pos2(0.25, 0.75), pos2(0.25, 0.25)];
        let shape = vec![outer, hole];
        let lines = hatch(&shape, FillPattern::HorizontalLines, 0.1, 0.0, true);
        // 10 rows; the 5 rows through the hole split in two
        assert_eq!(lines.len(), 15);
        // nothing is drawn inside the hole
        for l in &lines {
            let mid = pos2((l[0].x + l[1].x) / 2.0, l[0].y);
            assert!(!(mid.x > 0.26 && mid.x < 0.74 && mid.y > 0.26 && mid.y < 0.74));
        }
        // a margin shortens the lines
        let inset = hatch(&shape, FillPattern::HorizontalLines, 0.1, 0.05, true);
        let longest = |ls: &Vec<Contour>| ls.iter().map(|l| (l[1] - l[0]).length()).fold(0.0f32, f32::max);
        assert!(longest(&inset) < longest(&lines));
        // cross-hatch has two directions, concentric gives rings
        assert!(hatch(&shape, FillPattern::CrossHatch, 0.1, 0.0, true).len() > lines.len());
        assert!(hatch(&shape, FillPattern::Concentric, 0.1, 0.0, true).len() >= 2);
    }
    #[test]
    fn svg_real_size() {
        let k = svg_inches_per_unit("<svg width=\"50.8mm\" height=\"10mm\" viewBox=\"0 0 50.8 10\">").unwrap();
        assert!((k - 1.0 / 25.4).abs() < 1e-6);
        assert!((svg_inches_per_unit("<svg viewBox='0 0 10 10'>").unwrap() - 1.0 / 96.0).abs() < 1e-6);
        assert!((svg_inches_per_unit("<svg width=\"2in\" viewBox=\"0 0 200 100\">").unwrap() - 0.01).abs() < 1e-6);
    }
    #[test]
    fn dxf_circle_and_line() {
        let d = "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n5\n21\n5\n0\nCIRCLE\n10\n1\n20\n1\n40\n2\n0\nENDSEC\n0\nEOF\n";
        assert_eq!(parse_dxf(d).len(), 2);
    }
}
