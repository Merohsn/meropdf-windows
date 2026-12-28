//! The ribbon, rebuilt to the reference: four tabs of named groups, a large button over small rows.
//!
//! The framework's ribbon draws the tab strip, the group titles and the fit: a group gives up its
//! labels, then folds into one button, as the window narrows. This module supplies the content:
//! the tabs, their groups, and each group's buttons, bound to the engine's own commands so a
//! button's label, enabled state and action are the command's and the ribbon can never offer
//! something the menus do not.
//!
//! Two sizes of control stand in one group, as the reference draws them: a large button with its
//! icon over a two-line label, and a column of up to three small rows with the icon beside the
//! label. A group's items are listed in the order they should read; consecutive small items pack
//! into columns of three.

use craft::behavior::IconId;
use craft::keymap::mnemonic::literal;
use craft::menu::ribbon::{RibbonBody, RibbonFit, RibbonLook};
use craft::menu::{Ribbon, RibbonGroup, RibbonTab};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Bind, Entry, Gap, Show as _, ShowContainer as _, Trigger};
use craft::ui::layout_components::Stack;
use craft::ui::menu::Menu;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::Label;

use crate::PdfCraftApp;

/// One button: the command it runs, the icon it shows, and how it stands in its group.
pub(crate) struct Item {
    pub id: &'static str,
    pub icon: &'static str,
    /// A small row in a column of three, rather than a large button.
    pub small: bool,
    /// Further commands the item opens under it (Add, Update, Remove): empty for a plain button.
    pub menu: &'static [&'static str],
}

const fn wide(id: &'static str, icon: &'static str) -> Item {
    Item { id, icon, small: false, menu: &[] }
}

const fn row(id: &'static str, icon: &'static str) -> Item {
    Item { id, icon, small: true, menu: &[] }
}

/// A large button that opens `menu` under itself, the first command of the menu being its own.
const fn opened(id: &'static str, icon: &'static str, menu: &'static [&'static str]) -> Item {
    Item { id, icon, small: false, menu }
}

/// One named group of buttons, with the icon its folded form shows.
pub(crate) struct Group {
    pub name: &'static str,
    pub icon: &'static str,
    pub items: &'static [Item],
}

/// One tab.
pub(crate) struct Tab {
    pub name: &'static str,
    pub groups: &'static [Group],
}

/// The tabs the references name, left to right. Nothing else: a tab with nothing behind it reads as
/// a promise the app does not keep.
pub(crate) static TABS: &[Tab] = &[
    Tab {
        name: "Home",
        groups: &[
            Group {
                name: "Tools",
                icon: "hand",
                items: &[
                    wide("view.hand_tool", "hand"),
                    wide("view.select_tool", "mouse_pointer_2"),
                    row("view.palette", "list"),
                    row("edit.find", "search"),
                    row("edit.advanced_search", "file-search"),
                ],
            },
            Group {
                name: "Clipboard",
                icon: "copy",
                items: &[
                    wide("edit.copy", "copy"),
                    wide("page.paste", "clipboard-paste"),
                    wide("edit.snapshot", "camera"),
                    row("page.cut", "scissors"),
                ],
            },
            Group {
                name: "View",
                icon: "zoom_in",
                items: &[
                    wide("view.zoom.in", "zoom_in"),
                    wide("view.zoom.out", "minus"),
                    row("view.zoom.actual_size", "maximize"),
                    row("view.zoom.fit_width", "columns-2"),
                    row("view.fit_visible", "eye_off"),
                    row("view.rotate.ccw", "rotate_ccw"),
                    row("view.rotate.cw", "rotate_cw"),
                    row("view.layout.single", "square"),
                    row("view.layout.two_up", "columns-2"),
                    row("view.continuous", "layers"),
                ],
            },
            Group {
                name: "Objects",
                icon: "text-cursor-input",
                items: &[
                    wide("edit.edit_text", "text-cursor-input"),
                    wide("edit.text", "type"),
                    row("edit.image", "image"),
                    row("edit.attach", "paperclip"),
                ],
            },
            Group {
                name: "Comment",
                icon: "sticky-note",
                items: &[
                    wide("comment.freetext", "text-cursor-input"),
                    wide("comment.note", "sticky-note"),
                    row("comment.highlight", "highlighter"),
                    row("comment.underline", "text_underline"),
                    row("comment.arrow", "move-right"),
                    row("comment.square", "rectangle"),
                ],
            },
            Group {
                name: "Stamp",
                icon: "stamp",
                items: &[wide("comment.stamp", "stamp")],
            },
            Group {
                name: "Links",
                icon: "paperclip",
                items: &[
                    wide("edit.link", "paperclip"),
                    row("edit.links_from_urls", "file-symlink"),
                    row("edit.remove_links", "trash-2"),
                ],
            },
            Group {
                name: "Protect",
                icon: "shield-check",
                items: &[wide("sign.digital", "signature")],
            },
        ],
    },
    Tab {
        name: "View",
        groups: &[
            Group {
                name: "Tools",
                icon: "hand",
                items: &[
                    wide("view.hand_tool", "hand"),
                    wide("view.select_tool", "mouse_pointer_2"),
                    row("view.palette", "list"),
                ],
            },
            Group {
                name: "Go To",
                icon: "move-right",
                items: &[
                    wide("view.previous_view", "move-horizontal"),
                    wide("view.next_view", "move-right"),
                    wide("view.focus_page_input", "file-search"),
                    row("view.first_page", "move-horizontal"),
                    row("view.previous_page", "move-horizontal"),
                    row("view.next_page", "move-right"),
                ],
            },
            Group {
                name: "Actual Size",
                icon: "maximize",
                items: &[wide("view.zoom.actual_size", "maximize")],
            },
            Group {
                name: "Zoom",
                icon: "zoom_in",
                items: &[
                    wide("view.zoom.in", "zoom_in"),
                    wide("view.zoom.out", "minus"),
                    row("view.zoom.fit_width", "columns-2"),
                    row("view.zoom.page_level", "maximize"),
                    row("view.marquee_zoom", "search"),
                ],
            },
            Group {
                name: "Rotate View",
                icon: "rotate_cw",
                items: &[
                    wide("view.rotate.cw", "rotate_cw"),
                    wide("view.rotate.ccw", "rotate_ccw"),
                ],
            },
            Group {
                name: "Page Display",
                icon: "layers",
                items: &[
                    row("view.rulers", "ruler"),
                    row("view.layout.single", "square"),
                    row("view.layout.two_up", "columns-2"),
                    row("view.continuous", "layers"),
                    row("view.page_gaps", "swap_vertical"),
                    row("view.layout.cover", "book-open"),
                ],
            },
            Group {
                name: "Split",
                icon: "layout_grid",
                items: &[wide("view.split", "layout_grid")],
            },
            Group {
                name: "Window",
                icon: "columns-2",
                items: &[
                    row("view.previous_tab", "move-horizontal"),
                    row("view.next_tab", "move-right"),
                    row("view.side_panel", "columns-2"),
                    row("view.tools_pane", "list"),
                    row("view.theme", "settings"),
                ],
            },
            Group {
                name: "Reading",
                icon: "book-open",
                items: &[
                    wide("view.read_mode", "book-open"),
                    row("view.full_screen", "maximize"),
                ],
            },
        ],
    },
    Tab {
        name: "Comment",
        groups: &[
            Group {
                name: "Tools",
                icon: "hand",
                items: &[
                    wide("view.hand_tool", "hand"),
                    wide("view.select_tool", "mouse_pointer_2"),
                    row("view.palette", "list"),
                ],
            },
            Group {
                name: "Text Markup",
                icon: "highlighter",
                items: &[
                    wide("comment.freetext", "text-cursor-input"),
                    wide("comment.callout", "message-square-quote"),
                    wide("comment.note", "sticky-note"),
                    wide("comment.attach", "paperclip"),
                    row("comment.highlight", "highlighter"),
                    row("comment.underline", "text_underline"),
                    row("comment.strikeout", "text_strikethrough"),
                    row("comment.freehand_highlight", "pencil"),
                    row("comment.caret", "text-select"),
                    row("comment.replace", "replace"),
                ],
            },
            Group {
                name: "Drawing",
                icon: "pencil",
                items: &[
                    wide("comment.arrow", "move-right"),
                    wide("comment.line", "spline"),
                    wide("comment.ink", "pencil"),
                    wide("comment.eraser", "trash-2"),
                    row("comment.square", "rectangle"),
                    row("comment.circle", "circle"),
                    row("comment.polygon", "square"),
                ],
            },
            Group {
                name: "Stamp",
                icon: "stamp",
                items: &[wide("comment.stamp", "stamp")],
            },
            Group {
                name: "Manage Comments",
                icon: "message-square-quote",
                items: &[
                    wide("comment.summarize", "message-square-quote"),
                    wide("comment.list", "list"),
                    row("comment.import", "file-input"),
                    row("comment.flatten", "layers"),
                    row("comment.export", "file-output"),
                    row("comment.hide_all", "eye_off"),
                ],
            },
        ],
    },
    Tab {
        name: "Organize",
        groups: &[
            Group {
                name: "Tools",
                icon: "hand",
                items: &[
                    wide("view.hand_tool", "hand"),
                    wide("view.select_tool", "mouse_pointer_2"),
                    row("view.palette", "list"),
                ],
            },
            Group {
                name: "Pages",
                icon: "files",
                items: &[
                    wide("page.insert_blank", "file-plus-2"),
                    wide("page.delete", "trash-2"),
                    wide("page.extract", "file-output"),
                    wide("page.organize", "layout_grid"),
                    row("page.combine", "files"),
                    row("page.split", "scissors"),
                    row("page.duplicate", "copy"),
                    row("page.replace", "replace"),
                    row("page.reverse", "swap_vertical"),
                    row("page.insert", "file-input"),
                ],
            },
            Group {
                name: "Transform Pages",
                icon: "rotate_cw",
                items: &[
                    wide("page.rotate_dialog", "rotate_cw"),
                    wide("page.crop", "square"),
                    wide("page.scale", "maximize"),
                    wide("page.boxes", "columns-2"),
                ],
            },
            Group {
                name: "Page Marks",
                icon: "stamp",
                items: &[
                    opened("edit.watermark", "stamp", &["edit.watermark.update", "edit.watermark.remove"]),
                    opened("edit.background", "image", &["edit.background.update", "edit.background.remove"]),
                    opened("edit.header_footer", "layers", &["edit.header_footer.update", "edit.header_footer.remove"]),
                    wide("edit.bates", "list"),
                    wide("page.number", "hash"),
                ],
            },
        ],
    },
    Tab {
        name: "Convert",
        groups: &[
            Group {
                name: "Create",
                icon: "file-down",
                items: &[
                    wide("optimize.reduce", "file-down"),
                    row("optimize.advanced", "settings-2"),
                    row("export.all_images", "image"),
                ],
            },
            Group {
                name: "Modify",
                icon: "file-text",
                items: &[
                    wide("export.docx", "file-text"),
                    wide("export.pptx", "presentation"),
                    row("export.rtf", "file-text"),
                    row("export.html", "file-symlink"),
                ],
            },
            Group {
                name: "Export",
                icon: "image",
                items: &[
                    wide("export.image", "image"),
                    wide("export.text", "type"),
                ],
            },
            Group {
                name: "OCR",
                icon: "scan-text",
                items: &[
                    wide("ocr.recognize", "scan-text"),
                    row("ocr.enhance", "sparkles"),
                    row("ocr.recognize_batch", "files"),
                    row("ocr.correct", "text-select"),
                ],
            },
            Group {
                name: "Enhance Pages",
                icon: "scan",
                items: &[
                    wide("actions.optimize_scans", "scan"),
                    row("ocr.enhance_camera", "image"),
                ],
            },
            Group {
                name: "Convert Colors",
                icon: "settings-2",
                items: &[
                    wide("prepress.convert_colors", "settings-2"),
                    row("prepress.marks", "shield-check"),
                ],
            },
        ],
    },
];

/// The ribbon's own metrics: a large icon over a two-line label, small rows packed three to the
/// group's height, and a label that wraps at fourteen characters rather than clipping.
const LOOK: RibbonLook = RibbonLook::new(30, 16).row(22).one_line(14).body(RibbonBody::Band).fit(RibbonFit::Reduce);

/// Where the ribbon keeps the tab it shows between passes.
fn tab_memory() -> egui::Id {
    egui::Id::new("ribbon-tab")
}

/// The tab the ribbon shows, remembered across passes.
fn shown_tab(ui: &egui::Ui) -> usize {
    ui.data(|d| d.get_temp::<usize>(tab_memory())).unwrap_or(0).min(TABS.len() - 1)
}

/// How tall the ribbon stands: the strip, a large button's icon over a two-line label, and the
/// group titles under them. The shell's slot takes its content's height, and a bare row measures
/// short of its own captions, so the ribbon names the room it needs.
const RIBBON: f32 = 116.0;

/// The ribbon: File, then the tabs, then the shown tab's groups.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let mut at = shown_tab(ui);
    let tabs: Vec<RibbonTab<usize>> = TABS.iter().enumerate().map(|(n, tab)| RibbonTab::new(n, tab.name)).collect();
    let full = egui::vec2(ui.available_width(), RIBBON);
    ui.allocate_ui_with_layout(full, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_size(full);
        let out = ui
            .horizontal(|ui| {
                // File is not a tab of groups: it opens the File menu the window already has.
                file_tab(app, ui);
                Ribbon::new("MeroPDF ribbon", &tabs, Bind::bound(&mut at))
                    .look(LOOK)
                    .show(ui, |ribbon, key| {
                        let tab = &TABS[*key];
                        for group in tab.groups {
                            ribbon.group(RibbonGroup::new(group.name, group.name, IconId::new(group.icon).into()), |ui| {
                                body(app, ui, group);
                            });
                        }
                    })
            })
            .inner;
        if let Some(key) = out.shown {
            at = key;
        }
        ui.data_mut(|d| d.insert_temp(tab_memory(), at));
    });
}

/// One group's content: large buttons and columns of small rows, in the order the group lists them.
fn body(app: &mut PdfCraftApp, ui: &mut egui::Ui, group: &'static Group) {
    let mut run: Vec<&'static Item> = Vec::new();
    for item in group.items {
        if item.small {
            run.push(item);
            if run.len() == 3 {
                column(app, ui, &run);
                run.clear();
            }
        } else {
            column(app, ui, &run);
            run.clear();
            large(app, ui, item);
        }
    }
    column(app, ui, &run);
}

/// A column of up to three small rows.
fn column(app: &mut PdfCraftApp, ui: &mut egui::Ui, items: &[&'static Item]) {
    if items.is_empty() {
        return;
    }
    let _ = Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        for item in items {
            let item: &'static Item = item;
            if item.menu.is_empty() {
                Button::command(item.id).icon(IconSpec::svg(IconId::new(item.icon))).arrangement(Arrangement::Inline).show(ui);
            } else {
                menu_button(app, ui, item, Arrangement::Inline);
            }
        }
    });
}

/// A large button, or a large button with a menu under it.
fn large(app: &mut PdfCraftApp, ui: &mut egui::Ui, item: &'static Item) {
    if item.menu.is_empty() {
        Button::command(item.id).icon(IconSpec::svg(IconId::new(item.icon))).arrangement(Arrangement::Stacked).show(ui);
    } else {
        menu_button(app, ui, item, Arrangement::Stacked);
    }
}

/// A button whose face is the item's own command, opening the rest of its commands under it: the
/// reference's Watermarks, which opens Add, Update and Remove.
fn menu_button(app: &mut PdfCraftApp, ui: &mut egui::Ui, item: &'static Item, arrangement: Arrangement) {
    let label = command_label(item.id);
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

/// File: a button in the strip's own row that opens the File commands as a menu, the way the menu
/// bar did before the ribbon took its place.
fn file_tab(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let commands: Vec<&'static pdfcraft_engine::commands::CommandSpec> = pdfcraft_engine::commands::menu("File").collect();
    let entries: Vec<Entry<usize>> = commands
        .iter()
        .enumerate()
        .map(|(n, spec)| Entry::new(n, Label::from(literal(&crate::i18n::menu_label(spec.id, spec.label)))).enabled(app.command_enabled(spec)))
        .collect();
    let opener = Button::new(literal("File")).show(ui);
    let picked = Menu::new(literal("File")).opened_by(&opener, Trigger::Click).pick(ui, &entries).picked;
    if let Some(n) = picked
        && let Some(spec) = commands.get(n)
    {
        app.run_command(ui.ctx(), spec.id);
    }
}
