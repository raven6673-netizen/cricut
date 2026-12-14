//! Raster → vector tracing, a self-contained Rust port of the core of Vecline's trace pipeline
//! (github.com/shunyagatha/Vecline, MIT). The chain is: quantise colours → label the pixels →
//! crack-follow exact boundary loops (holes detected by signed area) → fit Bézier curves
//! (Schneider least-squares) → flatten to cut contours. One colour becomes one layer, so flat
//! artwork comes back as smooth, colour-separated outlines without any external tracer.

use egui::pos2;

use crate::geometry::Contour;

// ---- Tuning (Vecline TRACE_DEFAULTS and fit constants) -------------------------------------
const TOLERANCE: f64 = 0.4; // Douglas–Peucker tolerance, px
const FIT_ERROR: f64 = 0.4; // max Bézier fitting error, px
const CORNER_ANGLE_DEG: f64 = 75.0; // turn sharper than this is a hard corner
const TANGENT_WINDOW: usize = 4;
const MAX_NEWTON_ITERATIONS: usize = 6;
const NEWTON_BAND: f64 = 4.0;
const MAX_HANDLE_RATIO: f64 = 1.0;
const COLLINEAR_EPSILON: f64 = 0.05;
/// Flattening tolerance when turning fitted curves back into polylines, in px.
const FLATTEN_TOL: f64 = 0.2;
/// How far a vertex may travel from where the lattice put it, px (the grid's own uncertainty).
const REGULARISE_BAND: f64 = 0.75;
const REGULARISE_PASSES: usize = 3;

type P = (f64, f64);

/// Trace a picture into colour-separated cut layers. `rgba` is the picture, `keep[i]` is true for
/// foreground pixels (the background is ignored). Returns `(rgb, contours)` per colour, in picture
/// pixel coordinates.
pub fn vectorize(rgba: &[u8], w: usize, h: usize, keep: &[bool]) -> Vec<([u8; 3], Vec<Contour>)> {
    if w == 0 || h == 0 {
        return Vec::new();
    }
    // Trace small and medium sources at 2x so thin strokes and tiny letter counters have enough
    // pixels to resolve (e.g. the fine text in a stamp or seal). `load` caps imports near 1400 px, so
    // this upscales essentially every real import to ~2000-2800 px; only an already-large source is
    // left at 1x. The 50%-boundary assignment below keeps the upsampled edges clean, and we divide the
    // result back so contours stay in the original pixel coordinate system. A ~1 MP logo traces in
    // well under a second at 2x, so the sharper fine-text result is cheap.
    let up = if w.max(h) < 1400 { 2usize } else { 1 };
    let (rgba2, keep2, w2, h2) = if up == 2 { upscale(rgba, keep, w, h, 2) } else { (rgba.to_vec(), keep.to_vec(), w, h) };
    let inv = 1.0 / up as f32;

    let bg = background_color(&rgba2, w2, h2);
    let (palette, labels) = quantize(&rgba2, w2, h2, &keep2, bg);
    if palette.is_empty() {
        return Vec::new();
    }
    let loops = trace_components(&labels, w2, h2, palette.len());
    let bg_alpha = [0, w2 - 1, w2 * (h2 - 1), w2 * h2 - 1]
        .iter()
        .map(|&i| rgba2[i * 4 + 3] as f64)
        .sum::<f64>() / 4.0;
    let bg = premultiplied(bg, bg_alpha);
    let mut out: Vec<([u8; 3], Vec<Contour>)> = Vec::new();
    for (ci, color) in palette.iter().enumerate() {
        let mut contours: Vec<Contour> = Vec::new();
        for lp in &loops[ci] {
            let pts = refine_loop(&lp.pts, &rgba2, &labels, w2, ci as i32, *color, bg);
            if let Some((start, segs)) = fit_loop(&pts) {
                let mut c = segments_to_contour(start, &segs);
                if up != 1 {
                    for p in c.iter_mut() {
                        *p = pos2(p.x * inv, p.y * inv);
                    }
                }
                contours.push(c);
            }
        }
        if !contours.is_empty() {
            out.push((*color, contours));
        }
    }
    out
}

/// Upscale the picture (bilinear, for clean edges) and the keep mask (nearest) by `f`.
fn upscale(rgba: &[u8], keep: &[bool], w: usize, h: usize, f: usize) -> (Vec<u8>, Vec<bool>, usize, usize) {
    let img = match image::RgbaImage::from_raw(w as u32, h as u32, rgba.to_vec()) {
        Some(i) => i,
        None => return (rgba.to_vec(), keep.to_vec(), w, h),
    };
    let (nw, nh) = (w * f, h * f);
    let r = image::imageops::resize(&img, nw as u32, nh as u32, image::imageops::FilterType::Triangle);
    let mut k2 = vec![false; nw * nh];
    for y in 0..nh {
        for x in 0..nw {
            k2[y * nw + x] = keep[(y / f) * w + (x / f)];
        }
    }
    (r.into_raw(), k2, nw, nh)
}

/// Widen enclosed letter counters so they cut as real holes. The light-background mask opens only the
/// bright core of a small counter (the lower bowl of a "B", a condensed "R") and keeps its anti-aliased
/// ring as ink, so the counter traces much smaller than it looks in the source — or collapses to a
/// hairline the stroke swallows. A hole here is a run of dropped (`!keep`) pixels that does not reach the
/// image border; each such hole below `MAX_AREA` is dilated into the surrounding ink by a fraction of its
/// own radius, recovering that ring proportionally. Large interior gaps and the outer background both
/// reach the border, so they are left exactly as they were.
/// `soft`, when given, limits growth to anti-aliased pixels so solid ink around a hole is never eroded.
pub(crate) fn open_tiny_counters(keep: &[bool], w: usize, h: usize, soft: Option<&[bool]>) -> Vec<bool> {
    const MAX_AREA: usize = 300; // counters only; larger negative spaces reach the border and are skipped
    // Label 4-connected void components, noting which touch the border.
    let n = w * h;
    let mut comp = vec![-1i32; n];
    let mut areas: Vec<usize> = Vec::new();
    let mut border: Vec<bool> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for s in 0..n {
        if keep[s] || comp[s] != -1 {
            continue;
        }
        let id = areas.len() as i32;
        areas.push(0);
        border.push(false);
        comp[s] = id;
        stack.push(s);
        while let Some(i) = stack.pop() {
            areas[id as usize] += 1;
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                border[id as usize] = true;
            }
            let mut push = |nx: usize, ny: usize, stack: &mut Vec<usize>| {
                let j = ny * w + nx;
                if !keep[j] && comp[j] == -1 {
                    comp[j] = id;
                    stack.push(j);
                }
            };
            if x > 0 { push(x - 1, y, &mut stack); }
            if x < w - 1 { push(x + 1, y, &mut stack); }
            if y > 0 { push(x, y - 1, &mut stack); }
            if y < h - 1 { push(x, y + 1, &mut stack); }
        }
    }
    // Seed from every small, fully enclosed hole. Smaller holes need to grow more to clear the stroke
    // that rings them, so each seed carries the grow radius for its hole; the dilation runs outward in
    // rounds and each ink pixel opens once, in the first round any seed reaches it.
    let tiny = |id: i32| id >= 0 && !border[id as usize] && areas[id as usize] <= MAX_AREA;
    // The luminance mask opens only the bright core of a counter and keeps its anti-aliased ring as ink,
    // so every counter traces smaller than it looks in the source. Grow each one back by a fixed
    // fraction of its own radius (clamped), which recovers that ring proportionally: a pinhole gains a
    // ring, a roomy bowl gains a few, and relative sizes are preserved.
    let grow_for = |id: i32| -> u8 {
        let r = (areas[id as usize] as f32 / std::f32::consts::PI).sqrt();
        (0.3 * r).round().clamp(1.0, 4.0) as u8
    };
    // reach[i] = rounds of growth still available at pixel i (0 = not part of a growing hole).
    let mut reach = vec![0u8; n];
    let mut any = false;
    for i in 0..n {
        if tiny(comp[i]) {
            reach[i] = grow_for(comp[i]);
            any = true;
        }
    }
    if !any {
        return keep.to_vec();
    }
    let mut out = keep.to_vec();
    let mut frontier: Vec<usize> = (0..n).filter(|&i| reach[i] > 0).collect();
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &i in &frontier {
            let r = reach[i];
            if r == 0 {
                continue;
            }
            let (x, y) = (i % w, i / w);
            let neigh = [
                (x > 0).then(|| i - 1),
                (x < w - 1).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y < h - 1).then(|| i + w),
            ];
            for j in neigh.into_iter().flatten() {
                if out[j] && soft.map_or(true, |s| s[j]) {
                    out[j] = false; // open this ink pixel into the counter
                    reach[j] = r - 1;
                    next.push(j);
                }
            }
        }
        frontier = next;
    }
    out
}

// ---- Colour quantisation ------------------------------------------------------------------
// Reduce the foreground to a small palette and label every pixel with its nearest palette index
// (background = -1). Hard assignment folds anti-aliased edge pixels into the nearest solid colour,
// so flat artwork does not sprout halo layers.

const MERGE_DIST2: i64 = 96 * 96; // merge palette colours within this RGB distance

fn quantize(rgba: &[u8], w: usize, h: usize, keep: &[bool], bg: [u8; 3]) -> (Vec<[u8; 3]>, Vec<i32>) {
    // Coarse 5-bit-per-channel histogram of the foreground.
    let mut hist: std::collections::HashMap<u16, (u64, u64, u64, u64)> = std::collections::HashMap::new();
    for i in 0..(w * h) {
        if !keep.get(i).copied().unwrap_or(false) {
            continue;
        }
        if rgba[i * 4 + 3] < 40 {
            continue;
        }
        let (r, g, b) = (rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]);
        let key = ((r as u16 >> 3) << 10) | ((g as u16 >> 3) << 5) | (b as u16 >> 3);
        let e = hist.entry(key).or_insert((0, 0, 0, 0));
        e.0 += r as u64;
        e.1 += g as u64;
        e.2 += b as u64;
        e.3 += 1;
    }
    if hist.is_empty() {
        return (Vec::new(), vec![-1; w * h]);
    }
    // Most populous bins first, as average colours.
    let mut bins: Vec<([u8; 3], u64)> = hist
        .values()
        .map(|&(r, g, b, n)| ([(r / n) as u8, (g / n) as u8, (b / n) as u8], n))
        .collect();
    bins.sort_by(|a, b| b.1.cmp(&a.1));
    bins.truncate(32);

    // Greedily merge bins within MERGE_DIST2; heaviest bin is the representative.
    let mut palette: Vec<([u8; 3], u64)> = Vec::new();
    for (c, n) in bins {
        if let Some(p) = palette.iter_mut().find(|p| dist2(p.0, c) <= MERGE_DIST2) {
            p.1 += n;
        } else {
            palette.push((c, n));
        }
    }
    palette.sort_by(|a, b| b.1.cmp(&a.1));
    // Keep only the dominant colours — the smallest set covering ~92% of the foreground. The tail
    // is anti-aliasing: thin blends between a solid colour and the background that survived the
    // mask. Dropping them here (and snapping their pixels to the nearest kept colour below) is what
    // stops a 2-colour logo sprouting pink/light-blue halo layers.
    let total: u64 = palette.iter().map(|p| p.1).sum::<u64>().max(1);
    let mut covered = 0u64;
    let mut keep_n = 0usize;
    for (i, p) in palette.iter().enumerate() {
        covered += p.1;
        keep_n = i + 1;
        if covered as f64 >= total as f64 * 0.92 {
            break;
        }
    }
    palette.truncate(keep_n.clamp(1, 12));
    let colors: Vec<[u8; 3]> = palette.iter().map(|p| p.0).collect();

    // Background colour (corner average), so an anti-aliased edge pixel closer to the background
    // than to any ink colour reads as background rather than thickening the ink. Without this, the
    // 1–2px halo round every stroke closes small letter counters and swallows thin features.
    // Label each foreground pixel with its nearest palette colour, unless the background is nearer.
    let mut labels = vec![-1i32; w * h];
    for i in 0..(w * h) {
        if !keep.get(i).copied().unwrap_or(false) || rgba[i * 4 + 3] < 40 {
            continue;
        }
        let c = [rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]];
        let mut best = 0usize;
        let mut bd = i64::MAX;
        for (k, pc) in colors.iter().enumerate() {
            let d = dist2(*pc, c);
            if d < bd {
                bd = d;
                best = k;
            }
        }
        if dist2(bg, c) < bd {
            continue; // nearer the background: leave as void so the edge lands at the true boundary
        }
        labels[i] = best as i32;
    }
    (colors, labels)
}

fn background_color(rgba: &[u8], w: usize, h: usize) -> [u8; 3] {
    let corners = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    let mut acc = [0u32; 3];
    for (x, y) in corners {
        let i = (y * w + x) * 4;
        for c in 0..3 {
            acc[c] += rgba[i + c] as u32;
        }
    }
    [(acc[0] / 4) as u8, (acc[1] / 4) as u8, (acc[2] / 4) as u8]
}

fn dist2(a: [u8; 3], b: [u8; 3]) -> i64 {
    let dr = a[0] as i64 - b[0] as i64;
    let dg = a[1] as i64 - b[1] as i64;
    let db = a[2] as i64 - b[2] as i64;
    dr * dr + dg * dg + db * db
}

// ---- Crack-following boundary extraction (Vecline contour.ts) -----------------------------

struct Loop {
    pts: Vec<(i32, i32)>,
}

/// Trace every boundary loop of every labelled region. Edges run with the interior on the right,
/// walking the cracks between pixels so vertices land on the integer lattice. Returns one list of
/// loops per label id.
fn trace_components(labels: &[i32], w: usize, h: usize, label_count: usize) -> Vec<Vec<Loop>> {
    let vw = w + 1;
    let vertex_count = vw * (h + 1);
    let at = |x: usize, y: usize| labels[y * w + x];

    // Pass 1: count edges.
    let mut edge_count = 0usize;
    for y in 0..h {
        for x in 0..w {
            let c = at(x, y);
            if c == -1 {
                continue;
            }
            if y == 0 || at(x, y - 1) != c {
                edge_count += 1;
            }
            if x == w - 1 || at(x + 1, y) != c {
                edge_count += 1;
            }
            if y == h - 1 || at(x, y + 1) != c {
                edge_count += 1;
            }
            if x == 0 || at(x - 1, y) != c {
                edge_count += 1;
            }
        }
    }

    let mut edge_from = vec![0i32; edge_count];
    let mut edge_to = vec![0i32; edge_count];
    let mut edge_comp = vec![0i32; edge_count];
    let mut edge_next = vec![-1i32; edge_count];
    let mut used = vec![false; edge_count];
    let mut head = vec![-1i32; vertex_count];
    let mut e = 0usize;
    let mut emit = |from: i32, to: i32, comp: i32, head: &mut [i32], edge_from: &mut [i32], edge_to: &mut [i32], edge_comp: &mut [i32], edge_next: &mut [i32]| {
        edge_from[e] = from;
        edge_to[e] = to;
        edge_comp[e] = comp;
        edge_next[e] = head[from as usize];
        head[from as usize] = e as i32;
        e += 1;
    };

    // Pass 2: emit edges, interior on the right.
    for y in 0..h {
        for x in 0..w {
            let c = at(x, y);
            if c == -1 {
                continue;
            }
            let tl = (y * vw + x) as i32;
            let tr = tl + 1;
            let bl = ((y + 1) * vw + x) as i32;
            let br = bl + 1;
            if y == 0 || at(x, y - 1) != c {
                emit(tl, tr, c, &mut head, &mut edge_from, &mut edge_to, &mut edge_comp, &mut edge_next); // top →
            }
            if x == w - 1 || at(x + 1, y) != c {
                emit(tr, br, c, &mut head, &mut edge_from, &mut edge_to, &mut edge_comp, &mut edge_next); // right ↓
            }
            if y == h - 1 || at(x, y + 1) != c {
                emit(br, bl, c, &mut head, &mut edge_from, &mut edge_to, &mut edge_comp, &mut edge_next); // bottom ←
            }
            if x == 0 || at(x - 1, y) != c {
                emit(bl, tl, c, &mut head, &mut edge_from, &mut edge_to, &mut edge_comp, &mut edge_next); // left ↑
            }
        }
    }

    let mut result: Vec<Vec<Loop>> = (0..label_count).map(|_| Vec::new()).collect();
    for start in 0..edge_count {
        if used[start] {
            continue;
        }
        let comp = edge_comp[start];
        if let Some(lp) = walk_loop(start, comp, &edge_from, &edge_to, &edge_comp, &edge_next, &head, &mut used, vw, w, h) {
            result[comp as usize].push(lp);
        }
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn walk_loop(
    start_edge: usize,
    comp: i32,
    edge_from: &[i32],
    edge_to: &[i32],
    edge_comp: &[i32],
    edge_next: &[i32],
    head: &[i32],
    used: &mut [bool],
    vw: usize,
    w: usize,
    h: usize,
) -> Option<Loop> {
    let mut pts = Vec::new();
    let mut current = start_edge;
    loop {
        used[current] = true;
        let from = edge_from[current];
        let to = edge_to[current];
        let fx = from % vw as i32;
        let fy = from / vw as i32;
        let tx = to % vw as i32;
        let ty = to / vw as i32;
        pts.push((fx, fy));
        let dx = tx - fx;
        let dy = ty - fy;
        match pick_next(to, dx, dy, comp, edge_to, edge_comp, edge_next, head, used, vw, w, h) {
            Some(n) => current = n,
            None => break,
        }
    }
    // Keep unit edges so refinement can sample the two pixels across each crack.
    (pts.len() >= 3).then_some(Loop { pts })
}

fn premultiplied(rgb: [u8; 3], alpha: f64) -> [f64; 4] {
    let a = alpha / 255.0;
    [rgb[0] as f64 * a, rgb[1] as f64 * a, rgb[2] as f64 * a, alpha]
}

/// Interpolate the half-coverage crossing between the pixel centres on each side of a crack.
/// The segment from background to ink in premultiplied RGBA represents the coverage ramp.
fn refine_loop(
    pts: &[(i32, i32)], rgba: &[u8], labels: &[i32], w: usize, label: i32,
    ink: [u8; 3], bg: [f64; 4],
) -> Vec<P> {
    let h = labels.len() / w;
    let ink = premultiplied(ink, 255.0);
    let axis: [f64; 4] = std::array::from_fn(|c| ink[c] - bg[c]);
    let half = axis.iter().map(|v| v * v).sum::<f64>() * 0.5;
    let score = |i: usize| {
        let p = &rgba[i * 4..i * 4 + 4];
        let p = premultiplied([p[0], p[1], p[2]], p[3] as f64);
        (0..4).map(|c| (p[c] - bg[c]) * axis[c]).sum::<f64>() - half
    };
    let index = |x: i32, y: i32| {
        (x >= 0 && y >= 0 && x < w as i32 && y < h as i32)
            .then(|| y as usize * w + x as usize)
    };
    let n = pts.len();
    let shifts: Vec<P> = (0..n).map(|i| {
        let (x, y) = pts[i];
        let (qx, qy) = pts[(i + 1) % n];
        let (dx, dy) = (qx - x, qy - y);
        let (x, y) = (x.min(qx), y.min(qy));
        // The walk puts ink on the right of each directed edge.
        let across = if dx != 0 {
            index(x, y - i32::from(dx < 0)).zip(index(x, y - i32::from(dx > 0)))
        } else {
            index(x - i32::from(dy > 0), y).zip(index(x - i32::from(dy < 0), y))
        };
        let Some((inside, outside)) = across else { return (0.0, 0.0) };
        if labels[outside] != -1 {
            return (0.0, 0.0);
        }
        let (a, b) = (score(inside), score(outside));
        // A mask can force a crack where the samples do not bracket half coverage.
        if a < 0.0 || b > 0.0 || a == b {
            return (0.0, 0.0);
        }
        // Stay just inside the pixel centres so opposite cracks cannot collapse onto one centre.
        let shift = (0.5 - a / (a - b)).clamp(-0.49, 0.49);
        (-dy as f64 * shift, dx as f64 * shift)
    }).collect();

    let refined: Vec<P> = (0..n).map(|i| {
        let (x, y) = pts[i];
        let point = (x as f64, y as f64);
        if x == 0 || y == 0 || x == w as i32 || y == h as i32 {
            return point;
        }
        let j = y as usize * w + x as usize;
        let cells = [labels[j - w - 1], labels[j - w], labels[j - 1], labels[j]];
        let filled = cells.map(|c| c == label);
        // Pin colour junctions and diagonal contacts, where two loops can share a vertex.
        if cells.iter().any(|&c| c >= 0 && c != label)
            || (filled[0] == filled[3] && filled[1] == filled[2] && filled[0] != filled[1])
        {
            return point;
        }
        let prev = (i + n - 1) % n;
        let next = (i + 1) % n;
        let (ax, ay) = shifts[prev];
        let (bx, by) = shifts[i];
        // Average the crossings on a straight run. At turns each edge contributes its normal.
        let weight = if pts[prev].0 == pts[next].0 || pts[prev].1 == pts[next].1 { 0.5 } else { 1.0 };
        (point.0 + (ax + bx) * weight, point.1 + (ay + by) * weight)
    }).collect();

    // Keep variation along a straight run, dropping redundant samples before regularisation.
    (0..n).filter_map(|i| {
        let p = refined[i];
        let a = refined[(i + n - 1) % n];
        let b = refined[(i + 1) % n];
        let cross = (p.0 - a.0) * (b.1 - p.1) - (p.1 - a.1) * (b.0 - p.0);
        (cross.abs() > 1e-9).then_some(p)
    }).collect()
}

#[allow(clippy::too_many_arguments)]
fn pick_next(
    vertex: i32,
    dx: i32,
    dy: i32,
    comp: i32,
    edge_to: &[i32],
    edge_comp: &[i32],
    edge_next: &[i32],
    head: &[i32],
    used: &[bool],
    vw: usize,
    w: usize,
    h: usize,
) -> Option<usize> {
    let vx = vertex % vw as i32;
    let vy = vertex / vw as i32;
    // Preference order relative to travel: clockwise (cut), straight, counter-clockwise (hug), reverse.
    let dirs = [(-dy, dx), (dx, dy), (dy, -dx), (-dx, -dy)];
    let mut edges = [None; 4];
    for (d, (ddx, ddy)) in dirs.iter().enumerate() {
        let nx = vx + ddx;
        let ny = vy + ddy;
        if nx < 0 || nx > w as i32 || ny < 0 || ny > h as i32 {
            continue;
        }
        let target = ny * vw as i32 + nx;
        let mut g = head[vertex as usize];
        while g != -1 {
            let gu = g as usize;
            if !used[gu] && edge_comp[gu] == comp && edge_to[gu] == target {
                edges[d] = Some(gu);
                break;
            }
            g = edge_next[gu];
        }
    }
    // The saddle: both a cut and a hug exist. Always cut (Vecline's default "white"/left policy),
    // which is the only choice that never lets the loop cross itself.
    if edges[0].is_some() && edges[2].is_some() {
        return edges[0];
    }
    edges.into_iter().flatten().next()
}

// ---- Schneider cubic Bézier fitting (Vecline fit.ts) --------------------------------------

enum Seg {
    Line(P),
    Cubic(P, P, P), // c1, c2, end
}

/// Fit a closed boundary loop with Bézier curves. Returns the start point and the segments, or None
/// if the loop is degenerate.
fn fit_loop(pts: &[P]) -> Option<(P, Vec<Seg>)> {
    let n = pts.len();
    if n < 3 {
        return None;
    }
    let (mut px, mut py): (Vec<_>, Vec<_>) = pts.iter().copied().unzip();

    // Smooth residual stair steps before fitting, within a 0.75px band around the refined points.
    regularise_closed(&mut px, &mut py, REGULARISE_BAND, REGULARISE_PASSES);

    let mut tolerance = TOLERANCE;
    let mut anchors = simplify_closed(&px, &py, tolerance);
    while anchors.len() < 3 && tolerance > 0.0 {
        tolerance = if tolerance > 0.05 { tolerance / 2.0 } else { 0.0 };
        anchors = simplify_closed(&px, &py, tolerance);
    }
    if anchors.len() < 3 {
        return None;
    }

    // If Douglas–Peucker removed nothing, emit a polygon through the input vertices.
    if anchors.len() == n {
        let mut segs = Vec::new();
        for &a in anchors.iter().skip(1) {
            segs.push(Seg::Line((px[a], py[a])));
        }
        return Some(((px[anchors[0]], py[anchors[0]]), segs));
    }

    let breaks = find_breakpoints(&px, &py, &anchors, CORNER_ANGLE_DEG);
    let mut segs: Vec<Seg> = Vec::new();
    let bn = breaks.len();
    for b in 0..bn {
        let (start_idx, _) = breaks[b];
        let (end_idx, _) = breaks[(b + 1) % bn];
        let chain = extract_chain(&px, &py, start_idx, end_idx);
        if chain.len() < 2 {
            continue;
        }
        let t1 = if breaks[b].1 {
            left_tangent(&chain, 0)
        } else {
            center_tangent_at(&px, &py, start_idx)
        };
        let t2 = if breaks[(b + 1) % bn].1 {
            right_tangent(&chain, chain.len() - 1)
        } else {
            negate(center_tangent_at(&px, &py, end_idx))
        };
        fit_cubic(&chain, 0, chain.len() - 1, t1, t2, FIT_ERROR, &mut segs, 0);
    }
    if segs.is_empty() {
        return None;
    }
    Some(((px[breaks[0].0], py[breaks[0].0]), segs))
}

/// Laplacian smoothing of a closed polyline, each vertex clamped to within `band` of its original
/// (lattice) position so no point leaves the half-pixel band the grid actually constrains.
fn regularise_closed(px: &mut [f64], py: &mut [f64], band: f64, passes: usize) {
    let n = px.len();
    if n < 4 || passes == 0 {
        return;
    }
    let ox = px.to_vec();
    let oy = py.to_vec();
    for _ in 0..passes {
        let cx = px.to_vec();
        let cy = py.to_vec();
        for i in 0..n {
            let p = (i + n - 1) % n;
            let q = (i + 1) % n;
            let mut nx = cx[i] * 0.5 + cx[p] * 0.25 + cx[q] * 0.25;
            let mut ny = cy[i] * 0.5 + cy[p] * 0.25 + cy[q] * 0.25;
            let (dx, dy) = (nx - ox[i], ny - oy[i]);
            let d = (dx * dx + dy * dy).sqrt();
            if d > band {
                nx = ox[i] + dx / d * band;
                ny = oy[i] + dy / d * band;
            }
            px[i] = nx;
            py[i] = ny;
        }
    }
}

/// Douglas–Peucker on a closed polygon: split at the point farthest from the start, DP each half.
fn simplify_closed(px: &[f64], py: &[f64], tolerance: f64) -> Vec<usize> {
    let n = px.len();
    if n <= 3 || tolerance <= 0.0 {
        return (0..n).collect();
    }
    let mut far = 0usize;
    let mut far_d = -1.0f64;
    for i in 1..n {
        let d = (px[i] - px[0]).powi(2) + (py[i] - py[0]).powi(2);
        if d > far_d {
            far_d = d;
            far = i;
        }
    }
    if far == 0 {
        return (0..n).collect();
    }
    let mut first: Vec<usize> = Vec::new();
    douglas_peucker(px, py, 0, far, tolerance, &mut first, n, far);
    let mut second: Vec<usize> = Vec::new();
    douglas_peucker(px, py, 0, n - far, tolerance, &mut second, n, far);
    let mut out = vec![0usize];
    out.extend(first);
    out.push(far);
    out.extend(second.into_iter().filter(|&i| i != 0 && i != far));
    // dedupe preserving order
    let mut seen = vec![false; n];
    let mut dedup = Vec::new();
    for i in out {
        if !seen[i] {
            seen[i] = true;
            dedup.push(i);
        }
    }
    dedup
}

/// Classic DP over a chain addressed through a wrap offset (`far` when wrapping, else identity).
#[allow(clippy::too_many_arguments)]
fn douglas_peucker(px: &[f64], py: &[f64], first: usize, last: usize, tolerance: f64, out: &mut Vec<usize>, n: usize, far: usize) {
    // `map(i)`: when this is the wrapping half (first==0,last==n-far), index maps to (far+i)%n.
    let wrapping = last == n - far && far != 0;
    let map = |i: usize| -> usize {
        if wrapping {
            (far + i) % n
        } else {
            i
        }
    };
    if last <= first + 1 {
        return;
    }
    let mut keep: Vec<usize> = Vec::new();
    let mut stack: Vec<(usize, usize)> = vec![(first, last)];
    while let Some((f, l)) = stack.pop() {
        if l <= f + 1 {
            continue;
        }
        let (ax, ay) = (px[map(f)], py[map(f)]);
        let (bx, by) = (px[map(l)], py[map(l)]);
        let (dx, dy) = (bx - ax, by - ay);
        let len_sq = dx * dx + dy * dy;
        let mut worst = usize::MAX;
        let mut worst_d = tolerance;
        for i in (f + 1)..l {
            let (cx, cy) = (px[map(i)], py[map(i)]);
            let dist = if len_sq == 0.0 {
                ((cx - ax).powi(2) + (cy - ay).powi(2)).sqrt()
            } else {
                (dy * cx - dx * cy + bx * ay - by * ax).abs() / len_sq.sqrt()
            };
            if dist > worst_d {
                worst_d = dist;
                worst = i;
            }
        }
        if worst == usize::MAX {
            continue;
        }
        keep.push(worst);
        stack.push((f, worst));
        stack.push((worst, l));
    }
    keep.sort_unstable();
    for i in keep {
        out.push(map(i));
    }
}

/// Corner detection: a turn sharper than `corner_angle` is a hard corner. Returns (index, is_corner).
fn find_breakpoints(px: &[f64], py: &[f64], anchors: &[usize], corner_angle: f64) -> Vec<(usize, bool)> {
    let threshold = (corner_angle * std::f64::consts::PI / 180.0).cos();
    let m = anchors.len();
    let mut corners: Vec<(usize, bool)> = Vec::new();
    for i in 0..m {
        let prev = anchors[(i + m - 1) % m];
        let cur = anchors[i];
        let next = anchors[(i + 1) % m];
        let (ax, ay) = (px[cur] - px[prev], py[cur] - py[prev]);
        let (bx, by) = (px[next] - px[cur], py[next] - py[cur]);
        let la = (ax * ax + ay * ay).sqrt();
        let lb = (bx * bx + by * by).sqrt();
        if la == 0.0 || lb == 0.0 {
            continue;
        }
        let cos = (ax * bx + ay * by) / (la * lb);
        if cos < threshold {
            corners.push((cur, true));
        }
    }
    if corners.len() >= 2 {
        return corners;
    }
    // A corner-free blob still needs two breaks so a closed curve is fitted as two open chains.
    if corners.len() == 1 {
        let start = anchors.iter().position(|&a| a == corners[0].0).unwrap_or(0);
        let opposite = anchors[(start + m / 2) % m];
        return vec![corners[0], (opposite, false)];
    }
    vec![(anchors[0], false), (anchors[m / 2], false)]
}

fn extract_chain(px: &[f64], py: &[f64], start: usize, end: usize) -> Vec<P> {
    let n = px.len();
    let count = if start <= end { end - start + 1 } else { n - start + end + 1 };
    (0..count).map(|i| {
        let idx = (start + i) % n;
        (px[idx], py[idx])
    }).collect()
}

fn left_tangent(chain: &[P], i: usize) -> P {
    let k = TANGENT_WINDOW.min(chain.len() - 1 - i);
    let (mut vx, mut vy) = (0.0, 0.0);
    for j in 1..=k {
        vx += (chain[i + j].0 - chain[i].0) / j as f64;
        vy += (chain[i + j].1 - chain[i].1) / j as f64;
    }
    normalize(vx, vy)
}

fn right_tangent(chain: &[P], i: usize) -> P {
    let k = TANGENT_WINDOW.min(i);
    let (mut vx, mut vy) = (0.0, 0.0);
    for j in 1..=k {
        vx += (chain[i - j].0 - chain[i].0) / j as f64;
        vy += (chain[i - j].1 - chain[i].1) / j as f64;
    }
    normalize(vx, vy)
}

fn center_tangent_at(px: &[f64], py: &[f64], i: usize) -> P {
    let n = px.len();
    let k = TANGENT_WINDOW.min(n / 2 - 1).max(1);
    let before = (i + n * 2 - k) % n;
    let after = (i + k) % n;
    normalize(px[after] - px[before], py[after] - py[before])
}

fn normalize(x: f64, y: f64) -> P {
    let len = (x * x + y * y).sqrt();
    if len == 0.0 {
        (0.0, 0.0)
    } else {
        (x / len, y / len)
    }
}

fn negate(p: P) -> P {
    (-p.0, -p.1)
}

#[allow(clippy::too_many_arguments)]
fn fit_cubic(chain: &[P], first: usize, last: usize, t1: P, t2: P, error: f64, out: &mut Vec<Seg>, depth: u32) {
    let n_pts = last - first + 1;
    if n_pts == 2 {
        let dist = ((chain[last].0 - chain[first].0).powi(2) + (chain[last].1 - chain[first].1).powi(2)).sqrt() / 3.0;
        let bez = [
            chain[first].0, chain[first].1,
            chain[first].0 + t1.0 * dist, chain[first].1 + t1.1 * dist,
            chain[last].0 + t2.0 * dist, chain[last].1 + t2.1 * dist,
            chain[last].0, chain[last].1,
        ];
        emit(&bez, out);
        return;
    }
    let mut u = chord_length_parameterize(chain, first, last);
    let mut bez = generate_bezier(chain, first, last, &u, t1, t2);
    let (mut max_error, mut split) = compute_max_error(chain, first, last, &bez, &u);

    if max_error < error && max_continuous_deviation(chain, first, last, &bez) < error {
        emit(&bez, out);
        return;
    }
    if max_error < error * NEWTON_BAND {
        for _ in 0..MAX_NEWTON_ITERATIONS {
            let u_prime = reparameterize(chain, first, last, &u, &bez);
            bez = generate_bezier(chain, first, last, &u_prime, t1, t2);
            let (me, sp) = compute_max_error(chain, first, last, &bez, &u_prime);
            if me < error && max_continuous_deviation(chain, first, last, &bez) < error {
                emit(&bez, out);
                return;
            }
            u = u_prime;
            max_error = me;
            split = sp;
        }
    }
    let _ = max_error;
    if depth > 24 {
        emit(&bez, out);
        return;
    }
    if split <= first || split >= last {
        split = first + ((last - first) / 2).max(1);
    }
    let t_center = center_tangent_of_chain(chain, split);
    fit_cubic(chain, first, split, t1, negate(t_center), error, out, depth + 1);
    fit_cubic(chain, split, last, t_center, t2, error, out, depth + 1);
}

fn center_tangent_of_chain(chain: &[P], i: usize) -> P {
    let a = if i == 0 { chain.len() - 1 } else { i - 1 };
    let b = (i + 1) % chain.len();
    normalize(chain[b].0 - chain[a].0, chain[b].1 - chain[a].1)
}

fn emit(bez: &[f64; 8], out: &mut Vec<Seg>) {
    let (p0x, p0y, c1x, c1y, c2x, c2y, p3x, p3y) = (bez[0], bez[1], bez[2], bez[3], bez[4], bez[5], bez[6], bez[7]);
    let (dx, dy) = (p3x - p0x, p3y - p0y);
    let len = (dx * dx + dy * dy).sqrt();
    if len > 0.0 {
        let d1 = (dy * c1x - dx * c1y + p3x * p0y - p3y * p0x).abs() / len;
        let d2 = (dy * c2x - dx * c2y + p3x * p0y - p3y * p0x).abs() / len;
        if d1 < COLLINEAR_EPSILON && d2 < COLLINEAR_EPSILON {
            out.push(Seg::Line((p3x, p3y)));
            return;
        }
    }
    out.push(Seg::Cubic((c1x, c1y), (c2x, c2y), (p3x, p3y)));
}

fn chord_length_parameterize(chain: &[P], first: usize, last: usize) -> Vec<f64> {
    let mut u = vec![0.0; last - first + 1];
    for i in (first + 1)..=last {
        u[i - first] = u[i - first - 1] + ((chain[i].0 - chain[i - 1].0).powi(2) + (chain[i].1 - chain[i - 1].1).powi(2)).sqrt();
    }
    let total = u[last - first];
    if total > 0.0 {
        for v in u.iter_mut().skip(1) {
            *v /= total;
        }
    }
    u
}

fn generate_bezier(chain: &[P], first: usize, last: usize, u: &[f64], t1: P, t2: P) -> [f64; 8] {
    let n_pts = last - first + 1;
    let (mut c00, mut c01, mut c11, mut x0, mut x1) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for i in 0..n_pts {
        let t = u[i];
        let (b0, b1, b2, b3) = (bb0(t), bb1(t), bb2(t), bb3(t));
        let (a0x, a0y) = (t1.0 * b1, t1.1 * b1);
        let (a1x, a1y) = (t2.0 * b2, t2.1 * b2);
        c00 += a0x * a0x + a0y * a0y;
        c01 += a0x * a1x + a0y * a1y;
        c11 += a1x * a1x + a1y * a1y;
        let tmp_x = chain[first + i].0 - (chain[first].0 * (b0 + b1) + chain[last].0 * (b2 + b3));
        let tmp_y = chain[first + i].1 - (chain[first].1 * (b0 + b1) + chain[last].1 * (b2 + b3));
        x0 += a0x * tmp_x + a0y * tmp_y;
        x1 += a1x * tmp_x + a1y * tmp_y;
    }
    let det_c = c00 * c11 - c01 * c01;
    let det_xc1 = x0 * c11 - c01 * x1;
    let det_c0x = c00 * x1 - c01 * x0;
    let mut alpha_l = if det_c == 0.0 { 0.0 } else { det_xc1 / det_c };
    let mut alpha_r = if det_c == 0.0 { 0.0 } else { det_c0x / det_c };
    let seg_len = ((chain[last].0 - chain[first].0).powi(2) + (chain[last].1 - chain[first].1).powi(2)).sqrt();
    let epsilon = 1e-6 * seg_len;
    if alpha_l < epsilon || alpha_r < epsilon {
        alpha_l = seg_len / 3.0;
        alpha_r = seg_len / 3.0;
    }
    let max_alpha = seg_len * MAX_HANDLE_RATIO;
    alpha_l = alpha_l.min(max_alpha);
    alpha_r = alpha_r.min(max_alpha);
    [
        chain[first].0, chain[first].1,
        chain[first].0 + t1.0 * alpha_l, chain[first].1 + t1.1 * alpha_l,
        chain[last].0 + t2.0 * alpha_r, chain[last].1 + t2.1 * alpha_r,
        chain[last].0, chain[last].1,
    ]
}

fn compute_max_error(chain: &[P], first: usize, last: usize, bez: &[f64; 8], u: &[f64]) -> (f64, usize) {
    let mut max_error = 0.0;
    let mut split = (last - first + 1) / 2 + first;
    for i in (first + 1)..last {
        let p = bezier_at(bez, u[i - first]);
        let dist = (p.0 - chain[i].0).powi(2) + (p.1 - chain[i].1).powi(2);
        if dist >= max_error {
            max_error = dist;
            split = i;
        }
    }
    (max_error.sqrt(), split)
}

fn max_continuous_deviation(chain: &[P], first: usize, last: usize, bez: &[f64; 8]) -> f64 {
    let span = last - first;
    if span == 0 {
        return 0.0;
    }
    let n = (span * 4).clamp(20, 800);
    let mut worst = 0.0f64;
    for k in 0..=n {
        let t = k as f64 / n as f64;
        let p = bezier_at(bez, t);
        let mut best = f64::INFINITY;
        for i in first..last {
            let d = dist_to_segment(p, chain[i], chain[i + 1]);
            if d < best {
                best = d;
            }
        }
        if best > worst {
            worst = best;
        }
    }
    worst
}

fn dist_to_segment(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let mut t = if len2 == 0.0 { 0.0 } else { ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2 };
    t = t.clamp(0.0, 1.0);
    ((p.0 - (a.0 + t * dx)).powi(2) + (p.1 - (a.1 + t * dy)).powi(2)).sqrt()
}

fn reparameterize(chain: &[P], first: usize, last: usize, u: &[f64], bez: &[f64; 8]) -> Vec<f64> {
    let mut out = u.to_vec();
    for i in first..=last {
        out[i - first] = newton(bez, chain[i], u[i - first]);
    }
    out
}

fn newton(bez: &[f64; 8], p: P, u: f64) -> f64 {
    let (b0, b1, b2, b3) = (bb0(u), bb1(u), bb2(u), bb3(u));
    let qx = bez[0] * b0 + bez[2] * b1 + bez[4] * b2 + bez[6] * b3;
    let qy = bez[1] * b0 + bez[3] * b1 + bez[5] * b2 + bez[7] * b3;
    let (h0x, h0y) = ((bez[2] - bez[0]) * 3.0, (bez[3] - bez[1]) * 3.0);
    let (h1x, h1y) = ((bez[4] - bez[2]) * 3.0, (bez[5] - bez[3]) * 3.0);
    let (h2x, h2y) = ((bez[6] - bez[4]) * 3.0, (bez[7] - bez[5]) * 3.0);
    let mt = 1.0 - u;
    let d1x = h0x * mt * mt + h1x * 2.0 * mt * u + h2x * u * u;
    let d1y = h0y * mt * mt + h1y * 2.0 * mt * u + h2y * u * u;
    let d2x = (h1x - h0x) * 2.0 * mt + (h2x - h1x) * 2.0 * u;
    let d2y = (h1y - h0y) * 2.0 * mt + (h2y - h1y) * 2.0 * u;
    let numerator = (qx - p.0) * d1x + (qy - p.1) * d1y;
    let denominator = d1x * d1x + d1y * d1y + (qx - p.0) * d2x + (qy - p.1) * d2y;
    if denominator == 0.0 {
        u
    } else {
        u - numerator / denominator
    }
}

fn bezier_at(bez: &[f64; 8], t: f64) -> P {
    let (b0, b1, b2, b3) = (bb0(t), bb1(t), bb2(t), bb3(t));
    (
        bez[0] * b0 + bez[2] * b1 + bez[4] * b2 + bez[6] * b3,
        bez[1] * b0 + bez[3] * b1 + bez[5] * b2 + bez[7] * b3,
    )
}

fn bb0(t: f64) -> f64 {
    let m = 1.0 - t;
    m * m * m
}
fn bb1(t: f64) -> f64 {
    let m = 1.0 - t;
    3.0 * t * m * m
}
fn bb2(t: f64) -> f64 {
    let m = 1.0 - t;
    3.0 * t * t * m
}
fn bb3(t: f64) -> f64 {
    t * t * t
}

// ---- Flatten fitted segments to a cut contour ---------------------------------------------

fn segments_to_contour(start: P, segs: &[Seg]) -> Contour {
    let mut c: Contour = vec![pos2(start.0 as f32, start.1 as f32)];
    let mut pen = start;
    for s in segs {
        match s {
            Seg::Line(e) => {
                c.push(pos2(e.0 as f32, e.1 as f32));
                pen = *e;
            }
            Seg::Cubic(c1, c2, e) => {
                flatten_cubic(&mut c, pen, *c1, *c2, *e, 0);
                pen = *e;
            }
        }
    }
    // Close the loop.
    if c.len() > 1 {
        c.push(c[0]);
    }
    c
}

fn flatten_cubic(out: &mut Contour, p0: P, p1: P, p2: P, p3: P, depth: u8) {
    let (dx, dy) = (p3.0 - p0.0, p3.1 - p0.1);
    let denom = dx * dx + dy * dy;
    let off = |p: P| -> f64 {
        if denom < 1e-12 {
            ((p.0 - p0.0).powi(2) + (p.1 - p0.1).powi(2)).sqrt()
        } else {
            let t = ((p.0 - p0.0) * dx + (p.1 - p0.1) * dy) / denom;
            let proj = (p0.0 + dx * t, p0.1 + dy * t);
            ((p.0 - proj.0).powi(2) + (p.1 - proj.1).powi(2)).sqrt()
        }
    };
    if depth >= 18 || off(p1).max(off(p2)) <= FLATTEN_TOL {
        out.push(pos2(p3.0 as f32, p3.1 as f32));
        return;
    }
    let mid = |a: P, b: P| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let p01 = mid(p0, p1);
    let p12 = mid(p1, p2);
    let p23 = mid(p2, p3);
    let p012 = mid(p01, p12);
    let p123 = mid(p12, p23);
    let m = mid(p012, p123);
    flatten_cubic(out, p0, p01, p012, m, depth + 1);
    flatten_cubic(out, m, p123, p23, p3, depth + 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_tiny_enclosed_counters_only() {
        // 11x11 solid block of ink with a single enclosed 1-pixel hole at the centre.
        let (w, h) = (11usize, 11usize);
        let mut keep = vec![true; w * h];
        keep[5 * w + 5] = false; // the tiny counter
        let out = open_tiny_counters(&keep, w, h, None);
        // A pinhole grows by the minimum one ring, so its 4-neighbours open but not the ring beyond.
        assert!(!out[5 * w + 5], "centre stays open");
        assert!(!out[5 * w + 4] && !out[5 * w + 6], "grows left/right");
        assert!(!out[4 * w + 5] && !out[6 * w + 5], "grows up/down");
        assert!(out[5 * w + 3] && out[5 * w + 7], "a pinhole grows only one ring");
        // Corners of the block are far from the hole and stay ink.
        assert!(out[0] && out[w * h - 1], "block edges untouched");

        // A roomy counter grows by more than one ring (a fraction of its radius).
        let (mw, mh) = (28usize, 28usize);
        let mut mid = vec![true; mw * mh];
        for y in 9..19 {
            for x in 9..19 {
                mid[y * mw + x] = false; // 10x10 = 100, radius ~5.6 -> grow 2
            }
        }
        let mid_out = open_tiny_counters(&mid, mw, mh, None);
        assert!(!mid_out[13 * mw + 7] && !mid_out[13 * mw + 20], "the bowl widened two rings into the ink");

        // A large enclosed hole (above MAX_AREA) is left exactly as it is.
        let (bw, bh) = (44usize, 44usize);
        let mut big = vec![true; bw * bh];
        for y in 2..42 {
            for x in 2..42 {
                big[y * bw + x] = false; // 40x40 = 1600 > MAX_AREA
            }
        }
        let big_out = open_tiny_counters(&big, bw, bh, None);
        assert_eq!(big_out, big, "large interior gaps are not grown");

        // The outer background (reaches the border) is never grown into the shape.
        let mut framed = vec![false; w * h];
        for y in 3..8 {
            for x in 3..8 {
                framed[y * w + x] = true; // a small ink square surrounded by background
            }
        }
        let framed_out = open_tiny_counters(&framed, w, h, None);
        assert_eq!(framed_out, framed, "border-connected background is untouched");
    }

    #[test]
    fn refines_cracks_to_half_coverage() {
        let pts = [(1, 1), (2, 1), (2, 2), (2, 3), (1, 3), (1, 2)];
        let labels = [-1, -1, -1, -1, 0, -1, -1, 0, -1, -1, -1, -1];
        let coverage = [0, 0, 0, 0, 204, 102, 0, 204, 102, 0, 0, 0];
        for transparent in [false, true] {
            let rgba: Vec<u8> = coverage.iter().flat_map(|&a| {
                if transparent {
                    [0, 0, 0, a]
                } else {
                    [255 - a, 255 - a, 255 - a, 255]
                }
            }).collect();
            let bg = if transparent { [0.0; 4] } else { [255.0; 4] };
            let refined = refine_loop(&pts, &rgba, &labels, 3, 0, [0; 3], bg);
            let right = refined.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
            assert!((right - 2.25).abs() < 1e-9, "right edge at {right}");
        }
    }

    #[test]
    fn traces_two_colours() {
        // 40x20: red square left, blue square right, white (background, dropped) between.
        let (w, h) = (40usize, 20usize);
        let mut rgba = vec![255u8; w * h * 4];
        let mut keep = vec![false; w * h];
        for y in 4..16 {
            for x in 4..16 {
                let i = y * w + x;
                rgba[i * 4] = 220;
                rgba[i * 4 + 1] = 20;
                rgba[i * 4 + 2] = 20;
                keep[i] = true;
            }
            for x in 24..36 {
                let i = y * w + x;
                rgba[i * 4] = 20;
                rgba[i * 4 + 1] = 20;
                rgba[i * 4 + 2] = 220;
                keep[i] = true;
            }
        }
        let layers = vectorize(&rgba, w, h, &keep);
        assert_eq!(layers.len(), 2, "red and blue layers");
        assert!(layers.iter().any(|(c, _)| c[0] > 150 && c[2] < 100));
        assert!(layers.iter().any(|(c, _)| c[2] > 150 && c[0] < 100));
        for (_, cs) in &layers {
            assert!(!cs.is_empty());
            // the square's outline bounds ~12px wide
            let (min, max) = crate::geometry::bounds(cs.iter().flatten().copied());
            assert!((max.x - min.x) > 8.0 && (max.x - min.x) < 16.0, "width {}", max.x - min.x);
        }
    }

    /// Dev harness (no-op unless env vars are set): trace a PNG to a colour-separated SVG so the
    /// output can be eyeballed. Run with:
    ///   MC_PNG=shots/svg/ref/source-logo.png MC_OUT=shots/svg/ref/out.svg cargo test trace_fixture -- --nocapture
    #[test]
    fn trace_fixture() {
        let (Ok(src), Ok(out)) = (std::env::var("MC_PNG"), std::env::var("MC_OUT")) else { return };
        let img = image::open(&src).expect("open png").to_rgba8();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let rgba = img.into_raw();
        // Foreground = anything not near the white-ish corner background.
        let bg = background_color(&rgba, w, h);
        let keep: Vec<bool> = (0..w * h).map(|i| {
            let c = [rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]];
            rgba[i * 4 + 3] >= 40 && dist2(bg, c) > 60 * 60
        }).collect();
        let layers = vectorize(&rgba, w, h, &keep);
        let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n");
        for (col, cs) in &layers {
            let d: Vec<String> = cs.iter().filter(|c| c.len() > 1).map(|c| {
                let mut p = String::new();
                for (i, pt) in c.iter().enumerate() {
                    p.push_str(if i == 0 { "M" } else { "L" });
                    p.push_str(&format!("{:.2} {:.2} ", pt.x, pt.y));
                }
                p.push('Z');
                p
            }).collect();
            s.push_str(&format!("<path fill=\"#{:02x}{:02x}{:02x}\" fill-rule=\"evenodd\" d=\"{}\"/>\n", col[0], col[1], col[2], d.join(" ")));
        }
        s.push_str("</svg>\n");
        std::fs::write(&out, s).unwrap();
        let pts: usize = layers.iter().flat_map(|(_, cs)| cs.iter()).map(|c| c.len()).sum();
        eprintln!("trace_fixture: {} layers, {} loops, {} pts -> {out}", layers.len(), layers.iter().map(|(_, c)| c.len()).sum::<usize>(), pts);
    }

    #[test]
    fn fits_a_circle_smoothly() {
        // A filled disc should fit with curves and stay round.
        let (w, h) = (60usize, 60usize);
        let (cx, cy, r) = (30.0f32, 30.0f32, 20.0f32);
        let mut rgba = vec![255u8; w * h * 4];
        let mut keep = vec![false; w * h];
        for y in 0..h {
            for x in 0..w {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                if d <= r {
                    let i = y * w + x;
                    rgba[i * 4] = 10;
                    rgba[i * 4 + 1] = 10;
                    rgba[i * 4 + 2] = 10;
                    keep[i] = true;
                }
            }
        }
        let layers = vectorize(&rgba, w, h, &keep);
        assert_eq!(layers.len(), 1);
        let pts: Vec<egui::Pos2> = layers[0].1.iter().flatten().copied().collect();
        // Every traced point sits near radius r of the centre (a real circle, not a square).
        for p in &pts {
            let rr = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt();
            assert!((rr - r).abs() < 1.5, "point {p:?} off circle r={rr}");
        }
    }
}
