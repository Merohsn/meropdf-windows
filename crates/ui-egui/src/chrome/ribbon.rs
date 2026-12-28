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
const BUTTON: f32 = 80.0;
/// What a group adds around its buttons.
const GROUP_PAD: f32 = 18.0;
/// How wide a collapsed group's button is, before its name is measured.
const COLLAPSED: f32 = 26.0;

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
///
/// The whole ribbon is laid out at its own height. A content-sized slot measures what it is given, and a bare row of
/// buttons followed by a caption line used to come back short of the caption, which was then painted under the slot's
/// edge and cut in half. The strip, the buttons and the caption now have room named here.
const STRIP: f32 = 30.0;
const RIBBON: f32 = 118.0;
/// The caption line under each open group.
const CAPTION: f32 = 16.0;

pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let mut at = shown_tab(ui);
    let full = egui::vec2(ui.available_width(), RIBBON);
    ui.allocate_ui_with_layout(full, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_size(full);
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.allocate_ui_with_layout(
            egui::vec2(full.x, STRIP),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                // File first, as the mock and the reference have it: a tab that opens the app's own File menu.
                file_tab(app, ui);
                for (n, tab) in TABS.iter().enumerate() {
                    let text = egui::RichText::new(tab.name).size(13.0);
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
            egui::vec2(room, RIBBON - STRIP),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (n, group) in groups.iter().enumerate() {
                    if n > 0 {
                        ui.separator();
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
fn open_group(_app: &mut PdfCraftApp, ui: &mut egui::Ui, group: &'static Group) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        ui.horizontal(|ui| {
            for item in group.items {
                button(ui, item);
            }
        });
        ui.label(egui::RichText::new(group.name).size(10.5).color(ui.visuals().weak_text_color()));
    });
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
    let label = format!("{} \u{25be}", group.name);
    let width = COLLAPSED
        + ui.painter().layout_no_wrap(label.clone(), egui::FontId::proportional(11.5), egui::Color32::BLACK).size().x;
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
