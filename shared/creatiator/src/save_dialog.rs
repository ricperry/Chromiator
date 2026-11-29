// SPDX-License-Identifier: GPL-3.0-or-later
//! GTK save destinations shared by applications that supply a filename extension.

use std::path::{Path, PathBuf};

use gtk::gio::prelude::FileExt;
use gtk::{gio, glib};

/// Opens the configured save dialog and returns the selected and normalized local paths.
///
/// A Flatpak document grant covers the chosen filename. If the application's
/// naming rule changes that filename, the chooser presents the corrected name
/// and obtains a grant for the final selection. On other installations the
/// caller receives both paths for its usual destination and overwrite checks.
/// A non-local selection returns `Ok(None)`.
///
/// # Errors
/// Returns GTK's dismissal or dialog error, or an invalid-name error when an
/// adjusted basename cannot be presented in GTK. The caller owns the write.
pub async fn choose_save_path(
    dialog: &gtk::FileDialog,
    window: &gtk::Window,
    normalize: impl Fn(PathBuf) -> PathBuf,
) -> Result<Option<(PathBuf, PathBuf)>, glib::Error> {
    let sandboxed = Path::new("/.flatpak-info").is_file();
    loop {
        let Some(chosen) = dialog.save_future(Some(window)).await?.path() else {
            return Ok(None);
        };
        let normalized = normalize(chosen.clone());
        if !requires_new_grant(&chosen, &normalized, sandboxed) {
            return Ok(Some((chosen, normalized)));
        }
        let name = normalized
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                glib::Error::new(
                    gio::IOErrorEnum::InvalidFilename,
                    "Choose a filename with its full extension.",
                )
            })?;
        dialog.set_initial_name(Some(name));
    }
}

/// Reports when writing the normalized path would exceed the chosen file grant.
fn requires_new_grant(chosen: &Path, normalized: &Path, sandboxed: bool) -> bool {
    sandboxed && chosen != normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Covers a complete name, an added extension, and ordinary local normalization.
    #[test]
    fn a_document_grant_covers_only_the_selected_name() {
        let chosen = Path::new("result");
        let png = Path::new("result.png");
        assert!(requires_new_grant(chosen, png, true));
        assert!(!requires_new_grant(png, png, true));
        assert!(!requires_new_grant(chosen, png, false));
    }
}
