//! Headless screenshot of the real PdfCraft shell (egui_kittest + wgpu, no window needed).
//!
//! ```text
//! cargo run -p pdfcraft-ui-egui --example shot -- out.png [file.pdf] [--size 1440x900] [--scale 2] [--page 3 --panel pages …]
//! ```
//! `--width N` downscales the image to N pixels wide (README screenshots). Any other
//! `--key value` pair is passed to `PdfCraftApp::set_option`
//! (the same verbs as the desktop app's command-line flags and the future control channel).
//! `--ocr-verify on` ignores any file and instead builds a synthetic scanned page, recognizes
//! it with the real engines (models required: `cargo xtask models`) and opens the OCR Verify
//! screen on the result, as a reviewer sees it.

use std::time::{Duration, Instant};

use egui_kittest::Harness;
use pdfcraft_engine::ocr::{MergeStrategy, OcrSettings};
use pdfcraft_engine::{Session, export};
use pdfcraft_ui_egui::PdfCraftApp;

/// Build a one-page PDF that is only a picture of a sentence (as a scanner would produce),
/// recognize it with the engines named in `settings` and open the OCR Verify screen on the
/// result — the same path the review tests use, with a real recognition behind it. The toolbar
/// dropdowns are seeded to the ensemble the shot ran.
fn load_ocr_verify(app: &mut PdfCraftApp) -> Result<(), String> {
    let mut s = Session::new();
    let text = s
        .create_from_text(
            "t",
            "Scanned pages are pictures of words.\nThe Verify screen reads them back before anything is applied.\nReview the uncertain words, then Accept.",
        )
        .map_err(|e| e.to_string())?;
    let id = s.open("text.pdf", None, text, None).map_err(|e| e.to_string())?;
    let png = export::Exporter::new(s.get(id).ok_or("the document is gone")?).png(0, 150.0).map_err(|e| e.to_string())?;
    // Keep the text block of the rendered page, so the scan is a short note-sized picture:
    // the whole page and the confidence legend fit in the shot's source-page pane.
    let page = craft_image_codecs::decode(&png).map_err(|e| e.to_string())?;
    let crop_h = ((page.height() as f32 * 0.34) as u32).max(1);
    let bpp = page.layout().channels() as usize;
    let row_bytes = page.width() as usize * bpp;
    let cropped_data = page.as_u8().ok_or("expected 8-bit PNG")?[..crop_h as usize * row_bytes].to_vec();
    let cropped = craft_image_codecs::Image::from_u8(page.width(), crop_h, page.layout(), cropped_data).map_err(|e| e.to_string())?;
    let scan_png = craft_image_codecs::encode(&cropped, craft_image_codecs::Format::Png, &craft_image_codecs::EncodeOptions::default())
        .map_err(|e| e.to_string())?;
    let scan = s.create_from_images(&[("scan.png".into(), scan_png)]).map_err(|e| e.to_string())?.to_vec();
    let settings =
        OcrSettings { engine: pdfcraft_engine::ocr::EngineChoice::Auto, strategy: MergeStrategy::ConfidenceWeighted, ..OcrSettings::default() };
    app.ocr_draft.engine = settings.engine;
    app.ocr_draft.strategy = settings.strategy;
    app.open_bytes(&egui::Context::default(), "scan.pdf", None, scan).map_err(|e| e.to_string())?;
    if !app.execute(&egui::Context::default(), "ocr.correct") {
        return Err("ocr.correct did not run".into());
    }
    let Some((_, id)) = app.active_ids() else { return Err("no open document".into()) };
    let job = app.session.ocr_job(id, &[], settings.clone()).ok_or("the OCR job could not be captured")?;
    let recognizers = pdfcraft_engine::ocr::recognizers(&settings)?;
    let guard = job.guard.clone();
    let pages = job.run(&recognizers, |_, _| true);
    app.ocr_verify.load(id, guard, pages);
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let out = args.next().ok_or("usage: shot <out.png> [file.pdf] [--option value …]")?;
    let (mut file, mut opts) = (None, Vec::new());
    let (mut size, mut scale) = (egui::vec2(1440.0, 900.0), 2.0f32);
    let mut width: Option<u32> = None;
    let mut ocr_verify = false;
    // Points to click, in the shot's own coordinates, before it is taken: a popup a person would have opened.
    let mut clicks: Vec<(f32, f32)> = Vec::new();
    // Drags to make, as x0,y0,x1,y1: a selection drawn by hand before the shot.
    let mut drags: Vec<(f32, f32, f32, f32)> = Vec::new();
    // Arm the Snapshot tool on the open document, so a drag draws a selection rather than panning.
    let mut snapshot = false;
    // A Snapshot area to keep, in page points, for a shot of the kept selection and its grips.
    let mut area: Option<[f32; 4]> = None;
    // A command to run once the document is open, for a shot of a dialog.
    let mut run: Option<String> = None;
    // Areas to render as a Snapshot would, each printing its pixel size: the capture at more than one size and shape.
    let mut captures: Vec<[f32; 4]> = Vec::new();
    // The app's unit, so a dialog's lengths read in it.
    let mut units: Option<String> = None;
    // The watermark draft's offsets, in points, so a dialog shot has lengths to show.
    let mut wm_offset: Option<[f64; 2]> = None;
    // How long to keep stepping frames before the capture, for a picture that a background render fills in.
    let mut settle = 0u64;
    while let Some(a) = args.next() {
        match a.strip_prefix("--") {
            Some("size") => {
                let v = args.next().unwrap_or_default();
                let (w, h) = v.split_once('x').ok_or("--size WxH")?;
                size = egui::vec2(w.parse().map_err(|_| "bad width")?, h.parse().map_err(|_| "bad height")?);
            }
            Some("scale") => scale = args.next().and_then(|v| v.parse().ok()).ok_or("bad --scale")?,
            Some("width") => width = Some(args.next().and_then(|v| v.parse().ok()).ok_or("bad --width")?),
            Some("ocr-verify") => ocr_verify = args.next().is_some_and(|v| v == "on"),
            Some("snapshot") => snapshot = true,
            Some("run") => run = args.next(),
            Some("units") => units = Some(args.next().unwrap_or_default()),
            Some("settle") => settle = args.next().and_then(|v| v.parse().ok()).ok_or("bad --settle ms")?,
            Some("capture") => {
                let v = args.next().unwrap_or_default();
                let n: Vec<f32> = v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                let [x0, y0, x1, y1] = n[..] else { return Err("--capture x0,y0,x1,y1".into()) };
                captures.push([x0, y0, x1, y1]);
            }
            Some("wm-offset") => {
                let v = args.next().unwrap_or_default();
                let n: Vec<f64> = v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                let [x, y] = n[..] else { return Err("--wm-offset x,y".into()) };
                wm_offset = Some([x, y]);
            }
            Some("area") => {
                let v = args.next().unwrap_or_default();
                let n: Vec<f32> = v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                let [x0, y0, x1, y1] = n[..] else { return Err("--area x0,y0,x1,y1".into()) };
                area = Some([x0, y0, x1, y1]);
            }
            Some("drag") => {
                let v = args.next().unwrap_or_default();
                let n: Vec<f32> = v.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                let [x0, y0, x1, y1] = n[..] else { return Err("--drag x0,y0,x1,y1".into()) };
                drags.push((x0, y0, x1, y1));
            }
            Some("click") => {
                let v = args.next().unwrap_or_default();
                let (x, y) = v.split_once(',').ok_or("--click X,Y")?;
                clicks.push((x.parse().map_err(|_| "bad --click x")?, y.parse().map_err(|_| "bad --click y")?));
            }
            Some(k) => opts.push((k.to_string(), args.next().unwrap_or_default())),
            None => file = Some(a),
        }
    }
    // The context, kept so a check can ask the app about the kept area after the drags have run.
    let shot_ctx: std::sync::Arc<std::sync::Mutex<Option<egui::Context>>> = Default::default();
    let ctx_slot = shot_ctx.clone();
    let mut harness = Harness::builder().with_size(size).with_pixels_per_point(scale).build_eframe(move |cc| {
        *ctx_slot.lock().expect("the context slot") = Some(cc.egui_ctx.clone());
        let mut app = PdfCraftApp::new(&cc.egui_ctx);
        if ocr_verify {
            if let Err(e) = load_ocr_verify(&mut app) {
                eprintln!("shot: --ocr-verify: {e}");
                // an empty Verify screen must not pass for the documentation's screenshot
                std::process::exit(1);
            }
        } else if let Some(f) = &file {
            let bytes = std::fs::read(f).unwrap_or_default();
            let name = std::path::Path::new(f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if let Err(e) = app.open_bytes(&cc.egui_ctx, &name, Some(f.clone()), bytes) {
                eprintln!("shot: {f}: {e}");
            }
        }
        for (k, v) in &opts {
            if let Err(e) = app.set_option(&egui::Context::default(), k, v) {
                eprintln!("shot: --{k} {v}: {e}");
            }
        }
        if snapshot && !app.execute(&cc.egui_ctx, "edit.snapshot") {
            eprintln!("shot: --snapshot: the Snapshot tool did not arm");
        }
        if let Some(rect) = area {
            app.shot_keep_snapshot_area(0, rect);
        }
        for rect in &captures {
            match app.shot_capture_size(&cc.egui_ctx, 0, 0, *rect) {
                Ok((w, h)) => eprintln!("shot: capture {rect:?} -> {w}x{h}"),
                Err(e) => eprintln!("shot: capture {rect:?} failed: {e}"),
            }
        }
        if let Some((w, h)) = app.shot_last_snapshot() {
            eprintln!("shot: last snapshot {w}x{h}");
        }
        if let Some(unit) = &units {
            app.shot_set_units(unit);
        }
        if let Some(offset) = wm_offset {
            app.shot_set_watermark_offset(offset);
        }
        if let Some(id) = &run
            && !app.execute(&cc.egui_ctx, id)
        {
            eprintln!("shot: --run {id}: the command did not run");
        }
        app
    });
    // Let fonts install, layout settle and background renders arrive.
    let start = Instant::now();
    harness.run_steps(4);
    while start.elapsed() < Duration::from_secs(20) {
        harness.run_steps(2);
        if !harness.state().render_pending() {
            harness.run_steps(3);
            if !harness.state().render_pending() {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    for (x, y) in &clicks {
        let at = egui::pos2(*x, *y);
        harness.hover_at(at);
        harness.run_steps(1);
        harness.drag_at(at);
        harness.run_steps(1);
        harness.drop_at(at);
        harness.run_steps(6);
    }
    for (x0, y0, x1, y1) in &drags {
        let (from, to) = (egui::pos2(*x0, *y0), egui::pos2(*x1, *y1));
        harness.hover_at(from);
        harness.run_steps(1);
        harness.drag_at(from);
        harness.run_steps(1);
        // A press that does not move is a click, so the pointer walks to the far corner while held.
        harness.hover_at(from.lerp(to, 0.5));
        harness.run_steps(1);
        harness.hover_at(to);
        harness.run_steps(1);
        harness.drop_at(to);
        harness.run_steps(6);
    }
    // A dialog's preview fills in from a background page render; keep stepping frames so the capture shows it.
    let settle_start = Instant::now();
    while settle_start.elapsed() < Duration::from_millis(settle) {
        harness.run_steps(2);
        std::thread::sleep(Duration::from_millis(30));
    }
    // What the Snapshot tool kept once the drags ran, and the pixels a copy of it makes: a grip drag either resized
    // the kept area or it did not, and this says which.
    if let Some(ctx) = shot_ctx.lock().expect("the context slot").clone()
        && let Some((page, rect, (w, h))) = harness.state().shot_kept_area(&ctx)
    {
        eprintln!("shot: kept area page {page} {rect:?} -> {w}x{h}");
    }
    let mut image = harness.render()?;
    if let Some(w) = width.filter(|w| *w < image.width()) {
        let h = (image.height() as f64 * w as f64 / image.width() as f64).round() as u32;
        image = image::imageops::resize(&image, w, h, image::imageops::FilterType::Lanczos3);
    }
    let (w, h) = (image.width(), image.height());
    let out_img = craft_image_codecs::Image::from_u8(w, h, craft_image_codecs::ChannelLayout::Rgba, image.into_raw()).map_err(|e| e.to_string())?;
    let encoded = craft_image_codecs::encode(&out_img, craft_image_codecs::Format::Png, &craft_image_codecs::EncodeOptions::default())
        .map_err(|e| e.to_string())?;
    std::fs::write(&out, encoded).map_err(|e| e.to_string())?;
    eprintln!("shot: wrote {out} ({w}×{h})");
    Ok(())
}
