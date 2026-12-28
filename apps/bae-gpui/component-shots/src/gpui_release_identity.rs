use std::rc::Rc;

use bae_gpui_bae_kit::{
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgePressingFacts, BridgeRawPressingEdit, BridgeRawReleaseEdit, BridgeStandingCredit,
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::kept_focus,
    shot_elements::shown_text,
};
use bae_gpui_components::{Artwork, ArtworkMask, EditingCommitCommands};
use bae_gpui_release_editing::{
    GpuiReleaseIdentity, OptionalReleaseSlot, ReleaseFieldWriter, ReleaseFieldsSetup,
    ReleaseIdentitySlots, ReleaseMetadataLayout, ReleaseSlot,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Role, Styled, Task, Window,
};

use crate::{
    gpui_album_picker::library_album_picker,
    gpui_people_picker::services,
    gpui_presentations::stack,
    scenes::{board_picture, component, preview, ComponentDraw},
};
use bae_gpui_fixtures::people_picker::{field, standing_credit};

const TITLE: &str = "Low Tide Hours";

/// One row of the board.
#[derive(Clone, Copy)]
struct Row {
    cover: bool,
    title: &'static str,
    year: &'static str,
    /// The album's artists, each with whether it adds a person.
    artists: &'static [(&'static str, bool)],
    /// Whether the audio line and the album picker stand under the year.
    details: bool,
    /// Whether the cover's button is off, as while a save reads a file.
    cover_off: bool,
}

const FILLED: Row = Row {
    cover: true,
    title: TITLE,
    year: "1992",
    artists: &[("Mara Quill", false)],
    details: true,
    cover_off: false,
};

const MANY: &[(&str, bool)] = &[
    ("Artist Name 1", false),
    ("Artist Name 2", false),
    ("Artist Name 3", false),
    ("Artist Name 4", false),
    ("Artist Name 5", false),
    ("Artist Name 6", false),
    ("Artist Name 7", false),
    ("Artist Name 8", false),
    ("Artist Name 9", false),
    ("Artist Name 10", false),
    ("New Artist One", true),
    ("New Artist Two", true),
];

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.release-identity.filled", |w, cx| draw(FILLED, w, cx)),
    component("gpui.component.release-identity.new-artist", |w, cx| {
        draw(Row { artists: &[("Mara Quill", true)], ..FILLED }, w, cx)
    }),
    component("gpui.component.release-identity.many-artists", |w, cx| {
        draw(Row { artists: MANY, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-identity.cover-off-while-a-save-reads", |w, cx| {
        draw(Row { cover_off: true, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-identity.no-cover", |w, cx| {
        draw(Row { cover: false, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-identity.long-title", |w, cx| {
        let title = "Low Tide Hours and Other Songs from the Harbor at Night";
        draw(Row { title, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-identity.nothing-under-it", |w, cx| {
        draw(Row { details: false, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-identity.empty", |w, cx| {
        let empty = Row {
            cover: false,
            title: "",
            year: "",
            artists: &[],
            details: false,
            cover_off: false,
        };
        draw(empty, w, cx)
    }),
];

fn slots(row: Row) -> ReleaseIdentitySlots {
    let cover: ReleaseSlot = Rc::new(move |window, cx| {
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(bae_gpui_bae_kit::theme::ThemeRadius::ARTWORK),
            ..Artwork::square(ReleaseMetadataLayout::COVER_SIZE, BaeShotLook::theme())
        };
        if !row.cover {
            return artwork.face(None, None, cx);
        }
        // The editor's cover well opens the change of the cover.
        let picture = board_picture(TITLE, ReleaseMetadataLayout::COVER_SIZE, window, cx);
        let name = text!(&BaeShotLook::strings(), Localizable, "Change cover").into_owned();
        let focus = kept_focus("change-cover", window, cx);
        let control = Control::new("change-cover", name, &focus).enabled(!row.cover_off);
        let face = div().child(artwork.face(Some(picture), None, cx));
        let view = control.element(face, Role::Button, BaeShotLook::theme());
        control.pressed_button(view, OnReturn::PassOn, |_, _| {}, cx).into_any_element()
    });
    let audio_facts: OptionalReleaseSlot = Rc::new(move |_, cx| {
        row.details.then(|| {
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(BaeShotLook::theme().color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shown_text("FLAC · 44.1 kHz · 16-bit · Stereo", cx))
                .into_any_element()
        })
    });
    let album_row: OptionalReleaseSlot =
        Rc::new(move |window, cx| row.details.then(|| library_album_picker(window, cx)));
    ReleaseIdentitySlots { cover, audio_facts, album_row }
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    let shown_stack = stack.clone();
    let identity = window.use_keyed_state("release-identity", cx, |window, cx| {
        let setup = ReleaseFieldsSetup {
            writer: ReleaseFieldWriter::new(|_, _, _| Task::ready(Ok(()))),
            commands: EditingCommitCommands::new(cx),
            stack,
            strings: cx.new(|_| BaeShotLook::strings()),
            theme: GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
        };
        let values = BridgeRawReleaseEdit {
            album_title: row.title.into(),
            album_year: row.year.into(),
            pressing: BridgeRawPressingEdit {
                year: String::new(),
                labels: Vec::new(),
                barcodes: Vec::new(),
                facts: BridgePressingFacts {
                    area: None,
                    media: Vec::new(),
                    status: None,
                    packaging: None,
                    discogs_details: Vec::new(),
                },
                media_is_empty: true,
                discogs_details_are_empty: true,
            },
        };
        let credits: Vec<BridgeStandingCredit> =
            row.artists.iter().map(|(name, new)| standing_credit(name, *new, None)).collect();
        let album_people = (!credits.is_empty()).then(|| field(credits));
        let people = services(None, &[], window, cx);
        GpuiReleaseIdentity::new(setup, people, slots(row), &values, album_people, window, cx)
    });
    preview(
        div()
            .size_full()
            .relative()
            .flex()
            .items_center()
            .child(div().w(px(560.)).child(identity.clone()))
            .child(shown_stack),
    )
}
