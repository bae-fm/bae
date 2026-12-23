//! The choice of an album's release in its header.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText, strings::Strings, text_direction::TextDirection, theme::GpuiTheme,
    BridgeAlbumReleaseChoices,
};
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use bae_gpui_components::{GpuiSegmentedControl, Segment};
use gpui::{AnyElement, App, Entity, Window};

/// Show the release with this id.
pub type SelectRelease = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// One segment for each of the album's releases, with a speaker on the release
/// that holds the current track.
pub struct GpuiReleasePicker<'a> {
    pub choices: &'a BridgeAlbumReleaseChoices,
    pub select: SelectRelease,
}

impl GpuiReleasePicker<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { choices, select } = self;
        // The shown release's place is the place of one of the releases, since
        // one read returns both.
        let shown = &choices.releases[choices.shown_release_index as usize];
        let words = strings.read(cx);
        let direction = TextDirection::translated(words);
        let segments = choices
            .releases
            .iter()
            .map(|release| Segment {
                choice: Choice::new(release.id.clone(), release.name.text(words)),
                icon: release.holds_current_track.then_some("volume_mute.svg"),
            })
            .collect();
        GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "release-picker".into(),
                label: "".into(),
                selected: Some(shown.id.clone().into()),
                enabled: true,
                direction,
                theme,
            },
            segments,
            fills_width: false,
        }
        .element(move |id, window, cx| select(id.to_string(), window, cx), window, cx)
    }
}
