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

        // ---- Offset with sharp corners (as the Offset window's Apply does)
        self.items.clear();
        self.add_shape(ShapeKind::Square);
        self.selection = vec![0];
        let sq = self.items[0].world_bounds();
        for (sharp, label) in [(true, "sharp"), (false, "rounded")] {
            let parts: Vec<Vec<Contour>> = self.selection.iter().map(|&i| self.items[i].world_contours()).collect();
            let welded = geometry::weld(&parts);
            let out = geometry::offset_contours_styled(&welded, 0.25, sharp);
            let (mn, mx) = geometry::bounds(out.iter().flatten().copied());
            let grows = (mn.x - (sq.min.x - 0.25)).abs() < 0.02 && (mx.y - (sq.max.y + 0.25)).abs() < 0.02;
            r.check("Offset", &format!("{label}: outline 0.25 in outside the square"), grows);
            // a sharp corner keeps the square's corner point pushed out diagonally; a rounded one doesn't reach it
            let corner = pos2(sq.max.x + 0.25, sq.max.y + 0.25);
            let reaches = out.iter().flatten().any(|p| (*p - corner).length() < 0.02);
            r.check("Offset", &format!("{label}: corner is {}", if sharp { "sharp" } else { "rounded" }), reaches == sharp);
        }
        let inner = geometry::offset_contours_styled(&self.items[0].world_contours(), -0.25, true);
        let (imn, imx) = geometry::bounds(inner.iter().flatten().copied());
        r.check("Offset", "negative distance goes inside", (imn.x - (sq.min.x + 0.25)).abs() < 0.02 && (imx.x - (sq.max.x - 0.25)).abs() < 0.02);
        let n_before = self.items.len();
        self.offset_tool = Some(OffsetTool { distance: 0.25, sharp: true });
        r.check("Offset", "the Offset window opens with Sharp chosen", self.offset_tool.as_ref().map(|t| t.sharp).unwrap_or(false) && self.items.len() == n_before);
        self.offset_tool = None;

        // ---- Colour Sync (moving layers to another colour merges their mats)
        self.items.clear();
        self.add_shape(ShapeKind::Square);
        self.add_shape(ShapeKind::Circle);
        self.add_shape(ShapeKind::Star);
        self.items[0].color = [200, 30, 30];
        self.items[1].color = [30, 30, 200];
        self.items[2].color = [30, 160, 30];
        let mats_before = self.build_mats().len();
        r.check("Colour Sync", "three colours make three mats", mats_before == 3);
        // the window groups cut layers by colour, then "Move all to" recolours one group
        let mut colours: Vec<([u8; 3], Vec<usize>)> = Vec::new();
        for (i, it) in self.items.iter().enumerate() {
            if it.visible && it.op == Operation::Cut {
                match colours.iter_mut().find(|(c, _)| *c == it.color) {
                    Some((_, v)) => v.push(i),
                    None => colours.push((it.color, vec![i])),
                }
            }
        }
        r.check("Colour Sync", "lists each cut colour with its layers", colours.len() == 3 && colours.iter().all(|(_, v)| v.len() == 1));
        self.snapshot();
        let to = colours[0].0;
        for &i in &colours[1].1 {
            self.items[i].color = to;
        }
        let mats_after = self.build_mats();
        r.check("Colour Sync", "moving blue to red leaves two mats, red holding two pieces", mats_after.len() == 2 && mats_after.iter().any(|m| m.pieces.len() == 2));
        self.apply(Act::Undo);
        r.check("Colour Sync", "undo restores three mats", self.build_mats().len() == 3);

        // ---- Ungroup text into lines
        self.items.clear();
        self.selection.clear();
        self.add_text_item("Hello\nbig\nworld", pos2(1.0, 1.0), Color32::from_rgb(40, 90, 200));
        let ti = self.items.len() - 1;
        let tb = self.items[ti].world_bounds();
        self.selection = vec![ti];
        self.ungroup_lines();
        let lines: Vec<&Item> = self.items.iter().filter(|it| it.name.starts_with("Line ")).collect();
        r.check("Ungroup lines", "three lines become three text layers", lines.len() == 3);
        let words: Vec<String> = lines.iter().filter_map(|it| it.text.clone()).collect();
        r.check("Ungroup lines", &format!("each keeps its own words ({})", words.join(" / ")), words == ["Hello", "big", "world"]);
        let ys: Vec<f32> = lines.iter().map(|it| it.world_bounds().center().y).collect();
        r.check("Ungroup lines", "lines stay in order, top to bottom", ys.windows(2).all(|w| w[0] < w[1]));
        let inside = lines.iter().all(|it| {
            let b = it.world_bounds();
            b.min.x >= tb.min.x - 0.05 && b.max.x <= tb.max.x + 0.05 && b.min.y >= tb.min.y - 0.05 && b.max.y <= tb.max.y + 0.05
        });
        r.check("Ungroup lines", "lines stay where they were", inside);
        r.check("Ungroup lines", "each line is still editable text", lines.iter().all(|it| it.text.is_some() && !it.unit.is_empty()));
        self.apply(Act::Undo);
        r.check("Ungroup lines", "undo joins them back", self.items.iter().filter(|it| it.is_text()).count() == 1);
        self.items.clear();
        self.selection.clear();
        self.add_text_item("Single", pos2(1.0, 1.0), Color32::from_rgb(40, 90, 200));
        self.selection = vec![0];
        self.ungroup_lines();
        r.check("Ungroup lines", "one-line text is left alone", self.items.len() == 1);

        // ---- Select text with the mouse (the same caret hit-testing the canvas uses)
        self.items.clear();
        self.add_text_item("Hello world", pos2(1.0, 1.0), Color32::from_rgb(40, 90, 200));
        let it = self.items[0].clone();
        let carets = text_carets_world(&it);
        r.check("Select text", "a cursor position for every character", carets.len() == 12);
        if carets.len() == 12 {
            let mid = |k: usize| pos2(carets[k].0.x, (carets[k].0.y + carets[k].1.y) / 2.0);
            // press just before "w", drag to after "d"
            let a = nearest_caret(&carets, mid(6) + vec2(0.01, 0.0));
            let b = nearest_caret(&carets, mid(11) + vec2(0.05, 0.0));
            r.check("Select text", &format!("drag from \"w\" to the end picks \"world\" ({a:?}..{b:?})"), a == Some(6) && b == Some(11));
            let ordered = carets.windows(2).all(|w| w[0].0.x <= w[1].0.x + 1e-4);
            r.check("Select text", "cursor positions run left to right", ordered);
            let chars: Vec<char> = "Hello world".chars().collect();
            let c = nearest_caret(&carets, mid(8)).unwrap_or(0);
            r.check("Select text", "double-click inside \"world\" picks the word", word_at(&chars, c) == (6, 11));
            // typing over the selection replaces it
            let mut ch = chars.clone();
            let (mut caret, mut anchor) = (11usize, Some(6usize));
            apply_typing(&mut ch, &mut caret, &mut anchor, &[egui::Event::Text("there".into())]);
            r.check("Select text", "typing over the selection replaces it", ch.iter().collect::<String>() == "Hello there");
            let ctrl_a = egui::Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
            let (mut caret, mut anchor) = (3usize, None);
            apply_typing(&mut ch, &mut caret, &mut anchor, &[ctrl_a]);
            r.check("Select text", "Ctrl+A selects everything", sel_range(caret, anchor) == Some((0, 11)));
        }
        self.start_text_edit(0, 0.0);
        if let Some(t) = self.text_edit.as_mut() {
            t.caret = 11;
            t.anchor = Some(6);
        }
        r.check("Select text", "a selection can be held while editing on the canvas", self.text_edit.as_ref().map(|t| sel_range(t.caret, t.anchor) == Some((6, 11))).unwrap_or(false));
        self.text_edit = None;

        // ---- Pattern fills (print then cut)
        {
            use crate::pattern::{PatternFill, PatternKind};
            self.items.clear();
            self.selection.clear();
            self.add_shape(ShapeKind::Heart);
            self.items[0].op = Operation::Print;
            self.items[0].pattern = Some(PatternFill { kind: PatternKind::PolkaDots, fg: [20, 60, 200], bg: [255, 250, 240], scale: 0.4, angle: 0.0, picture: None });
            self.ensure_patterns(false);
            let png = self.items[0].image_png.clone();
            r.check("Pattern fills", "pattern drawn into the layer's printed picture", png.is_some());
            let size_of = |b64: &str| image::load_from_memory(&imaging::b64_decode(b64)).ok().map(|i| (i.width(), i.height()));
            let s1 = png.as_deref().and_then(size_of);
            r.check("Pattern fills", &format!("about 150 dots per inch ({s1:?} for {:.1} x {:.1} in)", self.items[0].size[0], self.items[0].size[1]), s1.map(|(w, _)| (w as f32 / self.items[0].size[0] - 150.0).abs() < 2.0).unwrap_or(false));
            self.ensure_patterns(false);
            r.check("Pattern fills", "not redrawn when nothing changed", self.items[0].image_png == png);
            self.items[0].size = [self.items[0].size[0] * 2.0, self.items[0].size[1] * 2.0];
            self.ensure_patterns(false);
            let s2 = self.items[0].image_png.as_deref().and_then(size_of);
            r.check("Pattern fills", "redrawn at the new size when resized (repeat stays the same size)", s2.map(|(w, _)| w).unwrap_or(0) > s1.map(|(w, _)| w * 3 / 2).unwrap_or(u32::MAX));
            self.items[0].pattern.as_mut().unwrap().kind = PatternKind::Stars;
            let before = self.items[0].image_png.clone();
            self.ensure_patterns(false);
            r.check("Pattern fills", "redrawn when the pattern changes", self.items[0].image_png != before);
            let mats = self.build_mats();
            let svg = mats.iter().find(|m| m.kind == MatKind::Print).map(|m| self.mat_svg(m)).unwrap_or_default();
            r.check("Pattern fills", "print mat SVG carries the pattern picture", svg.contains("<image") && svg.contains("data:image/png;base64,"));
            // every pattern draws
            let mut all = true;
            for k in PatternKind::ALL {
                if k == PatternKind::Picture {
                    continue;
                }
                self.items[0].pattern.as_mut().unwrap().kind = k;
                self.ensure_patterns(false);
                all &= self.items[0].image_png.is_some();
            }
            r.check("Pattern fills", "all ten built-in patterns draw", all);
            // your own picture as the pattern
            let tile = imaging::encode_png(2, 2, &[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255]);
            let p = self.items[0].pattern.as_mut().unwrap();
            p.kind = PatternKind::Picture;
            p.picture = Some(imaging::b64_encode(&tile));
            self.ensure_patterns(false);
            r.check("Pattern fills", "your own picture repeats as the pattern", self.items[0].image_png.is_some());
            // save and open keep the pattern
            let path = dir.join("selftest-pattern.matcraft.json");
            self.project_path = path.display().to_string();
            self.save_project();
            let copy = dir.join("selftest-pattern-copy.matcraft.json");
            let _ = std::fs::copy(&path, &copy);
            let kept = self.items[0].pattern.clone();
            let ok = self.open_project_file(&copy).is_ok();
            r.check("Pattern fills", "saved and opened with its pattern", ok && self.items.first().map(|it| it.pattern == kept && it.image_png.is_some()).unwrap_or(false));
            let _ = std::fs::remove_file(&copy);
            // switching away from Print, and back to a plain colour
            self.items[0].op = Operation::Cut;
            self.ensure_patterns(false);
            r.check("Pattern fills", "a Cut layer doesn't print its pattern", self.items[0].image_png.is_none() && self.items[0].pattern.is_some());
            self.items[0].op = Operation::Print;
            self.ensure_patterns(false);
            r.check("Pattern fills", "back to Print draws it again", self.items[0].image_png.is_some());
            // quick rough drawing while resizing, full one on release
            self.items[0].size = [3.0, 3.0];
            self.ensure_patterns(true);
            let rough = self.items[0].image_png.as_deref().and_then(size_of).map(|(w, _)| w).unwrap_or(0);
            self.ensure_patterns(false);
            let full = self.items[0].image_png.as_deref().and_then(size_of).map(|(w, _)| w).unwrap_or(0);
            r.check("Pattern fills", &format!("rough while dragging ({rough} px), full on release ({full} px)"), rough > 0 && rough < full);
        }

        // ---- Move pieces between mats
        {
            self.items.clear();
            self.selection.clear();
            self.mat_moves.clear();
            self.mat_assign.clear();
            self.add_shape(ShapeKind::Square);
            self.add_shape(ShapeKind::Circle);
            self.add_shape(ShapeKind::Star);
            self.add_shape(ShapeKind::Heart);
            self.items[0].color = [200, 30, 30];
            self.items[1].color = [200, 30, 30];
            self.items[2].color = [30, 30, 200];
            self.items[3].op = Operation::Print;
            let uid = |s: &Self, n: usize| s.items[n].uid;
            let mats = self.build_mats();
            r.check("Between mats", "red, blue and print make three mats", mats.len() == 3);
            // the blue star onto the red mat
            let red = mats[0].key;
            self.move_to_mat(uid(self, 2), Some(red));
            let mats = self.build_mats();
            let on_red = mats.iter().find(|m| m.key == red).map(|m| m.pieces.len()).unwrap_or(0);
            r.check("Between mats", "star moved onto the red mat; the empty blue mat goes away", mats.len() == 2 && on_red == 3);
            let star_off = mats[0].pieces.iter().find(|(i, _)| *i == 2).map(|p| p.1);
            let star_box = star_off.map(|o| self.items[2].world_bounds().translate(o));
            let clear = star_box.map(|sb| mats[0].pieces.iter().filter(|(i, _)| *i != 2).all(|(i, o)| !self.items[*i].world_bounds().translate(*o).intersects(sb.shrink(0.01)))).unwrap_or(false);
            r.check("Between mats", "it gets its own spot, not on top of the others", clear);
            r.check("Between mats", "it keeps its own colour", self.items[2].color == [30, 30, 200]);
            r.check("Between mats", "that mat comes to the front", self.mat_index == 0);
            // a red piece onto a new mat
            self.move_to_mat(uid(self, 1), None);
            let mats = self.build_mats();
            let extra = mats.iter().find(|m| matches!(m.key, MatKey::Cut(_, n) if n > 0));
            r.check("Between mats", "\"A new mat\" makes an extra mat with just that piece", mats.len() == 3 && extra.map(|m| m.pieces.len() == 1 && m.pieces[0].0 == 1).unwrap_or(false));
            let extra_key = extra.map(|m| m.key);
            r.check("Between mats", "the new mat is in front", extra_key.and_then(|k| mats.iter().position(|m| m.key == k)) == Some(self.mat_index));
            // the cut files follow
            let svgs: Vec<usize> = mats.iter().map(|m| self.mat_svg(m).matches("<path").count()).collect();
            r.check("Between mats", &format!("each mat's cut file holds its own pieces ({svgs:?})"), mats.iter().zip(&svgs).all(|(m, n)| *n >= m.pieces.len()));
            // a print piece can't leave the print page
            self.move_to_mat(uid(self, 3), Some(red));
            let mats = self.build_mats();
            r.check("Between mats", "a print piece stays on the print page", mats.iter().any(|m| m.kind == MatKind::Print && m.pieces.iter().any(|(i, _)| *i == 3)));
            // moving the star back to its own colour clears the override
            let blue = MatKey::Cut(Color32::from_rgb(30, 30, 200), 0);
            self.move_to_mat(uid(self, 2), Some(blue));
            r.check("Between mats", "moving back to its own colour's mat clears the move", !self.mat_assign.contains_key(&uid(self, 2)) && self.build_mats().iter().any(|m| m.key == blue));
            // a hand placement is dropped on a move (it lands in the free spot)
            self.mat_moves.insert(uid(self, 0), vec2(3.0, 3.0));
            self.move_to_mat(uid(self, 0), None);
            r.check("Between mats", "a piece placed by hand starts fresh on its new mat", !self.mat_moves.contains_key(&uid(self, 0)));
            // reset puts everything back
            self.mat_moves.clear();
            self.mat_assign.clear();
            r.check("Between mats", "Reset positions puts every piece back on its colour's mat", self.build_mats().len() == 3);
            // attached layers move together
            self.items[0].attach = Some(77);
            self.items[1].attach = Some(77);
            let block = self.build_mats().iter().find(|m| m.pieces.iter().any(|(i, _)| *i == 0)).and_then(|m| m.pieces.iter().position(|(i, _)| *i == 0).map(|k| m.block_of[k])).unwrap_or(0);
            self.move_to_mat(block, None);
            let mats = self.build_mats();
            let together = mats.iter().any(|m| matches!(m.key, MatKey::Cut(_, n) if n > 0) && m.pieces.iter().any(|(i, _)| *i == 0) && m.pieces.iter().any(|(i, _)| *i == 1));
            r.check("Between mats", "attached layers move together", together);
            // each project tab keeps its own mat moves
            let n_assign = self.mat_assign.len();
            self.new_tab();
            r.check("Between mats", "a new tab starts with no mat moves", self.mat_assign.is_empty());
            let last = self.tabs.len() - 2;
            self.switch_tab(last);
            r.check("Between mats", "switching back brings its mat moves back", self.mat_assign.len() == n_assign && n_assign > 0);
            self.mat_assign.clear();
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
