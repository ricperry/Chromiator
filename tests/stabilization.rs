use chromiator::{document::PixelImage, example, processing, scheduler::LatestGeneration, voronoi};

#[test]
fn palette_cancellation_in_either_source_pass_returns_no_partial_sites() {
    let source = PixelImage::new(256, 128, vec![[0.2, 0.4, 0.1, 1.0]; 256 * 128]).unwrap();
    for cancel_at in [0.1, 0.5] {
        let generations = LatestGeneration::default();
        let token = generations.begin_token();
        let mut reached = false;
        assert!(
            voronoi::auto_initialize_cancellable(&source, &token, |progress| {
                if progress >= cancel_at {
                    reached = true;
                    generations.cancel();
                }
            })
            .is_none()
        );
        assert!(reached, "must exercise the requested pass");
        let replacement = generations.begin_token();
        assert!(
            !voronoi::auto_initialize_cancellable(&source, &replacement, |_| {})
                .unwrap()
                .sites
                .is_empty()
        );
    }
}

#[test]
fn cancellable_palette_preserves_real_example_sites_and_processed_pixels() {
    let document = example::spectrum_document().unwrap();
    let token = LatestGeneration::default().begin_token();
    let actual = voronoi::auto_initialize_cancellable(&document.source, &token, |_| {}).unwrap();
    assert_eq!(actual, document.recipe.voronoi);
    let mut recipe = document.recipe.clone();
    recipe.voronoi = actual;
    assert_eq!(
        processing::process(&document.source, &recipe).pixels,
        processing::process(&document.source, &document.recipe).pixels
    );
}

#[test]
#[ignore = "coordinated release-only 8MP palette and cancellation measurement"]
fn large_palette_measurement() {
    use std::time::Instant;
    let example = example::spectrum_document().unwrap();
    let (width, height) = (3840usize, 2160usize);
    let pixels = (0..height)
        .flat_map(|y| {
            let source = &example.source;
            (0..width).map(move |x| {
                source.pixels[(y * source.height as usize / height) * source.width as usize
                    + x * source.width as usize / width]
            })
        })
        .collect();
    let source = PixelImage::new(width as u32, height as u32, pixels).unwrap();
    let jobs = LatestGeneration::default();
    let token = jobs.begin_token();
    let start = Instant::now();
    let sites = voronoi::auto_initialize_cancellable(&source, &token, |_| {}).unwrap();
    eprintln!(
        "8MP palette: {:?}, sites: {:?}",
        start.elapsed(),
        sites
            .sites
            .iter()
            .map(|s| (s.id, s.position, s.source_color))
            .collect::<Vec<_>>()
    );
    for pass in [0.1, 0.5] {
        let token = jobs.begin_token();
        let mut cancelled = None;
        assert!(
            voronoi::auto_initialize_cancellable(&source, &token, |p| {
                if p >= pass && cancelled.is_none() {
                    cancelled = Some(Instant::now());
                    jobs.cancel();
                }
            })
            .is_none()
        );
        let cancel = cancelled.unwrap();
        let acknowledge = cancel.elapsed();
        let replacement = jobs.begin_token();
        assert!(
            voronoi::auto_initialize_cancellable(&example.source, &replacement, |_| {}).is_some()
        );
        eprintln!(
            "pass {pass}: cancellation acknowledged {acknowledge:?}; cancel to example replacement {:?}",
            cancel.elapsed()
        );
    }
    eprintln!(
        "{}",
        std::fs::read_to_string("/proc/self/status")
            .unwrap()
            .lines()
            .filter(|l| l.starts_with("VmHWM:") || l.starts_with("VmRSS:"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn viewport_maps_zoomed_and_panned_source_coordinates_without_changing_split_space() {
    use chromiator::canvas::{Viewport, divider_from_canvas_x};
    let viewport = Viewport {
        scale: Some(1.0),
        pan: [123.0, -57.0],
    };
    let rect = viewport.rect([3840, 2160], [900.0, 700.0]);
    assert_eq!((rect.width, rect.height), (3840.0, 2160.0));
    for point in [[0.0, 0.0], [0.31, 0.72], [1.0, 1.0]] {
        let back = rect.position(rect.point(point)).unwrap();
        assert!((point[0] - back[0]).abs() < 1e-12 && (point[1] - back[1]).abs() < 1e-12);
    }
    assert!(rect.position([rect.left - 1.0, rect.top]).is_none());
    assert_eq!(divider_from_canvas_x(450.0, 900), 0.5);
}

#[test]
fn export_preference_survives_project_save_and_recipe_undo_tracks_savepoint() {
    use chromiator::{
        export::ExportFormat,
        project,
        session::{DocumentSession, EditCommand},
    };
    let mut session = DocumentSession::default();
    session.load(example::spectrum_document().unwrap()).unwrap();
    session.remember_export_format(ExportFormat::Png8);
    assert!(session.is_dirty());
    session.mark_saved();
    session.edit(EditCommand::SetHue(10.0), None).unwrap();
    session.undo().unwrap();
    assert!(!session.is_dirty());
    assert_eq!(session.preview_status(), "Preview current");
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("chosen.chromiator");
    project::save(&path, session.document().unwrap()).unwrap();
    let reopened = project::open(&path).unwrap();
    assert_eq!(
        ExportFormat::from_defaults(&reopened.export_defaults),
        ExportFormat::Png8
    );
    assert_eq!(
        ExportFormat::Png8.suggested_name("Artwork study.tiff"),
        "Artwork study-result.png"
    );
    assert_eq!(
        ExportFormat::OpenExr32Float.suggested_name("Artwork study.tiff"),
        "Artwork study-result.exr"
    );
}

#[test]
fn real_export_cancel_keeps_existing_bytes_and_success_replaces_with_alpha() {
    use chromiator::{
        document::Recipe,
        export::{self, ExportFormat},
        raster,
    };
    let source = PixelImage::new(64, 64, vec![[0.2, 0.4, 0.1, 0.5]; 4096]).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("existing.png");
    std::fs::write(&path, b"retained original").unwrap();
    let jobs = LatestGeneration::default();
    let token = jobs.begin_token();
    assert!(
        export::export_recipe_cancellable(
            &path,
            &source,
            &Recipe::default(),
            ExportFormat::Png8,
            &token,
            |p, _| {
                if p >= 0.5 {
                    jobs.cancel();
                }
            }
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"retained original");
    for format in [
        ExportFormat::Png8,
        ExportFormat::Png16,
        ExportFormat::OpenExr32Float,
    ] {
        let token = jobs.begin_token();
        export::export_recipe_cancellable(
            &path,
            &source,
            &Recipe::default(),
            format,
            &token,
            |_, _| {},
        )
        .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let pixel = if format == ExportFormat::OpenExr32Float {
            image::load_from_memory_with_format(&bytes, image::ImageFormat::OpenExr)
                .unwrap()
                .into_rgba32f()
                .get_pixel(0, 0)
                .0
        } else {
            raster::decode(&bytes, None).unwrap().pixels.pixels[0]
        };
        let tolerance = if format == ExportFormat::Png8 {
            0.005
        } else {
            0.0001
        };
        for (actual, expected) in pixel.into_iter().zip([0.2, 0.4, 0.1, 0.5]) {
            assert!(
                (actual - expected).abs() < tolerance,
                "{format:?}: {pixel:?}"
            );
        }
    }
}

#[test]
fn detail_preview_contains_real_source_pixels_and_fit_releases_detail_buffers() {
    use chromiator::{document::Recipe, scheduler::PreviewScheduler};
    let mut pixels = vec![[0.1, 0.2, 0.3, 1.0]; 1800];
    pixels[1733] = [0.9, 0.5, 0.7, 0.25];
    let source = PixelImage::new(1800, 1, pixels).unwrap();
    let scheduler = PreviewScheduler::new();
    let wait = || {
        let start = std::time::Instant::now();
        loop {
            if let Some(result) = scheduler.try_latest() {
                break result;
            }
            assert!(start.elapsed().as_secs() < 5);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    scheduler.schedule_detail(source.clone(), Recipe::default(), true);
    let detailed = wait();
    let (full, source_display, result_display) = detailed.detail.unwrap();
    assert_eq!(full.pixels[1733], source.pixels[1733]);
    assert_eq!(source_display.width, 1800);
    assert_eq!(result_display.width, 1800);
    assert_eq!(
        &source_display.bytes[1733 * 4..1734 * 4],
        &result_display.bytes[1733 * 4..1734 * 4]
    );
    assert_eq!(detailed.image.width, 1600);
    scheduler.schedule_detail(source, Recipe::default(), false);
    assert!(wait().detail.is_none());
}

#[test]
fn actual_pixels_accounts_for_hidpi_and_fit_remains_independent() {
    use chromiator::canvas::Viewport;
    for factor in [1, 2] {
        let view = Viewport::actual_pixels(factor);
        let rect = view.rect([3840, 2160], [900.0, 700.0]);
        assert_eq!(rect.width * factor as f64, 3840.0);
        assert_eq!(rect.height * factor as f64, 2160.0);
        assert_eq!(
            rect.position(rect.point([0.25, 0.75])).unwrap(),
            [0.25, 0.75]
        );
    }
    let fit = Viewport::default().rect([3840, 2160], [900.0, 700.0]);
    assert_eq!(fit.width, 900.0);
    assert!(fit.height < 700.0);
}

/// Public synthetic workload: xorshift32 seed "CHRO", one u32 supplies RGBA8 per pixel.
/// Preparation is separate from the uncontended measurement; no external artwork/data is used.
#[test]
#[ignore = "coordinated release-only 8MP high-entropy palette measurement"]
fn high_entropy_palette_measurement() {
    use chromiator::{document::Recipe, raster};
    use std::{
        path::PathBuf,
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        },
        time::Instant,
    };
    let output =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/validation/stabilization-20261128");
    std::fs::create_dir_all(&output).unwrap();
    let fixture = output.join("high-entropy-rgba8-3840x2160.png");
    let (width, height) = (3840_u32, 2160_u32);
    let rss = || -> serde_json::Value {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        serde_json::json!(
            status
                .lines()
                .filter(|line| line.starts_with("VmHWM:") || line.starts_with("VmRSS:"))
                .collect::<Vec<_>>()
        )
    };
    let fingerprint = |image: &PixelImage| -> String {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for pixel in image.pixels.iter() {
            for channel in pixel {
                for byte in channel.to_bits().to_le_bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
        format!("fnv1a64:f32le:{hash:016x}")
    };
    if std::env::var_os("CHROMIATOR_PREPARE_HIGH_ENTROPY").is_some() {
        let mut state = 0x4348_524f_u32;
        let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
        let mut counts = [[0_u64; 256]; 4];
        for _ in 0..width as usize * height as usize {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let rgba = state.to_le_bytes();
            for (channel, byte) in rgba.into_iter().enumerate() {
                counts[channel][usize::from(byte)] += 1;
                bytes.push(byte);
            }
        }
        image::RgbaImage::from_raw(width, height, bytes)
            .unwrap()
            .save(&fixture)
            .unwrap();
        let entropy = counts.map(|bins| {
            bins.into_iter()
                .filter(|&n| n > 0)
                .map(|n| {
                    let probability = n as f64 / (f64::from(width) * f64::from(height));
                    -probability * probability.log2()
                })
                .sum::<f64>()
        });
        assert!(entropy.into_iter().all(|value| value > 7.999));
        std::fs::write(output.join("high-entropy-fixture.json"), serde_json::to_vec_pretty(&serde_json::json!({
            "generator": "xorshift32, seed 0x4348524f, shifts 13/17/5, little-endian RGBA8 per state",
            "dimensions": [width, height], "pixels": u64::from(width)*u64::from(height),
            "channel_entropy_bits": entropy, "alpha_histogram": counts[3].to_vec(),
            "encoded_png_bytes": std::fs::metadata(&fixture).unwrap().len(),
            "raw_rgba8_bytes": u64::from(width)*u64::from(height)*4,
            "canonical_rgba_f32_bytes": u64::from(width)*u64::from(height)*16,
            "ownership": "Public deterministic generated workload; no private or licensed source artwork",
        })).unwrap()).unwrap();
        eprintln!("Prepared {}", fixture.display());
        return;
    }

    assert!(
        fixture.is_file(),
        "prepare the deterministic fixture before reserving the measurement slot"
    );
    let start = Instant::now();
    let encoded = std::fs::read(&fixture).unwrap();
    let read_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let decoded = raster::decode(&encoded, Some(&fixture)).unwrap();
    let decode_ms = start.elapsed().as_secs_f64() * 1000.0;
    let source = decoded.pixels;
    assert_eq!((source.width, source.height), (width, height));
    let source_allocation = std::mem::size_of_val(source.pixels.as_ref());
    assert_eq!(source_allocation, width as usize * height as usize * 16);
    let decoded_rss = rss();
    let jobs = LatestGeneration::default();
    let token = jobs.begin_token();
    let start = Instant::now();
    let sites = voronoi::auto_initialize_cancellable(&source, &token, |_| {}).unwrap();
    let palette_ms = start.elapsed().as_secs_f64() * 1000.0;
    let palette_rss = rss();
    assert!(!sites.sites.is_empty() && sites.sites.len() <= 6);
    for site in &sites.sites {
        let sample = voronoi::sample_color(
            &source,
            site.position.unwrap(),
            chromiator::document::SampleSize::Point,
        )
        .unwrap();
        assert_eq!(sample, site.source_color);
        assert_eq!(&site.target_color, &sample[..3]);
    }
    let replay_token = jobs.begin_token();
    let start = Instant::now();
    let replay = voronoi::auto_initialize_cancellable(&source, &replay_token, |_| {}).unwrap();
    let replay_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(
        sites, replay,
        "palette IDs, order, colors, attachments and weights replay exactly"
    );
    let recipe = Recipe {
        voronoi: sites.clone(),
        ..Recipe::default()
    };
    let start = Instant::now();
    let rendered = processing::process(&source, &recipe);
    let process_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert!(
        source
            .pixels
            .iter()
            .zip(rendered.pixels.iter())
            .all(|(a, b)| a[3] == b[3])
    );
    // Independent direct-distance oracle for 1,024 spread source pixels. This does not call
    // CompiledVoronoi or its winner resolver, and neutral Influence means ordinary OKLab distance.
    let mut oracle_samples = 0;
    for sample_index in 0..1024 {
        let index = sample_index * (source.pixels.len() - 1) / 1023;
        let pixel = source.pixels[index];
        if pixel[3] == 0.0 {
            assert_eq!(rendered.pixels[index], [0.0; 4]);
            continue;
        }
        let point = voronoi::linear_rgb_to_oklab([pixel[0], pixel[1], pixel[2]]);
        let winner = sites
            .sites
            .iter()
            .min_by(|a, b| {
                let distance = |site: &chromiator::document::VoronoiSite| {
                    let lab = voronoi::linear_rgb_to_oklab([
                        site.source_color[0],
                        site.source_color[1],
                        site.source_color[2],
                    ]);
                    point
                        .iter()
                        .zip(lab)
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f64>()
                };
                distance(a)
                    .total_cmp(&distance(b))
                    .then_with(|| a.order.cmp(&b.order))
                    .then_with(|| a.id.cmp(&b.id))
            })
            .unwrap();
        assert_eq!(
            rendered.pixels[index],
            [
                winner.target_color[0],
                winner.target_color[1],
                winner.target_color[2],
                pixel[3]
            ]
        );
        oracle_samples += 1;
    }
    let rendered_fingerprint = fingerprint(&rendered);
    let source_fingerprint = fingerprint(&source);
    let alpha_visible = source.pixels.iter().filter(|pixel| pixel[3] > 0.0).count();
    drop(rendered);
    let replay_recipe = Recipe {
        voronoi: replay,
        ..Recipe::default()
    };
    assert_eq!(
        fingerprint(&processing::process(&source, &replay_recipe)),
        rendered_fingerprint
    );
    let example = example::spectrum_document().unwrap();
    let mut cancellation = Vec::new();
    for threshold in [0.1_f64, 0.5] {
        let token = jobs.begin_token();
        let source = source.clone();
        let progress = Arc::new(AtomicU64::new(0));
        let worker_progress = progress.clone();
        let (phase_sender, phase_receiver) = crossbeam_channel::bounded(1);
        let worker = std::thread::spawn(move || {
            let mut notified = false;
            voronoi::auto_initialize_cancellable(&source, &token, |fraction| {
                worker_progress.store(fraction.to_bits(), Ordering::Release);
                if !notified && fraction >= threshold {
                    phase_sender.send(()).unwrap();
                    notified = true;
                }
            })
        });
        phase_receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        let request = Instant::now();
        jobs.cancel();
        let phase_at_request = f64::from_bits(progress.load(Ordering::Acquire));
        assert!(
            phase_at_request >= threshold
                && phase_at_request < if threshold < 0.4 { 0.4 } else { 0.8 }
        );
        assert!(worker.join().unwrap().is_none());
        let acknowledge_ms = request.elapsed().as_secs_f64() * 1000.0;
        let replacement = jobs.begin_token();
        assert_eq!(
            voronoi::auto_initialize_cancellable(&example.source, &replacement, |_| {}).unwrap(),
            example.recipe.voronoi
        );
        cancellation.push(serde_json::json!({"pass": if threshold < 0.4 {1} else {2}, "progress_at_request":phase_at_request,
            "independent_thread_cancel_to_join_ms":acknowledge_ms,
            "cancel_to_example_palette_ready_ms": request.elapsed().as_secs_f64()*1000.0}));
    }
    let report = serde_json::json!({
        "profile": "release", "dimensions": [width,height], "fixture": fixture,
        "encoded_png_bytes": encoded.len(), "canonical_source_allocation_bytes": source_allocation,
        "read_ms":read_ms,"decode_ms":decode_ms,"rss_after_decode":decoded_rss,
        "palette_ms":palette_ms,"rss_after_palette":palette_rss,"replay_palette_ms":replay_ms,
        "palette_replay_exact":true,"selected_sites":sites,
        "source_fingerprint":source_fingerprint,"output_fingerprint":rendered_fingerprint,
        "full_output_replay_exact_fingerprint":true,"full_alpha_preserved":true,
        "visible_pixels":alpha_visible,"direct_distance_oracle_samples":oracle_samples,
        "full_output_process_ms":process_ms,"cancellation":cancellation,"final_rss":rss(),
    });
    std::fs::write(
        output.join("palette-high-entropy-8mp.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    eprintln!("{}", serde_json::to_string_pretty(&report).unwrap());
}

#[test]
fn equivalent_pending_previews_share_work_but_real_edits_and_fit_replace_it() {
    use chromiator::{document::Recipe, scheduler::PreviewScheduler};
    let source = PixelImage::new(64, 64, vec![[0.12, 0.34, 0.56, 0.5]; 4096]).unwrap();
    let scheduler = PreviewScheduler::new();
    let first = scheduler.schedule_detail(source.clone(), Recipe::default(), true);
    assert!(scheduler.is_pending());
    for _ in 0..64 {
        assert_eq!(
            scheduler.schedule_detail(source.clone(), Recipe::default(), true),
            first
        );
    }
    assert_eq!(scheduler.current_generation(), first);
    let mut recipe = Recipe::default();
    recipe.set_hue_degrees(17.0);
    let edited = scheduler.schedule_detail(source.clone(), recipe.clone(), true);
    assert!(edited > first);
    assert_eq!(
        scheduler.schedule_detail(source.clone(), recipe.clone(), true),
        edited
    );
    let replacement = PixelImage::new(64, 64, vec![[0.6, 0.2, 0.1, 0.75]; 4096]).unwrap();
    let replaced = scheduler.schedule_detail(replacement.clone(), recipe.clone(), true);
    assert!(replaced > edited);
    let reshaped = PixelImage {
        width: 32,
        height: 128,
        pixels: replacement.pixels.clone(),
    };
    let changed_dimensions = scheduler.schedule_detail(reshaped.clone(), recipe.clone(), true);
    assert!(changed_dimensions > replaced);
    let fit = scheduler.schedule_detail(reshaped.clone(), recipe.clone(), false);
    assert!(fit > changed_dimensions);
    for _ in 0..64 {
        assert_eq!(
            scheduler.schedule_detail(reshaped.clone(), recipe.clone(), false),
            fit
        );
    }
    let start = std::time::Instant::now();
    let preview = loop {
        if let Some(result) = scheduler.try_latest() {
            break result;
        }
        assert!(start.elapsed().as_secs() < 5);
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert_eq!(preview.generation, fit);
    assert!(!scheduler.is_pending());
    assert!(
        preview.detail.is_none(),
        "Fit cancels detail and publishes no full-resolution buffers"
    );
    assert_eq!(
        preview.image.pixels,
        processing::process(&reshaped, &recipe).pixels
    );
    scheduler.invalidate();
    let after_invalidation = scheduler.current_generation();
    assert!(scheduler.schedule_detail(reshaped, recipe, false) > after_invalidation);
}

#[test]
fn document_identity_explains_open_source_project_save_and_clean_undo() {
    assert_eq!(
        chromiator::workflow::document_name(
            "source.png",
            Some(std::path::Path::new("/artwork/Edited palette.chromiator"))
        ),
        "Edited palette.chromiator"
    );
    assert_eq!(
        chromiator::workflow::document_name("source.png", None),
        "source.png"
    );
    use chromiator::workflow::{document_presentation, suggested_project_name};
    let source = std::path::Path::new("/qa/Documents/source-art.png");
    let project = std::path::Path::new("/qa/Documents/working-copy.chromiator");
    let fresh = document_presentation("source-art.png", Some(source), None, false, false);
    assert_eq!(fresh.title, "source-art.png");
    assert_eq!(fresh.subtitle, "Image · Project not saved");
    assert!(fresh.save_needed && fresh.details.contains("/qa/Documents/source-art.png"));
    let saved = document_presentation("source-art.png", None, Some(project), false, false);
    assert_eq!(saved.title, "working-copy.chromiator");
    assert_eq!(saved.subtitle, "Project · Saved");
    assert!(
        !saved.save_needed
            && saved
                .details
                .contains("/qa/Documents/working-copy.chromiator")
    );
    let edited = document_presentation("source-art.png", None, Some(project), false, true);
    assert!(edited.title.ends_with('•') && edited.save_needed);
    assert_eq!(
        suggested_project_name("source-art.png"),
        "source-art.chromiator"
    );
}

#[test]
fn exact_targets_is_one_undoable_edit_and_resolves_all_hue_steps_without_changing_sampling() {
    use chromiator::{
        document::{ComponentOperation, ProcessingStep, TransitionProfile},
        session::{DocumentSession, EditCommand},
        workflow::palette_description,
    };
    let mut document = example::spectrum_document().unwrap();
    document.recipe.preprocessing.input_smoothing = 0.1;
    document.recipe.voronoi.transition = TransitionProfile::HARD.with_width(0.5);
    document.recipe.set_hue_degrees(20.0);
    let mut another: ProcessingStep = document.recipe.steps[0].clone();
    another.operation = ComponentOperation::RotateHue { degrees: -10.0 };
    document.recipe.steps.push(another);
    assert_eq!(
        palette_description(&document.recipe),
        "Blending + Hue · intermediate colors"
    );
    let before = document.recipe.clone();
    let mut session = DocumentSession::default();
    session.load(document).unwrap();
    let selection = session.selection();
    let changed = session.edit(EditCommand::UseExactTargets, None).unwrap();
    assert!(changed.changed && changed.preview_required && session.undo_len() == 1);
    assert_eq!(session.selection(), selection);
    let recipe = &session.document().unwrap().recipe;
    assert_eq!(recipe.preprocessing.input_smoothing, 0.1);
    assert_eq!(recipe.voronoi.sites, before.voronoi.sites);
    assert_eq!(recipe.voronoi.transition, TransitionProfile::HARD);
    assert!(recipe.steps.iter().all(|step| matches!(
        step.operation,
        ComponentOperation::RotateHue { degrees: 0.0 }
    )));
    let rendered = processing::process(&session.document().unwrap().source, recipe);
    assert!(
        rendered
            .pixels
            .iter()
            .filter(|pixel| pixel[3] > 0.0)
            .all(|pixel| recipe
                .voronoi
                .sites
                .iter()
                .any(|site| pixel[..3] == site.target_color))
    );
    assert!(
        !session
            .edit(EditCommand::UseExactTargets, None)
            .unwrap()
            .changed
    );
    assert_eq!(session.undo_len(), 1);
    assert_eq!(session.undo().unwrap().recipe, before);
    session.redo().unwrap();
    assert_eq!(
        session.document().unwrap().recipe.voronoi.transition,
        TransitionProfile::HARD
    );
}
