//! The card at the top of the release editor: the Identify bar over the cover and the release's
//! fields.

use bae_gpui_bae_kit::{
    bridge_words::BridgeText, BridgeAudioFormat, BridgeCatalog, BridgeReleaseRecord,
    BridgeSourceAudioDescriptor, BridgeSourceAudioLayout, BridgeSourceAudioSummary,
};
use gpui::{px, size, Bounds, Pixels, TestAppContext};

use super::{
    release_table_fixtures::{one_side, track_row},
    saved_release_stage::{changed, saved, SavedEditor},
};
use crate::test_strings::strings_in;

const IDENTIFY: &str = "release-editor-identify-automatic";
const SEARCH: &str = "release-editor-identify-search";
const METADATA: &str = "release-editor-identify-metadata";
const COVER: &str = "release-editor-cover";

fn audio() -> BridgeSourceAudioSummary {
    BridgeSourceAudioSummary::Uniform {
        descriptor: BridgeSourceAudioDescriptor {
            layout: BridgeSourceAudioLayout::Cue,
            format: BridgeAudioFormat {
                codec: "FLAC".into(),
                sample_rate_hz: 44_100,
                bits_per_sample: Some(16),
                bitrate_kbps: None,
                channels: 2,
            },
        },
    }
}

impl SavedEditor {
    fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        let bounds = self.window.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("The window has no {id}"))
    }

    /// The Identify bar's two ways to a release and its menu read from left to right in a row
    /// of their own above the cover.
    fn assert_actions_lead_the_card(&mut self) {
        let cover = self.bounds(COVER);
        let [identify, search, metadata] = [IDENTIFY, SEARCH, METADATA].map(|id| self.bounds(id));
        for action in [identify, search, metadata] {
            assert!(action.bottom() <= cover.top(), "{action:?} over {cover:?}");
        }
        assert!(identify.right() <= search.left(), "{identify:?} {search:?}");
        assert!(search.right() <= metadata.left(), "{search:?} {metadata:?}");
    }
}

#[gpui::test]
async fn source_actions_lead_the_card_above_cover_and_fields(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open(saved(one_side(vec![track_row(1)])), changed).await;
    editor.assert_actions_lead_the_card();
    editor.finish();
}

#[gpui::test]
async fn matched_release_keeps_the_card_actions(_cx: &mut TestAppContext) {
    let mut form = saved(one_side(vec![track_row(1)]));
    form.head.as_mut().expect("a saved release has a head").records =
        Some(vec![BridgeReleaseRecord {
            catalog: BridgeCatalog::MusicBrainz,
            url: "https://example.com/release".parse().expect("a valid address"),
        }]);
    let mut editor = SavedEditor::open(form, changed).await;
    editor.assert_actions_lead_the_card();
    editor.finish();
}

/// A blank release keeps its title and album year beside the cover, and the pressing's year
/// below it with the form's dash. It has no label or barcode row.
#[gpui::test]
async fn identity_fields_sit_beside_the_cover_and_release_fields_under_it(
    _cx: &mut TestAppContext,
) {
    // With no track, the card's fields are the window's text fields.
    let mut form = saved(one_side(Vec::new()));
    form.values.album_title.clear();
    form.values.album_year.clear();
    form.values.pressing.year.clear();
    form.values.pressing.labels.clear();
    form.values.pressing.barcodes.clear();
    let mut editor = SavedEditor::open(form, changed).await;

    let cover = editor.bounds(COVER);
    for id in ["album-title", "album-year"] {
        let field = editor.bounds(id);
        assert!(field.left() >= cover.right(), "{id} {field:?} {cover:?}");
        assert!(field.top() < cover.bottom() && field.bottom() > cover.top(), "{id} {field:?}");
    }
    assert!(editor.bounds("release-year").top() >= cover.bottom());
    assert!(editor.paints("\u{2014}"));
    editor.window.input.activate_accessibility();
    editor.window.app.settle().unwrap();
    let nodes = editor.window.input.read_in_order().into_iter();
    let names: Vec<_> = nodes
        .filter(|node| node["aria"]["role"] == "TextInput")
        .map(|node| node["aria"]["label"].clone())
        .collect();
    assert_eq!(names, ["Album title", "Album year", "Year"]);
    // The empty title and album year show their names, and the pressing's year the dash.
    let painted = editor.window.input.painted_semantics().into_iter();
    let empty = painted.filter(|(field, _)| field.value.as_deref() == Some(""));
    let placeholders: Vec<_> = empty.filter_map(|(field, _)| field.placeholder).collect();
    assert_eq!(placeholders, ["Album title", "Album year", "\u{2014}"]);
    editor.finish();
}

#[gpui::test]
async fn each_draft_command_runs_only_its_own_action(_cx: &mut TestAppContext) {
    let form = saved(one_side(vec![track_row(1)]));
    let mut editor = SavedEditor::open(form, |before, _| Ok(before.clone())).await;
    let counts = |editor: &SavedEditor| {
        [editor.calls("apply_release_edit_file_tags"), editor.calls("clear_release_edit")]
            .map(|calls| calls.len())
    };

    editor.press("Open the Metadata menu", METADATA);
    editor.window.input.activate_accessibility();
    editor.window.app.settle().unwrap();
    let nodes = editor.window.input.read_in_order().into_iter();
    let lines: Vec<String> = nodes
        .filter(|node| {
            node["aria"]["role"].as_str().is_some_and(|role| role.starts_with("MenuItem"))
        })
        .map(|node| node["aria"]["label"].as_str().expect("a line has a name").to_owned())
        .collect();
    assert_eq!(lines, ["Reset to file metadata", "Clear metadata"]);
    editor.press("Pick the reset", "menu-line-0");
    editor.press_answering("Accept the question", "alert-answer-0", 1);
    assert_eq!(counts(&editor), [1, 0]);

    editor.run_metadata_command("menu-line-1", 1);
    assert_eq!(counts(&editor), [1, 1]);
    assert!(editor.calls("auto_identify_release").is_empty());
    editor.finish();
}

#[gpui::test]
async fn source_audio_summary_has_no_disclosure_control(_cx: &mut TestAppContext) {
    let mut form = saved(one_side(vec![track_row(1)]));
    form.head.as_mut().expect("a saved release has a head").source_audio = Some(audio());
    let mut editor = SavedEditor::open(form, changed).await;
    editor.window.input.resize(size(px(1200.), px(1100.)));
    editor.window.input.activate_accessibility();
    editor.window.app.settle().unwrap();

    let node = editor.window.input.accessible_node("Label", "Audio");
    assert!(node["aria"]["expanded"].is_null(), "{node}");
    assert!(node["aria"]["actions"].as_array().is_none_or(Vec::is_empty), "{node}");
    editor.finish();
}

#[test]
fn source_audio_facts_break_only_between_components() {
    assert_eq!(audio().text(&strings_in("en-US")), "FLAC · 44.1\u{a0}kHz · 16\u{2011}bit · Stereo");
}
