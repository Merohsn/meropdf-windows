//! The ribbon: PDF-XChange's interface over the commands this app already has.
//!
//! Eleven tabs, each a row of named groups. A button is a command the engine's registry already
//! knows, drawn icon over label; the label, enabled state and activation are the command's own, so
//! the ribbon can never offer something the menus do not. A group the window no longer has room for
//! collapses to one button that opens the group's commands in a flyout, from the right.

/// One button: the command it runs, the icon it shows, and how it stands in its group.
pub(crate) struct Item {
    pub id: &'static str,
    pub icon: &'static str,
    /// A small row in a column of three, rather than a large button.
    pub small: bool,
    /// Further commands the button opens under it (Add, Update, Remove): empty for a plain button.
    pub menu: &'static [&'static str],
}

/// One named group of buttons.
pub(crate) struct Group {
    pub name: &'static str,
    pub items: &'static [Item],
    /// Icons alone, no labels under them: the reference draws its editing row that way, and eleven labelled buttons
    /// would be as wide as the window.
    pub icon_only: bool,
}

/// One tab.
pub(crate) struct Tab {
    pub name: &'static str,
    pub groups: &'static [Group],
}

/// The tabs, left to right, as the references draw them: the ones he sent, and no others.
pub(crate) static TABS: &[Tab] = &[
    Tab {
        name: "Home",
        groups: &[
            // The editing row he sent, as its own group before Clipboard and View: the same commands the tool rail
            // carries, so the ribbon and the rail can never disagree. Each tool with a triangle opens its picker.
            Group {
                name: "Tools",
                icon_only: true,
                items: &[
                    Item { id: "view.select_tool", icon: "mouse_pointer_2", small: false, menu: &[] },
                    Item { id: "view.hand_tool", icon: "hand", small: false, menu: &[] },
                    Item { id: "page.crop", icon: "crop", small: false, menu: &[] },
                    Item { id: "edit.undo", icon: "undo", small: true, menu: &[] },
                    Item { id: "edit.redo", icon: "redo", small: true, menu: &[] },
                    Item { id: "edit.edit_text", icon: "text-cursor-input", small: true, menu: &[] },
                    // Markup: the text marks, the freehand marks, the shapes and the notes, each with its own picker.
                    Item {
                        id: "comment.highlight",
                        icon: "highlighter",
                        small: false,
                        menu: &["comment.underline", "comment.strikeout", "comment.squiggly"],
                    },
                    Item { id: "comment.ink", icon: "pencil", small: false, menu: &["comment.freehand_highlight"] },
                    Item { id: "comment.square", icon: "square", small: false, menu: &["comment.circle", "comment.line", "comment.arrow"] },
                    Item { id: "comment.note", icon: "sticky-note", small: false, menu: &["comment.freetext"] },
                    Item { id: "app.preferences", icon: "settings", small: true, menu: &[] },
                    Item { id: "view.palette", icon: "list", small: true, menu: &[] },
                    Item { id: "edit.find", icon: "search", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Clipboard",
                icon_only: false,
                items: &[
                    Item { id: "edit.copy", icon: "copy", small: false, menu: &[] },
                    Item { id: "page.paste", icon: "clipboard-paste", small: false, menu: &[] },
                    Item { id: "edit.snapshot", icon: "camera", small: false, menu: &[] },
                    // One click copies the page whole, beside the Snapshot tool that copies a dragged area.
                    Item { id: "edit.snapshot_page", icon: "camera", small: false, menu: &[] },
                    Item { id: "page.cut", icon: "scissors", small: true, menu: &[] },
                ],
            },
            Group {
                name: "View",
                icon_only: false,
                items: &[
                    Item { id: "view.zoom.in", icon: "zoom_in", small: false, menu: &[] },
                    Item { id: "view.zoom.out", icon: "minus", small: false, menu: &[] },
                    Item { id: "view.zoom.actual_size", icon: "maximize", small: true, menu: &[] },
                    Item { id: "view.zoom.fit_width", icon: "columns-2", small: true, menu: &[] },
                    Item { id: "view.fit_visible", icon: "eye_off", small: true, menu: &[] },
                    Item { id: "view.rotate.ccw", icon: "rotate_ccw", small: true, menu: &[] },
                    Item { id: "view.rotate.cw", icon: "rotate_cw", small: true, menu: &[] },
                    Item { id: "view.layout.single", icon: "square", small: true, menu: &[] },
                    Item { id: "view.layout.two_up", icon: "columns-2", small: true, menu: &[] },
                    Item { id: "view.continuous", icon: "layers", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Objects",
                icon_only: false,
                items: &[
                    Item { id: "edit.edit_text", icon: "text-cursor-input", small: false, menu: &[] },
                    Item { id: "edit.text", icon: "type", small: false, menu: &[] },
                    Item { id: "edit.image", icon: "image", small: true, menu: &[] },
                    Item { id: "edit.attach", icon: "paperclip", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Comment",
                icon_only: false,
                items: &[
                    Item { id: "comment.freetext", icon: "text-cursor-input", small: false, menu: &[] },
                    Item { id: "comment.note", icon: "sticky-note", small: false, menu: &[] },
                    Item { id: "comment.highlight", icon: "highlighter", small: true, menu: &[] },
                    Item { id: "comment.underline", icon: "text_underline", small: true, menu: &[] },
                    Item { id: "comment.arrow", icon: "move-right", small: true, menu: &[] },
                    Item { id: "comment.square", icon: "rectangle", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Stamp",
                icon_only: false,
                items: &[Item { id: "comment.stamp", icon: "stamp", small: false, menu: &[] }],
            },
            Group {
                name: "Links",
                icon_only: false,
                items: &[
                    Item { id: "edit.link", icon: "paperclip", small: false, menu: &[] },
                    Item { id: "edit.links_from_urls", icon: "file-symlink", small: true, menu: &[] },
                    Item { id: "edit.remove_links", icon: "trash-2", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Protect",
                icon_only: false,
                items: &[Item { id: "sign.digital", icon: "signature", small: false, menu: &[] }],
            },
        ],
    },
    Tab {
        name: "View",
        groups: &[
            Group {
                name: "Tools",
                icon_only: false,
                items: &[
                    Item { id: "view.hand_tool", icon: "hand", small: false, menu: &[] },
                    Item { id: "view.select_tool", icon: "mouse_pointer_2", small: false, menu: &[] },
                    Item { id: "view.palette", icon: "list", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Go To",
                icon_only: false,
                items: &[
                    Item { id: "view.previous_view", icon: "move-horizontal", small: false, menu: &[] },
                    Item { id: "view.next_view", icon: "move-right", small: false, menu: &[] },
                    Item { id: "view.focus_page_input", icon: "file-search", small: false, menu: &[] },
                    Item { id: "view.first_page", icon: "move-horizontal", small: true, menu: &[] },
                    Item { id: "view.previous_page", icon: "move-horizontal", small: true, menu: &[] },
                    Item { id: "view.next_page", icon: "move-right", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Actual Size",
                icon_only: false,
                items: &[Item { id: "view.zoom.actual_size", icon: "maximize", small: false, menu: &[] }],
            },
            Group {
                name: "Zoom",
                icon_only: false,
                items: &[
                    Item { id: "view.zoom.in", icon: "zoom_in", small: false, menu: &[] },
                    Item { id: "view.zoom.out", icon: "minus", small: false, menu: &[] },
                    Item { id: "view.zoom.fit_width", icon: "columns-2", small: true, menu: &[] },
                    Item { id: "view.zoom.page_level", icon: "maximize", small: true, menu: &[] },
                    Item { id: "view.marquee_zoom", icon: "search", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Rotate View",
                icon_only: false,
                items: &[
                    Item { id: "view.rotate.cw", icon: "rotate_cw", small: false, menu: &[] },
                    Item { id: "view.rotate.ccw", icon: "rotate_ccw", small: false, menu: &[] },
                ],
            },
            Group {
                name: "Page Display",
                icon_only: false,
                items: &[
                    Item { id: "view.rulers", icon: "ruler", small: true, menu: &[] },
                    Item { id: "view.layout.single", icon: "square", small: true, menu: &[] },
                    Item { id: "view.layout.two_up", icon: "columns-2", small: true, menu: &[] },
                    Item { id: "view.continuous", icon: "layers", small: true, menu: &[] },
                    Item { id: "view.page_gaps", icon: "swap_vertical", small: true, menu: &[] },
                    Item { id: "view.layout.cover", icon: "book-open", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Split",
                icon_only: false,
                items: &[Item { id: "view.split", icon: "layout_grid", small: false, menu: &[] }],
            },
            Group {
                name: "Window",
                icon_only: false,
                items: &[
                    Item { id: "view.previous_tab", icon: "move-horizontal", small: true, menu: &[] },
                    Item { id: "view.next_tab", icon: "move-right", small: true, menu: &[] },
                    Item { id: "view.side_panel", icon: "columns-2", small: true, menu: &[] },
                    Item { id: "view.tools_pane", icon: "list", small: true, menu: &[] },
                    Item { id: "view.theme", icon: "settings", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Reading",
                icon_only: false,
                items: &[
                    Item { id: "view.read_mode", icon: "book-open", small: false, menu: &[] },
                    Item { id: "view.full_screen", icon: "maximize", small: true, menu: &[] },
                ],
            },
        ],
    },
    Tab {
        name: "Comment",
        groups: &[
            Group {
                name: "Tools",
                icon_only: false,
                items: &[
                    Item { id: "view.hand_tool", icon: "hand", small: false, menu: &[] },
                    Item { id: "view.select_tool", icon: "mouse_pointer_2", small: false, menu: &[] },
                    Item { id: "view.palette", icon: "list", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Text Markup",
                icon_only: false,
                items: &[
                    Item { id: "comment.freetext", icon: "text-cursor-input", small: false, menu: &[] },
                    Item { id: "comment.callout", icon: "message-square-quote", small: false, menu: &[] },
                    Item { id: "comment.note", icon: "sticky-note", small: false, menu: &[] },
                    Item { id: "comment.attach", icon: "paperclip", small: false, menu: &[] },
                    Item { id: "comment.highlight", icon: "highlighter", small: true, menu: &[] },
                    Item { id: "comment.underline", icon: "text_underline", small: true, menu: &[] },
                    Item { id: "comment.strikeout", icon: "text_strikethrough", small: true, menu: &[] },
                    Item { id: "comment.freehand_highlight", icon: "pencil", small: true, menu: &[] },
                    Item { id: "comment.caret", icon: "text-select", small: true, menu: &[] },
                    Item { id: "comment.replace", icon: "replace", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Drawing",
                icon_only: false,
                items: &[
                    Item { id: "comment.arrow", icon: "move-right", small: false, menu: &[] },
                    Item { id: "comment.line", icon: "spline", small: false, menu: &[] },
                    Item { id: "comment.ink", icon: "pencil", small: false, menu: &[] },
                    Item { id: "comment.eraser", icon: "trash-2", small: false, menu: &[] },
                    Item { id: "comment.square", icon: "rectangle", small: true, menu: &[] },
                    Item { id: "comment.circle", icon: "circle", small: true, menu: &[] },
                    Item { id: "comment.polygon", icon: "square", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Stamp",
                icon_only: false,
                items: &[Item { id: "comment.stamp", icon: "stamp", small: false, menu: &[] }],
            },
            Group {
                name: "Manage Comments",
                icon_only: false,
                items: &[
                    Item { id: "comment.summarize", icon: "message-square-quote", small: false, menu: &[] },
                    Item { id: "comment.list", icon: "list", small: false, menu: &[] },
                    Item { id: "comment.import", icon: "file-input", small: true, menu: &[] },
                    Item { id: "comment.flatten", icon: "layers", small: true, menu: &[] },
                    Item { id: "comment.export", icon: "file-output", small: true, menu: &[] },
                    Item { id: "comment.hide_all", icon: "eye_off", small: true, menu: &[] },
                ],
            },
        ],
    },
    Tab {
        name: "Organize",
        groups: &[
            Group {
                name: "Tools",
                icon_only: false,
                items: &[
                    Item { id: "view.hand_tool", icon: "hand", small: false, menu: &[] },
                    Item { id: "view.select_tool", icon: "mouse_pointer_2", small: false, menu: &[] },
                    Item { id: "view.palette", icon: "list", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Pages",
                icon_only: false,
                items: &[
                    Item { id: "page.insert_blank", icon: "file-plus-2", small: false, menu: &[] },
                    Item { id: "page.delete", icon: "trash-2", small: false, menu: &[] },
                    Item { id: "page.extract", icon: "file-output", small: false, menu: &[] },
                    Item { id: "page.organize", icon: "layout_grid", small: false, menu: &[] },
                    Item { id: "page.combine", icon: "files", small: true, menu: &[] },
                    Item { id: "page.split", icon: "scissors", small: true, menu: &[] },
                    Item { id: "page.duplicate", icon: "copy", small: true, menu: &[] },
                    Item { id: "page.replace", icon: "replace", small: true, menu: &[] },
                    Item { id: "page.reverse", icon: "swap_vertical", small: true, menu: &[] },
                    Item { id: "page.insert", icon: "file-input", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Transform Pages",
                icon_only: false,
                items: &[
                    Item { id: "page.rotate_dialog", icon: "rotate_cw", small: false, menu: &[] },
                    Item { id: "page.crop", icon: "square", small: false, menu: &[] },
                    Item { id: "page.scale", icon: "maximize", small: false, menu: &[] },
                    Item { id: "page.boxes", icon: "columns-2", small: false, menu: &[] },
                ],
            },
            Group {
                name: "Page Marks",
                icon_only: false,
                items: &[
                    Item { id: "edit.watermark", icon: "stamp", small: false, menu: &["edit.watermark.update", "edit.watermark.remove"] },
                    Item { id: "edit.background", icon: "image", small: false, menu: &["edit.background.update", "edit.background.remove"] },
                    Item { id: "edit.header_footer", icon: "layers", small: false, menu: &["edit.header_footer.update", "edit.header_footer.remove"] },
                    Item { id: "edit.bates", icon: "list", small: false, menu: &[] },
                    Item { id: "page.number", icon: "hash", small: false, menu: &[] },
                ],
            },
        ],
    },
    Tab {
        name: "Convert",
        groups: &[
            Group {
                name: "Create",
                icon_only: false,
                items: &[
                    Item { id: "optimize.reduce", icon: "file-down", small: false, menu: &[] },
                    Item { id: "optimize.advanced", icon: "settings-2", small: true, menu: &[] },
                    Item { id: "export.all_images", icon: "image", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Modify",
                icon_only: false,
                items: &[
                    Item { id: "export.docx", icon: "file-text", small: false, menu: &[] },
                    Item { id: "export.pptx", icon: "presentation", small: false, menu: &[] },
                    Item { id: "export.rtf", icon: "file-text", small: true, menu: &[] },
                    Item { id: "export.html", icon: "file-symlink", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Export",
                icon_only: false,
                items: &[
                    Item { id: "export.image", icon: "image", small: false, menu: &[] },
                    Item { id: "export.text", icon: "type", small: false, menu: &[] },
                ],
            },
            Group {
                name: "OCR",
                icon_only: false,
                items: &[
                    Item { id: "ocr.recognize", icon: "scan-text", small: false, menu: &[] },
                    Item { id: "ocr.enhance", icon: "sparkles", small: true, menu: &[] },
                    Item { id: "ocr.recognize_batch", icon: "files", small: true, menu: &[] },
                    Item { id: "ocr.correct", icon: "text-select", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Enhance Pages",
                icon_only: false,
                items: &[
                    Item { id: "actions.optimize_scans", icon: "scan", small: false, menu: &[] },
                    Item { id: "ocr.enhance_camera", icon: "image", small: true, menu: &[] },
                ],
            },
            Group {
                name: "Convert Colors",
                icon_only: false,
                items: &[
                    Item { id: "prepress.convert_colors", icon: "settings-2", small: false, menu: &[] },
                    Item { id: "prepress.marks", icon: "shield-check", small: true, menu: &[] },
                ],
            },
        ],
    },
];

use craft::behavior::IconId;
use craft::keymap::mnemonic::literal;
use craft::keymap::CommandRef;
use craft::ui::buttons::{Arrangement, Button, IconButton};
use craft::ui::contract::{Entry, LeastWidth, Show as _, Trigger};
use craft::ui::menu::Menu;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::Label;

use crate::PdfCraftApp;

/// The least width a large button keeps: its icon over its label, as the reference draws them.
const BUTTON: f32 = 46.0;
/// The least width a column of three small rows keeps: the icon beside its label.
const SMALL_COLUMN: f32 = 92.0;
/// What a group adds around its buttons.
const GROUP_PAD: f32 = 10.0;
/// What the rule between two groups takes.
const SEPARATOR: f32 = 9.0;
/// How wide one icon-only button is in a group drawn as a row of icons.
const ICON: f32 = 28.0;
/// How wide a collapsed group's button is, before its name is measured.
const COLLAPSED: f32 = 22.0;
/// The size a group's name is drawn at under its buttons, and the size the fold arithmetic measures labels at.
const CAPTION_TEXT: f32 = 9.5;
/// The size the tab strip draws its tabs at.
const TAB_TEXT: f32 = 12.0;

/// Where the ribbon keeps the tab it shows between passes.
fn tab_memory() -> egui::Id {
    egui::Id::new("ribbon-tab")
}

/// The tab the ribbon shows, remembered across passes.
fn shown_tab(ui: &egui::Ui) -> usize {
    ui.data(|d| d.get_temp::<usize>(tab_memory())).unwrap_or(0).min(TABS.len() - 1)
}

/// `a` mixed towards `b` by `t`: how the ribbon tints its band, its rules and its captions with the window's accent
/// instead of drawing its buttons on grey.
fn mix(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round().clamp(0.0, 255.0) as u8;
    egui::Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// How wide `text` is drawn at `size`: the fold arithmetic measures the labels themselves, so a group is folded when
/// it would not fit rather than drawn past the window's edge.
fn text_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), egui::FontId::proportional(size), egui::Color32::BLACK).size().x
}

/// The label a button shows: the command's own, or the short name the ribbon gives a command the engine does not name.
fn item_label(item: &Item) -> String {
    plain_label(item.id).map_or_else(|| command_label(item.id), str::to_owned)
}

/// How wide a large button is: its least width, or its longest word plus the room a label needs if that is wider. The
/// label wraps to two lines, so its longest word is what sets the button's width.
fn button_width(ui: &egui::Ui, item: &Item) -> f32 {
    let longest = item_label(item).split_whitespace().map(|word| text_width(ui, word, CAPTION_TEXT)).fold(0.0, f32::max);
    (BUTTON - 4.0).max(longest + 10.0)
}

/// How wide a small row is: its icon, its label on one line, and the room between them.
fn small_width(ui: &egui::Ui, item: &Item) -> f32 {
    text_width(ui, &item_label(item), CAPTION_TEXT) + 24.0
}

/// How wide a column of up to three small rows is: its least width, or its widest row.
fn column_width(ui: &egui::Ui, run: &[&Item]) -> f32 {
    run.iter().map(|item| small_width(ui, item)).fold(SMALL_COLUMN, f32::max)
}

/// How wide a group is when its buttons are drawn in one row, measured from its labels rather than counted from its
/// buttons: a group whose labels are long is wider than its columns.
fn natural_width(ui: &egui::Ui, group: &Group) -> f32 {
    if group.icon_only {
        // A tool with variants carries its triangle beside the icon.
        let triangles = group.items.iter().filter(|item| !item.menu.is_empty()).count() as f32;
        return group.items.len() as f32 * ICON + triangles * 9.0 + GROUP_PAD;
    }
    let mut columns = 0.0;
    let mut run: Vec<&Item> = Vec::new();
    for item in group.items {
        if item.small {
            run.push(item);
            if run.len() == 3 {
                columns += column_width(ui, &run);
                run.clear();
            }
        } else {
            if !run.is_empty() {
                columns += column_width(ui, &run);
                run.clear();
            }
            columns += button_width(ui, item);
        }
    }
    if !run.is_empty() {
        columns += column_width(ui, &run);
    }
    columns + GROUP_PAD
}

/// How wide a group's folded button is: its name, its chevron and the room around them.
fn folded_width(ui: &egui::Ui, group: &Group) -> f32 {
    COLLAPSED + text_width(ui, &format!("{} \u{25be}", group.name), CAPTION_TEXT) + 16.0
}

/// How many groups the row opens, left to right: the most that fit with one folded button for every group after them,
/// so nothing is ever drawn past the window's edge.
fn fit_count(widths: &[f32], folded: &[f32], room: f32) -> usize {
    let mut best = 0;
    for n in 0..=widths.len() {
        let open: f32 = widths[..n].iter().sum::<f32>() + SEPARATOR * n.saturating_sub(1) as f32;
        let shut: f32 = folded[n..].iter().sum::<f32>() + SEPARATOR * folded.len().saturating_sub(n) as f32;
        if open + shut <= room {
            best = n;
        } else if n > 0 {
            break;
        }
    }
    best
}

/// The ribbon: the tab strip, then the selected tab's groups, with the groups that no longer fit collapsed from the
/// right into one button each that opens the group's commands in a flyout.
///
/// The whole ribbon is laid out at its own height. A content-sized slot measures what it is given, and a bare row of
/// buttons followed by a caption line used to come back short of the caption, which was then painted under the slot's
/// edge and cut in half. The strip, the buttons and the caption now have room named here.
const STRIP: f32 = 30.0;
const RIBBON: f32 = 146.0;
/// The caption line under each open group.
const CAPTION: f32 = 16.0;

pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let mut at = shown_tab(ui);
    let full = egui::vec2(ui.available_width(), RIBBON);
    ui.allocate_ui_with_layout(full, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_size(full);
        ui.spacing_mut().item_spacing.y = 0.0;
        // The ribbon's own band, a tint of the window's accent rather than the plain surface, with a rule under it:
        // the colour carries the strip, its rules and its captions, and the buttons stay on their own surface.
        let accent = ui.visuals().selection.bg_fill;
        let band = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 46);
        let area = ui.max_rect();
        let band_rect = egui::Rect::from_min_size(area.min, egui::vec2(area.width(), RIBBON));
        ui.painter().rect_filled(band_rect, 0.0, band);
        ui.painter().hline(band_rect.x_range(), band_rect.bottom() - 0.5, egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 150)));
        ui.allocate_ui_with_layout(
            egui::vec2(full.x, STRIP),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                // File first, as the mock and the reference have it: a tab that opens the app's own File menu.
                file_tab(app, ui);
                for (n, tab) in TABS.iter().enumerate() {
                    let text = egui::RichText::new(tab.name).size(TAB_TEXT);
                    // The open tab in the app's red with its rule under it; the others in the window's own text colour,
                    // so they read as tabs and not as a grey run of labels.
                    let text = if n == at {
                        text.color(ui.visuals().selection.bg_fill).strong()
                    } else {
                        text.color(ui.visuals().text_color())
                    };
                    let out = ui.add(egui::Button::new(text).frame(false).min_size(egui::vec2(0.0, STRIP)));
                    if out.clicked() {
                        at = n;
                    }
                    if n == at {
                        let rect = out.rect;
                        ui.painter().rect_filled(
                            egui::Rect::from_min_max(
                                egui::pos2(rect.left() + 2.0, rect.bottom() - 3.0),
                                egui::pos2(rect.right() - 2.0, rect.bottom() - 1.0),
                            ),
                            1.0,
                            ui.visuals().selection.bg_fill,
                        );
                    }
                }
            },
        );
        ui.data_mut(|d| d.insert_temp(tab_memory(), at));

        let room = full.x;
        let groups = TABS[at].groups;
        // The groups that fit open, left to right; the rest fold into one button each that opens their commands in a
        // flyout. The widths come from the labels themselves, so a group that would not fit folds instead of being
        // drawn past the window's edge, which is what a width counted from the buttons did.
        let widths: Vec<f32> = groups.iter().map(|group| natural_width(ui, group)).collect();
        let folded: Vec<f32> = groups.iter().map(|group| folded_width(ui, group)).collect();
        let fit = fit_count(&widths, &folded, room);
        ui.allocate_ui_with_layout(
            egui::vec2(room, RIBBON - STRIP),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (n, group) in groups.iter().enumerate() {
                    if n > 0 {
                        // A rule in the accent rather than the plain separator, so the groups read as columns.
                        let x = ui.cursor().min.x + SEPARATOR / 2.0;
                        let top = ui.max_rect().top() + 4.0;
                        let bottom = ui.max_rect().bottom() - 2.0;
                        ui.painter().vline(x, top..=bottom, egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 120)));
                        ui.add_space(SEPARATOR);
                    }
                    if n < fit {
                        open_group(app, ui, group);
                    } else {
                        collapsed_group(app, ui, group);
                    }
                }
            },
        );
    });
}

/// The File tab: not a page of buttons but the app's own File menu, opened from the tab itself, which is the shape
/// the mock draws. Nothing is duplicated: the entries are the commands the engine already files under the File menu,
/// with their own labels, their own shortcuts and their own enabled state.
fn file_tab(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let label = egui::RichText::new("File").size(13.0).color(ui.visuals().text_color());
    let opener = ui.add(egui::Button::new(label).frame(false).min_size(egui::vec2(0.0, STRIP)));
    let entries: Vec<Entry<&'static str>> = pdfcraft_engine::commands::menu("File")
        .map(|spec| {
            Entry::new(
                spec.id,
                Label::from(literal(&crate::i18n::menu_label(spec.id, spec.label))),
            )
            .enabled(app.command_enabled(spec))
        })
        .collect();
    let picked = Menu::new("File".to_string()).opened_by(&opener, Trigger::Click).pick(ui, &entries).picked;
    if let Some(id) = picked {
        app.run_command(ui.ctx(), id);
    }
}

/// One group, drawn in full: its buttons in a row, its name under them.
fn open_group(app: &mut PdfCraftApp, ui: &mut egui::Ui, group: &'static Group) {
    if group.icon_only {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for item in group.items {
                    tool_icon(app, ui, item);
                }
            });
            ui.label(egui::RichText::new(group.name).size(CAPTION_TEXT).color(mix(ui.visuals().weak_text_color(), ui.visuals().selection.bg_fill, 0.85)));
        });
        return;
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let mut run: Vec<&'static Item> = Vec::new();
            for item in group.items {
                if item.small {
                    run.push(item);
                    if run.len() == 3 {
                        small_column(app, ui, &run);
                        run.clear();
                    }
                } else {
                    small_column(app, ui, &run);
                    run.clear();
                    large_button(app, ui, item);
                }
            }
            small_column(app, ui, &run);
        });
        ui.label(egui::RichText::new(group.name).size(CAPTION_TEXT).color(mix(ui.visuals().weak_text_color(), ui.visuals().selection.bg_fill, 0.85)));
    });
}

/// A column of up to three small rows, the icon beside its label, as the reference draws the
/// secondary commands of a group.
fn small_column(app: &mut PdfCraftApp, ui: &mut egui::Ui, items: &[&'static Item]) {
    if items.is_empty() {
        return;
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for item in items {
            if let Some(label) = plain_label(item.id) {
                let face = Button::new(literal(label)).icon(IconSpec::svg(IconId::new(item.icon))).arrangement(Arrangement::Inline);
                if face.show(ui).clicked() {
                    app.run_command(ui.ctx(), item.id);
                }
            } else if item.menu.is_empty() {
                Button::command(item.id).icon(IconSpec::svg(IconId::new(item.icon))).arrangement(Arrangement::Inline).show(ui);
            } else {
                menu_button(app, ui, item, Arrangement::Inline);
            }
        }
    });
}

/// One tool of an icon-only group: the icon alone, its name in the tooltip, and the picker under it where the tool has
/// variants. Every id in such a group is a registry command, so the button is bound to it.
fn tool_icon(app: &mut PdfCraftApp, ui: &mut egui::Ui, item: &'static Item) {
    let icon = IconSpec::svg(IconId::new(item.icon));
    if item.menu.is_empty() {
        IconButton::command(icon, CommandRef::new(item.id)).show(ui);
        return;
    }
    let label = item_label(item);
    // The icon runs the tool; the triangle beside it opens the picker of its variants.
    IconButton::command(icon, CommandRef::new(item.id)).show(ui);
    let opener = ui.add(
        egui::Button::new(egui::RichText::new("\u{25be}").size(7.0))
            .frame(false)
            .min_size(egui::vec2(9.0, 9.0)),
    );
    let mut ids: Vec<&'static str> = vec![item.id];
    ids.extend(item.menu.iter().copied());
    let entries: Vec<Entry<usize>> = ids
        .iter()
        .enumerate()
        .filter_map(|(n, id)| {
            let spec = pdfcraft_engine::commands::command(id)?;
            Some(Entry::new(n, Label::from(literal(&crate::i18n::menu_label(spec.id, spec.label)))).enabled(app.command_enabled(spec)))
        })
        .collect();
    let picked = Menu::new(label).opened_by(&opener, Trigger::Click).pick(ui, &entries).picked;
    if let Some(n) = picked
        && let Some(id) = ids.get(n).copied()
    {
        app.run_command(ui.ctx(), id);
    }
}

/// A large button, or one that opens the rest of its commands under it.
fn large_button(app: &mut PdfCraftApp, ui: &mut egui::Ui, item: &'static Item) {
    if item.menu.is_empty() {
        button(app, ui, item);
    } else {
        menu_button(app, ui, item, Arrangement::Stacked);
    }
}

/// A button named for its command, opening the rest of the item's commands under itself: the
/// reference's Watermarks, which opens Add, Update and Remove.
fn menu_button(app: &mut PdfCraftApp, ui: &mut egui::Ui, item: &'static Item, arrangement: Arrangement) {
    let label = item_label(item);
    let face = Button::new(format!("{label} \u{25be}")).icon(IconSpec::svg(IconId::new(item.icon))).arrangement(arrangement);
    let opener = face.show(ui);
    let mut ids: Vec<&'static str> = vec![item.id];
    ids.extend(item.menu.iter().copied());
    let entries: Vec<Entry<usize>> = ids
        .iter()
        .enumerate()
        .filter_map(|(n, id)| {
            let spec = pdfcraft_engine::commands::command(id)?;
            Some(Entry::new(n, Label::from(literal(&crate::i18n::menu_label(spec.id, spec.label)))).enabled(app.command_enabled(spec)))
        })
        .collect();
    let picked = Menu::new(label).opened_by(&opener, Trigger::Click).pick(ui, &entries).picked;
    if let Some(n) = picked
        && let Some(id) = ids.get(n).copied()
    {
        app.run_command(ui.ctx(), id);
    }
}

/// The command's label in the window's language, as the menus write it.
fn command_label(id: &str) -> String {
    match pdfcraft_engine::commands::command(id) {
        Some(spec) => crate::i18n::menu_label(spec.id, spec.label),
        None => id.to_owned(),
    }
}

/// One button: the command's icon over the command's own label, bound to the command so its enabled state and its
/// action are the engine's, not the ribbon's.
fn button(app: &mut PdfCraftApp, ui: &mut egui::Ui, item: &'static Item) {
    // The clipboard commands are the framework's, not the engine's, so they carry no label of ours to show:
    // they are named here and run on the click.
    if let Some(label) = plain_label(item.id) {
        let face = Button::new(literal(label)).icon(IconSpec::svg(IconId::new(item.icon))).arrangement(Arrangement::Stacked).least_width(LeastWidth::Points((BUTTON - 4.0) as u16));
        if face.show(ui).clicked() {
            app.run_command(ui.ctx(), item.id);
        }
        return;
    }
    Button::command(item.id)
        .icon(IconSpec::svg(IconId::new(item.icon)))
        .arrangement(Arrangement::Stacked)
        .least_width(LeastWidth::Points((BUTTON - 4.0) as u16))
        .show(ui);
}

/// The name of a command the engine's registry does not name: the framework's clipboard commands.
fn plain_label(id: &str) -> Option<&'static str> {
    match id {
        "edit.copy" => Some("Copy"),
        "edit.paste" => Some("Paste"),
        "edit.cut" => Some("Cut"),
        // The reference names these short, and a small row is as wide as its words: the engine's own names
        // ("Rotate view counterclockwise") would make one row as wide as a whole group.
        "view.rotate.cw" => Some("Rotate right"),
        "view.rotate.ccw" => Some("Rotate left"),
        "view.side_panel" => Some("Side panel"),
        "view.tools_pane" => Some("Tools panel"),
        "view.theme" => Some("Theme"),
        "edit.snapshot_page" => Some("Snapshot page"),
        // The editing row's short names: a tool's own name ("Draw a rectangle") would make the group as wide as the
        // window, and the picker under it carries the long name anyway.
        "comment.highlight" => Some("Highlight"),
        "comment.ink" => Some("Draw"),
        "comment.square" => Some("Shape"),
        "comment.note" => Some("Note"),
        "edit.edit_text" => Some("Edit text"),
        "edit.undo" => Some("Undo"),
        "edit.redo" => Some("Redo"),
        _ => None,
    }
}

/// A group the row had no room for: one button carrying the group's name, which opens the group's commands under it.
fn collapsed_group(app: &mut PdfCraftApp, ui: &mut egui::Ui, group: &'static Group) {
    let label = format!("{} \u{25be}", group.name);
    let width = COLLAPSED
        + ui.painter().layout_no_wrap(label.clone(), egui::FontId::proportional(CAPTION_TEXT), egui::Color32::BLACK).size().x;
    // Centred in the button row, so a collapsed group sits level with the open groups' buttons instead of riding
    // the top edge of the ribbon.
    let opener = ui
        .allocate_ui_with_layout(
            // Room for the label and its chevron: the box is a cap, so it has to be wider than the least width the
            // button asks for, or the label comes back truncated as "Ed...".
            egui::vec2(width + 28.0, RIBBON - STRIP - CAPTION),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| Button::new(label).least_width(LeastWidth::Points((width - 6.0) as u16)).show(ui),
        )
        .inner;
    let entries: Vec<Entry<usize>> = group
        .items
        .iter()
        .enumerate()
        .filter_map(|(n, item)| {
            let spec = pdfcraft_engine::commands::command(item.id)?;
            Some(Entry::new(n, Label::from(literal(&crate::i18n::menu_label(spec.id, spec.label)))).enabled(app.command_enabled(spec)))
        })
        .collect();
    let picked = Menu::new(group.name.to_string()).opened_by(&opener, Trigger::Click).pick(ui, &entries).picked;
    if let Some(n) = picked
        && let Some(item) = group.items.get(n)
    {
        app.run_command(ui.ctx(), item.id);
    }
}

#[cfg(test)]
mod fit_tests {
    use super::fit_count;

    #[test]
    fn every_group_opens_when_the_row_has_room() {
        assert_eq!(fit_count(&[100.0, 120.0], &[40.0, 40.0], 400.0), 2);
    }

    #[test]
    fn a_group_that_would_not_fit_folds_instead_of_being_clipped() {
        // 100 + 200 + 150 open needs 450 with its rules, and the row has 360: the last one folds.
        assert_eq!(fit_count(&[100.0, 200.0, 150.0], &[40.0, 40.0, 40.0], 360.0), 2);
    }

    #[test]
    fn even_the_first_group_folds_when_it_does_not_fit() {
        assert_eq!(fit_count(&[500.0, 100.0], &[40.0, 40.0], 100.0), 0);
    }
}
