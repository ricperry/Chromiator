use anyhow::Result;

use crate::document::{Document, ExportDefaults, Recipe};
use crate::{raster, voronoi};

pub const SPECTRUM_BYTES: &[u8] = include_bytes!("../assets/examples/SpectrumBreakpoint.png");

pub fn spectrum_document() -> Result<Document> {
    let token = crate::scheduler::LatestGeneration::default().begin_token();
    spectrum_document_cancellable(&token)
}

pub fn spectrum_document_cancellable(token: &crate::scheduler::JobToken) -> Result<Document> {
    let decoded = raster::decode(SPECTRUM_BYTES, None)?;
    let source = decoded.pixels;
    let recipe = Recipe {
        voronoi: voronoi::auto_initialize_cancellable(&source, token, |_| {})
            .ok_or_else(|| anyhow::anyhow!("open cancelled"))?,
        ..Recipe::default()
    };
    Ok(Document {
        source_name: "Spectrum Example.png".into(),
        source_bytes: SPECTRUM_BYTES.into(),
        source,
        interpretation: decoded.interpretation,
        recipe,
        export_defaults: ExportDefaults::default(),
        dirty: false,
    })
}
