//! Transitional UI-audit driver isolated from application state and worker orchestration.

use std::rc::Weak;
use std::time::Instant;

use super::*;

/// Release the registry borrow before an action can rebuild or close its widget.
fn cloned_control<T: Clone>(control: &RefCell<Option<T>>) -> Option<T> {
    control.borrow().clone()
}

#[derive(Clone)]
struct AuditLog {
    scenario: String,
    path: PathBuf,
    started: Instant,
    seq: Rc<Cell<u64>>,
    state: Weak<RefCell<State>>,
}

impl AuditLog {
    fn event(&self, phase: &str, control: &str, action: &str, value: serde_json::Value) {
        use std::io::Write;
        let seq = self.seq.get() + 1;
        self.seq.set(seq);
        let snapshot = self
            .state
            .upgrade()
            .map(|state| {
                let state = state.borrow();
                serde_json::json!({
                    "preview_generation": state.scheduler.current_generation(),
                    "dirty": state.session.document().is_some_and(|document| document.dirty),
                    "dialog_state": {
                        "picker": state.picker_visible,
                    },
                    "job_busy": state.jobs.is_busy(),
                })
            })
            .unwrap_or(serde_json::Value::Null);
        let event = serde_json::json!({
            "seq": seq,
            "elapsed_ms": self.started.elapsed().as_millis(),
            "phase": phase,
            "scenario": self.scenario,
            "control": control,
            "action": action,
            "value": value,
            "callback_depth": 0,
            "state": snapshot,
        });
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(file, "{event}");
        }
    }
}

pub(super) fn maybe_start_ui_audit(ui: &Rc<Ui>, state: &Rc<RefCell<State>>) {
    let Some(scenario) = ui.cli.ui_audit_scenario.clone() else {
        return;
    };
    if ui.audit_started.get()
        || state.borrow().session.document().is_none()
        || state.borrow().jobs.is_busy()
    {
        return;
    }
    ui.audit_started.set(true);
    let path = ui
        .cli
        .ui_audit_log
        .clone()
        .unwrap_or_else(|| PathBuf::from("tests/artifacts/audit/ui-audit.jsonl"));
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::remove_file(&path);
    let log = AuditLog {
        scenario: scenario.clone(),
        path,
        started: Instant::now(),
        seq: Rc::new(Cell::new(0)),
        state: Rc::downgrade(state),
    };
    log.event("begin", "scenario", "start", serde_json::json!(scenario));
    if ![
        "shell",
        "voronoi",
        "picker",
        "presets",
        "io",
        "responsive",
        "savepoint",
        "viewport",
        "focus-regions",
    ]
    .contains(&scenario.as_str())
    {
        log.event(
            "fail",
            "scenario",
            "unknown-scenario",
            serde_json::json!({
                "scenario": scenario,
                "reason": "scenario is not part of the retained native GTK audit contract"
            }),
        );
        let window = ui.window.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(80), move || {
            if let Some(app) = window.application() {
                app.quit();
            }
        });
        return;
    }

    if scenario == "focus-regions" {
        run_focus_regions_audit(ui, state, log);
        return;
    }

    if scenario == "savepoint" {
        run_savepoint_audit(ui, state, log);
        return;
    }

    let initial_generation = state.borrow().scheduler.current_generation();
    let initial_history = state.borrow().session.undo_len();
    let initial_colors = state
        .borrow()
        .session
        .document()
        .map(|document| {
            document
                .recipe
                .voronoi
                .sites
                .iter()
                .map(|site| (site.source_color, site.target_color))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let action_ui = ui.clone();
    let action_state = state.clone();
    let action_log = log.clone();
    let action_scenario = scenario.clone();
    glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
        let action_ok = if action_scenario == "shell" {
            action_ui.source_mode.set_active(true);
            let source = action_state.borrow().mode == CompareMode::Source;
            action_ui.split_mode.set_active(true);
            let split = action_state.borrow().mode == CompareMode::Split;
            action_ui.result_mode.set_active(true);
            source && split && action_state.borrow().mode == CompareMode::Result
        } else if action_scenario == "viewport" {
            let fit_generation = action_state.borrow().scheduler.current_generation();
            for _ in 0..16 {
                viewport::change_view(&action_ui, &action_state, "fit");
            }
            let idle_fit = action_state.borrow().scheduler.current_generation() == fit_generation;
            viewport::change_view(&action_ui, &action_state, "actual");
            let pending_generation = action_state.borrow().scheduler.current_generation();
            for _ in 0..16 {
                viewport::change_view(&action_ui, &action_state, "in");
                viewport::change_view(&action_ui, &action_state, "out");
            }
            let shared_pending =
                action_state.borrow().scheduler.current_generation() == pending_generation;
            viewport::change_view(&action_ui, &action_state, "fit");
            let cancelled_generation = action_state.borrow().scheduler.current_generation();
            for _ in 0..16 {
                viewport::change_view(&action_ui, &action_state, "fit");
            }
            let repeated_fit = cancelled_generation > pending_generation
                && action_state.borrow().scheduler.current_generation() == cancelled_generation;
            viewport::change_view(&action_ui, &action_state, "actual");
            let scale = action_state.borrow().viewport.scale.unwrap();
            let actual = (scale * action_ui.canvas.scale_factor() as f64 - 1.0).abs() < 1e-12;
            action_state.borrow_mut().viewport.pan = [31.0, -27.0];
            action_ui.canvas.queue_draw();
            idle_fit
                && shared_pending
                && repeated_fit
                && actual
                && action_state.borrow().session.undo_len() == initial_history
        } else if action_scenario == "voronoi" {
            action_ui.voronoi_matching.set_selected(1);
            action_ui.voronoi_matching.set_selected(2);
            let no_op_generation = action_state.borrow().scheduler.current_generation();
            let no_op_history = action_state.borrow().session.undo_len();
            action_ui.voronoi_matching.set_selected(2);
            let no_op = action_state.borrow().scheduler.current_generation() == no_op_generation
                && action_state.borrow().session.undo_len() == no_op_history;
            let adjusted =
                cloned_control(&action_ui.audit_site_influence).is_some_and(|influence| {
                    let previous = influence.value();
                    influence.set_value(if previous < 3.9 {
                        previous + 0.1
                    } else {
                        previous - 0.1
                    });
                    influence.value() != previous
                });
            let expanded =
                cloned_control(&action_ui.audit_other_site_expander).is_some_and(|row| {
                    row.set_expanded(true);
                    row.is_expanded()
                });
            no_op && adjusted && expanded
        } else if action_scenario == "picker" {
            let selected_before = action_state.borrow().session.selection().selected;
            let colors_before = action_state
                .borrow()
                .session
                .document()
                .and_then(|document| {
                    let site = document.recipe.voronoi.site(selected_before?)?;
                    Some((site.source_color, site.target_color))
                });
            let cancelled_draft =
                cloned_control(&action_ui.audit_site_source).is_some_and(|button| {
                    button.emit_clicked();
                    if let Some(entry) = cloned_control(&action_ui.audit_picker_hex) {
                        entry.set_text("#E85D04");
                        entry.emit_activate();
                    }
                    if let Some(cancel) = cloned_control(&action_ui.audit_picker_cancel) {
                        cancel.emit_clicked();
                    }
                    action_state.borrow().session.undo_len() == initial_history
                });
            let opened = cloned_control(&action_ui.audit_site_target).is_some_and(|button| {
                button.emit_clicked();
                action_state.borrow().picker_visible
            });
            let edited = cloned_control(&action_ui.audit_picker_hex).is_some_and(|entry| {
                entry.set_text("#2F80ED");
                entry.emit_activate();
                true
            });
            let committed = cloned_control(&action_ui.audit_picker_select).is_some_and(|button| {
                button.emit_clicked();
                true
            });
            let target_only = action_state
                .borrow()
                .session
                .document()
                .is_some_and(|document| {
                    let Some(site) =
                        selected_before.and_then(|id| document.recipe.voronoi.site(id))
                    else {
                        return false;
                    };
                    colors_before.is_some_and(|(source, target)| {
                        site.source_color == source && site.target_color != target
                    })
                });
            cancelled_draft
                && opened
                && edited
                && committed
                && target_only
                && action_state.borrow().session.selection().selected == selected_before
        } else if action_scenario == "presets" {
            let selected = action_ui
                .window
                .application()
                .and_then(|app| app.lookup_action("select-preset"));
            if let Some(selected) = selected {
                selected.activate(None);
            }
            let selected =
                action_ui.preset_dialog.is_visible() && action_ui.preset_model.n_items() > 1;
            if selected {
                action_ui.preset_dropdown.set_selected(1);
                action_ui.preset_apply.emit_clicked();
                if let Some(save) = action_ui
                    .window
                    .application()
                    .and_then(|app| app.lookup_action("save-preset"))
                {
                    save.activate(None);
                }
                if let Some(cancel) = cloned_control(&action_ui.audit_preset_cancel) {
                    cancel.emit_clicked();
                }
            }
            selected
        } else if action_scenario == "responsive" {
            action_ui.window.set_default_size(700, 700);
            action_ui.sidebar_button.set_active(false);
            !action_ui.inspector_scroll.is_visible()
        } else {
            let Some((_, token)) = begin_job(
                &action_ui,
                &action_state,
                "Audit cancellable file operation…",
            ) else {
                return;
            };
            action_ui.cancel.emit_clicked();
            let cancelled = !token.is_current();
            let acknowledged = action_state
                .borrow_mut()
                .jobs
                .acknowledge(token.generation());
            finish_job(&action_ui, &action_state);
            cancelled && acknowledged
        };
        action_log.event(
            if action_ok { "action" } else { "fail" },
            "retained-controls",
            "exercise",
            serde_json::json!({"success": action_ok}),
        );
    });

    let assert_ui = ui.clone();
    let assert_state = state.clone();
    let assert_log = log.clone();
    let assert_scenario = scenario.clone();
    let window = ui.window.clone();
    glib::timeout_add_local_once(
        std::time::Duration::from_millis(if scenario == "viewport" { 2000 } else { 450 }),
        move || {
            let current = assert_state.borrow();
            let common = current.session.document().is_some()
                && !current.jobs.is_busy()
                && !current.picker_visible
                && assert_ui.result_mode.is_sensitive()
                && assert_ui.source_mode.is_sensitive()
                && assert_ui.split_mode.is_sensitive();
            let scenario_ok = if assert_scenario == "shell" {
                current.mode == CompareMode::Result
                    && assert_ui.result_mode.is_active()
                    && assert_ui.window.width() > 0
                    && assert_ui.window.height() > 0
            } else if assert_scenario == "viewport" {
                let document = current.session.document().unwrap();
                let rect = current.viewport.rect(
                    [document.source.width, document.source.height],
                    [
                        assert_ui.canvas.width() as f64,
                        assert_ui.canvas.height() as f64,
                    ],
                );
                let physical_width = rect.width * assert_ui.canvas.scale_factor() as f64;
                current.detail_result.is_some()
                    && (physical_width - document.source.width as f64).abs() < 1e-9
                    && current.session.undo_len() == initial_history
                    && current.viewport.pan == [31.0, -27.0]
                    && rect
                        .position(rect.point([0.4, 0.6]))
                        .is_some_and(|p| (p[0] - 0.4).abs() < 1e-12 && (p[1] - 0.6).abs() < 1e-12)
            } else if assert_scenario == "voronoi" {
                current.session.document().is_some_and(|document| {
                    document.recipe.voronoi.matching == VoronoiMatching::Hsv
                        && document.recipe.voronoi.transition
                            == chromiator::document::TransitionProfile::HARD
                        && current.session.selection().selected
                            == current.session.selection().expanded
                        && current.session.selection().expanded.is_some()
                        && document
                            .recipe
                            .voronoi
                            .sites
                            .iter()
                            .map(|site| (site.source_color, site.target_color))
                            .eq(initial_colors.iter().copied())
                }) && current.scheduler.current_generation() > initial_generation
                    && current.session.undo_len() > initial_history
                    && assert_ui.audit_site_source.borrow().is_some()
                    && assert_ui.audit_site_target.borrow().is_some()
            } else if assert_scenario == "picker" {
                !current.picker_visible
                    && current.session.undo_len() == initial_history + 1
                    && current.scheduler.current_generation() > initial_generation
                    && current.session.selection().selected.is_some()
            } else if assert_scenario == "presets" {
                !current.picker_visible
                    && !assert_ui.preset_dialog.is_visible()
                    && assert_ui.audit_preset_name.borrow().is_none()
                    && current.session.undo_len() == initial_history + 1
                    && current.scheduler.current_generation() > initial_generation
            } else if assert_scenario == "responsive" {
                !assert_ui.inspector_scroll.is_visible()
                    && assert_ui.canvas.width() > 0
                    && assert_ui.canvas.height() > 0
                    && assert_ui.sidebar_button.is_sensitive()
            } else {
                !current.jobs.is_busy()
                    && current.session.undo_len() == initial_history
                    && current.scheduler.current_generation() == initial_generation
                    && assert_ui.open.is_sensitive()
                    && assert_ui.save_as.is_sensitive()
                    && assert_ui.export.is_sensitive()
            };
            let valid = common && scenario_ok;
            assert_log.event(
            if valid { "assert" } else { "fail" },
            "retained-controls",
            "readback",
            serde_json::json!({
                "valid": valid,
                "matching": current.session.document().map(|document| format!("{:?}", document.recipe.voronoi.matching)),
                "generation_delta": current.scheduler.current_generation().saturating_sub(initial_generation),
                "history_delta": current.session.undo_len().saturating_sub(initial_history),
                "expanded_site": current.session.selection().expanded,
                "window": [assert_ui.window.width(), assert_ui.window.height()],
                "scale_factor": assert_ui.canvas.scale_factor(),
                "viewport_scale": current.viewport.scale,
            }),
        );
            drop(current);
            log.event("settled", "scenario", "complete", serde_json::Value::Null);
            if let Some(app) = window.application() {
                app.quit();
            }
        },
    );
}

fn run_savepoint_audit(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, log: AuditLog) {
    let output = log.path.with_extension("chromiator");
    ui.hue.set_value(11.0);
    state.borrow_mut().project_path = Some(output.clone());
    ui.save.emit_clicked();
    let ui = ui.clone();
    let state = state.clone();
    let started = Instant::now();
    let mut edited = false;
    glib::timeout_add_local(std::time::Duration::from_millis(30), move || {
        if started.elapsed().as_secs() > 12 {
            log.event("fail", "savepoint", "timeout", serde_json::Value::Null);
            if let Some(app) = ui.window.application() {
                app.quit();
            }
            return glib::ControlFlow::Break;
        }
        if state.borrow().jobs.is_busy() {
            return glib::ControlFlow::Continue;
        }
        if !edited {
            if state.borrow().session.is_dirty() || !output.is_file() {
                return glib::ControlFlow::Continue;
            }
            let disk_matches = project::open(&output)
                .is_ok_and(|d| d.recipe == state.borrow().session.document().unwrap().recipe);
            ui.hue.set_value(31.0);
            let dirty = state.borrow().session.is_dirty() && ui.save.is_sensitive();
            if let Some(action) = ui
                .window
                .application()
                .and_then(|app| app.lookup_action("creative-undo"))
            {
                action.activate(None);
            }
            let clean = !state.borrow().session.is_dirty() && !ui.save.is_sensitive();
            log.event(if disk_matches && dirty && clean { "action" } else { "fail" }, "savepoint", "save-edit-undo", serde_json::json!({"disk_matches": disk_matches, "dirty_after_edit": dirty, "clean_after_undo": clean}));
            edited = true;
            return glib::ControlFlow::Continue;
        }
        if ui.status.label() != state.borrow().session.preview_status() {
            return glib::ControlFlow::Continue;
        }
        let valid = !ui.save.is_sensitive()
            && !state.borrow().session.is_dirty()
            && state.borrow().session.can_redo();
        log.event(
            if valid { "assert" } else { "fail" },
            "savepoint",
            "preview-readback",
            serde_json::json!({"valid": valid, "status": ui.status.label().to_string()}),
        );
        log.event("settled", "scenario", "complete", serde_json::Value::Null);
        if let Some(app) = ui.window.application() {
            app.quit();
        }
        glib::ControlFlow::Break
    });
}

/// Exercise the real collapsed GtkExpander and GTK focus, not just region arithmetic.
fn run_focus_regions_audit(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, log: AuditLog) {
    let ui = ui.clone();
    let state = state.clone();
    let generation = state.borrow().scheduler.current_generation();
    let history = state.borrow().session.undo_len();
    ui.mapping_panel.set_expanded(false);
    ui.voronoi_panel.set_expanded(false);
    ui.canvas.grab_focus();
    let sequence = [
        (false, 1),
        (false, 2),
        (false, 0),
        (true, 2),
        (true, 1),
        (true, 0),
    ];
    let mut index = 0;
    let mut pending = false;
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        if pending {
            let focus = gtk::prelude::GtkWindowExt::focus(&ui.window);
            let expected = sequence[index].1;
            let valid = focus.as_ref().is_some_and(|widget| match expected {
                1 => {
                    widget == ui.voronoi_matching.upcast_ref::<gtk::Widget>()
                        || widget.is_ancestor(&ui.voronoi_matching)
                }
                2 => {
                    widget == ui.groups.upcast_ref::<gtk::Widget>()
                        || widget.is_ancestor(&ui.groups)
                }
                _ => widget == ui.canvas.upcast_ref::<gtk::Widget>(),
            });
            log.event(
                if valid { "assert" } else { "fail" },
                "focus",
                "region",
                serde_json::json!({"step": index, "backwards": sequence[index].0,
                    "expected": expected, "valid": valid,
                    "mapping_expanded": ui.mapping_panel.is_expanded(),
                    "sites_expanded": ui.voronoi_panel.is_expanded()}),
            );
            if !valid {
                if let Some(app) = ui.window.application() {
                    app.quit();
                }
                return glib::ControlFlow::Break;
            }
            index += 1;
            if index == sequence.len() {
                let current = state.borrow();
                let valid = current.scheduler.current_generation() == generation
                    && current.session.undo_len() == history;
                log.event(
                    if valid { "assert" } else { "fail" },
                    "document",
                    "unchanged",
                    serde_json::json!({"valid": valid}),
                );
                log.event("settled", "scenario", "complete", serde_json::Value::Null);
                if let Some(app) = ui.window.application() {
                    app.quit();
                }
                return glib::ControlFlow::Break;
            }
        }
        focus_editing_region(&ui, sequence[index].0);
        pending = true;
        glib::ControlFlow::Continue
    });
}
