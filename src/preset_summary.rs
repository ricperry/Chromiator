//! Read-only, bounded recipe illustration for the preset browser.
use std::cell::RefCell;

use chromiator::color::display_hex;
use chromiator::document::{PixelImage, Recipe};
use chromiator::processing::{linear_to_srgb, process_cancellable, to_display_rgba8};
use chromiator::scheduler::LatestGeneration;
use gtk::prelude::*;

const SAMPLE_WIDTH: u32 = 288;
const SAMPLE_HEIGHT: u32 = 48;

#[derive(Clone)]
pub(super) struct PresetSummary {
    pub root: gtk::Box,
    palette: gtk::DrawingArea,
    sample: gtk::Picture,
    values: gtk::Label,
    feedback: gtk::Label,
    generations: LatestGeneration,
    recipe: std::rc::Rc<RefCell<Option<Recipe>>>,
}

impl PresetSummary {
    pub fn new() -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let palette = gtk::DrawingArea::builder()
            .content_height(22)
            .hexpand(true)
            .build();
        palette.set_accessible_role(gtk::AccessibleRole::Img);
        let sample = gtk::Picture::builder()
            .height_request(SAMPLE_HEIGHT as i32)
            .can_shrink(true)
            .build();
        sample.set_accessible_role(gtk::AccessibleRole::Img);
        sample.set_tooltip_text(Some("Illustrative 288 × 48 source-pixel sample: a Source-color ramp above narrow and broad marks. Smoothing acts on these sample pixels; your full-size artwork may differ."));
        sample.update_property(&[
            gtk::accessible::Property::Label("Processed preset sample"),
            gtk::accessible::Property::Description("Illustrative 288 by 48 source-pixel sample. Top: continuous ramp through Source colors. Bottom: narrow and broad Source marks to illustrate smoothing. This is not your artwork."),
        ]);
        let values = gtk::Label::builder().xalign(0.0).wrap(true).build();
        let feedback = gtk::Label::builder()
            .xalign(0.0)
            .height_request(18)
            .max_width_chars(30)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["caption", "dim-label"])
            .build();
        root.append(
            &gtk::Label::builder()
                .label("Target colors")
                .xalign(0.0)
                .css_classes(["heading"])
                .build(),
        );
        root.append(&palette);
        root.append(
            &gtk::Label::builder()
                .label("Illustrative sample")
                .xalign(0.0)
                .css_classes(["caption"])
                .build(),
        );
        root.append(&sample);
        root.append(&values);
        root.append(&feedback);
        let summary = Self {
            root,
            palette,
            sample,
            values,
            feedback,
            generations: LatestGeneration::default(),
            recipe: Default::default(),
        };
        summary.update(None, None);
        summary
    }

    pub fn cancel(&self) {
        self.generations.cancel();
        self.recipe.replace(None);
    }

    pub fn update(&self, recipe: Option<Recipe>, window: Option<&gtk::Window>) {
        if recipe.is_some() && *self.recipe.borrow() == recipe {
            return;
        }
        self.cancel();
        self.recipe.replace(recipe.clone());
        self.sample.set_paintable(gtk::gdk::Paintable::NONE);
        let colors: Vec<_> = recipe
            .as_ref()
            .map(|recipe| {
                recipe
                    .voronoi
                    .sites
                    .iter()
                    .map(|site| site.target_color)
                    .collect()
            })
            .unwrap_or_default();
        let names = colors
            .iter()
            .map(|color| display_hex(color.map(f64::from)))
            .collect::<Vec<_>>()
            .join(", ");
        self.palette
            .update_property(&[gtk::accessible::Property::Label(&if colors.is_empty() {
                "Target colors: none".to_owned()
            } else {
                format!("Target colors: {names}")
            })]);
        self.palette
            .set_tooltip_text((!names.is_empty()).then_some(names.as_str()));
        self.palette
            .set_draw_func(move |_, context, width, height| {
                for (index, color) in colors.iter().enumerate() {
                    let encoded = color.map(linear_to_srgb);
                    context.set_source_rgb(encoded[0] as f64, encoded[1] as f64, encoded[2] as f64);
                    let x = index as f64 * width as f64 / colors.len() as f64;
                    let end = (index + 1) as f64 * width as f64 / colors.len() as f64;
                    context.rectangle(x, 0.0, end - x, height as f64);
                    let _ = context.fill();
                }
            });
        self.palette.queue_draw();
        let Some(recipe) = recipe else {
            self.values.set_label("Select a preset to see its settings");
            self.feedback.set_label("");
            return;
        };
        self.values.set_label(&format!(
            "Transition width: {}%\nSmoothing: σ {} source px",
            format_percent(recipe.voronoi.transition.width()),
            recipe.preprocessing.input_smoothing
        ));
        self.feedback.set_label("Rendering sample…");
        let Some(window) = window else {
            return;
        };
        let window = window.downgrade();
        let token = self.generations.begin_token();
        let worker_token = token.clone();
        let summary = self.clone();
        glib::spawn_future_local(async move {
            let rendered = gio::spawn_blocking(move || {
                let source = sample_source(&recipe);
                process_cancellable(
                    &source,
                    &recipe,
                    worker_token.generation(),
                    worker_token.current(),
                )
                .map(|image| to_display_rgba8(&image))
            })
            .await;
            if !token.is_current() || !window.upgrade().is_some_and(|window| window.is_visible()) {
                return;
            }
            match rendered {
                Ok(Some(display)) => {
                    summary
                        .sample
                        .set_paintable(Some(&gtk::gdk::Texture::for_pixbuf(&super::pixbuf(
                            display,
                        ))));
                    summary.feedback.set_label("");
                }
                Ok(None) => {}
                Err(_) => summary
                    .feedback
                    .set_label("Sample unavailable; preset settings remain available"),
            }
        });
    }
}

// Suppress f32 subtraction noise while retaining normal sub-percent settings.
fn format_percent(width: f32) -> String {
    let text = format!("{:.4}", f64::from(width) * 100.0);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn sample_source(recipe: &Recipe) -> PixelImage {
    let mut colors: Vec<_> = recipe
        .voronoi
        .sites
        .iter()
        .map(|site| site.source_color)
        .map(|color| [color[0], color[1], color[2]])
        .collect();
    if colors.len() < 2 {
        colors = vec![[0.0; 3], [1.0; 3]];
    }
    let mut pixels = Vec::with_capacity((SAMPLE_WIDTH * SAMPLE_HEIGHT) as usize);
    for y in 0..SAMPLE_HEIGHT {
        for x in 0..SAMPLE_WIDTH {
            let color = if y < SAMPLE_HEIGHT / 2 {
                let position = x as f32 / (SAMPLE_WIDTH - 1) as f32 * (colors.len() - 1) as f32;
                let start = (position.floor() as usize).min(colors.len() - 2);
                let mix = position - start as f32;
                std::array::from_fn(|channel| {
                    colors[start][channel] * (1.0 - mix) + colors[start + 1][channel] * mix
                })
            } else {
                let broad = x / 48;
                let mark = if x % 48 < 24 { x / 2 } else { x / 12 };
                colors[(broad as usize + mark as usize) % colors.len()]
            };
            pixels.push([color[0], color[1], color[2], 1.0]);
        }
    }
    PixelImage::new(SAMPLE_WIDTH, SAMPLE_HEIGHT, pixels).expect("fixed sample dimensions")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chromiator::processing::process;
    use chromiator::starter_looks::{STARTER_LOOKS, recipe_for_starter_look};

    fn variants() -> [Recipe; 3] {
        let mut hard = recipe_for_starter_look(STARTER_LOOKS[0]);
        hard.voronoi.transition = hard.voronoi.transition.with_width(0.0);
        hard.preprocessing.input_smoothing = 0.0;
        let mut blended = hard.clone();
        blended.voronoi.transition = blended.voronoi.transition.with_width(0.8);
        let mut smoothed = hard.clone();
        smoothed.preprocessing.input_smoothing = 4.0;
        [hard, blended, smoothed]
    }

    #[test]
    fn percentage_readout_removes_float_noise_without_losing_normal_decimals() {
        assert_eq!(format_percent(0.29999998), "30");
        assert_eq!(format_percent(0.123456), "12.3456");
        assert_eq!(format_percent(0.0), "0");
        assert_eq!(format_percent(1.0), "100");
    }

    #[test]
    fn width_and_smoothing_independently_change_the_same_sample() {
        let recipes = variants();
        let source = sample_source(&recipes[0]);
        let outputs = recipes.each_ref().map(|recipe| process(&source, recipe));
        assert_ne!(outputs[0], outputs[1]);
        assert_ne!(outputs[0], outputs[2]);
        assert_ne!(outputs[1], outputs[2]);
        for pixel in outputs[0].pixels.iter() {
            assert_eq!(pixel[3], 1.0);
            assert!(
                recipes[0]
                    .voronoi
                    .sites
                    .iter()
                    .any(|site| site.target_color == pixel[..3])
            );
        }
        assert_eq!(sample_source(&recipes[0]), sample_source(&recipes[2]));
    }

    #[test]
    fn sample_is_bounded_opaque_and_handles_empty_or_single_site() {
        let mut recipe = variants()[0].clone();
        recipe.voronoi.sites.truncate(1);
        let one = sample_source(&recipe);
        recipe.voronoi.sites.clear();
        let empty = sample_source(&recipe);
        assert_eq!(one, empty);
        assert_eq!((empty.width, empty.height), (SAMPLE_WIDTH, SAMPLE_HEIGHT));
        assert!(empty.pixels.iter().all(|pixel| {
            pixel[3] == 1.0
                && pixel[..3]
                    .iter()
                    .all(|channel| (0.0..=1.0).contains(channel))
        }));
        assert_eq!(process(&empty, &recipe), empty);
        let generations = LatestGeneration::default();
        let token = generations.begin_token();
        generations.cancel();
        assert!(
            process_cancellable(&empty, &recipe, token.generation(), token.current()).is_none()
        );
    }

    #[test]
    #[ignore = "writes explicitly requested sample evidence"]
    fn write_summary_evidence() {
        let root = std::path::Path::new("target/validation/preset-workspace");
        std::fs::create_dir_all(root).unwrap();
        let recipes = variants();
        let source = sample_source(&recipes[0]);
        let images = [
            source.clone(),
            process(&source, &recipes[0]),
            process(&source, &recipes[1]),
            process(&source, &recipes[2]),
        ];
        for (name, image) in ["source", "hard", "width-80", "smoothing-4"]
            .into_iter()
            .zip(images)
        {
            let display = to_display_rgba8(&image);
            image::save_buffer(
                root.join(format!("{name}.png")),
                &display.bytes,
                display.width,
                display.height,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
}
