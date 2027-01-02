//! Edit ▸ Take a Snapshot (drag a rectangle to copy that area as an image) and Fit Visible.

use craft::behavior::{CancelReason, Cursor, CursorIcon};
use craft::host::PickRequest;
use craft::pages::Fit;
use craft::pages::ui::{GoTo, PlacedPage};
use craft::platform::clipboard::ClipboardImage;
use craft::print::ui::HostedPrint;
use craft::ui::canvas::{CanvasTool, ToolAction, ToolContext, ToolPath, ToolPointer};
use craft::ui::canvas_controls::TaskBar;
use craft::ui::contract::Show as _;
use craft::ui::primitives::{Draw, PaintShape};
use craft::ui::style::UiTokens;
use egui::{Pos2, Rect, Vec2, pos2};
use pdfcraft_render::{RenderConfig, RenderRequest, RequestKind, Tile};

use super::page_box_drag::{PageBoxDrag, page_under};
use crate::PdfCraftApp;
use crate::canvas::PageXform;

/// What was chosen in the menu under a copied area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaChoice {
    /// Print only this area (Acrobat's "print selected area").
    Print,
    /// Save the copied picture as a PNG file.
    Save,
}

/// A grip of the kept area: a corner or an edge midpoint, dragged to resize it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
}

/// A gesture on the kept Snapshot area. The page tools are built each pass, so the gesture lives on the session
/// from its press to its release, as the rectangle drag does.
#[derive(Clone, Copy, Debug)]
pub(crate) enum AreaGesture {
    /// A grip taken: which one, its page, and the screen rectangle the area had at the press.
    Resize { grip: Grip, page: usize, start: Rect },
    /// The middle of the area pressed: its page, the screen rectangle at the press, and where the pointer pressed.
    Move { page: usize, start: Rect, from: Pos2 },
}

/// The smallest the kept area can be dragged to, in screen points: a grip stops here instead of collapsing it.
const MIN_AREA: f32 = 8.0;

/// The side of a grip's square, in screen points.
const GRIP: f32 = 9.0;
/// How near a press has to land to take a grip.
const GRIP_REACH: f32 = 7.0;

/// The eight grip centres of a screen rectangle, in `Grip` order.
fn grip_centres(r: Rect) -> [Pos2; 8] {
    let (cx, cy) = (r.center().x, r.center().y);
    [
        r.left_top(),
        pos2(cx, r.top()),
        r.right_top(),
        pos2(r.right(), cy),
        r.right_bottom(),
        pos2(cx, r.bottom()),
        r.left_bottom(),
        pos2(r.left(), cy),
    ]
}

/// `start` with the side `grip` names moved to `at`, kept inside `bounds`. The pointer only moves the
/// sides the grip belongs to, so a corner changes two and an edge midpoint one.
fn resized(grip: Grip, start: Rect, at: Pos2, bounds: Rect) -> Rect {
    let mut r = start;
    match grip {
        Grip::Nw => (r.min.x, r.min.y) = (at.x, at.y),
        Grip::N => r.min.y = at.y,
        Grip::Ne => (r.max.x, r.min.y) = (at.x, at.y),
        Grip::E => r.max.x = at.x,
        Grip::Se => (r.max.x, r.max.y) = (at.x, at.y),
        Grip::S => r.max.y = at.y,
        Grip::Sw => (r.min.x, r.max.y) = (at.x, at.y),
        Grip::W => r.min.x = at.x,
    }
    // A grip stops at the minimum size instead of collapsing the area or turning it inside out.
    if r.width() < MIN_AREA {
        match grip {
            Grip::W | Grip::Nw | Grip::Sw => r.min.x = r.max.x - MIN_AREA,
            _ => r.max.x = r.min.x + MIN_AREA,
        }
    }
    if r.height() < MIN_AREA {
        match grip {
            Grip::N | Grip::Nw | Grip::Ne => r.min.y = r.max.y - MIN_AREA,
            _ => r.max.y = r.min.y + MIN_AREA,
        }
    }
    Rect::from_two_pos(r.min, r.max).intersect(bounds)
}

/// `start` moved by `delta`, kept whole inside `bounds`: a press in the middle of the kept area moves it rather
/// than starting a new one, and the whole rectangle stays on the paper.
fn moved(start: Rect, delta: Vec2, bounds: Rect) -> Rect {
    let size = start.size();
    let mut min = start.min + delta;
    min.x = min.x.clamp(bounds.left(), (bounds.right() - size.x).max(bounds.left()));
    min.y = min.y.clamp(bounds.top(), (bounds.bottom() - size.y).max(bounds.top()));
    Rect::from_min_size(min, size)
}

/// The grip of `screen` that `at` takes, if any.
fn grip_at(screen: Rect, at: Pos2) -> Option<Grip> {
    const GRIPS: [Grip; 8] = [Grip::Nw, Grip::N, Grip::Ne, Grip::E, Grip::Se, Grip::S, Grip::Sw, Grip::W];
    grip_centres(screen)
        .iter()
        .zip(GRIPS)
        .filter(|(centre, _)| centre.distance(at) <= GRIP_REACH)
        .min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)))
        .map(|(_, grip)| grip)
}

/// The Snapshot tool, built per pass over the placed pages. A drag reports the page and the
/// rectangle in page view points; a click with no drag, or under 2 points either way, reports nothing.
pub(crate) struct SnapshotTool<'a> {
    placed: Vec<PlacedPage>,
    /// Per placed page: its unrotated view-space size.
    sizes: Vec<(usize, (f32, f32))>,
    rotation: u16,
    /// The session's drag, kept from the press to the release.
    drag: &'a mut PageBoxDrag,
    /// The area the last copy kept, whose grips resize it: the page and the rectangle in page view points. It is the
    /// session's own, so a drag that resizes it leaves the new rectangle where the release reads it.
    area: &'a mut Option<(usize, [f32; 4])>,
    /// The gesture in flight on the kept area: a grip resizing it, or its middle moving it. It lives on the session
    /// (the tool is built each pass), so the drag that follows a press finds it again.
    gesture: &'a mut Option<AreaGesture>,
    done: Option<(usize, [f32; 4])>,
}

impl<'a> SnapshotTool<'a> {
    /// A tool over `placed`, in a view turned by `rotation`, with its rectangle in `drag`; `page_size_of` gives a
    /// page's size in view points.
    pub(crate) fn new(
        drag: &'a mut PageBoxDrag,
        placed: &[PlacedPage],
        rotation: u16,
        page_size_of: impl Fn(usize) -> (f32, f32),
        area: &'a mut Option<(usize, [f32; 4])>,
        gesture: &'a mut Option<AreaGesture>,
    ) -> Self {
        let sizes = placed.iter().map(|p| (p.page, page_size_of(p.page))).collect();
        Self { placed: placed.to_vec(), sizes, rotation, drag, area, gesture, done: None }
    }

    /// The kept area's page transform, its page and its rectangle on screen.
    fn area_screen(&self) -> Option<(PageXform, usize, Rect)> {
        let (page, rect) = (*self.area)?;
        let placed = self.placed.iter().find(|p| p.page == page)?;
        let size = self.sizes.iter().find(|(p, _)| *p == page).map(|(_, s)| *s)?;
        let xf = PageXform::of(placed, self.rotation, size);
        let screen = xf.view_rect(rect);
        Some((xf, page, screen))
    }

    /// The press that is not the kept area's starts a new rectangle on the page under the pointer.
    fn start_rectangle(&mut self, pos: Pos2) -> ToolAction {
        match page_under(&self.placed, pos) {
            Some(placed) if self.drag.press(placed, pos) => ToolAction::Claimed,
            _ => ToolAction::Ignored,
        }
    }

    /// The press at `pos`: a grip resizes the kept area, a press inside it moves it, and a press anywhere else
    /// starts a new rectangle. Says whether the press was the area's.
    fn press_at(&mut self, pos: Pos2) -> bool {
        if let Some((_, page, screen)) = self.area_screen() {
            if let Some(grip) = grip_at(screen, pos) {
                *self.gesture = Some(AreaGesture::Resize { grip, page, start: screen });
                return true;
            }
            if screen.contains(pos) {
                *self.gesture = Some(AreaGesture::Move { page, start: screen, from: pos });
                return true;
            }
        }
        false
    }

    /// The pointer at `pos` while the button is down: the area follows the gesture, or the new rectangle follows the
    /// pointer.
    fn drag_to(&mut self, pos: Pos2) {
        match *self.gesture {
            Some(AreaGesture::Resize { grip, page, start }) => {
                let Some((xf, _, _)) = self.area_screen() else { return };
                // The area stays on its page: a grip dragged past the paper stops at its edge.
                let r = resized(grip, start, pos, xf.rect);
                let (a, b) = (xf.screen_to_view(r.left_top()), xf.screen_to_view(r.right_bottom()));
                *self.area = Some((page, [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]));
            }
            Some(AreaGesture::Move { page, start, from }) => {
                let Some((xf, _, _)) = self.area_screen() else { return };
                // The area keeps its size and stays on its page, so a move past the paper stops at its edge.
                let r = moved(start, pos - from, xf.rect);
                let (a, b) = (xf.screen_to_view(r.left_top()), xf.screen_to_view(r.right_bottom()));
                *self.area = Some((page, [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]));
            }
            None => self.drag.drag(pos),
        }
    }

    /// The button let go at `pos`: a grip or a move copies the area where it was left, and a rectangle drag reports
    /// the rectangle it drew.
    fn release_at(&mut self, pos: Pos2) {
        if let Some(gesture) = self.gesture.take() {
            let page = match gesture {
                AreaGesture::Resize { page, .. } | AreaGesture::Move { page, .. } => page,
            };
            if let Some((_, rect)) = *self.area {
                self.done = Some((page, rect));
            }
            return;
        }
        self.drag.drag(pos);
        let Some(scale) = self.drag.current().and_then(|(bounds, _)| self.placed.iter().find(|p| p.rect == bounds)).map(|p| p.scale as f32) else {
            self.drag.cancel();
            return;
        };
        let Some((page, rect)) = self.drag.release(2.0 * scale) else {
            // A click that drew no rectangle with Snapshot active copies the whole page, which is the one-click
            // capture beside the draggable area. A click off the paper copies nothing.
            if let Some(placed) = page_under(&self.placed, pos)
                && let Some(size) = self.sizes.iter().find(|(p, _)| *p == placed.page).map(|(_, s)| *s)
            {
                self.done = Some((placed.page, [0.0, 0.0, size.0, size.1]));
            }
            return;
        };
        let Some(placed) = self.placed.iter().find(|p| p.page == page) else { return };
        let Some(size) = self.sizes.iter().find(|(p, _)| *p == page).map(|(_, s)| *s) else { return };
        let xf = PageXform::of(placed, self.rotation, size);
        let (a, b) = (xf.screen_to_view(rect.left_top()), xf.screen_to_view(rect.right_bottom()));
        self.done = Some((page, [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]));
    }

    /// The area the last release made, once.
    pub(crate) fn take_result(&mut self) -> Option<(usize, [f32; 4])> {
        self.done.take()
    }
}

impl CanvasTool for SnapshotTool<'_> {
    fn press(&mut self, pointer: &ToolPointer, _cx: &mut ToolContext<'_>) -> ToolAction {
        if self.press_at(pointer.pos) { ToolAction::Claimed } else { self.start_rectangle(pointer.pos) }
    }

    fn drag(&mut self, pointer: &ToolPointer, _cx: &mut ToolContext<'_>) {
        self.drag_to(pointer.pos);
    }

    fn release(&mut self, pointer: &ToolPointer, _cx: &mut ToolContext<'_>) {
        self.release_at(pointer.pos);
    }

    fn cancel(&mut self, _reason: CancelReason, _cx: &mut ToolContext<'_>) {
        *self.gesture = None;
        self.drag.cancel();
    }

    fn paint(&self, draw: &Draw<'_>, cx: &ToolContext<'_>) {
        self.drag.paint(cx);
        if self.drag.is_active() {
            return;
        }
        let Some((_, _, screen)) = self.area_screen() else { return };
        let color = draw.role(|tokens| tokens.accent.solid);
        for centre in grip_centres(screen) {
            let square = Rect::from_center_size(centre, Vec2::splat(GRIP));
            draw.fill(&PaintShape::Rect(square, UiTokens::corner(1.0)), color);
        }
    }

    fn cursor(&self, cx: &ToolContext<'_>) -> Cursor {
        if let (Some((_, _, screen)), Some(p)) = (self.area_screen(), cx.pointer)
            && let Some(grip) = grip_at(screen, p.pos)
        {
            return Cursor::System(match grip {
                Grip::Nw | Grip::Se => CursorIcon::ResizeNwSe,
                Grip::Ne | Grip::Sw => CursorIcon::ResizeNeSw,
                Grip::N | Grip::S => CursorIcon::ResizeVertical,
                Grip::E | Grip::W => CursorIcon::ResizeHorizontal,
            });
        }
        if let (Some((_, _, screen)), Some(p)) = (self.area_screen(), cx.pointer)
            && screen.contains(p.pos)
        {
            return Cursor::System(CursorIcon::Move);
        }
        if cx.pointer.is_some_and(|p| page_under(&self.placed, p.pos).is_some()) {
            Cursor::System(CursorIcon::Crosshair)
        } else {
            Cursor::System(CursorIcon::Default)
        }
    }

    fn command_form(&self) -> ToolPath {
        ToolPath::Command("the Print area and Save as image commands of the area bar")
    }
}

/// The fixed task bar under the kept area `area_pick` (page, view-space rect) with what can be done
/// with it: the choice made this pass. The outline itself is the page body's (marching ants).
pub(crate) fn area_bar(
    ui: &mut egui::Ui,
    body: &craft::pages::ui::PageBody<'_>,
    placed: &[PlacedPage],
    area_pick: Option<(usize, [f32; 4])>,
    rotation: u16,
    page_size_of: impl Fn(usize) -> (f32, f32),
) -> Option<AreaChoice> {
    let (page, area) = area_pick?;
    let placed = placed.iter().find(|p| p.page == page)?;
    let screen = PageXform::of(placed, rotation, page_size_of(page)).view_rect(area);
    let anchor = [screen.left_top(), screen.right_top(), screen.right_bottom(), screen.left_bottom()].map(|p| body.view.to_doc(p));
    let mut choice = None;
    TaskBar::fixed(tl!("Snapshot area"), &anchor).show(ui, body.rect, |ui, _cx| {
        if craft::ui::buttons::Button::new(tl!("Print area…")).show(ui).clicked() {
            choice = Some(AreaChoice::Print);
        }
        if craft::ui::buttons::Button::new(tl!("Save as image…")).show(ui).clicked() {
            choice = Some(AreaChoice::Save);
        }
    });
    choice
}

impl PdfCraftApp {
    /// Keep `rect` (page view points) as the Snapshot area of `page` on the shown document, as a drag would, so a
    /// screenshot can show the kept selection and its grips without a pointer. A harness hook; the app itself
    /// never calls it.
    #[doc(hidden)]
    pub fn shot_keep_snapshot_area(&mut self, page: usize, rect: [f32; 4]) {
        if let Some(view) = self.active.and_then(|i| self.views.get_mut(i)) {
            view.session.area_pick = Some((page, rect));
        }
    }

    /// The pixel size of the last picture the Snapshot tool or the whole-page command copied. A harness hook; the app
    /// itself never calls it.
    #[doc(hidden)]
    pub fn shot_last_snapshot(&self) -> Option<(u32, u32)> {
        self.last_snapshot.as_ref().map(|(w, h, _)| (*w, *h))
    }

    /// The kept Snapshot area on the shown document and the pixel size a copy of it makes, so a harness can say what a
    /// drag left behind. A harness hook; the app itself never calls it.
    #[doc(hidden)]
    pub fn shot_kept_area(&self, ctx: &egui::Context) -> Option<(usize, [f32; 4], (u32, u32))> {
        let index = self.active?;
        let (page, rect) = self.views.get(index)?.session.area_pick?;
        let (w, h, _) = self.render_area(ctx, index, page, rect).ok()?;
        Some((page, rect, (w, h)))
    }

    /// Render `rect` (page view points) of `page` as a Snapshot would and report its pixel size, so a check can
    /// compare two areas without the clipboard. A harness hook; the app itself never calls it.
    #[doc(hidden)]
    pub fn shot_capture_size(&self, ctx: &egui::Context, index: usize, page: usize, rect: [f32; 4]) -> Result<(u32, u32), String> {
        self.render_area(ctx, index, page, rect).map(|(w, h, _)| (w, h))
    }

    /// Count lengths in the unit `id` names (`in`, `mm`, `cm`, `pt`), so a screenshot can show a dialog's lengths in
    /// it. A harness hook; the app itself never calls it.
    #[doc(hidden)]
    pub fn shot_set_units(&mut self, id: &str) {
        let unit = match id {
            "in" | "inch" | "inches" => crate::persist::units::Unit::Inches,
            "mm" | "millimetre" | "millimetres" | "millimeter" | "millimeters" => crate::persist::units::Unit::Millimetres,
            "cm" | "centimetre" | "centimetres" | "centimeter" | "centimeters" => crate::persist::units::Unit::Centimetres,
            _ => crate::persist::units::Unit::Points,
        };
        self.units = unit;
    }

    /// The watermark draft's offsets, in points, before its dialog opens. A harness hook; the app itself never
    /// calls it.
    #[doc(hidden)]
    pub fn shot_set_watermark_offset(&mut self, offset: [f64; 2]) {
        self.marks_draft.wm.offset = offset;
    }

    /// Finish a Snapshot drag: copy the area `view_rect` of `page`.
    pub(crate) fn finish_marquee(&mut self, ctx: &egui::Context, index: usize, done: (usize, [f32; 4])) {
        let (page, view_rect) = done;
        // The tool outlives the tab it was chosen on.
        if self.views.get(index).map(|v| v.id).is_some_and(|id| !self.may_copy(id)) {
            return;
        }
        match self.snapshot(ctx, index, page, view_rect) {
            Ok((w, h)) => {
                self.views[index].session.area_pick = Some((page, view_rect));
                self.notify_fmt("The selected area has been copied ({w} × {h} pixels)", &[("w", &w.to_string()), ("h", &h.to_string())])
            }
            Err(e) => self.notify_fmt("Couldn't take the snapshot: {e}", &[("e", &e.to_string())]),
        }
    }

    /// View ▸ Zoom ▸ Fit Visible on the current page: find where the page has ink (a quick
    /// low-resolution render) and ask the page view to bring that to the window's width. A blank
    /// page fits the width.
    pub fn fit_visible(&mut self, index: usize) -> Result<(), String> {
        let view = &self.views[index];
        let page = view.view.current;
        let doc = self.session.get(view.id).ok_or("no document")?;
        let config = RenderConfig { password: doc.password.as_deref().map(std::sync::Arc::from), ..RenderConfig::default() };
        let mut r = pdfcraft_render::PageRenderer::new(doc.bytes.clone(), config);
        // About 800 px along the longer side is plenty to find the margins.
        let size = doc.info.pages.get(page).map_or(792.0, |p| p.width.max(p.height));
        let out =
            r.render(RenderRequest { page, kind: RequestKind::Pixels, tile: None, scale: (800.0 / size).clamp(0.1, 4.0), tag: 0, preview: false });
        if let Some(e) = out.error {
            return Err(e);
        }
        let rot = view.view.rotation % 360;
        let (w, h) = doc.info.pages.get(page).map_or((612.0, 792.0), |p| (f64::from(p.width), f64::from(p.height)));
        // The page as the view shows it: turned a quarter swaps its sides.
        let (shown_w, shown_h) = if rot == 90 || rot == 270 { (h, w) } else { (w, h) };
        let view = &mut self.views[index].view;
        match ink_bounds(out.width as usize, out.height as usize, &out.rgba) {
            Some([u0, v0, u1, v1]) => {
                // View space → the rotated view on screen.
                let rotate = |u: f32, v: f32| match rot {
                    90 => (1.0 - v, u),
                    180 => (1.0 - u, 1.0 - v),
                    270 => (v, 1.0 - u),
                    _ => (u, v),
                };
                let (a, b) = (rotate(u0, v0), rotate(u1, v1));
                let (x0, x1) = (f64::from(a.0.min(b.0)) * shown_w, f64::from(a.0.max(b.0)) * shown_w);
                let (y0, y1) = (f64::from(a.1.min(b.1)) * shown_h, f64::from(a.1.max(b.1)) * shown_h);
                view.fit = Fit::None;
                // The page view fits `rect` to its viewport in its own pass; a margin of 0 keeps its side gap.
                view.go_to = Some(GoTo::Rect { page, rect: craft::behavior::kurbo::Rect::new(x0, y0, x1, y1), margin: 0.0 });
            }
            None => view.fit = Fit::Width,
        }
        Ok(())
    }

    /// Print ▸ Selected area: the Print dialog for only `view_rect` (page view points, y down) of
    /// `page`, sized like a page of its own (Fit to paper or Actual size).
    pub(crate) fn open_print_area(&mut self, page: usize, view_rect: [f32; 4]) {
        let Some((_, id)) = self.active_ids() else { return };
        let Some(height) = self.session.get(id).and_then(|d| d.info.pages.get(page)).map(|p| f64::from(p.height)) else { return };
        self.open_print();
        if self.dialogs.is_open::<HostedPrint>() {
            let [x0, y0, x1, y1] = view_rect.map(f64::from);
            let d = &mut self.print_draft;
            // The print crate takes the area in display space, y up.
            d.area = Some((page, [x0.min(x1), height - y0.max(y1), x0.max(x1), height - y0.min(y1)]));
            d.which = crate::print_ui::Which::Area;
            d.handling = crate::print_ui::Handling::Size;
            d.sheet = 0;
        }
    }

    /// Save the area `view_rect` of `page` that view `index` copied as a PNG file (asked where).
    /// The last snapshot is used when it was taken of that area; otherwise (another tab
    /// snapshotted since) the area is rendered again.
    pub(crate) fn save_snapshot_image(&mut self, ctx: &egui::Context, index: usize, page: usize, view_rect: [f32; 4]) {
        let this_area = self.views.get(index).is_some_and(|v| self.last_snapshot_of == Some((v.id, page, view_rect)));
        let png = match self.last_snapshot.as_ref() {
            Some((w, h, pixels)) if this_area => pdfcraft_engine::export::encode_png(*w, *h, pixels),
            _ => self.render_area(ctx, index, page, view_rect).and_then(|(w, h, pixels)| pdfcraft_engine::export::encode_png(w, h, &pixels)),
        };
        let png = match png {
            Ok(png) => png,
            Err(e) => {
                self.notify_fmt("Couldn't save the image: {e}", &[("e", &e)]);
                return;
            }
        };
        let stem = self
            .active_ids()
            .and_then(|(_, id)| self.session.get(id))
            .map_or_else(String::new, |d| d.name.trim_end_matches(".pdf").trim_end_matches(".PDF").to_string());
        let name = format!("{stem} area.png");
        self.pick_first(PickRequest::save("snapshot").file_name(name).filter("PNG", &["png"]), None, move |app, _, path| {
            match craft::atomic::atomic_write(&path, &png) {
                Ok(()) => app.notify_fmt("Exported to {path}", &[("path", &path.display().to_string())]),
                Err(e) => app.notify_fmt("Couldn't write {name}: {e}", &[("name", &path.display().to_string()), ("e", &e.to_string())]),
            }
        });
    }

    /// Copy the whole of the current page as the Snapshot tool does: one action, no rectangle to drag.
    pub fn snapshot_page(&mut self, ctx: &egui::Context, index: usize) -> bool {
        let Some((id, page)) = self.views.get(index).map(|v| (v.id, v.current())) else { return false };
        if !self.may_copy(id) {
            return false;
        }
        let Some(rect) = self
            .session
            .get(id)
            .and_then(|d| d.info.pages.get(page))
            .map(|p| [0.0, 0.0, f32::from(p.width), f32::from(p.height)])
        else {
            return false;
        };
        match self.snapshot(ctx, index, page, rect) {
            Ok((w, h)) => {
                self.notify_fmt("The whole page has been copied ({w} × {h} pixels)", &[("w", &w.to_string()), ("h", &h.to_string())]);
                true
            }
            Err(e) => {
                self.notify_fmt("Couldn't take the snapshot: {e}", &[("e", &e.to_string())]);
                false
            }
        }
    }

    /// Render `view_rect` (page view points) of `page` and copy it to the clipboard (and keep it
    /// in `last_snapshot`), at the current zoom or [`SNAPSHOT_MIN_SCALE`] if that is finer.
    pub fn snapshot(&mut self, ctx: &egui::Context, index: usize, page: usize, view_rect: [f32; 4]) -> Result<(u32, u32), String> {
        let (w, h, rgba) = self.render_area(ctx, index, page, view_rect)?;
        // The picture is kept before the clipboard is tried: Save as image works from it, and a machine with no
        // clipboard (a headless check, a locked desktop) still has the copy to save.
        let image = ClipboardImage { width: w, height: h, rgba: rgba.to_vec() };
        self.last_snapshot = Some((w, h, rgba));
        self.last_snapshot_of = Some((self.views[index].id, page, view_rect));
        self.clipboard.write_image(&image).map(|_| ()).map_err(|e| e.to_string())?;
        Ok((w, h))
    }

    /// Render `view_rect` (page view points) of `page` in view `index` at its current zoom:
    /// (width, height, premultiplied RGBA).
    fn render_area(
        &self,
        ctx: &egui::Context,
        index: usize,
        page: usize,
        view_rect: [f32; 4],
    ) -> Result<(u32, u32, pdfcraft_render::Pixels), String> {
        let view = self.views.get(index).ok_or("no document")?;
        let doc = self.session.get(view.id).ok_or("no document")?;
        let scale = snapshot_scale(view.render_scale(ctx.pixels_per_point()), view_rect[2] - view_rect[0], view_rect[3] - view_rect[1]);
        let tile = Tile {
            x: (view_rect[0] * scale).floor().max(0.0) as u32,
            y: (view_rect[1] * scale).floor().max(0.0) as u32,
            w: ((view_rect[2] - view_rect[0]) * scale).ceil().max(1.0) as u32,
            h: ((view_rect[3] - view_rect[1]) * scale).ceil().max(1.0) as u32,
        };
        if (tile.w as u64) * (tile.h as u64) > 64_000_000 {
            return Err("the area is too large at this zoom".into());
        }
        let config = RenderConfig { password: doc.password.as_deref().map(std::sync::Arc::from), ..RenderConfig::default() };
        let mut r = pdfcraft_render::PageRenderer::new(doc.bytes.clone(), config);
        let out = r.render(RenderRequest { page, kind: RequestKind::Pixels, tile: Some(tile), scale, tag: 0, preview: false });
        if let Some(e) = out.error {
            return Err(e);
        }
        Ok((out.width, out.height, out.rgba))
    }
}

/// The fewest pixels per point a snapshot is drawn at: 300 ppi, so what it copies stays readable
/// however far the page is zoomed out (#5716).
const SNAPSHOT_MIN_SCALE: f32 = 300.0 / 72.0;

/// The longest side a snapshot has, in pixels: the renderer draws at most 4096 a side in one tile
/// and cuts a larger area short, and this leaves room for rounding up.
const SNAPSHOT_MAX_SIDE: f32 = 4095.0;

/// The pixels per point to draw a `width` × `height` point area at, given the `on_screen` scale:
/// the finer of that and the minimum, or as fine as the renderer can draw the whole area.
fn snapshot_scale(on_screen: f32, width: f32, height: f32) -> f32 {
    on_screen.max(SNAPSHOT_MIN_SCALE).min(SNAPSHOT_MAX_SIDE / width.max(height).max(1.0)).max(0.01)
}

/// The normalised bounds [u0, v0, u1, v1] of the pixels that aren't (near) white, if any.
pub(crate) fn ink_bounds(w: usize, h: usize, rgba: &[u8]) -> Option<[f32; 4]> {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return None;
    }
    let ink = |p: &[u8]| p[3] > 16 && (p[0] < 240 || p[1] < 240 || p[2] < 240);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (y, row) in rgba.chunks_exact(w * 4).take(h).enumerate() {
        for (x, p) in row.as_chunks::<4>().0.iter().enumerate() {
            if ink(p) {
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
                y0 = y0.min(y);
                y1 = y1.max(y + 1);
            }
        }
    }
    (x1 > x0 && y1 > y0).then_some([x0 as f32 / w as f32, y0 as f32 / h as f32, x1 as f32 / w as f32, y1 as f32 / h as f32])
}

#[cfg(test)]
mod tests {
    use super::{SNAPSHOT_MAX_SIDE, SNAPSHOT_MIN_SCALE, snapshot_scale};

    #[test]
    fn a_snapshot_is_drawn_at_the_finer_of_the_zoom_and_the_minimum() {
        assert_eq!(snapshot_scale(0.5, 100.0, 100.0), SNAPSHOT_MIN_SCALE, "zoomed out");
        assert_eq!(snapshot_scale(SNAPSHOT_MIN_SCALE, 100.0, 100.0), SNAPSHOT_MIN_SCALE);
        assert_eq!(snapshot_scale(8.0, 100.0, 100.0), 8.0, "zoomed in further, it keeps the detail on screen");
    }

    #[test]
    fn a_snapshot_stays_within_what_the_renderer_draws_at_once() {
        // Past 983 pt a side, 300 ppi is more than one tile holds.
        for (on_screen, w, h) in [(1.0, 2384.0, 3370.0), (1.0, 3370.0, 100.0), (8.0, 1000.0, 1000.0), (8.0, 14_400.0, 14_400.0)] {
            let scale = snapshot_scale(on_screen, w, h);
            let side = (w * scale).ceil().max((h * scale).ceil());
            assert!(side <= SNAPSHOT_MAX_SIDE + 1.0, "{on_screen} on {w} × {h}: {side} pixels");
        }
    }

    #[test]
    fn ink_bounds_finds_the_marked_area() {
        let (w, h) = (10, 20);
        let mut px = vec![255u8; w * h * 4];
        for (x, y) in [(2, 5), (7, 15)] {
            px[(y * w + x) * 4] = 0;
        }
        assert_eq!(super::ink_bounds(w, h, &px), Some([0.2, 0.25, 0.8, 0.8]));
        assert_eq!(super::ink_bounds(w, h, &vec![255u8; w * h * 4]), None);
    }
}

#[cfg(test)]
mod grip_tests {
    use super::*;

    /// The eight grips sit on the corners and edge midpoints of the area, and a press takes the one under it.
    #[test]
    fn the_grips_sit_on_the_corners_and_the_edges() {
        let area = Rect::from_min_max(pos2(100.0, 100.0), pos2(300.0, 200.0));
        let centres = grip_centres(area);
        assert_eq!(centres[0], pos2(100.0, 100.0), "north-west is the top left corner");
        assert_eq!(centres[2], pos2(300.0, 100.0), "north-east is the top right corner");
        assert_eq!(centres[4], pos2(300.0, 200.0), "south-east is the bottom right corner");
        assert_eq!(centres[6], pos2(100.0, 200.0), "south-west is the bottom left corner");
        assert_eq!(centres[1], pos2(200.0, 100.0), "north is the middle of the top edge");
        assert_eq!(centres[7], pos2(100.0, 150.0), "west is the middle of the left edge");
        assert_eq!(grip_at(area, pos2(101.0, 99.0)), Some(Grip::Nw), "a press at a corner takes it");
        assert_eq!(grip_at(area, pos2(200.0, 101.0)), Some(Grip::N), "a press at an edge midpoint takes it");
        assert_eq!(grip_at(area, pos2(200.0, 150.0)), None, "a press in the middle of the area takes no grip");
    }

    /// A press on a grip, a drag and a release, each on the tool instance its own pass builds, resize the kept area
    /// and copy the new rectangle. This is the bug the app shipped: the gesture and the area were kept in the tool, so
    /// the release read the rectangle from before the drag.
    fn grip_drag_across_passes(scale: f32) {
        use craft::pages::ui::PlacedPage;
        let placed = [PlacedPage::new(
            0,
            Rect::from_min_max(pos2(100.0, 50.0), pos2(100.0 + 612.0 * scale, 50.0 + 792.0 * scale)),
            scale as f64,
            (0.0, 792.0),
        )];
        let size = |_: usize| (612.0, 792.0);
        let mut drag = PageBoxDrag::default();
        let mut area: Option<(usize, [f32; 4])> = Some((0, [100.0, 100.0, 340.0, 180.0]));
        let mut gesture: Option<AreaGesture> = None;
        // The south-east grip of that area, on screen, and a point further out, at this zoom.
        let on_screen = |x: f32, y: f32| pos2(100.0 + x * scale, 50.0 + y * scale);
        let grip = on_screen(340.0, 180.0);
        let out = on_screen(400.0, 230.0);

        let claimed = {
            let mut tool = SnapshotTool::new(&mut drag, &placed, 0, size, &mut area, &mut gesture);
            tool.press_at(grip)
        };
        assert!(claimed, "a press on the south-east grip belongs to the kept area");
        assert!(matches!(gesture, Some(AreaGesture::Resize { grip: Grip::Se, .. })), "and it takes that grip");
        {
            let mut tool = SnapshotTool::new(&mut drag, &placed, 0, size, &mut area, &mut gesture);
            tool.drag_to(out);
        }
        let dragged = area.expect("the area is still there");
        // Screen and page points round-trip through a scale, so the untouched corner comes back a hair off.
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(near(dragged.1[0], 100.0) && near(dragged.1[1], 100.0), "the corner opposite the grip stays put: {dragged:?}");
        assert!(dragged.1[2] > 340.0 && dragged.1[3] > 180.0, "the dragged corner follows the pointer out: {dragged:?}");
        let result = {
            let mut tool = SnapshotTool::new(&mut drag, &placed, 0, size, &mut area, &mut gesture);
            tool.release_at(out);
            tool.take_result()
        };
        assert_eq!(result, Some(dragged), "the release copies the rectangle the drag left, not the one before it");
        assert!(gesture.is_none(), "and the gesture is finished");
    }

    #[test]
    fn a_grip_drag_across_passes_resizes_and_copies_the_area() {
        grip_drag_across_passes(1.0);
    }

    /// The same walk at 200%: the pointer arrives in screen points and has to come back to page points at any zoom.
    #[test]
    fn a_grip_drag_at_two_hundred_percent_resizes_and_copies_the_area() {
        grip_drag_across_passes(2.0);
    }

    /// A click with Snapshot active, no rectangle drawn at all, copies the whole page: the one-click capture beside
    /// the draggable area.
    #[test]
    fn a_click_with_no_drag_copies_the_whole_page() {
        use craft::pages::ui::PlacedPage;
        let placed = [PlacedPage::new(0, Rect::from_min_max(pos2(100.0, 50.0), pos2(712.0, 842.0)), 1.0, (0.0, 792.0))];
        let size = |_: usize| (612.0, 792.0);
        let mut drag = PageBoxDrag::default();
        let mut area: Option<(usize, [f32; 4])> = None;
        let mut gesture: Option<AreaGesture> = None;
        let at = pos2(300.0, 400.0);
        let result = {
            let mut tool = SnapshotTool::new(&mut drag, &placed, 0, size, &mut area, &mut gesture);
            assert!(!tool.press_at(at), "a press on bare page is not the kept area's");
            // The tool's own press starts the rectangle after `press_at` declines it, as the canvas tool does.
            assert!(matches!(tool.start_rectangle(at), ToolAction::Claimed), "the page takes the press");
            tool.drag_to(at);
            tool.release_at(at);
            tool.take_result()
        };
        assert_eq!(result, Some((0, [0.0, 0.0, 612.0, 792.0])), "a click copies the whole page");
    }

    /// A grip dragged onto its opposite side stops at the minimum size instead of collapsing the area.
    #[test]
    fn a_grip_stops_at_the_minimum_size() {
        let start = Rect::from_min_max(pos2(100.0, 100.0), pos2(300.0, 200.0));
        let page = Rect::from_min_max(pos2(0.0, 0.0), pos2(595.0, 842.0));
        let collapsed = resized(Grip::E, start, pos2(20.0, 150.0), page);
        assert!((collapsed.width() - MIN_AREA).abs() < 0.01, "the east grip stops at the minimum width");
        assert_eq!(collapsed.min, start.min, "and leaves the other side where it was");
        let flattened = resized(Grip::S, start, pos2(200.0, 20.0), page);
        assert!((flattened.height() - MIN_AREA).abs() < 0.01, "the south grip stops at the minimum height");
        assert_eq!(flattened.min, start.min, "with the top where it was");
    }

    /// A press in the middle moves the area without changing its size, and the area stops at the paper's edge.
    #[test]
    fn a_press_in_the_middle_moves_the_area() {
        let start = Rect::from_min_max(pos2(100.0, 100.0), pos2(300.0, 200.0));
        let page = Rect::from_min_max(pos2(0.0, 0.0), pos2(595.0, 842.0));
        let shifted = moved(start, Vec2::new(40.0, 25.0), page);
        assert_eq!(shifted.size(), start.size(), "a move keeps the area's size");
        assert_eq!(shifted.min, pos2(140.0, 125.0), "the area follows the pointer");
        let past = moved(start, Vec2::new(-500.0, -500.0), page);
        assert_eq!(past.min, pos2(0.0, 0.0), "a move past the top left stops at it");
        assert_eq!(past.size(), start.size(), "and keeps its size");
        let far = moved(start, Vec2::new(5000.0, 5000.0), page);
        assert_eq!(far.max, pos2(595.0, 842.0), "a move past the bottom right stops at it too");
        assert_eq!(far.size(), start.size(), "with the size still kept");
    }

    /// A corner moves both of its sides and an edge midpoint only one, and the area never leaves the page.
    #[test]
    fn a_dragged_grip_resizes_the_area_inside_the_page() {
        let start = Rect::from_min_max(pos2(100.0, 100.0), pos2(300.0, 200.0));
        let page = Rect::from_min_max(pos2(0.0, 0.0), pos2(595.0, 842.0));
        let south_east = resized(Grip::Se, start, pos2(400.0, 260.0), page);
        assert_eq!((south_east.min, south_east.max), (start.min, pos2(400.0, 260.0)), "a corner moves its own two sides");
        let west = resized(Grip::W, start, pos2(40.0, 500.0), page);
        assert_eq!((west.min, west.max), (pos2(40.0, 100.0), start.max), "an edge moves one side and ignores the other axis");
        let past = resized(Grip::Nw, start, pos2(-50.0, -50.0), page);
        assert_eq!(past.min, pos2(0.0, 0.0), "a grip dragged past the paper stops at its edge");
        let crossed = resized(Grip::E, start, pos2(20.0, 150.0), page);
        assert!(crossed.min.x <= crossed.max.x, "a grip dragged past its opposite side leaves a rectangle, not an inside-out one");
    }
}
