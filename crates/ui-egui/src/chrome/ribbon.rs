//! The ribbon: PDF-XChange's interface over the commands this app already has.
//!
//! Eleven tabs, each a row of named groups. A button is a command the engine's registry already
//! knows, drawn icon over label; the label, enabled state and activation are the command's own, so
//! the ribbon can never offer something the menus do not. A group the window no longer has room for
//! collapses to one button that opens the group's commands in a flyout, from the right.

/// One button: the command it runs and the icon it shows.
pub(crate) struct Item {
    pub id: &'static str,
    pub icon: &'static str,
}

/// One named group of buttons.
pub(crate) struct Group {
    pub name: &'static str,
    pub items: &'static [Item],
}

/// One tab.
pub(crate) struct Tab {
    pub name: &'static str,
    pub groups: &'static [Group],
}

/// The tabs, left to right, exactly as the approved mock draws them.
pub(crate) static TABS: &[Tab] = &[
    Tab {
        name: "Home",
        groups: &[
            Group {
                name: "Tools",
                items: &[
                    Item { id: "view.select_tool", icon: "mouse_pointer_2" },
                    Item { id: "view.hand_tool", icon: "hand" },
                    Item { id: "edit.snapshot", icon: "camera" },
                ],
            },
            Group {
                name: "Clipboard",
                items: &[
                    Item { id: "edit.copy", icon: "copy" },
                    Item { id: "page.paste", icon: "clipboard-paste" },
                ],
            },
            Group {
                name: "File",
                items: &[
                    Item { id: "file.open", icon: "folder_open" },
                    Item { id: "file.save", icon: "save" },
                    Item { id: "file.save_as", icon: "save" },
                    Item { id: "print.dialog", icon: "printer" },
                ],
            },
            Group {
                name: "Edit",
                items: &[
                    Item { id: "edit.undo", icon: "undo" },
                    Item { id: "edit.redo", icon: "redo" },
                    Item { id: "edit.find", icon: "search" },
                    Item { id: "edit.replace", icon: "replace" },
                ],
            },
            Group {
                name: "Document",
                items: &[
                    Item { id: "file.properties", icon: "info" },
                    Item { id: "file.word_count", icon: "hash" },
                ],
            },
        ],
    },
    Tab {
        name: "View",
        groups: &[
            Group {
                name: "Page display",
                items: &[
                    Item { id: "view.layout.single", icon: "file-text" },
                    Item { id: "view.layout.two_up", icon: "columns-2" },
                    Item { id: "view.continuous", icon: "swap_vertical" },
                    Item { id: "view.page_gaps", icon: "swap_vertical" },
                ],
            },
            Group {
                name: "Zoom",
                items: &[
                    Item { id: "view.zoom.fit_width", icon: "move-horizontal" },
                    Item { id: "view.zoom.actual_size", icon: "scan" },
                    Item { id: "view.marquee_zoom", icon: "zoom_in" },
                ],
            },
            Group {
                name: "Rotate view",
                items: &[
                    Item { id: "view.rotate.cw", icon: "rotate_cw" },
                    Item { id: "view.rotate.ccw", icon: "rotate_ccw" },
                ],
            },
            Group {
                name: "Window",
                items: &[
                    Item { id: "view.split", icon: "columns-2" },
                    Item { id: "view.rulers", icon: "ruler" },
                ],
            },
            Group {
                name: "Screen",
                items: &[
                    Item { id: "view.full_screen", icon: "maximize" },
                    Item { id: "view.read_mode", icon: "book-open" },
                ],
            },
        ],
    },
    Tab {
        name: "Comment",
        groups: &[
            Group {
                name: "Notes",
                items: &[
                    Item { id: "comment.note", icon: "sticky-note" },
                    Item { id: "comment.freetext", icon: "type" },
                    Item { id: "comment.callout", icon: "message-square-quote" },
                ],
            },
            Group {
                name: "Text markup",
                items: &[
                    Item { id: "comment.highlight", icon: "highlighter" },
                    Item { id: "comment.underline", icon: "text_underline" },
                    Item { id: "comment.strikeout", icon: "text_strikethrough" },
                    Item { id: "comment.squiggly", icon: "spline" },
                ],
            },
            Group {
                name: "Drawing",
                items: &[
                    Item { id: "comment.ink", icon: "pencil" },
                    Item { id: "comment.line", icon: "minus" },
                    Item { id: "comment.square", icon: "square" },
                    Item { id: "comment.circle", icon: "circle" },
                    Item { id: "comment.arrow", icon: "move-right" },
                ],
            },
            Group {
                name: "Stamps",
                items: &[
                    Item { id: "comment.stamp", icon: "stamp" },
                    Item { id: "comment.attach", icon: "paperclip" },
                ],
            },
            Group {
                name: "Measure",
                items: &[
                    Item { id: "measure.distance", icon: "ruler" },
                    Item { id: "measure.perimeter", icon: "ruler" },
                    Item { id: "measure.area", icon: "ruler" },
                ],
            },
        ],
    },
    Tab {
        name: "Protect",
        groups: &[
            Group {
                name: "Security",
                items: &[
                    Item { id: "protect.password", icon: "lock" },
                    Item { id: "protect.remove", icon: "lock_open" },
                    Item { id: "protect.properties", icon: "shield-check" },
                ],
            },
            Group {
                name: "Redaction",
                items: &[
                    Item { id: "redact.mark", icon: "rectangle" },
                    Item { id: "redact.search", icon: "file-search" },
                    Item { id: "redact.apply", icon: "check" },
                    Item { id: "redact.properties", icon: "settings-2" },
                ],
            },
            Group {
                name: "Signatures",
                items: &[
                    Item { id: "sign.digital", icon: "signature" },
                    Item { id: "sign.validate", icon: "badge-check" },
                    Item { id: "sign.panel", icon: "signature" },
                ],
            },
            Group {
                name: "Standards",
                items: &[
                    Item { id: "standards.pdfa", icon: "file-check" },
                    Item { id: "protect.remove_hidden", icon: "eye_off" },
                ],
            },
        ],
    },
    Tab {
        name: "Form",
        groups: &[
            Group {
                name: "Fields",
                items: &[
                    Item { id: "form.fields", icon: "list" },
                    Item { id: "form.detect", icon: "scan" },
                    Item { id: "form.flatten", icon: "layers" },
                    Item { id: "form.prepare", icon: "text-cursor-input" },
                ],
            },
            Group {
                name: "Data",
                items: &[
                    Item { id: "form.import_data", icon: "file-input" },
                    Item { id: "form.export_data", icon: "file-output" },
                    Item { id: "form.merge_data", icon: "file-spreadsheet" },
                ],
            },
            Group {
                name: "Fill & Sign",
                items: &[
                    Item { id: "sign.fill.text", icon: "type" },
                    Item { id: "sign.fill.check", icon: "check" },
                    Item { id: "sign.fill.cross", icon: "close" },
                    Item { id: "sign.fill.signature", icon: "signature" },
                ],
            },
        ],
    },
    Tab {
        name: "Organize",
        groups: &[
            Group {
                name: "Pages",
                items: &[
                    Item { id: "page.copy", icon: "copy" },
                    Item { id: "page.cut", icon: "scissors" },
                    Item { id: "page.paste", icon: "clipboard-paste" },
                    Item { id: "page.rotate", icon: "rotate_cw" },
                    Item { id: "page.rotate_ccw", icon: "rotate_ccw" },
                    Item { id: "page.delete", icon: "trash-2" },
                ],
            },
            Group {
                name: "Insert",
                items: &[
                    Item { id: "page.insert", icon: "file-input" },
                    Item { id: "page.insert_blank", icon: "new_file" },
                    Item { id: "page.extract", icon: "file-output" },
                    Item { id: "page.split", icon: "scissors" },
                ],
            },
            Group {
                name: "Combine",
                items: &[
                    Item { id: "page.combine", icon: "files" },
                    Item { id: "page.organize", icon: "layout_grid" },
                ],
            },
            Group {
                name: "Optimize",
                items: &[
                    Item { id: "optimize.reduce", icon: "file-down" },
                    Item { id: "optimize.advanced", icon: "settings-2" },
                    Item { id: "optimize.audit", icon: "gauge" },
                ],
            },
        ],
    },
    Tab {
        name: "Convert",
        groups: &[
            Group {
                name: "Export",
                items: &[
                    Item { id: "export.image", icon: "image" },
                    Item { id: "export.text", icon: "type" },
                    Item { id: "export.docx", icon: "file-text" },
                    Item { id: "export.pptx", icon: "presentation" },
                    Item { id: "export.html", icon: "file-symlink" },
                ],
            },
            Group {
                name: "Recognise text",
                items: &[
                    Item { id: "ocr.recognize", icon: "scan-text" },
                    Item { id: "ocr.enhance", icon: "sparkles" },
                    Item { id: "ocr.correct", icon: "text-select" },
                ],
            },
            Group {
                name: "Create",
                items: &[
                    Item { id: "create.blank", icon: "file-plus-2" },
                    Item { id: "create.file", icon: "file-input" },
                    Item { id: "create.images", icon: "image" },
                    Item { id: "create.clipboard", icon: "copy-plus" },
                ],
            },
        ],
    },
    Tab {
        name: "Share",
        groups: &[
            Group {
                name: "Send",
                items: &[
                    Item { id: "file.save_as", icon: "save" },
                    Item { id: "export.image", icon: "image" },
                    Item { id: "print.dialog", icon: "printer" },
                ],
            },
        ],
    },
    Tab {
        name: "Review",
        groups: &[
            Group {
                name: "Compare",
                items: &[
                    Item { id: "doc.compare", icon: "git-compare" },
                ],
            },
            Group {
                name: "Accessibility",
                items: &[
                    Item { id: "a11y.check", icon: "accessibility" },
                    Item { id: "a11y.report", icon: "file-text" },
                    Item { id: "a11y.reading_options", icon: "book-open" },
                ],
            },
            Group {
                name: "Prepare",
                items: &[
                    Item { id: "actions.wizard", icon: "list-checks" },
                    Item { id: "actions.distribution", icon: "send" },
                ],
            },
        ],
    },
    Tab {
        name: "Bookmarks",
        groups: &[
            Group {
                name: "Bookmarks",
                items: &[
                    Item { id: "bookmark.add", icon: "bookmark-plus" },
                    Item { id: "bookmark.from_structure", icon: "list" },
                    Item { id: "bookmark.from_text_styles", icon: "list" },
                ],
            },
        ],
    },
    Tab {
        name: "Help",
        groups: &[
            Group {
                name: "Help",
                items: &[
                    Item { id: "help.shortcuts", icon: "circle-help" },
                    Item { id: "help.about", icon: "info" },
                    Item { id: "help.check_updates", icon: "cloud" },
                ],
            },
            Group {
                name: "App",
                items: &[
                    Item { id: "app.preferences", icon: "settings" },
                    Item { id: "tools.js_console", icon: "square-terminal" },
                ],
            },
        ],
    },
];

use craft::behavior::IconId;
use craft::keymap::mnemonic::literal;
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Entry, LeastWidth, Show as _, Trigger};
use craft::ui::menu::Menu;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::Label;

use crate::PdfCraftApp;

/// The width one button keeps, so a group's length is known before it is drawn.
const BUTTON: f32 = 78.0;
/// What a group adds around its buttons: the space either side of them.
const GROUP_PAD: f32 = 22.0;
/// The height of the button row inside a group.
const ROW_HEIGHT: f32 = 62.0;
/// The height of the tab strip above the groups.
const STRIP_HEIGHT: f32 = 30.0;

/// Where the ribbon keeps the tab it shows between passes.
fn tab_memory() -> egui::Id {
    egui::Id::new("ribbon-tab")
}

/// The tab the ribbon shows, remembered across passes.
fn shown_tab(ui: &egui::Ui) -> usize {
    ui.data(|d| d.get_temp::<usize>(tab_memory())).unwrap_or(0).min(TABS.len() - 1)
}

/// How wide a group is when its buttons are drawn in one row.
fn natural_width(group: &Group) -> f32 {
    group.items.len() as f32 * BUTTON + GROUP_PAD
}

/// The ribbon: the tab strip, then the selected tab's groups, with the groups that no longer fit collapsed from the
/// right into one button each that opens the group's commands in a flyout.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let mut at = shown_tab(ui);
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), STRIP_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (n, tab) in TABS.iter().enumerate() {
                let out = ui.add(egui::Button::new(egui::RichText::new(tab.name).size(12.5)).frame(false));
                if out.clicked() {
                    at = n;
                }
                if n == at {
                    // The open tab's own red rule, under its label.
                    let rect = out.rect;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_max(egui::pos2(rect.left() + 6.0, rect.bottom() - 2.0), egui::pos2(rect.right() - 6.0, rect.bottom())),
                        1.0,
                        ui.visuals().selection.bg_fill,
                    );
                }
            }
        },
    );
    ui.data_mut(|d| d.insert_temp(tab_memory(), at));

    let room = ui.available_width();
    let groups = TABS[at].groups;
    // The groups that fit, left to right; the first that does not takes the rest of the row with it.
    let mut fit = groups.len();
    let mut used = 0.0;
    for (n, group) in groups.iter().enumerate() {
        used += natural_width(group);
        if used > room {
            fit = n;
            break;
        }
    }
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ROW_HEIGHT + 20.0),
        egui::Layout::left_to_right(egui::Align::Min),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for group in &groups[..fit] {
                open_group(app, ui, group);
            }
            for group in &groups[fit..] {
                collapsed_group(app, ui, group);
            }
        },
    );
}

/// One group, drawn in full: its buttons in a row, its name under them, a rule at its right.
fn open_group(app: &mut PdfCraftApp, ui: &mut egui::Ui, group: &'static Group) {
    let width = natural_width(group);
    let start = ui.cursor().min;
    ui.allocate_ui_with_layout(egui::vec2(width, ROW_HEIGHT + 18.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        ui.horizontal(|ui| {
            for item in group.items {
                button(ui, item);
            }
        });
        ui.label(egui::RichText::new(group.name).size(10.5).color(ui.visuals().weak_text_color()));
    });
    let rect = egui::Rect::from_min_size(start, egui::vec2(width, ROW_HEIGHT + 18.0));
    let line = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.painter().vline(rect.right(), rect.top() + 4.0..=rect.bottom() - 4.0, egui::Stroke::new(1.0, line));
}

/// One button: the command's icon over the command's own label, bound to the command so its enabled state and its
/// action are the engine's, not the ribbon's.
fn button(ui: &mut egui::Ui, item: &'static Item) {
    Button::command(item.id)
        .icon(IconSpec::svg(IconId::new(item.icon)))
        .arrangement(Arrangement::Stacked)
        .least_width(LeastWidth::Points((BUTTON - 4.0) as u16))
        .show(ui);
}

/// A group the row had no room for: one button carrying the group's name, which opens the group's commands under it.
fn collapsed_group(app: &mut PdfCraftApp, ui: &mut egui::Ui, group: &'static Group) {
    let label = format!("{} ▾", group.name);
    let width = 26.0 + ui.painter().layout_no_wrap(label.clone(), egui::FontId::proportional(11.5), egui::Color32::BLACK).size().x;
    let out = ui.allocate_ui_with_layout(egui::vec2(width, ROW_HEIGHT + 18.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        Button::new(label).least_width(LeastWidth::Points((width - 6.0) as u16)).show(ui)
    });
    let opener = out.inner;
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
