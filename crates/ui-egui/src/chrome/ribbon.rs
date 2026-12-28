//! The ribbon: PDF-XChange's interface over the commands this app already has.
//!
//! Eleven tabs, each a row of named groups. A button is a command the engine's registry already
//! knows, drawn icon over label; the label, enabled state and activation are the command's own, so
//! the ribbon can never offer something the menus do not. A group the window no longer has room for
//! collapses to one button that opens the group's commands in a flyout, from the right.
//!
//! A heavy tab is filled out from the engine's own tool catalogue: every group the catalogue marks Ready for that tab
//! appears after the hand-written ones, so the tab shows what the app can really do and never a command that does not
//! exist. Two tabs only exist while something on the page is selected - Text for a text selection, Comment for a
//! selected comment - and the Commenting Tools chip sits at the right end of the strip beside them.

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

/// The catalogue groups each tab takes its extra groups from. A tab keeps the hand-written groups it had and gains,
/// after them, every group of these the catalogue marks Ready.
const FROM_CATALOG: &[(&str, &[&str])] = &[
    ("Home", &["edit"]),
    ("Comment", &["comment", "stamp"]),
    ("Protect", &["protect", "redact", "certificate", "standards"]),
    ("Form", &["form", "fill_sign"]),
    ("Organize", &["organize", "combine", "compress", "print_production"]),
    ("Convert", &["export", "create", "scan"]),
    ("Review", &["compare", "accessibility"]),
];

/// The Text tab: what the app can do to a text selection. It exists only while there is one.
static TEXT_TAB: Tab = Tab {
    name: "Text",
    groups: &[
        Group {
            name: "Markup",
            items: &[
                Item { id: "comment.highlight", icon: "highlighter" },
                Item { id: "comment.underline", icon: "text_underline" },
                Item { id: "comment.strikeout", icon: "text_strikethrough" },
                Item { id: "comment.squiggly", icon: "spline" },
            ],
        },
        Group {
            name: "Selection",
            items: &[
                Item { id: "comment.copy", icon: "copy" },
                Item { id: "edit.find", icon: "search" },
                Item { id: "redact.mark", icon: "rectangle" },
            ],
        },
    ],
};

/// The Comment tab: what the app can do to a comment that is selected. It exists only while one is.
static COMMENT_TAB: Tab = Tab {
    name: "Comment",
    groups: &[
        Group {
            name: "Selected comment",
            items: &[
                Item { id: "comment.copy", icon: "copy" },
                Item { id: "comment.paste", icon: "clipboard-paste" },
                Item { id: "comment.replace", icon: "replace" },
            ],
        },
        Group {
            name: "All comments",
            items: &[
                Item { id: "comment.list", icon: "list" },
                Item { id: "comment.summarize", icon: "file-text" },
                Item { id: "comment.flatten", icon: "layers" },
                Item { id: "comment.hide_all", icon: "eye_off" },
            ],
        },
    ],
};

/// What the page has selected, which decides whether a contextual tab and the chip exist.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Context {
    Text,
    Comment,
}

fn context(app: &PdfCraftApp) -> Option<Context> {
    let (index, _) = app.active_ids()?;
    let view = app.views.get(index)?;
    if view.session.comments.primary().is_some() {
        return Some(Context::Comment);
    }
    if view.selected_text().is_some_and(|text| !text.is_empty()) {
        return Some(Context::Text);
    }
    None
}

/// The tabs the strip shows: the eleven always there, then the contextual one when the page has a selection.
fn visible_tabs(app: &PdfCraftApp) -> Vec<&'static Tab> {
    let mut tabs: Vec<&'static Tab> = TABS.iter().collect();
    match context(app) {
        Some(Context::Text) => tabs.push(&TEXT_TAB),
        Some(Context::Comment) => tabs.push(&COMMENT_TAB),
        None => {}
    }
    tabs
}

/// A group a tab takes from the tool catalogue at run time.
struct LiveGroup {
    name: &'static str,
    items: Vec<(&'static str, &'static str)>,
}

impl LiveGroup {
    fn width(&self) -> f32 {
        self.items.len() as f32 * BUTTON + GROUP_PAD
    }
}

/// The catalogue's Ready groups for a tab, minus anything the tab already shows.
fn catalog_groups(tab: &'static str, taken: &[&'static str]) -> Vec<LiveGroup> {
    let Some((_, ids)) = FROM_CATALOG.iter().find(|(name, _)| *name == tab) else {
        return Vec::new();
    };
    let mut seen: Vec<&'static str> = taken.to_vec();
    let mut out: Vec<LiveGroup> = Vec::new();
    for id in ids.iter() {
        let Some(group) = pdfcraft_engine::catalog::group(id) else { continue };
        for section in group.sections {
            let items: Vec<(&'static str, &'static str)> = section
                .items
                .iter()
                .filter(|item| item.availability == pdfcraft_engine::catalog::Availability::Ready)
                .filter(|item| !item.command.is_empty() && !seen.contains(&item.command))
                .filter(|item| pdfcraft_engine::commands::command(item.command).is_some())
                .map(|item| (item.command, item.icon))
                .collect();
            if items.is_empty() {
                continue;
            }
            for item in &items {
                seen.push(item.0);
            }
            out.push(LiveGroup { name: section.title, items });
        }
    }
    out
}

/// One group of the row: a hand-written one, or one the tab took from the catalogue.
enum Row {
    Written(&'static Group),
    Live(LiveGroup),
}

impl Row {
    fn width(&self) -> f32 {
        match self {
            Row::Written(group) => natural_width(*group),
            Row::Live(group) => group.width(),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Row::Written(group) => group.name,
            Row::Live(group) => group.name,
        }
    }

    fn commands(&self) -> Vec<&'static str> {
        match self {
            Row::Written(group) => group.items.iter().map(|item| item.id).collect(),
            Row::Live(group) => group.items.iter().map(|item| item.0).collect(),
        }
    }
}

/// Where the ribbon keeps the tab it shows between passes.
fn tab_memory() -> egui::Id {
    egui::Id::new("ribbon-tab")
}

/// The tab the ribbon shows, remembered across passes.
fn shown_tab(ui: &egui::Ui, count: usize) -> usize {
    ui.data(|d| d.get_temp::<usize>(tab_memory())).unwrap_or(0).min(count.saturating_sub(1))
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
    let tabs = visible_tabs(app);
    let context = context(app);
    let mut at = shown_tab(ui, tabs.len());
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
                for (n, tab) in tabs.iter().enumerate() {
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
                // The Commenting Tools chip sits at the right end of the strip, and only while a comment is selected,
                // as the reference draws it. It opens the Comment tab, which is where those commands live.
                if context == Some(Context::Comment) {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = egui::RichText::new("Commenting Tools").size(12.0);
                        let chip = ui.add(egui::Button::new(label).min_size(egui::vec2(0.0, 22.0)));
                        if chip.clicked() {
                            at = tabs.len() - 1;
                        }
                    });
                }
            },
        );
        ui.data_mut(|d| d.insert_temp(tab_memory(), at));

        // The row: the tab's own groups, then what the tool catalogue adds to it, then collapsed from the right.
        let tab = tabs[at];
        let mut taken: Vec<&'static str> = Vec::new();
        for group in tab.groups {
            for item in group.items {
                taken.push(item.id);
            }
        }
        let mut rows: Vec<Row> = tab.groups.iter().map(Row::Written).collect();
        for group in catalog_groups(tab.name, &taken) {
            rows.push(Row::Live(group));
        }

        let room = full.x;
        let mut fit = rows.len();
        let mut used = 0.0;
        for (n, row) in rows.iter().enumerate() {
            used += row.width();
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
                for (n, row) in rows.iter().enumerate() {
                    if n > 0 {
                        ui.separator();
                    }
                    if n < fit {
                        open_row(app, ui, row);
                    } else {
                        collapsed_row(app, ui, row);
                    }
                }
            },
        );
    });
}

/// One group of the row, drawn in full.
fn open_row(app: &mut PdfCraftApp, ui: &mut egui::Ui, row: &Row) {
    match row {
        Row::Written(group) => open_group(app, ui, *group),
        Row::Live(group) => open_live_group(ui, group),
    }
}

/// A group the row had no room for: one button carrying its name, opening its commands under it.
fn collapsed_row(app: &mut PdfCraftApp, ui: &mut egui::Ui, row: &Row) {
    let name = row.name();
    let commands = row.commands();
    let label = format!("{} \u{{25be}}", name);
    let width = COLLAPSED
        + ui.painter().layout_no_wrap(label.clone(), egui::FontId::proportional(11.5), egui::Color32::BLACK).size().x;
    // Centred in the button row, so a collapsed group sits level with the open groups' buttons instead of riding
    // the top edge of the ribbon. The box has to be wider than the least width the button asks for, or the label
    // comes back truncated.
    let opener = ui
        .allocate_ui_with_layout(
            egui::vec2(width + 28.0, RIBBON - STRIP - CAPTION),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| Button::new(label).least_width(LeastWidth::Points((width - 6.0) as u16)).show(ui),
        )
        .inner;
    let entries: Vec<Entry<&'static str>> = commands
        .iter()
        .filter_map(|id| {
            let spec = pdfcraft_engine::commands::command(id)?;
            Some(Entry::new(*id, Label::from(literal(&crate::i18n::menu_label(spec.id, spec.label)))).enabled(app.command_enabled(spec)))
        })
        .collect();
    let picked = Menu::new(name.to_string()).opened_by(&opener, Trigger::Click).pick(ui, &entries).picked;
    if let Some(id) = picked {
        app.run_command(ui.ctx(), id);
    }
}

/// A catalogue group drawn in full: its buttons in a row, its section title under them.
fn open_live_group(ui: &mut egui::Ui, group: &LiveGroup) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        ui.horizontal(|ui| {
            for (id, icon) in &group.items {
                command_button(ui, id, icon);
            }
        });
        ui.label(egui::RichText::new(group.name).size(10.5).color(ui.visuals().weak_text_color()));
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
    command_button(ui, item.id, item.icon);
}

/// One button, from a command id and an icon: the command's own label, enabled state and action.
fn command_button(ui: &mut egui::Ui, id: &'static str, icon: &'static str) {
    Button::command(id)
        .icon(IconSpec::svg(IconId::new(icon)))
        .arrangement(Arrangement::Stacked)
        .least_width(LeastWidth::Points((BUTTON - 4.0) as u16))
        .show(ui);
}
