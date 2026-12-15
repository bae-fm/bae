//! Moving an import draft's CUE sheet onto the side the person put it on,
//! by the library's layout statement, so that the import pane and the
//! release editor move a sheet's tracks by one rule.

use super::layout_bindings::{json, mediums_json, moves_json, places_json};
use super::*;
use bae_records::records::layout::{draft_laid_out_on, DraftLayout, ReleaseLayout};

/// A track of the draft that a CUE sheet carves, as `:carving` binds it.
#[derive(serde::Serialize)]
pub struct CarvingJson<'a> {
    sheet_file_id: &'a str,
    track_id: &'a str,
}

impl ImportTables {
    /// The layout the library's layout statement gives `redrawn`'s draft
    /// with its sheet moves made; a draft that moves no sheet keeps its
    /// layout.
    pub async fn lay_out_sheet_moves(
        &self,
        redrawn: &bae_import_base::pane::RedrawnDraft,
    ) -> Result<ReleaseLayout, DbError> {
        let draft = &redrawn.draft;
        let carving: Vec<_> = redrawn
            .draft
            .tracks
            .iter()
            .filter_map(|track| match &track.edit.file {
                bae_import_base::AudioFile::SheetSlice { sheet_id, .. } => {
                    Some(CarvingJson { sheet_file_id: sheet_id, track_id: &track.edit.id })
                }
                bae_import_base::AudioFile::Standalone { .. } => None,
            })
            .collect();
        let mediums = mediums_json(draft, "an import draft's mediums")?;
        let places = places_json(draft, "an import draft's places")?;
        let carving = json(&carving, "an import draft's carved tracks")?;
        let moves = moves_json(
            redrawn.sheet_moves.iter().map(|(sheet, side)| (sheet.as_str(), *side)),
            "an import draft's sheet moves",
        )?;
        let layout = DraftLayout { mediums, places, carving, moves };
        self.store.read(move |sql| draft_laid_out_on(&sql, &layout)).await
    }
}

#[cfg(test)]
#[path = "draft_layout_tests.rs"]
pub mod tests;
