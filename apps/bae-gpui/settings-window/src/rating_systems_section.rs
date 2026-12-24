//! The Ratings section of the Library pane: how the library rates its albums and its tracks, for
//! everyone in it.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, Title},
    diagnostics::error_failed_call,
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeRatedItems, BridgeRatingSystem,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, FailedReadNotice, GpuiRow, GpuiSection, NoticeLook,
    PopUpChoose, RowValue,
};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiNote};
use bae_gpui_services::rating_systems_store::{RatingSystemsCalls, RatingSystemsStore};
use gpui::{App, Entity, IntoElement, SharedString, Window};

use crate::{row_pop_up::row_pop_up, settings_pane_parts::SettingsPaneParts};

/// Starts the read of the systems, which [`RatingSystemsStore::suspend`] ends.
pub(crate) fn follow_rating_systems<C: RatingSystemsCalls>(
    store: &Entity<RatingSystemsStore>,
    calls: &Arc<C>,
    parts: &SettingsPaneParts,
    cx: &mut App,
) {
    store.update(cx, |store, cx| {
        store.follow(
            calls.as_ref(),
            parts.unanswered(),
            |error| error_failed_call("Stop reading the rating systems", &error),
            cx,
        )
    });
}

/// The section: an admin changes each system in a pop-up and a member sees it as a plain value.
/// None before the first value, and why in its place after a failed read.
pub(crate) fn rating_systems_section<C: RatingSystemsCalls>(
    store: &Entity<RatingSystemsStore>,
    calls: &Arc<C>,
    parts: &SettingsPaneParts,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Option<GpuiSection> {
    let read_error = store.read(cx).read_error().cloned();
    let (systems, albums_pending, tracks_pending) = {
        let store = store.read(cx);
        (
            store.systems(),
            store.pending(BridgeRatedItems::Albums),
            store.pending(BridgeRatedItems::Tracks),
        )
    };
    let strings = parts.strings.read(cx);
    let title: SharedString = text!(strings, Localizable, "Ratings").into_owned().into();
    let failure = read_error.and_then(|error| error.display_error(strings));

    let (rows, footer) = if let Some(error) = failure {
        let (store, calls, parts_again) = (store.clone(), calls.clone(), parts.clone());
        let notice = FailedReadNotice {
            id: "rating-systems-failed",
            title: None,
            look: NoticeLook::Filled(Default::default()),
            error,
            retry: Rc::new(move |_, cx| {
                drop(store.update(cx, |store, cx| store.suspend(cx)));
                follow_rating_systems(&store, &calls, &parts_again, cx);
            }),
        }
        .element(&parts.presentations, &parts.strings, theme, window, cx);
        (vec![BoxRow::Notice(notice)], None)
    } else {
        let systems = systems?;
        let albums = albums_pending.unwrap_or(systems.albums);
        let tracks = tracks_pending.unwrap_or(systems.tracks);
        let rows = [(BridgeRatedItems::Albums, albums), (BridgeRatedItems::Tracks, tracks)].map(
            |(items, system)| {
                let row =
                    rating_row(store, calls, parts, items, system, systems.can_change, window, cx);
                BoxRow::Row(Box::new(row))
            },
        );
        let strings = parts.strings.read(cx);
        let note: SharedString =
            text!(strings, Localizable, "Applies to everyone in this library").into_owned().into();
        let footer = GpuiNote(note).element(theme, cx).into_any_element();
        (rows.into(), Some(footer))
    };
    let content = GpuiBox { rows, empty: None }
        .element(theme, parts.strings.read(cx), window, cx)
        .into_any_element();
    Some(GpuiSection { eyebrow: None, title: Some(title), content, footer })
}

/// The row of the system for `items`, which shows `system`.
#[expect(clippy::too_many_arguments, reason = "each names one part of the row")]
fn rating_row<C: RatingSystemsCalls>(
    store: &Entity<RatingSystemsStore>,
    calls: &Arc<C>,
    parts: &SettingsPaneParts,
    items: BridgeRatedItems,
    system: BridgeRatingSystem,
    can_change: bool,
    window: &mut Window,
    cx: &mut App,
) -> GpuiRow {
    let id = match items {
        BridgeRatedItems::Albums => "settings-ratings-albums",
        BridgeRatedItems::Tracks => "settings-ratings-tracks",
    };
    let focus = kept_focus(id, window, cx);
    let strings: &Strings = parts.strings.read(cx);
    let label: SharedString = match items {
        BridgeRatedItems::Albums => text!(strings, Localizable, "Albums"),
        BridgeRatedItems::Tracks => text!(strings, Localizable, "Tracks"),
    }
    .into_owned()
    .into();
    let title =
        |system: BridgeRatingSystem| -> SharedString { system.title(strings).into_owned().into() };
    let mut row = GpuiRow::new(label.clone());
    if !can_change {
        row.value = Some(RowValue::from(title(system)));
        return row;
    }
    let choices =
        [BridgeRatingSystem::Stars, BridgeRatingSystem::Heart, BridgeRatingSystem::Hidden]
            .map(|system| (system, title(system)))
            .into();
    let choose: PopUpChoose<BridgeRatingSystem> = {
        let (store, calls, parts) = (store.clone(), calls.clone(), parts.clone());
        Rc::new(move |&system, _, cx| {
            let report = parts.report.clone();
            store.update(cx, |store, cx| {
                store.choose(
                    items,
                    system,
                    calls.clone(),
                    parts.unanswered(),
                    move |error, cx| report("Save the rating system", &error, cx),
                    cx,
                )
            });
        })
    };
    row.controls.push(row_pop_up(
        Control::new(id, label, &focus),
        choices,
        system,
        choose,
        parts.presentations.clone(),
        parts.theme.read(cx).theme(),
    ));
    row
}
