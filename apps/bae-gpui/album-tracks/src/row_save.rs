//! A track row's length, or while the track is saved the ring of how far the save has got.

use bae_gpui_bae_kit::{
    strings::Strings, text, text_direction::TextDirection, theme::GpuiWindowTheme,
    unless_released::UpdateUnlessReleased,
};
use bae_gpui_bae_kit_store::{LatestSource, LatestStream, RingShare, ValueFollowing};
use bae_gpui_bae_kit_views::{progress_indicator, shot_elements::unspoken};
use bae_gpui_components::{GpuiProgressRing, PROGRESS_RING_SIDE};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Div, Entity, IntoElement, ParentElement,
    StyleRefinement, Styled, Window,
};

/// The running saves of single tracks, which a track's row follows to show its ring in place of
/// its length.
#[derive(Clone)]
pub struct TrackSaves {
    /// The share each save has written, by track id.
    pub shares: LatestStream<f64>,
    /// The window's theme, which the rows' rings draw in.
    pub theme: Entity<GpuiWindowTheme>,
}

impl TrackSaves {
    /// What the row of the track `track_id` follows.
    pub(crate) fn of(&self, track_id: &str) -> RowSaveSource {
        RowSaveSource { share: self.shares.source(track_id), theme: self.theme.clone() }
    }
}

/// The saves one row's track follows.
#[derive(Clone)]
pub struct RowSaveSource {
    share: LatestSource<f64>,
    theme: Entity<GpuiWindowTheme>,
}

impl RowSaveSource {
    /// Whether the track's save runs now. A row that [`RowSave::place`] draws draws again as
    /// the answer changes.
    pub(crate) fn runs(&self) -> bool {
        self.share.holds_value()
    }
}

/// Whether the track a row shows is being saved, kept while the row is drawn. It redraws the row
/// as a save starts or ends; while one runs, its ring draws each share between.
pub(crate) struct RowSave {
    theme: Entity<GpuiWindowTheme>,
    following: Option<(LatestSource<f64>, ValueFollowing<f64>)>,
    /// The ring of the running save; `None` while none runs.
    ring: Option<Entity<GpuiProgressRing>>,
}

impl RowSave {
    /// The row's `length`, or the ring in its place and width while the track of `save` is
    /// saved, so that nothing in the row moves. In a row that reads as `one_control`, whose
    /// name says that the track is being saved, the ring says nothing of its own.
    pub(crate) fn place(
        save: RowSaveSource,
        length: Div,
        one_control: bool,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let RowSaveSource { share, theme } = save;
        let state = window.use_keyed_state("track-save", cx, |_, _| Self {
            theme,
            following: None,
            ring: None,
        });
        state.update(cx, |state, cx| state.follow(share, cx));
        let Some(ring) = state.read(cx).ring.clone() else {
            return length.into_any_element();
        };
        let ring = ring.cached(StyleRefinement::default().size(PROGRESS_RING_SIDE));
        let ring = if one_control {
            ring.into_any_element()
        } else {
            let label = text!(strings, Localizable, "Saving").into_owned().into();
            progress_indicator("track-save-ring", label, None, ring, cx)
        };
        div()
            .relative()
            .flex_none()
            // The hidden length keeps its width, and a screen reader hears nothing of it.
            .child(unspoken(length.invisible()))
            .child(
                TextDirection::translated(strings)
                    .inset_trailing(div().absolute().top_0().bottom_0(), px(0.))
                    .flex()
                    .items_center()
                    .child(ring),
            )
            .into_any_element()
    }

    /// Follow the track's key, showing what it holds at once; a key already followed changes
    /// nothing.
    fn follow(&mut self, source: LatestSource<f64>, cx: &mut Context<Self>) {
        if self.following.as_ref().is_some_and(|(followed, _)| followed.is_same(&source)) {
            return;
        }
        let state = cx.weak_entity();
        let (current, following) = source.follow(move |share, cx| {
            // A released row is no longer on screen.
            state.update_unless_released(cx, |state, cx| state.take(share.is_some(), cx));
        });
        self.following = Some((source, following));
        self.ring = current.is_some().then(|| self.ring_of_followed(cx));
    }

    /// Note that the followed track's save runs, or no longer does.
    fn take(&mut self, saving: bool, cx: &mut Context<Self>) {
        if self.ring.is_some() != saving {
            self.ring = saving.then(|| self.ring_of_followed(cx));
            cx.notify();
        }
    }

    /// A ring of the followed key's shares.
    fn ring_of_followed(&self, cx: &mut Context<Self>) -> Entity<GpuiProgressRing> {
        let (source, _) = self.following.as_ref().expect("a ring is made for a followed track");
        let content = RingShare::Followed { source: source.clone(), turns_without_share: false };
        let theme = self.theme.clone();
        cx.new(|cx| {
            let mut ring = GpuiProgressRing::new(theme, cx);
            ring.show(content, cx);
            ring
        })
    }
}
