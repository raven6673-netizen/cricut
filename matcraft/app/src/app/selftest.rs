//! `--feature selftest`: runs the "partly" features from COMPARISON.md that work offline through the
//! app's own code paths and prints one PASS/FAIL line each (also written to `selftest.txt` in the
//! folder named by MATCRAFT_SELFTEST_DIR, or the temp folder). Nothing is saved to My Stuff.

use super::*;

struct Report {
    lines: Vec<(bool, String, String)>,
}

impl Report {
    fn check(&mut self, feature: &str, what: &str, ok: bool) {
        self.lines.push((ok, feature.to_string(), what.to_string()));
    }
}

fn test_picture(dir: &std::path::Path) -> std::path::PathBuf {
    // white background, a red disc, and a black square inside the disc
    let (w, h) = (200u32, 200u32);
    let mut img = image::RgbaImage::from_pixel(w, h, image::Rgba([255, 255, 255, 255]));
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 - 100.0, y as f32 - 100.0);
            if dx * dx + dy * dy < 80.0 * 80.0 {
                img.put_pixel(x, y, image::Rgba([220, 30, 40, 255]));
            }
            if (85..115).contains(&x) && (85..115).contains(&y) {
                img.put_pixel(x, y, image::Rgba([10, 10, 10, 255]));
            }
        }
    }
    let p = dir.join("selftest-picture.png");
    img.save(&p).expect("write test picture");
    p
}

impl App {
    pub fn run_selftest(&mut self) {
        let dir = std::env::var("MATCRAFT_SELFTEST_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
        let _ = std::fs::create_dir_all(&dir);
        let mut r = Report { lines: Vec::new() };
        // the font list is read in the background
        for _ in 0..300 {
            if fonts::families().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        self.items.clear();
        self.selection.clear();

        // ---- Monogram maker
        for (style, frame) in [(0u8, 0u8), (0, 1), (1, 2), (1, 0)] {
            let before = self.items.len();
            self.add_monogram("ABC", style, frame);
            let new = &self.items[before..];
            let label = format!("style {style}, frame {frame}");
            r.check("Monogram", &format!("{label}: adds layers"), !new.is_empty());
            r.check("Monogram", &format!("{label}: grouped"), new.iter().all(|it| it.group.is_some() && it.group == new[0].group));
            r.check("Monogram", &format!("{label}: letters still retypable"), new.iter().filter(|it| it.text.is_some()).count() == 3);
            r.check("Monogram", &format!("{label}: every layer has outlines"), new.iter().all(|it| !it.unit.is_empty()));
        }
        let before = self.items.len();
        self.add_monogram("", 0, 0);
        r.check("Monogram", "no initials: nothing added, asks for initials", self.items.len() == before && !self.status.is_empty());
        self.items.clear();

        // ---- Warp
        self.add_shape(ShapeKind::Square);
        let sq = self.items.len() - 1;
        let orig = self.items[sq].world_contours();
        let b = self.items[sq].world_bounds();
        for style in [geometry::WarpStyle::Arch, geometry::WarpStyle::Bulge, geometry::WarpStyle::Wave] {
            for amount in [0.5f32, -0.5] {
                let out = geometry::warp(&orig, (b.min, b.max), style, amount);
                let changed = out.iter().flatten().zip(orig.iter().flatten()).any(|(a, b)| (*a - *b).length() > 0.01) || out.iter().flatten().count() != orig.iter().flatten().count();
                let (mn, mx) = geometry::bounds(out.iter().flatten().copied());
                let sane = mn.x.is_finite() && mx.y.is_finite() && (mx.x - mn.x) > 0.2 && (mx.y - mn.y) > 0.2;
                r.check("Warp", &format!("{style:?} {amount:+}: shape changes and stays sane"), changed && sane);
            }
        }
        let zero = geometry::warp(&orig, (b.min, b.max), geometry::WarpStyle::Arch, 0.0);
        // (warp adds points along straight edges so they can bend; at 0 they stay on the outline)
        let (zmin, zmax) = geometry::bounds(zero.iter().flatten().copied());
        let (omin, omax) = geometry::bounds(orig.iter().flatten().copied());
        let same = (zmin - omin).length() < 1e-3 && (zmax - omax).length() < 1e-3;
        r.check("Warp", "amount 0 leaves the shape alone", same);
        self.items.clear();

        // ---- Flatten / unflatten and print then cut
        self.add_shape(ShapeKind::Circle);
        self.add_shape(ShapeKind::Star);
        self.selection = vec![0, 1];
        self.apply(Act::Flatten);
        let flat = self.items.iter().all(|it| it.op == Operation::Print) && self.items[0].attach.is_some() && self.items[0].attach == self.items[1].attach;
        r.check("Flatten", "both layers become Print, attached together", flat);
        let mats = self.build_mats();
        let print_mat = mats.iter().find(|m| m.kind == MatKind::Print);
        r.check("Flatten", "Prepare mats makes one print mat holding both", print_mat.map(|m| m.pieces.len() == 2).unwrap_or(false));
        if let Some(m) = print_mat {
            let svg = self.mat_svg(m);
            r.check("Print then cut", "print mat SVG has both shapes", svg.matches("<path").count() >= 2);
            let p = dir.join("selftest-print-mat.svg");
            r.check("Print then cut", "print mat SVG saves", std::fs::write(&p, &svg).is_ok());
            let area = self.print_area();
            r.check("Print then cut", &format!("SVG is the printable area ({:.2} x {:.2} in)", area.x, area.y), svg.contains(&format!("{}mm", area.x * 25.4)));
        }
        self.selection = vec![0, 1];
        self.apply(Act::Unflatten);
        r.check("Flatten", "unflatten puts them back to Cut, not attached", self.items.iter().all(|it| it.op == Operation::Cut && it.attach.is_none()));
        self.apply(Act::Undo);
        r.check("Flatten", "undo brings the flattened state back", self.items.iter().all(|it| it.op == Operation::Print));
        self.items.clear();

        // ---- Move pieces on a mat by hand
        self.add_shape(ShapeKind::Square);
        self.add_shape(ShapeKind::Heart);
        let col = self.items[0].color;
        self.items[1].color = col; // same colour: same mat
        let mats = self.build_mats();
        r.check("Mat move", "two same-colour pieces share one mat", mats.len() == 1 && mats[0].pieces.len() == 2);
        if let Some(m) = mats.first() {
            let before: Vec<Vec2> = m.pieces.iter().map(|p| p.1).collect();
            let key = m.block_of[0];
            self.mat_moves.insert(key, vec2(1.5, 2.0));
            let after = self.build_mats();
            let moved = after[0].pieces.iter().zip(&before).zip(&after[0].block_of).all(|(((_, o), b), k)| {
                if *k == key {
                    (*o - *b - vec2(1.5, 2.0)).length() < 1e-3
                } else {
                    (*o - *b).length() < 1e-3
                }
            });
            r.check("Mat move", "dragged piece moves by exactly the drag; others stay", moved);
            let svg_before = self.mat_svg(m);
            let svg_after = self.mat_svg(&after[0]);
            r.check("Mat move", "the cut file follows the new position", svg_before != svg_after);
            self.mat_moves.clear();
            let reset = self.build_mats();
            r.check("Mat move", "reset puts pieces back", reset[0].pieces.iter().zip(&before).all(|(p, b)| (p.1 - *b).length() < 1e-3));
        }
        self.items.clear();

        // ---- Remove background (click to erase), print and photo engraving from a picture
        let pic_path = test_picture(&dir);
        self.upload_path(&pic_path.display().to_string());
        let opened = self.image_import.is_some();
        r.check("Remove background", "picture opens in the upload window", opened);
        if let Some(imp) = self.image_import.as_mut() {
            let idx = |x: usize, y: usize| y * imp.pic.w + x;
            r.check("Remove background", "white background removed automatically", !imp.mask[idx(5, 5)] && imp.mask[idx(100, 40)]);
            let region = imaging::erase_region(&imp.pic, (100, 100), imp.erase_tol);
            r.check("Remove background", "click on the black square picks just that square", region.len() >= 30 * 30 - 4 && region.len() <= 30 * 30 + 64);
            imp.erased.push(region);
            imp.mask = imaging::mask(&imp.pic, &imp.cleanup);
            for &i in imp.erased.iter().flatten() {
                imp.mask[i] = false;
            }
            r.check("Remove background", "erased square is gone, red disc kept", !imp.mask[idx(100, 100)] && imp.mask[idx(100, 40)]);
            imp.erased.pop();
            imp.mask = imaging::mask(&imp.pic, &imp.cleanup);
            for &i in imp.erased.iter().flatten() {
                imp.mask[i] = false;
            }
            r.check("Remove background", "undo brings the square back", imp.mask[idx(100, 100)]);
            imp.print = true;
        }
        self.finish_image_import();
        let printed = self.items.last().map(|it| it.op == Operation::Print && it.image_png.is_some()).unwrap_or(false);
        r.check("Print then cut", "picture placed as a print layer with its image", printed);
        if printed {
            let mats = self.build_mats();
            let svg = mats.iter().find(|m| m.kind == MatKind::Print).map(|m| self.mat_svg(m)).unwrap_or_default();
            r.check("Print then cut", "print mat SVG embeds the picture", svg.contains("<image") && svg.contains("data:image/png;base64,"));
        }
        // photo engraving
        self.upload_path(&pic_path.display().to_string());
        if let Some(imp) = self.image_import.as_mut() {
            imp.engrave = true;
        }
        self.finish_image_import();
        let eng = self.items.last().map(|it| it.op == Operation::Engrave && it.engrave.style == EngraveStyle::Photo).unwrap_or(false);
        r.check("Engrave a photo", "picture placed as a photo engraving", eng);
        let last = self.items.len() - 1;
        self.ensure_engrave();
        let lines = self.engrave_cache.get(&self.items[last].uid).map(|(_, l)| l.len()).unwrap_or(0);
        r.check("Engrave a photo", &format!("engraving lines made ({lines})"), lines > 10);
        let base = lines;
        self.items[last].engrave.brightness = 0.5;
        self.ensure_engrave();
        let brighter = self.engrave_cache.get(&self.items[last].uid).map(|(_, l)| l.len()).unwrap_or(0);
        r.check("Engrave a photo", &format!("brightness changes the lines ({base} -> {brighter})"), brighter != base);
        self.items[last].engrave.brightness = 0.0;
        self.items[last].engrave.invert = true;
        self.ensure_engrave();
        let inv = self.engrave_cache.get(&self.items[last].uid).map(|(_, l)| l.len()).unwrap_or(0);
        r.check("Engrave a photo", &format!("invert changes the lines ({base} -> {inv})"), inv != base);

        // ---- Save / open projects (pictures included)
        let before_items = self.items.clone();
        let path = dir.join("selftest.matcraft.json");
        self.project_path = path.display().to_string();
        self.project_name = "Self test".into();
        self.save_project();
        let saved = path.exists();
        r.check("Save / open", "project saves to a file", saved);
        let copy = dir.join("selftest-copy.matcraft.json");
        let _ = std::fs::copy(&path, &copy);
        let tabs_before = self.tabs.len();
        let opened = self.open_project_file(&copy);
        r.check("Save / open", "file opens (into a new tab)", opened.is_ok() && self.tabs.len() == tabs_before + 1);
        let same = self.items.len() == before_items.len()
            && self.items.iter().zip(&before_items).all(|(a, b)| a.op == b.op && a.image_png == b.image_png && a.unit.len() == b.unit.len() && (a.pos[0] - b.pos[0]).abs() < 1e-4 && a.engrave.invert == b.engrave.invert);
        r.check("Save / open", "every layer comes back the same, pictures included", same);
        r.check("Save / open", "project name comes back", self.project_name == "Self test");
        let _ = std::fs::remove_file(&copy);

        // ---- Materials (custom ones, in memory only)
        let n = materials::all_materials(&self.prefs.custom_materials).len();
        self.prefs.custom_materials.push(materials::CustomMaterial { name: "Selftest felt".into(), tool: materials::Tool::RotaryBlade, pressure: 3, passes: 2 });
        let all = materials::all_materials(&self.prefs.custom_materials);
        let row = all.iter().find(|m| m.name == "Selftest felt");
        r.check("Materials", &format!("{} built in", n - self.prefs.custom_materials.len() + 1), materials::MATERIALS.len() >= 17);
        r.check("Materials", "a custom material joins the list with its tool, pressure and passes", row.map(|m| m.custom && m.passes == 2 && m.pressure == 3 && m.tool == materials::Tool::RotaryBlade).unwrap_or(false));
        self.prefs.custom_materials.pop();

        // ---- Fonts (library) and writing fonts for pens
        let fams = fonts::families().unwrap_or(&[]);
        r.check("Fonts", &format!("{} families found", fams.len()), fams.len() > 1500);
        for f in ["Lobster", "Roboto", "Pacifico"] {
            let fd = fonts::font_data(f, false, false);
            let real = fd.0.len() != epaint_default_fonts::UBUNTU_LIGHT.len();
            let opts = TextOpts { font: f.into(), ..Default::default() };
            let outl = geometry::layout_text("Hello", &fd.0, fd.1, &opts);
            r.check("Fonts", &format!("{f}: loads and draws text"), real && outl.len() == 5);
        }
        r.check("Fonts", "bold of a library font found as its own file", fonts::has_style("Roboto", true, false));
        let pen = fonts::extra_names().into_iter().find(|n| fonts::is_single_line(n));
        r.check("Writing fonts", "a single-line pen font is built in", pen.is_some());
        if let Some(pen) = pen {
            let fd = fonts::font_data(&pen, false, false);
            let opts = TextOpts { font: pen.clone(), ..Default::default() };
            let strokes: Vec<Contour> = geometry::layout_text("lo", &fd.0, fd.1, &opts).into_iter().flatten().collect();
            let open = strokes.iter().filter(|c| c.len() > 2 && (c[0] - c[c.len() - 1]).length() > 1e-3).count();
            r.check("Writing fonts", &format!("letters are open single strokes ({open} of {})", strokes.len()), !strokes.is_empty() && open >= 1);
            r.check("Writing fonts", "Lobster is not treated as a pen font", !fonts::is_single_line("Lobster"));
        }

        // ---- report
        let mut out = String::new();
        let fails = r.lines.iter().filter(|l| !l.0).count();
        for (ok, f, w) in &r.lines {
            out.push_str(&format!("{} {f}: {w}\n", if *ok { "PASS" } else { "FAIL" }));
        }
        out.push_str(&format!("{} checks, {} failed\n", r.lines.len(), fails));
        eprint!("{out}");
        let _ = std::fs::write(dir.join("selftest.txt"), &out);
    }
}
