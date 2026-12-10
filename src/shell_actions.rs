//! GTK shell actions and asynchronous file-job presentation.
//!
//! Background work communicates through `app_job::Work`; widgets only start jobs and render
//! admitted results on the main loop.

use super::*;

pub(super) fn mode_handler(
    button: &gtk::ToggleButton,
    mode: CompareMode,
    canvas: &gtk::DrawingArea,
    state: Rc<RefCell<State>>,
) {
    let c = canvas.clone();
    button.connect_toggled(move |b| {
        if b.is_active() {
            state.borrow_mut().mode = mode;
            c.set_cursor_from_name(None);
            c.set_tooltip_text(Some(if mode == CompareMode::Split {
                "Result is on the left; Source is on the right. Click the visible image color to add a site. Drag the divider or use Left/Right to move the split. When zoomed, drag between markers to pan; Space+drag pans anywhere. Scroll pans; Ctrl+wheel zooms."
            } else {
                "Click an image color to add a site: Source samples attach to the image; Result samples are detached. When zoomed, drag between markers to pan; Space+drag pans anywhere. Scroll pans; Ctrl+wheel zooms."
            }));
            c.queue_draw();
        }
    });
}

pub(super) fn replacement_handler(
    button: &gtk::Button,
    replacement: Replacement,
    ui: &Rc<Ui>,
    state: Rc<RefCell<State>>,
) {
    let ui = ui.clone();
    button.connect_clicked(move |_| request_replacement(replacement, &ui, &state));
}

fn preset_load_filter() -> gtk::FileFilter {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Chromiator projects and presets"));
    filter.add_suffix("chromiator");
    filter.add_suffix("json");
    filter
}

pub(super) fn load_preset_dialog(ui: &Rc<Ui>, state: &Rc<RefCell<State>>) {
    if !preset_actions_allowed(ui, state) {
        return;
    }
    let filter = preset_load_filter();
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = gtk::FileDialog::builder()
        .title("Load Preset")
        .filters(&filters)
        .default_filter(&filter)
        .build();
    let window = ui.window.clone();
    let ui = ui.clone();
    let state = state.clone();
    set_preset_dialog_open(&ui, &state, true);
    glib::spawn_future_local(async move {
        let path = dialog
            .open_future(Some(&window))
            .await
            .ok()
            .and_then(|file| file.path());
        set_preset_dialog_open(&ui, &state, false);
        if let Some(path) = path {
            start_preset_load(&ui, &state, path);
        }
    });
}

fn start_preset_load(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, path: PathBuf) {
    let Some((sender, token)) = begin_job(ui, state, "Reading preset file…") else {
        return;
    };
    thread::spawn(move || {
        let generation = token.generation();
        let _ = sender.send(Work::Progress(generation, 0.1, "Validating preset file…"));
        let result = Preset::load_from_file(&path)
            .and_then(|preset| {
                if token.is_current() {
                    Ok(preset)
                } else {
                    anyhow::bail!("preset load cancelled")
                }
            })
            .map_err(|error| format!("{error:#}"));
        let _ = sender.send(Work::PresetLoaded(generation, Box::new(result)));
    });
}

fn request_replacement(replacement: Replacement, ui: &Rc<Ui>, state: &Rc<RefCell<State>>) {
    let dirty = state
        .borrow()
        .session
        .document()
        .is_some_and(|document| document.dirty);
    if !dirty {
        execute_replacement(replacement, ui, state);
        return;
    }
    let (name, save_destination) = {
        let current = state.borrow();
        let name = current.session.document().map(|document| chromiator::workflow::document_name(&document.source_name, current.project_path.as_deref())).unwrap_or_else(|| "this document".into());
        let destination = current.project_path.as_ref().map(|path| format!("Save writes {}.", path.display()))
            .unwrap_or_else(|| "Save creates a separate editable Chromiator project; the source image is unchanged.".into());
        (name, destination)
    };
    let dialog = native_dialog::AlertDialog::builder()
        .heading(format!("Save changes to {name} before opening another document?"))
        .body(format!("{save_destination} Save continues only after writing succeeds. Discard continues without saving; Cancel keeps this document. Choosing or opening another file can still be cancelled without replacing this one."))
        .build();
    dialog.add_response("cancel", "Cancel");
    dialog.add_response("save", "Save");
    dialog.add_response("discard", "Discard");
    dialog.set_response_appearance("discard", native_dialog::ResponseAppearance::Destructive);
    let ui = ui.clone();
    let state = state.clone();
    glib::spawn_future_local(async move {
        match dialog.choose_future(Some(&ui.window)).await.as_str() {
            "save" => {
                state.borrow_mut().pending_replacement = Some(replacement);
                ui.save.emit_clicked();
            }
            "discard" => execute_replacement(replacement, &ui, &state),
            _ => {}
        }
    });
}

fn execute_replacement(replacement: Replacement, ui: &Rc<Ui>, state: &Rc<RefCell<State>>) {
    match replacement {
        Replacement::OpenImageOrProject => {
            present_open_dialog(ui, state, OpenIntent::ImageOrProject)
        }
        Replacement::OpenProject => present_open_dialog(ui, state, OpenIntent::Project),
        Replacement::Example => start_example_open(ui, state),
    }
}

fn add_supported_raster_types(filter: &gtk::FileFilter) {
    for suffix in ["png", "jpg", "jpeg", "tif", "tiff", "webp", "bmp", "gif"] {
        filter.add_suffix(suffix);
    }
    for mime in [
        "image/png",
        "image/jpeg",
        "image/tiff",
        "image/webp",
        "image/bmp",
        "image/gif",
    ] {
        filter.add_mime_type(mime);
    }
}

fn open_filter(intent: OpenIntent) -> gtk::FileFilter {
    let filter = gtk::FileFilter::new();
    match intent {
        OpenIntent::Image => {
            filter.set_name(Some("Supported raster images"));
            add_supported_raster_types(&filter);
        }
        OpenIntent::Project => {
            filter.set_name(Some("Chromiator projects"));
            filter.add_suffix("chromiator");
        }
        OpenIntent::ImageOrProject => {
            filter.set_name(Some("Supported raster images and Chromiator projects"));
            add_supported_raster_types(&filter);
            filter.add_suffix("chromiator");
        }
    }
    filter
}

fn present_open_dialog(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, intent: OpenIntent) {
    let filter = open_filter(intent);
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = gtk::FileDialog::builder()
        .title(match intent {
            OpenIntent::Image => "Open Image",
            OpenIntent::Project => "Open Chromiator Project",
            OpenIntent::ImageOrProject => "Open Image or Project",
        })
        .filters(&filters)
        .default_filter(&filter)
        .build();
    let win = ui.window.clone();
    let state = state.clone();
    let ui = ui.clone();
    for button in [
        &ui.open,
        &ui.empty_open,
        &ui.empty_project,
        &ui.empty_example,
    ] {
        button.set_sensitive(false);
    }
    glib::spawn_future_local(async move {
        if let Some(path) = dialog
            .open_future(Some(&win))
            .await
            .ok()
            .and_then(|file| file.path())
        {
            start_path_open(&ui, &state, path, intent);
        } else {
            finish_job_controls(&ui, &state);
        }
    });
}

fn start_path_open(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, path: PathBuf, intent: OpenIntent) {
    let kind = intent.selected_kind(&path);
    let document_kind = match kind {
        OpenKind::Image => DocumentKind::Image,
        OpenKind::Project => DocumentKind::Project,
    };
    let label = match kind {
        OpenKind::Image => "Reading image file…",
        OpenKind::Project => "Reading project archive…",
    };
    let Some((sender, token)) = begin_job(ui, state, label) else {
        return;
    };
    thread::spawn(move || {
        let result = match kind {
            OpenKind::Project => project::open(&path)
                .map(|document| (document, Some(path.clone()), DocumentKind::Project)),
            OpenKind::Image => {
                open_raster_job(&path, &token, &sender).and_then(|(bytes, decoded)| {
                    let mut document = Document {
                        source_name: path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        source_bytes: bytes,
                        source: decoded.pixels,
                        interpretation: decoded.interpretation,
                        recipe: Recipe::default(),
                        export_defaults: ExportDefaults::default(),
                        dirty: false,
                    };
                    initialize_voronoi(&mut document, &token, &sender)?;
                    Ok((document, Some(path.clone()), DocumentKind::Image))
                })
            }
        }
        .and_then(|(document, project_path, document_kind)| {
            prepare_document(document, project_path, document_kind, &token, &sender)
        });
        let _ = sender.send(Work::Open(
            token.generation(),
            document_kind,
            Box::new(result.map_err(|error| format!("{error:#}"))),
        ));
    });
}

/// Startup-only recent-project action; reuse the existing cancellable open job.
pub(super) fn open_recent_project(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, path: PathBuf) {
    if !ui.empty_project.is_sensitive() || state.borrow().session.document().is_some() {
        return;
    }
    start_path_open(ui, state, path, OpenIntent::Project);
}

pub(super) fn start_example_open(ui: &Rc<Ui>, state: &Rc<RefCell<State>>) {
    let Some((sender, token)) = begin_job(ui, state, "Loading included Spectrum example…") else {
        return;
    };
    let cli = ui.cli.clone();
    thread::spawn(move || {
        let result = example::spectrum_document_cancellable(&token).and_then(|mut document| {
            if let Some(degrees) = cli.hue {
                document.recipe.set_hue_degrees(degrees);
            }
            apply_cli_recipe(&cli, &mut document.recipe);
            prepare_document(document, None, DocumentKind::Example, &token, &sender)
        });
        let _ = sender.send(Work::Open(
            token.generation(),
            DocumentKind::Example,
            Box::new(result.map_err(|error| format!("{error:#}"))),
        ));
    });
}

fn finish_job_controls(ui: &Ui, state: &Rc<RefCell<State>>) {
    for button in [
        &ui.open,
        &ui.empty_open,
        &ui.empty_project,
        &ui.empty_example,
    ] {
        button.set_sensitive(true);
    }
    let has_document = state.borrow().session.document().is_some();
    ui.save_as.set_sensitive(has_document);
    ui.export.set_sensitive(has_document);
    sync_document_history_ui(ui, state);
}

async fn confirm_final_destination(window: &gtk::Window, chosen: &std::path::Path, final_path: &std::path::Path, kind: &str) -> bool {
    if chosen == final_path || !final_path.exists() { return true; }
    let confirm = native_dialog::AlertDialog::builder().heading(format!("Replace existing {kind}?"))
        .body(format!("{} already exists. Replace it?", final_path.display())).build();
    confirm.add_response("cancel", "Cancel");
    confirm.add_response("replace", "Replace");
    confirm.set_response_appearance("replace", native_dialog::ResponseAppearance::Destructive);
    confirm.choose_future(Some(window)).await == "replace"
}

pub(super) fn save_handler(
    button: &gtk::Button,
    ui: &Rc<Ui>,
    state: Rc<RefCell<State>>,
    force_as: bool,
) {
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        // Drop the read guard before begin_job needs mutable application state.
        let existing_path = state.borrow().project_path.clone();
        if !force_as && let Some(path) = existing_path {
            start_project_save(&ui, &state, path);
            return;
        }
        let suggested = {
            let current = state.borrow();
            current.project_path.as_ref().and_then(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned())
                .or_else(|| current.session.document().map(|document| chromiator::workflow::suggested_project_name(&document.source_name)))
                .unwrap_or_else(|| "Untitled.chromiator".into())
        };
        let dialog = gtk::FileDialog::builder()
            .title("Save Project As")
            .initial_name(suggested)
            .default_filter(&open_filter(OpenIntent::Project))
            .build();
        let win = ui.window.clone();
        let s = state.clone();
        let u = ui.clone();
        ui.save.set_sensitive(false);
        ui.save_as.set_sensitive(false);
        glib::spawn_future_local(async move {
            let path = creatiator::choose_save_path(&dialog, win.upcast_ref(), ensure_project_extension).await.ok().flatten();
            if let Some((path, final_path)) = path {
                if confirm_final_destination(win.upcast_ref(), &path, &final_path, "project").await {
                    start_project_save(&u, &s, final_path);
                } else {
                    s.borrow_mut().pending_replacement = None;
                    finish_job_controls(&u, &s);
                    sync_document_history_ui(&u, &s);
                }
            } else {
                s.borrow_mut().pending_replacement = None;
                sync_document_history_ui(&u, &s);
                u.save_as
                    .set_sensitive(s.borrow().session.document().is_some());
            }
        });
    });
}

fn start_project_save(ui: &Rc<Ui>, state: &Rc<RefCell<State>>, path: PathBuf) {
    let (document, sender) = {
        let state = state.borrow();
        (state.session.document_cloned(), state.sender.clone())
    };
    if let Some(document) = document {
        let Some((_, token)) = begin_job(ui, state, "Serializing project manifest…") else {
            return;
        };
        thread::spawn(move || {
            let generation = token.generation();
            let result = project::save_cancellable(&path, &document, &token, |fraction, label| {
                let _ = sender.send(Work::Progress(generation, fraction, label));
            })
            .map(|_| path)
            .map_err(|error| format!("{error:#}"));
            let _ = sender.send(Work::Save(generation, result));
        });
    }
}

pub(super) fn export_handler(button: &gtk::Button, ui: &Rc<Ui>, state: Rc<RefCell<State>>) {
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        ui.export.set_sensitive(false);
        let (previous, source_name) = {
            let current = state.borrow();
            let Some(document) = current.session.document() else { return; };
            (ExportFormat::from_defaults(&document.export_defaults), document.source_name.clone())
        };
        let choose = native_dialog::AlertDialog::builder()
            .heading("Export image")
            .body("PNG 8-bit is ready for sharing and supports transparency. PNG 16-bit keeps finer color steps for further editing. OpenEXR keeps linear-light floating-point colors for compatible editing tools. Save a Chromiator project to keep editable sites and settings.")
            .build();
        choose.add_response("cancel", "Cancel");
        choose.add_response("previous", &format!("Use {}", previous.label()));
        choose.set_default_response("previous");
        for (id, format) in [("p8", ExportFormat::Png8), ("p16", ExportFormat::Png16), ("exr", ExportFormat::OpenExr32Float)] {
            if format != previous { choose.add_response(id, format.label()); }
        }
        let win = ui.window.clone(); let state = state.clone(); let ui = ui.clone();
        glib::spawn_future_local(async move {
            let format = match choose.choose_future(Some(&win)).await.as_str() {
                "previous" => previous, "p8" => ExportFormat::Png8, "p16" => ExportFormat::Png16,
                "exr" => ExportFormat::OpenExr32Float, _ => { ui.export.set_sensitive(true); return; }
            };
            let dialog = gtk::FileDialog::builder().title(format.description()).initial_name(format.suggested_name(&source_name)).build();
            if let Some((chosen_path, path)) = creatiator::choose_save_path(&dialog, win.upcast_ref(), |path| format.ensure_extension(path)).await.ok().flatten() {
                if !confirm_final_destination(win.upcast_ref(), &chosen_path, &path, "image").await {
                    ui.export.set_sensitive(true);
                    return;
                }
                let (document, sender) = { let state = state.borrow(); (state.session.document_cloned(), state.sender.clone()) };
                if let Some(document) = document {
                    let Some((_, token)) = begin_job(&ui, &state, "Processing full-resolution rows…") else {
                        return;
                    };
                    thread::spawn(move || { let generation = token.generation(); let result = export::export_recipe_cancellable(&path, &document.source, &document.recipe, format, &token, |fraction, label| { let _ = sender.send(Work::Progress(generation, fraction, label)); }).map(|_| path).map_err(|error| format!("{error:#}")); let _ = sender.send(Work::Export(generation, format, result)); });
                }
            } else { ui.export.set_sensitive(true); }
        });
    });
}

pub(super) fn poll(ui: &Rc<Ui>, state: Rc<RefCell<State>>) {
    let ui = ui.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(30), move || {
        let preview = { state.borrow().scheduler.try_latest() };
        if let Some(preview) = preview {
            let mut s = state.borrow_mut();
            if let Some((image, source, result)) = preview.detail {
                s.detail_result = Some(image);
                s.detail_source_pixbuf = Some(pixbuf(source));
                s.detail_result_pixbuf = Some(pixbuf(result));
            }
            s.result_pixbuf = Some(pixbuf(preview.display));
            s.result = Some(preview.image);
            s.coverage = preview.coverage;
            drop(s);
            refresh_voronoi_ui(&ui, &state);
            ui.canvas.queue_draw();
            sync_document_history_ui(&ui, &state);
            let current = state.borrow();
            if !current.jobs.is_busy() {
                ui.status.set_label(current.session.preview_status());
            }
        }
        let work: Vec<_> = { state.borrow().receiver.try_iter().collect() };
        for w in work {
            match w {
                Work::Progress(generation, fraction, label) => {
                    let accepted = {
                        let mut state = state.borrow_mut();
                        state.jobs.is_current(generation)
                            && state.progress.accept(generation, fraction)
                    };
                    if accepted {
                        ui.progress.set_fraction(fraction);
                        ui.status.set_label(label);
                    }
                }
                Work::Open(generation, attempted_kind, result) => {
                    let current = state.borrow().jobs.is_current(generation);
                    if !state.borrow_mut().jobs.acknowledge(generation) {
                        continue;
                    }
                    finish_job(&ui, &state);
                    if !current {
                        resolve_pending_after_save(
                            &mut state.borrow_mut().pending_replacement,
                            SaveResolution::Cancelled,
                        );
                        ui.status.set_label("Cancelled");
                        continue;
                    }
                    match *result {
                        Ok((
                            mut d,
                            path,
                            document_kind,
                            preview_source,
                            result,
                            source_display,
                            result_display,
                            coverage,
                        )) => {
                            // Keep the inspector and reopened recipe synchronized without
                            // treating initialization as a creative edit.
                            ui.syncing.set(true);
                            ui.hue.set_value(d.recipe.hue_degrees() as f64);
                            ui.syncing.set(false);
                            let profile = match d.interpretation.profile {
                                ProfileInterpretation::UntaggedAssumedSrgb => {
                                    "untagged; assumed sRGB"
                                }
                                ProfileInterpretation::EmbeddedProfileConvertedToSrgb => {
                                    "embedded profile converted to sRGB"
                                }
                            };
                            let pipeline_profile = match d.interpretation.profile {
                                ProfileInterpretation::UntaggedAssumedSrgb => "sRGB assumed",
                                ProfileInterpretation::EmbeddedProfileConvertedToSrgb => {
                                    "ICC → sRGB"
                                }
                            };
                            d.dirty = false;
                            if let Some(index) = ui.cli.lock_site
                                && let Some(site) =
                                    d.recipe.voronoi.sites.get_mut(index.saturating_sub(1))
                            {
                                site.locked = true;
                            }
                            let mut s = state.borrow_mut();
                            s.scheduler.invalidate();
                            s.source_pixbuf = Some(pixbuf(source_display));
                            s.result_pixbuf = Some(pixbuf(result_display));
                            s.result = Some(result);
                            s.viewport = chromiator::canvas::Viewport::default();
                            s.detail_result = None;
                            s.detail_source_pixbuf = None;
                            s.detail_result_pixbuf = None;
                            s.preview_source = Some(preview_source);
                            s.coverage = coverage;
                            if let Err(error) = s.session.load(d) {
                                drop(s);
                                self::error(&ui, "Could not open document", &error.to_string());
                                continue;
                            }
                            s.project_path = (document_kind == DocumentKind::Project).then(|| path.clone()).flatten();
                            s.source_path = (document_kind == DocumentKind::Image).then(|| path.clone()).flatten();
                            s.document_kind = document_kind;
                            drop(s);
                            if document_kind == DocumentKind::Project && let Some(path) = path {
                                welcome::remember(&ui, &state, &path);
                            }
                            ui.voronoi_panel.set_visible(true);
                            ui.pipeline_status.set_label(&format!(
                                "32-bit float · Linear sRGB · {pipeline_profile}"
                            ));
                            ui.pipeline_status.set_tooltip_text(Some(&format!(
                                "Straight-alpha linear-sRGB RGBA f32; {profile}; preview quantizes once for display"
                            )));
                            {
                                let mut s = state.borrow_mut();
                                if let Some(index) = ui.cli.select_site {
                                    let site = s
                                        .session
                                        .document()
                                        .and_then(|document| {
                                            document
                                                .recipe
                                                .voronoi
                                                .sites
                                                .get(index.saturating_sub(1))
                                        })
                                        .map(|site| site.id);
                                    s.session.select(site, false);
                                    s.session.set_expanded(site);
                                }
                                s.sampling = ui.cli.sampling;
                            }
                            if ui.cli.sampling.is_some() {
                                ui.source_mode.set_active(true);
                            }
                            refresh_voronoi_ui(&ui, &state);
                            refresh_preset_ui(&ui, &state, false);
                            sync_recipe_controls(&ui, &state);
                            ui.stack.set_visible_child_name("document");
                            ui.save.set_sensitive(false);
                            ui.save_as.set_sensitive(true);
                            ui.export.set_sensitive(true);
                            sync_contextual_chrome(&ui, &state);
                            sync_document_history_ui(&ui, &state);
                            match ui.cli.sampling {
                                Some(SamplingState::AddColor) => ui.status.set_label("Click a visible image color to create a site — Escape cancels"),
                                Some(SamplingState::AddSample) => ui.status.set_label("Click a visible source color to reattach Source and reset Target — Escape cancels"),
                                None => ui.status.set_label("Ready"),
                            }
                            ui.canvas.queue_draw();
                            if ui.cli.screenshot.is_some()
                                && ui.cli.window_size.is_some_and(|(width, _)| width <= 800)
                            {
                                ui.sidebar_button.set_active(true);
                            }
                            if ui.cli.show_color_picker {
                                present_color_picker(
                                    &ui,
                                    &state,
                                    ui.cli.color_model,
                                    PickerPurpose::Target,
                                );
                            }
                            if ui.cli.show_preset_dialog {
                                present_save_preset(&ui, &state);
                            }
                            schedule_cli_screenshot(&ui, &state);
                        }
                        Err(e) => {
                            let has_document = state.borrow().session.document().is_some();
                            ui.save_as.set_sensitive(has_document);
                            ui.export.set_sensitive(has_document);
                            let heading = match attempted_kind {
                                DocumentKind::Project => "Could not open project",
                                DocumentKind::Example => "Could not load included example",
                                _ => "Could not open image",
                            };
                            error(&ui, heading, &e);
                        }
                    }
                }
                Work::PresetLoaded(generation, result) => {
                    let current = state.borrow().jobs.is_current(generation);
                    if !state.borrow_mut().jobs.acknowledge(generation) {
                        continue;
                    }
                    finish_job(&ui, &state);
                    if !current {
                        ui.status.set_label("Cancelled");
                        continue;
                    }
                    match *result {
                        Ok(preset) => super::apply_loaded_preset(&ui, &state, preset),
                        Err(error) => self::error(&ui, "Could not load preset", &error),
                    }
                }
                Work::Save(generation, result) => {
                    let current = state.borrow().jobs.is_current(generation);
                    if !state.borrow_mut().jobs.acknowledge(generation) {
                        continue;
                    }
                    finish_job(&ui, &state);
                    if !current {
                        resolve_pending_after_save(
                            &mut state.borrow_mut().pending_replacement,
                            SaveResolution::Cancelled,
                        );
                        ui.status.set_label("Cancelled");
                        continue;
                    }
                    match result {
                        Ok(path) => {
                            let replacement = {
                                let mut s = state.borrow_mut();
                                s.project_path = Some(path.clone());
                                s.document_kind = DocumentKind::Project;
                                mark_document_saved(&mut s);
                                resolve_pending_after_save(
                                    &mut s.pending_replacement,
                                    SaveResolution::CurrentSuccess,
                                )
                            };
                            ui.save.set_sensitive(false);
                            ui.save_as.set_sensitive(true);
                            sync_document_history_ui(&ui, &state);
                            ui.status.set_label(&format!("Saved {}", path.display()));
                            welcome::remember(&ui, &state, &path);
                            if let Some(replacement) = replacement {
                                execute_replacement(replacement, &ui, &state);
                            }
                        }
                        Err(e) => {
                            resolve_pending_after_save(
                                &mut state.borrow_mut().pending_replacement,
                                SaveResolution::Failed,
                            );
                            error(&ui, "Save failed", &e)
                        }
                    }
                }
                Work::Export(generation, format, result) => {
                    let current = state.borrow().jobs.is_current(generation);
                    if !state.borrow_mut().jobs.acknowledge(generation) {
                        continue;
                    }
                    finish_job(&ui, &state);
                    if !current {
                        ui.status.set_label("Cancelled");
                        continue;
                    }
                    match result {
                        Ok(path) => {
                            state.borrow_mut().session.remember_export_format(format);
                            sync_document_history_ui(&ui, &state);
                            ui.status.set_label(&format!("Exported {}", path.display()));
                        }
                        Err(e) => error(&ui, "Export failed", &e),
                    }
                }
            }
        }
        maybe_start_ui_audit(&ui, &state);
        glib::ControlFlow::Continue
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_info(name: &str) -> gio::FileInfo {
        let info = gio::FileInfo::new();
        info.set_display_name(name);
        let suffix = name
            .rsplit_once('.')
            .map(|(_, suffix)| suffix.to_ascii_lowercase());
        let mime = match suffix.as_deref() {
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("tif" | "tiff") => "image/tiff",
            Some("webp") => "image/webp",
            Some("bmp") => "image/bmp",
            Some("gif") => "image/gif",
            Some("svg") => "image/svg+xml",
            _ => "application/octet-stream",
        };
        info.set_content_type(mime);
        info
    }

    /// Exercises GTK's chooser filter rather than a duplicate extension predicate.
    #[test]
    #[ignore = "requires a display; run in the private Sway session"]
    fn project_filter_accepts_chromiator_files() {
        gtk::init().expect("GTK display required for file-filter regression");
        let filter = open_filter(OpenIntent::Project);
        for (name, expected) in [
            ("Artwork.chromiator", true),
            ("Artwork.CHROMIATOR", true),
            ("Artwork.ChRoMiAtOr", true),
            ("Artwork.threshiator", false),
            ("Artwork.chromiator.bak", false),
            ("Artwork.png", false),
        ] {
            let info = file_info(name);
            assert_eq!(filter.match_(&info), expected, "chooser filter: {name}");
        }
    }

    #[test]
    #[ignore = "requires a display; run in the private Sway session"]
    fn image_only_filter_accepts_supported_rasters_without_projects() {
        gtk::init().expect("GTK display required for file-filter regression");
        let filter = open_filter(OpenIntent::Image);
        for (name, expected) in [
            ("Artwork.png", true),
            ("Artwork.JPG", true),
            ("Artwork.tiff", true),
            ("Artwork.webp", true),
            ("Artwork.bmp", true),
            ("Artwork.gif", true),
            ("Artwork.chromiator", false),
            ("Artwork.svg", false),
            ("Artwork.exr", false),
        ] {
            let info = file_info(name);
            assert_eq!(filter.match_(&info), expected, "chooser filter: {name}");
        }
    }

    #[test]
    #[ignore = "requires a display; run in the private Sway session"]
    fn combined_open_filter_accepts_supported_rasters_and_projects() {
        gtk::init().expect("GTK display required for file-filter regression");
        let filter = open_filter(OpenIntent::ImageOrProject);
        for (name, expected) in [
            ("Artwork.png", true),
            ("Artwork.JPG", true),
            ("Artwork.tiff", true),
            ("Artwork.webp", true),
            ("Artwork.bmp", true),
            ("Artwork.gif", true),
            ("Artwork.chromiator", true),
            ("Artwork.CHROMIATOR", true),
            ("Artwork.threshiator", false),
            ("Artwork.svg", false),
            ("Artwork.exr", false),
        ] {
            let info = file_info(name);
            assert_eq!(filter.match_(&info), expected, "chooser filter: {name}");
        }
    }

    #[test]
    #[ignore = "requires a display; run in the private Sway session"]
    fn preset_load_filter_accepts_current_project_and_json_files() {
        gtk::init().expect("GTK display required for file-filter regression");
        let filter = preset_load_filter();
        for (name, expected) in [
            ("Artwork.chromiator", true),
            ("Artwork.CHROMIATOR", true),
            ("Arcade Four.json", true),
            ("Arcade Four.JSON", true),
            ("Artwork.png", false),
        ] {
            let info = gio::FileInfo::new();
            info.set_display_name(name);
            assert_eq!(filter.match_(&info), expected, "chooser filter: {name}");
        }
    }
}
