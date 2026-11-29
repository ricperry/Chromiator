use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenKind {
    Image,
    Project,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenIntent {
    Image,
    Project,
    ImageOrProject,
}

impl OpenIntent {
    pub fn selected_kind(self, path: &Path) -> OpenKind {
        match self {
            Self::Image => OpenKind::Image,
            Self::Project => OpenKind::Project,
            Self::ImageOrProject => classify_open_path(path),
        }
    }
}

pub fn classify_open_path(path: &Path) -> OpenKind {
    if path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("chromiator"))
    {
        OpenKind::Project
    } else {
        OpenKind::Image
    }
}

pub fn ensure_project_extension(path: PathBuf) -> PathBuf {
    if classify_open_path(&path) == OpenKind::Project {
        path
    } else {
        let mut value = path.into_os_string();
        value.push(".chromiator");
        value.into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplacementDecision {
    ReplaceNow,
    SaveThenReplace,
    KeepCurrent,
}

pub fn replacement_decision(dirty: bool, response: &str) -> ReplacementDecision {
    if !dirty {
        ReplacementDecision::ReplaceNow
    } else {
        match response {
            "save" => ReplacementDecision::SaveThenReplace,
            "discard" => ReplacementDecision::ReplaceNow,
            _ => ReplacementDecision::KeepCurrent,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveResolution {
    CurrentSuccess,
    Failed,
    Cancelled,
}

pub fn resolve_pending_after_save<T>(
    pending: &mut Option<T>,
    resolution: SaveResolution,
) -> Option<T> {
    match resolution {
        SaveResolution::CurrentSuccess => pending.take(),
        SaveResolution::Failed | SaveResolution::Cancelled => {
            pending.take();
            None
        }
    }
}

/// Creator-facing identity, separate from recipe history and archive implementation details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentPresentation {
    pub title: String,
    pub subtitle: String,
    pub details: String,
    pub save_needed: bool,
}

pub fn document_name(source_name: &str, project_path: Option<&Path>) -> String {
    project_path
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| source_name.to_owned())
}

pub fn document_presentation(
    source_name: &str,
    source_path: Option<&Path>,
    project_path: Option<&Path>,
    example: bool,
    dirty: bool,
) -> DocumentPresentation {
    let name = document_name(source_name, project_path);
    let title = format!("{name}{}", if dirty { " •" } else { "" });
    let (subtitle, details) = if let Some(path) = project_path {
        (
            format!(
                "Project · {}",
                if dirty { "Unsaved changes" } else { "Saved" }
            ),
            format!(
                "Project: {}\nSource image: {source_name} (embedded)\nSave writes this project; the original image is unchanged.",
                path.display()
            ),
        )
    } else {
        (
            format!(
                "{} · Project not saved",
                if example { "Example" } else { "Image" }
            ),
            format!(
                "{}: {}\nProject not saved. Save creates a separate editable .chromiator project; the original image is unchanged.",
                if example {
                    "Included example"
                } else {
                    "Source image"
                },
                source_path
                    .map_or_else(|| source_name.to_owned(), |path| path.display().to_string())
            ),
        )
    };
    DocumentPresentation {
        title,
        subtitle,
        details,
        save_needed: dirty || project_path.is_none(),
    }
}

pub fn suggested_project_name(source_name: &str) -> String {
    let stem = Path::new(source_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("Untitled");
    format!("{stem}.chromiator")
}

pub fn palette_description(recipe: &crate::document::Recipe) -> String {
    let count = recipe.voronoi.sites.len();
    if count == 0 {
        return "No sites · no palette mapping".into();
    }
    let hue = recipe.steps.iter().any(|step| match step.operation {
        crate::document::ComponentOperation::RotateHue { degrees } => degrees != 0.0,
    });
    match (recipe.voronoi.transition.width() > 0.0, hue) {
        (true, true) => "Blending + Hue · intermediate colors".into(),
        (true, false) => "Blending · intermediate colors".into(),
        (false, true) => "Hue changes final Target colors".into(),
        (false, false) => "Hard mapping · Target RGB only".into(),
    }
}
