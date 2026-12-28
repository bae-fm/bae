use std::rc::Rc;

use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackLeadActions, TrackRowLead, TrackRowLift, TrackRowListed, TrackRowRemove,
    TrackSaves,
};
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCreditLine, BridgeCreditedName, BridgeCurrentTrackState,
    BridgeDurationClock, BridgeImageRef, BridgeLibraryImageType, BridgeListedTrack,
    BridgeMemberRef, BridgeStars, BridgeTrackDisplay, BridgeTrackRating, ShareChange,
};
use bae_gpui_bae_kit_store::{LatestStream, Track};
use bae_gpui_components::{Artwork, ArtworkMask, Avatar, GpuiPersonTag};
use bae_gpui_fake_core::{FakeStream, OwedAnswers, SettleStep};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, ParentElement, Pixels,
    Styled, Window,
};

use crate::scenes::{board_picture, component, preview, ComponentDraw};

const PLAYING: Option<BridgeCurrentTrackState> = Some(BridgeCurrentTrackState::Playing);
const DURATION_MS: u64 = 303_000;
const TITLE: &str = "Low Tide Hours";
const ARTIST: &str = "Mara Quill";
const ALBUM: &str = "Northbound";

/// The row whose track is being saved, which [`settle_saving`] hands its share.
pub(super) const SAVING: Scene<ComponentDraw> =
    component("gpui.component.track-row.saving", saving);

/// The queue that the saving row's share answers from.
struct Saves(OwedAnswers);

impl Global for Saves {}

pub(super) const SCENES: [Scene<ComponentDraw>; 19] = [
    component("gpui.component.track-row.resting", |w, cx| album(|_| (), w, cx)),
    component("gpui.component.track-row.hover", |w, cx| album(|row| row.hover = true, w, cx)),
    component("gpui.component.track-row.current", |w, cx| {
        album(|row| row.current = PLAYING, w, cx)
    }),
    component("gpui.component.track-row.hover-on-current", |w, cx| {
        album(
            |row| {
                row.current = PLAYING;
                row.hover = true;
            },
            w,
            cx,
        )
    }),
    component("gpui.component.track-row.compilation", |w, cx| {
        album(|row| row.subtitle = Some(ARTIST.into()), w, cx)
    }),
    component("gpui.component.track-row.picked", |w, cx| album(|row| row.picked = true, w, cx)),
    component("gpui.component.track-row.picked-and-current", |w, cx| {
        album(
            |row| {
                row.picked = true;
                row.current = PLAYING;
            },
            w,
            cx,
        )
    }),
    component("gpui.component.track-row.rated", |w, cx| {
        album(|row| row.rating = stars(Some(BridgeStars::Four)), w, cx)
    }),
    component("gpui.component.track-row.rated-and-hover", |w, cx| {
        album(
            |row| {
                row.rating = stars(Some(BridgeStars::Four));
                row.hover = true;
            },
            w,
            cx,
        )
    }),
    component("gpui.component.track-row.heart-system", |w, cx| {
        album(|row| row.rating = BridgeTrackRating::Heart { hearted: true }, w, cx)
    }),
    component("gpui.component.track-row.none-system", |w, cx| {
        album(|row| row.rating = BridgeTrackRating::Hidden, w, cx)
    }),
    component("gpui.component.track-row.in-a-list", |w, cx| {
        listed(at_rest(), |_| (), px(0.), w, cx)
    }),
    component("gpui.component.track-row.remove-on-hover", |w, cx| {
        let remove = TrackRowRemove { focus: cx.focus_handle(), perform: Rc::new(|_, _| ()) };
        let place = TrackRowListed { remove: Some(remove), ..at_rest() };
        listed(place, |row| row.hover = true, px(0.), w, cx)
    }),
    component("gpui.component.track-row.playlist-number", |w, cx| {
        let width = px(20.);
        listed(
            at_rest(),
            |row| row.lead = TrackRowLead::Hanging { text: Some("4".into()), width },
            GpuiTrackRow::hang(width),
            w,
            cx,
        )
    }),
    component("gpui.component.track-row.history", |w, cx| {
        let width = px(56.);
        let who = BridgeMemberRef {
            member: "ana".into(),
            name: "Ana".into(),
            initials: "A".into(),
            avatar_version: None,
        };
        listed(
            TrackRowListed { who: Some(who), ..at_rest() },
            |row| row.lead = TrackRowLead::Hanging { text: Some("9:41 PM".into()), width },
            GpuiTrackRow::hang(width),
            w,
            cx,
        )
    }),
    component("gpui.component.track-row.on-a-page", |w, cx| {
        let place = TrackRowListed { bleed: true, ..at_rest() };
        listed(place, |row| row.hover = true, px(8.), w, cx)
    }),
    component("gpui.component.track-row.lifted", |w, cx| {
        let place = TrackRowListed { lift: TrackRowLift::Lifted, ..at_rest() };
        listed(place, |_| (), px(0.), w, cx)
    }),
    component("gpui.component.track-row.dragging", |w, cx| {
        let place = TrackRowListed { lift: TrackRowLift::Dragging, ..at_rest() };
        listed(place, |_| (), px(0.), w, cx)
    }),
    SAVING,
];

/// Hand the saving row its share, then settle as any component.
pub(super) fn settle_saving(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    cx.run_until_parked();
    let line = cx.update(|cx| cx.global::<Saves>().0.clone());
    while line.settle_step(0).map_err(std::io::Error::other)? == SettleStep::Delivered {
        cx.run_until_parked();
    }
    component_settle(cx, window)
}

/// A row in a list while its track's save has written two fifths of the file.
fn saving(window: &mut Window, cx: &mut App) -> AnyElement {
    let held = window.use_keyed_state("track-saves", cx, |_, cx| {
        let line = OwedAnswers::default();
        cx.set_global(Saves(line.clone()));
        let source = FakeStream::new(&line, "feed_track_save_shares");
        let shares = LatestStream::default();
        let feed = shares.fed_shares(
            source.clone(),
            |error, _| panic!("the saves' feed failed ({error})"),
            cx,
        );
        source.owe(Ok(vec![ShareChange { key: "track".into(), value: Some(0.4) }]));
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        (TrackSaves { shares, theme }, feed)
    });
    let saves = held.read(cx).0.clone();
    let row = listed_row(TITLE, DURATION_MS, at_rest(), &saves, |_| (), window, cx);
    preview(div().w_full().child(row))
}

/// A listed row's place with no person, drag, bleed or remove button.
pub(super) fn at_rest() -> TrackRowListed {
    TrackRowListed { who: None, lift: TrackRowLift::Resting, bleed: false, remove: None }
}

/// The rows of a board that shows no save running.
pub(super) fn no_saves(cx: &mut App) -> TrackSaves {
    let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
    TrackSaves { shares: LatestStream::default(), theme }
}

fn stars(mine: Option<BridgeStars>) -> BridgeTrackRating {
    BridgeTrackRating::Stars { mine }
}

/// The album page's row, as tall as its list makes it: two lines when it names an
/// artist.
fn album(change: impl FnOnce(&mut GpuiTrackRow), window: &mut Window, cx: &mut App) -> AnyElement {
    let track = Track {
        id: "track".into(),
        title: TITLE.into(),
        duration_clock: BridgeDurationClock::of_length(DURATION_MS),
        display_artist: None,
        position_text: "4".into(),
        rating: stars(None),
        current: None,
    };
    let actions = TrackLeadActions {
        focus: cx.focus_handle(),
        on_play: Rc::new(|_, _| ()),
        on_pause: Rc::new(|_, _| ()),
        on_resume: Rc::new(|_, _| ()),
    };
    let strings = BaeShotLook::strings();
    let saves = no_saves(cx);
    let mut row = GpuiTrackRow::album("row", &track, px(22.), actions, &saves, &strings);
    change(&mut row);
    let height = if row.subtitle.is_some() { px(52.) } else { px(40.) };
    let row = drawn(row, window, cx);
    preview(div().w_full().h(height).child(row))
}

/// A listed row on a list whose margin is `margin` wide, which a hanging lead and
/// a page's fill reach into.
#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
fn listed(
    place: TrackRowListed,
    change: impl FnOnce(&mut GpuiTrackRow),
    margin: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let saves = no_saves(cx);
    let row = listed_row(TITLE, DURATION_MS, place, &saves, change, window, cx);
    preview(div().w_full().flex().flex_col().pl(margin).child(row))
}

/// A listed row of the boards' artist and album.
pub(super) fn listed_row(
    title: &str,
    duration_ms: u64,
    place: TrackRowListed,
    saves: &TrackSaves,
    change: impl FnOnce(&mut GpuiTrackRow),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let track = BridgeListedTrack {
        track_id: "track".into(),
        display: BridgeTrackDisplay {
            title: title.into(),
            artist_line: Some(BridgeCreditLine {
                names: vec![BridgeCreditedName { name: ARTIST.into(), join: None, link: None }],
            }),
            album_id: "album".into(),
            release_id: "release".into(),
            album_title: ALBUM.into(),
            cover_image: Some(BridgeImageRef {
                id: ALBUM.into(),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            }),
        },
        duration_clock: BridgeDurationClock::of_length(duration_ms),
        duration_ms,
        rating: stars(None),
    };
    let strings = BaeShotLook::strings();
    let mut row = GpuiTrackRow::listed("row", &track, None, place, saves, &strings);
    change(&mut row);
    drawn(row, window, cx)
}

/// The row with the boards' cover and person.
fn drawn(row: GpuiTrackRow, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::theme();
    row.element(
        theme,
        &BaeShotLook::strings(),
        |cover, style, window, cx| {
            let picture = cover.map(|_| board_picture(ALBUM, style.side, window, cx));
            style.face(picture, None, cx)
        },
        |person, _, cx| {
            let style = Artwork {
                mask: ArtworkMask::Round,
                ..Artwork::square(GpuiPersonTag::picture_side(false), theme)
            };
            GpuiPersonTag { name: person.name.clone().into(), strong: false }.element(
                Avatar::initials(person.initials.clone().into(), style),
                theme,
                cx,
            )
        },
        window,
        cx,
    )
}
