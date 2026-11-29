//! Shared Creative Suite presentation, using only this application's embedded assets.
use super::*;

pub(super) fn main_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    for (title, entries) in [
        (
            "File",
            vec![
                ("Open…", "open"),
                ("Save", "save"),
                ("Save As…", "save-as"),
                ("Select Preset…", "select-preset"),
                ("Load Preset…", "load-preset"),
                ("Save Preset…", "save-preset"),
                ("Export…", "export"),
                ("Quit", "quit"),
            ],
        ),
        (
            "Edit",
            vec![("Undo", "creative-undo"), ("Redo", "creative-redo")],
        ),
        ("View", vec![("Settings", "settings")]),
        (
            "Help",
            vec![
                ("Keyboard Shortcuts", "shortcuts"),
                ("Help", "help"),
                ("About Chromiator", "about"),
            ],
        ),
    ] {
        let section = gio::Menu::new();
        for (label, action) in entries {
            section.append(Some(label), Some(&format!("app.{action}")));
        }
        menu.append_submenu(Some(title), &section);
    }
    menu
}

pub(super) fn editable_focus(window: &impl IsA<gtk::Window>) -> bool {
    let mut focus = gtk::prelude::GtkWindowExt::focus(window);
    while let Some(widget) = focus {
        if widget.is::<gtk::Editable>() || widget.is::<gtk::TextView>() {
            return true;
        }
        focus = widget.parent();
    }
    false
}

pub(super) fn install(app: &gtk::Application, ui: &Rc<Ui>) {
    if let Some(popover) = ui.document_menu.popover() {
        popover.connect_map(|popover| {
            let popover = popover.clone();
            glib::idle_add_local_once(move || label_menu_items(popover.upcast_ref()));
        });
    }
    for button in [&ui.open, &ui.save, &ui.undo, &ui.redo] {
        button.add_css_class("suite-icon-button");
    }
    ui.sidebar_button.add_css_class("suite-icon-button");
    ui.document_menu.add_css_class("suite-icon-button");
    ui.document_menu.set_tooltip_text(Some("Main Menu (F10)"));
    for (name, keys) in [
        ("quit", &["<primary>q"][..]),
        ("settings", &["<primary>comma"][..]),
        ("main-menu", &["F10"][..]),
        ("help", &["F1"][..]),
        (
            "shortcuts",
            &["<primary>question", "<primary><shift>slash"][..],
        ),
        ("about", &[][..]),
    ] {
        let action = gio::SimpleAction::new(name, None);
        if name == "settings" {
            action.set_enabled(ui.stack.visible_child_name().as_deref() == Some("document"));
        }
        let weak = Rc::downgrade(ui);
        action.connect_activate(move |_, _| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            // Main-window shortcuts never reach through an active modal dialog.
            if native_dialog::modal_child_open(&ui.window) {
                return;
            }
            match name {
                "quit" => ui.window.close(),
                "settings" => {
                    ui.sidebar_button.set_active(!ui.sidebar_button.is_active());
                    if ui.sidebar_button.is_active() {
                        ui.inspector_scroll
                            .child_focus(gtk::DirectionType::TabForward);
                    } else {
                        ui.canvas.grab_focus();
                    }
                }
                "main-menu" => ui.document_menu.popup(),
                "about" => {
                    // Reuse the native dialog instead of destroying an AT-SPI-addressable
                    // window while clients may still be traversing its accessible subtree.
                    let dialog = ui.about_dialog.borrow().clone().unwrap_or_else(|| {
                        let dialog = gtk::AboutDialog::builder()
                            .program_name("Chromiator")
                            .logo_icon_name("io.github.chromiator.Chromiator")
                            .version(env!("CARGO_PKG_VERSION"))
                            .comments(concat!(
                                "Artist-directed perceptual color-space partitioning and remapping",
                                "\n\nSource code: GNU GPL version 3 or later (",
                                env!("CARGO_PKG_LICENSE"),
                                ").\nThird-party components retain their respective licenses.",
                            ))
                            .license_type(gtk::License::Gpl30)
                            .website(env!("CARGO_PKG_REPOSITORY"))
                            .website_label(env!("CARGO_PKG_REPOSITORY"))
                            .transient_for(&ui.window)
                            .modal(true)
                            .hide_on_close(true)
                            .destroy_with_parent(true)
                            .build();
                        native_dialog::prepare_modal(&dialog, &ui.window);
                        dialog
                    });
                    *ui.about_dialog.borrow_mut() = Some(dialog.clone());
                    dialog.present();
                }
                "shortcuts" => show_help(
                    &ui.window,
                    "Keyboard Shortcuts",
                    include_str!("../docs/KEYBOARD_SHORTCUTS.txt"),
                ),
                _ => show_help(
                    &ui.window,
                    "Chromiator Help",
                    include_str!("../docs/QUICK_HELP.txt"),
                ),
            }
        });
        app.add_action(&action);
        app.set_accels_for_action(&format!("app.{name}"), keys);
    }
}

// Derive menu names from the generated native labels, retaining native roles and actions.
fn label_menu_items(widget: &gtk::Widget) {
    if widget.accessible_role() == gtk::AccessibleRole::MenuItem {
        if let Some(label) = first_menu_label(widget) {
            widget.reset_relation(gtk::AccessibleRelation::LabelledBy);
            widget.update_property(&[gtk::accessible::Property::Label(&label.text())]);
        }
        return;
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        label_menu_items(&current);
        child = current.next_sibling();
    }
}

fn first_menu_label(widget: &gtk::Widget) -> Option<gtk::Label> {
    if let Some(label) = widget.downcast_ref::<gtk::Label>()
        && !label.text().is_empty()
    {
        return Some(label.clone());
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(label) = first_menu_label(&current) {
            return Some(label);
        }
        child = current.next_sibling();
    }
    None
}

fn show_help(parent: &gtk::ApplicationWindow, title: &str, body: &str) {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.add_css_class("suite-dialog-content");
    let heading = gtk::Label::builder()
        .label(title)
        .xalign(0.0)
        .css_classes(["title-2"])
        .build();
    let text = gtk::Label::builder()
        .label(body)
        .wrap(true)
        .selectable(true)
        .xalign(0.0)
        .yalign(0.0)
        .max_width_chars(70)
        .build();
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&text)
        .build();
    content.append(&heading);
    content.append(&scroll);
    let close = gtk::Button::with_label("Close");
    close.set_halign(gtk::Align::End);
    content.append(&close);
    let dialog = gtk::Window::builder()
        .title(title)
        .default_width(560)
        .default_height(420)
        .transient_for(parent)
        .modal(true)
        .destroy_with_parent(true)
        .accessible_role(gtk::AccessibleRole::Dialog)
        .child(&content)
        .build();
    native_dialog::prepare_modal(&dialog, parent);
    let header = gtk::HeaderBar::new();
    header.add_css_class("suite-header");
    dialog.set_titlebar(Some(&header));
    dialog.set_default_widget(Some(&close));
    close.connect_clicked({
        let dialog = dialog.downgrade();
        move |_| {
            if let Some(dialog) = dialog.upgrade() {
                dialog.close();
            }
        }
    });
    dialog.present();
    text.select_region(0, 0);
    close.grab_focus();
}
