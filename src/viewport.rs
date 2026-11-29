//! Presentation-only zoom and pan controls; source geometry lives in canvas.rs.
use super::*;

pub(super) fn change_view(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, command: &str) {
    let mut current = state.borrow_mut();
    let Some(document) = current.session.document() else {
        return;
    };
    let dimensions = [document.source.width, document.source.height];
    let source = document.source.clone();
    let recipe = document.recipe.clone();
    let fit = (ui.canvas.width() as f64 / dimensions[0] as f64)
        .min(ui.canvas.height() as f64 / dimensions[1] as f64);
    let was_detailed = current.viewport.scale.is_some();
    let scale = current.viewport.scale.unwrap_or(fit);
    match command {
        "fit" => current.viewport = chromiator::canvas::Viewport::default(),
        "actual" => {
            current.viewport = chromiator::canvas::Viewport::actual_pixels(ui.canvas.scale_factor())
        }
        "in" => current.viewport.scale = Some((scale * 1.25).clamp(0.01, 16.0)),
        "out" => current.viewport.scale = Some((scale / 1.25).clamp(0.01, 16.0)),
        _ => return,
    }
    let detailed = current.viewport.scale.is_some();
    if !detailed {
        current.detail_result = None;
        current.detail_source_pixbuf = None;
        current.detail_result_pixbuf = None;
    }
    if (detailed && current.detail_result.is_none()) || (!detailed && was_detailed) {
        current.scheduler.schedule_detail(source, recipe, detailed);
        ui.status.set_label(if detailed {
            "Preparing full-resolution pixel view…"
        } else {
            "Updating preview…"
        });
    } else if !detailed {
        if !current.scheduler.is_pending() {
            ui.status.set_label(current.session.preview_status());
        }
    } else {
        ui.status.set_label(&format!(
            "Zoom {:.0}% · drag with middle button or Ctrl+arrow keys to pan",
            current.viewport.scale.unwrap_or(fit) * ui.canvas.scale_factor().max(1) as f64 * 100.0
        ));
    }
    ui.canvas.queue_draw();
}

pub(super) fn viewport_controls(ui: &Rc<Ui>, state: Rc<RefCell<State>>) {
    for (label, name, command) in [
        ("Fit", "Fit image", "fit"),
        ("100%", "Actual pixels", "actual"),
        ("−", "Zoom out", "out"),
        ("+", "Zoom in", "in"),
    ] {
        let button = gtk::Button::with_label(label);
        button.reset_relation(gtk::AccessibleRelation::LabelledBy);
        button.update_property(&[gtk::accessible::Property::Label(name)]);
        button.set_tooltip_text(Some(name));
        if let Some(row) = ui
            .source_mode
            .parent()
            .and_then(|p| p.downcast::<gtk::Box>().ok())
        {
            row.append(&button);
        }
        let weak = Rc::downgrade(ui);
        let state = state.clone();
        button.connect_clicked(move |_| {
            if let Some(ui) = weak.upgrade() {
                change_view(&ui, &state, command);
            }
        });
    }
    ui.canvas.update_property(&[gtk::accessible::Property::Description(
        "Plus and minus zoom; 0 fits; 1 shows actual pixels. Ctrl+arrow keys or middle-button drag pan. Arrow keys edit the selected marker; in Split, Left/Right moves the divider.",
    )]);
    let origin = Rc::new(Cell::new([0.0; 2]));
    let drag = gtk::GestureDrag::new();
    drag.set_button(2);
    drag.connect_drag_begin({
        let state = state.clone();
        let origin = origin.clone();
        move |_, _, _| origin.set(state.borrow().viewport.pan)
    });
    drag.connect_drag_update({
        let state = state.clone();
        let canvas = ui.canvas.clone();
        move |_, dx, dy| {
            state.borrow_mut().viewport.pan = [origin.get()[0] + dx, origin.get()[1] + dy];
            canvas.queue_draw();
        }
    });
    ui.canvas.add_controller(drag);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed({
        let weak = Rc::downgrade(ui);
        let state = state.clone();
        move |_, key, _, modifiers| {
            let Some(ui) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let command = match key {
                gtk::gdk::Key::plus | gtk::gdk::Key::equal | gtk::gdk::Key::KP_Add => Some("in"),
                gtk::gdk::Key::minus | gtk::gdk::Key::KP_Subtract => Some("out"),
                gtk::gdk::Key::_0 | gtk::gdk::Key::KP_0 => Some("fit"),
                gtk::gdk::Key::_1 | gtk::gdk::Key::KP_1 => Some("actual"),
                _ => None,
            };
            if let Some(command) = command {
                change_view(&ui, &state, command);
                return glib::Propagation::Stop;
            }
            if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                let delta = match key {
                    gtk::gdk::Key::Left => [48.0, 0.0],
                    gtk::gdk::Key::Right => [-48.0, 0.0],
                    gtk::gdk::Key::Up => [0.0, 48.0],
                    gtk::gdk::Key::Down => [0.0, -48.0],
                    _ => return glib::Propagation::Proceed,
                };
                let mut current = state.borrow_mut();
                for (pan, delta) in current.viewport.pan.iter_mut().zip(delta) {
                    *pan += delta;
                }
                ui.canvas.queue_draw();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }
    });
    ui.canvas.add_controller(keys);
    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    scroll.connect_scroll({
        let weak = Rc::downgrade(ui);
        move |controller, _, dy| {
            if !controller
                .current_event_state()
                .contains(gtk::gdk::ModifierType::CONTROL_MASK)
            {
                return glib::Propagation::Proceed;
            }
            if let Some(ui) = weak.upgrade() {
                change_view(&ui, &state, if dy < 0.0 { "in" } else { "out" });
            }
            glib::Propagation::Stop
        }
    });
    ui.canvas.add_controller(scroll);
}
