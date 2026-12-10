//! Shared Creative Suite presentation, using only this application's embedded assets.
use super::*;

pub(super) fn main_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    let file = gio::Menu::new();
    for entries in [
        vec![("Open…", "open")],
        vec![("Save Project", "save"), ("Save Project As…", "save-as")],
        vec![("Export Image…", "export")],
        vec![("Quit", "quit")],
    ] {
        let section = gio::Menu::new();
        for (label, action) in entries {
            section.append(Some(label), Some(&format!("app.{action}")));
        }
        file.append_section(None, &section);
    }
    menu.append_submenu(Some("File"), &file);
    let edit = gio::Menu::new();
    edit.append(Some("Undo"), Some("app.creative-undo"));
    edit.append(Some("Redo"), Some("app.creative-redo"));
    menu.append_submenu(Some("Edit"), &edit);
    let view = gio::Menu::new();
    let settings = gio::Menu::new();
    settings.append(Some("Color Settings"), Some("app.settings"));
    view.append_section(None, &settings);
    let comparison = gio::Menu::new();
    for (label, mode) in [
        ("Source", "source"),
        ("Split", "split"),
        ("Result", "result"),
    ] {
        let item = gio::MenuItem::new(Some(label), None);
        item.set_action_and_target_value(Some("app.comparison"), Some(&mode.to_variant()));
        comparison.append_item(&item);
    }
    view.append_section(Some("Compare"), &comparison);
    let zoom = gio::Menu::new();
    for (label, command) in [
        ("Fit Image", "fit"),
        ("100% · Actual Pixels", "actual"),
        ("Zoom In", "in"),
        ("Zoom Out", "out"),
    ] {
        zoom.append(Some(label), Some(&format!("app.zoom-{command}")));
    }
    view.append_section(Some("Zoom"), &zoom);
    menu.append_submenu(Some("View"), &view);
    let help = gio::Menu::new();
    help.append(Some("Keyboard Shortcuts"), Some("app.shortcuts"));
    help.append(Some("Help"), Some("app.help"));
    help.append(Some("About Chromiator"), Some("app.about"));
    menu.append_submenu(Some("Help"), &help);
    menu
}

pub(super) fn preset_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append(Some("Load Preset…"), Some("app.load-preset"));
    menu.append(Some("Save Preset…"), Some("app.save-preset"));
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
    install_menu_accessibility(ui.main_menu.upcast_ref());
    if let Some(popover) = ui.presets_menu.popover() {
        install_menu_accessibility(popover.upcast_ref());
    }
    let settings = gio::SimpleAction::new_stateful(
        "settings",
        None,
        &ui.sidebar_button.is_active().to_variant(),
    );
    settings.set_enabled(ui.stack.visible_child_name().as_deref() == Some("document"));
    settings.connect_activate(|action, _| {
        let active = action
            .state()
            .and_then(|state| state.get::<bool>())
            .unwrap_or(false);
        action.change_state(&(!active).to_variant());
    });
    settings.connect_change_state({
        let weak = Rc::downgrade(ui);
        move |action, value| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if native_dialog::modal_child_open(&ui.window) {
                return;
            }
            let Some(active) = value.and_then(|value| value.get::<bool>()) else {
                return;
            };
            ui.sidebar_button.set_active(active);
            action.set_state(&active.to_variant());
            if active {
                ui.inspector_scroll
                    .child_focus(gtk::DirectionType::TabForward);
            } else {
                ui.canvas.grab_focus();
            }
        }
    });
    ui.sidebar_button.connect_toggled({
        let action = settings.downgrade();
        move |button| {
            if let Some(action) = action.upgrade() {
                action.set_state(&button.is_active().to_variant());
            }
        }
    });
    ui.sidebar_button.connect_clicked({
        let canvas = ui.canvas.downgrade();
        move |button| {
            // Semantic activation need not focus the button. Programmatic resize
            // toggles do not emit clicked, so they cannot steal unrelated focus.
            if !button.is_active()
                && let Some(canvas) = canvas.upgrade()
            {
                canvas.grab_focus();
            }
        }
    });
    app.add_action(&settings);
    app.set_accels_for_action("app.settings", &["<primary>comma"]);
    for (name, keys) in [
        ("quit", &["<primary>q"][..]),
        ("main-menu", &["F10"][..]),
        ("help", &["F1"][..]),
        (
            "shortcuts",
            &["<primary>question", "<primary><shift>slash"][..],
        ),
        ("about", &[][..]),
    ] {
        let action = gio::SimpleAction::new(name, None);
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
                "main-menu" => {
                    // Native menu-bar items retain GTK's arrow navigation and Escape.
                    // Its mnemonic path focuses File; Down opens the menu.
                    if let Some(item) = ui.main_menu.first_child() {
                        item.mnemonic_activate(false);
                    }
                }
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

pub(super) fn install_view_actions(
    app: &gtk::Application,
    ui: &Rc<Ui>,
    state: &Rc<RefCell<State>>,
) {
    let initial = if ui.source_mode.is_active() {
        "source"
    } else if ui.split_mode.is_active() {
        "split"
    } else {
        "result"
    };
    let comparison = gio::SimpleAction::new_stateful(
        "comparison",
        Some(glib::VariantTy::STRING),
        &initial.to_variant(),
    );
    comparison.connect_activate({
        let weak = Rc::downgrade(ui);
        move |_, value| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if native_dialog::modal_child_open(&ui.window) {
                return;
            }
            match value.and_then(|value| value.get::<String>()).as_deref() {
                Some("source") => ui.source_mode.set_active(true),
                Some("split") => ui.split_mode.set_active(true),
                Some("result") => ui.result_mode.set_active(true),
                _ => (),
            }
        }
    });
    for (button, mode) in [
        (&ui.source_mode, "source"),
        (&ui.split_mode, "split"),
        (&ui.result_mode, "result"),
    ] {
        button.connect_toggled({
            let action = comparison.downgrade();
            move |button| {
                if button.is_active()
                    && let Some(action) = action.upgrade()
                {
                    action.set_state(&mode.to_variant());
                }
            }
        });
    }
    app.add_action(&comparison);
    for command in ["fit", "actual", "in", "out"] {
        let action = gio::SimpleAction::new(&format!("zoom-{command}"), None);
        action.connect_activate({
            let weak = Rc::downgrade(ui);
            let state = state.clone();
            move |_, _| {
                let Some(ui) = weak.upgrade() else {
                    return;
                };
                if !native_dialog::modal_child_open(&ui.window) {
                    viewport::change_view(&ui, &state, command);
                }
            }
        });
        app.add_action(&action);
    }
    sync_contextual_chrome(ui, state);
}

fn install_menu_accessibility(widget: &gtk::Widget) {
    label_menu_items(widget);
    if let Some(popover) = widget.downcast_ref::<gtk::Popover>() {
        popover.connect_map(|popover| {
            let popover = popover.clone();
            glib::idle_add_local_once(move || label_menu_items(popover.upcast_ref()));
        });
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        install_menu_accessibility(&current);
        child = current.next_sibling();
    }
}

// Derive menu names from the generated native labels, retaining native roles and actions.
fn label_menu_items(widget: &gtk::Widget) {
    if matches!(
        widget.accessible_role(),
        gtk::AccessibleRole::MenuItem
            | gtk::AccessibleRole::MenuItemCheckbox
            | gtk::AccessibleRole::MenuItemRadio
    ) && let Some(label) = first_menu_label(widget)
    {
        widget.reset_relation(gtk::AccessibleRelation::LabelledBy);
        widget.update_property(&[gtk::accessible::Property::Label(&label.text())]);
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
