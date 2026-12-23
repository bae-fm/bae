use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateDraftSummary, BridgeCandidateImages, BridgeCandidateTracks,
    BridgeCandidateUnplayedFiles, BridgeDraftAlbum, BridgeError, BridgeImportCandidateHead,
    BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeLeftOutAudio, BridgeSingleSelection,
};
use bae_gpui_bae_kit_services::{
    ImportCandidateQueries, InvalidCandidateQueries, KeyedDetailReader,
};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Subscription};

use crate::{
    candidate_pane_state::{CandidatePaneState, PaneMove},
    candidate_picks::{CandidatePicks, PickApplied},
    import_selection::ImportSelection,
    importer::Importer,
};

type ReportError = dyn Fn(BridgeError, &mut App);

/// Keep the panes on the one row the selection's read says is selected.
pub fn follow_selected_row(
    selection: &Entity<ImportSelection>,
    candidate_reads: Arc<impl ImportCandidateQueries + 'static>,
    invalid_reads: Arc<impl InvalidCandidateQueries + 'static>,
    candidate: Entity<ImportSelectionObservation>,
    invalid: Entity<InvalidCandidateSelectionObservation>,
    cx: &mut App,
) -> Subscription {
    cx.observe(selection, move |selection, cx| {
        let single = selection.read(cx).summary().and_then(|summary| summary.single.clone());
        let (folder, failed) = match single {
            Some(BridgeSingleSelection::Candidate { key }) => (Some(key), None),
            Some(BridgeSingleSelection::InvalidCandidate { key }) => (None, Some(key)),
            None => (None, None),
        };
        candidate.update(cx, |pane, cx| pane.selection_changed(&*candidate_reads, folder, cx));
        invalid.update(cx, |pane, cx| pane.selection_changed(&*invalid_reads, failed, cx));
    })
}

/// The head of the selected candidate's folder, as its read just answered; no audio when the
/// key names no scanned folder any more.
pub struct CandidateHeadArrived {
    pub key: Vec<u8>,
    pub audio: Option<String>,
}

impl EventEmitter<CandidateHeadArrived> for ImportSelectionObservation {}

/// End the picks the candidate pane's reads say are over, and move the pane back to the draft
/// when the pick of the candidate it shows lands.
pub fn follow_picks<I: Importer>(
    picks: &Entity<CandidatePicks<I>>,
    pane: &Entity<ImportSelectionObservation>,
    cx: &mut App,
) -> [Subscription; 2] {
    let heard = picks.clone();
    let heads = cx.subscribe(pane, move |_, head: &CandidateHeadArrived, cx| {
        heard.update(cx, |picks, cx| match &head.audio {
            Some(audio) => picks.check_audio(&head.key, audio, cx),
            None => picks.cancel(&head.key, cx),
        });
    });
    let pane = pane.downgrade();
    let applied = cx.subscribe(picks, move |_, PickApplied(key), cx| {
        match pane.upgrade().and_then(|pane| pane.read(cx).state_of(key)) {
            Some(state) => state.update(cx, |state, cx| state.move_pane(PaneMove::Draft, cx)),
            None => tracing::debug!("A pick landed for a candidate the pane no longer shows"),
        }
    });
    [heads, applied]
}

macro_rules! candidate_pane {
    (
        $pane:ident, $candidate:ident, $first:ident, $reads:ident;
        keeps { $($kept:ident: $kept_type:ty),* };
        head: $head_read:ident => $head_value:ty;
        $($part:ident: $read:ident => $value:ty),+ $(,)?
    ) => {
        pub struct $candidate {
            pub key: Vec<u8>,
            pub head: Entity<Option<$head_value>>,
            $(pub $part: Entity<Option<$value>>,)+
        }

        #[derive(Default)]
        struct $first {
            head: Option<Option<$head_value>>,
            $($part: Option<Option<$value>>,)+
        }

        pub struct $pane {
            selected: Option<Vec<u8>>,
            first: Option<$first>,
            shown: Option<$candidate>,
            $($kept: $kept_type,)*
            count: UnansweredCount,
            report: Rc<ReportError>,
            on_cancel_error: Rc<dyn Fn(BridgeError)>,
            head: KeyedDetailReader<Vec<u8>, $head_value>,
            $($part: KeyedDetailReader<Vec<u8>, $value>,)+
        }

        impl $pane {
            pub fn new(
                count: UnansweredCount,
                report: impl Fn(BridgeError, &mut App) + 'static,
                on_cancel_error: impl Fn(BridgeError) + 'static,
            ) -> Self {
                Self {
                    selected: None,
                    first: None,
                    shown: None,
                    $($kept: Default::default(),)*
                    count,
                    report: Rc::new(report),
                    on_cancel_error: Rc::new(on_cancel_error),
                    head: KeyedDetailReader::default(),
                    $($part: KeyedDetailReader::default(),)+
                }
            }

            pub fn shown(&self, cx: &App) -> Option<&$candidate> {
                self.shown.as_ref().filter(|shown| shown.head.read(cx).is_some())
            }

            pub fn selection_changed(
                &mut self,
                reads: &impl $reads,
                key: Option<Vec<u8>>,
                cx: &mut Context<Self>,
            ) {
                if self.selected == key {
                    return;
                }
                self.selected = key;
                if let Some(key) = self.selected.clone() {
                    self.follow(reads, key, cx);
                } else {
                    self.stop_reads();
                    self.first = None;
                    self.shown = None;
                    self.cleared();
                    cx.notify();
                }
            }

            pub fn retry(&mut self, reads: &impl $reads, cx: &mut Context<Self>) {
                if let Some(key) = self.selected.clone() {
                    self.stop_reads();
                    self.follow(reads, key, cx);
                }
            }

            fn stop_reads(&mut self) {
                drop(self.head.close());
                $(drop(self.$part.close());)+
            }

            fn follow(&mut self, reads: &impl $reads, key: Vec<u8>, cx: &mut Context<Self>) {
                self.first = Some($first::default());
                candidate_pane!(@follow self, reads, key, cx, head, $head_read);
                $(candidate_pane!(@follow self, reads, key, cx, $part, $read);)+
            }

            fn publish_first(&mut self, key: Vec<u8>, cx: &mut Context<Self>) -> Delivery {
                if !matches!(&self.first, Some($first { head: Some(_), $($part: Some(_),)+ })) {
                    return Delivery::Unchanged;
                }
                let first = self.first.take().expect("The candidate's reads have answered");
                self.shown = Some($candidate {
                    key,
                    head: cx.new(|_| first.head.flatten()),
                    $($part: cx.new(|_| first.$part.flatten()),)+
                });
                self.published(cx);
                Delivery::Changed
            }
        }
    };
    (@follow $self:ident, $reads:ident, $key:ident, $cx:ident, $part:ident, $read:ident) => {
        let on_cancel_error = $self.on_cancel_error.clone();
        let opened = $self.$part.show_with_context(
            $key.clone(),
            |key| $reads.$read(key.clone()),
            &$self.count,
            $cx,
            |pane, key, answer, cx| match answer {
                Ok(value) => {
                    candidate_pane!(@heard $part, pane, key, value, cx);
                    if let Some(first) = pane.first.as_mut() {
                        first.$part = Some(value);
                        pane.publish_first(key, cx)
                    } else {
                        let shown = pane.shown.as_ref().expect("The pane has published its reads");
                        let changed = candidate_pane!(@visibility $part, shown, value, cx);
                        shown.$part.update(cx, |part, cx| {
                            *part = value;
                            cx.notify();
                        });
                        changed
                    }
                }
                Err(error) => {
                    (pane.report)(error, cx);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel_error(error),
        );
        if let Err(error) = opened {
            ($self.report)(error, $cx);
        }
    };
    (@heard head, $pane:ident, $key:ident, $value:ident, $cx:ident) => {
        $pane.head_arrived(&$key, $value.as_ref(), $cx)
    };
    (@heard $part:ident, $pane:ident, $key:ident, $value:ident, $cx:ident) => {};
    (@visibility head, $shown:ident, $value:ident, $cx:ident) => {
        if $shown.head.read($cx).is_some() == $value.is_some() {
            Delivery::Unchanged
        } else {
            Delivery::Changed
        }
    };
    (@visibility $part:ident, $shown:ident, $value:ident, $cx:ident) => {
        Delivery::Unchanged
    };
}

candidate_pane! {
    ImportSelectionObservation, Candidate, FirstCandidate, ImportCandidateQueries;
    keeps { state: Option<(Vec<u8>, Entity<CandidatePaneState>)> };
    head: subscribe_import_candidate_head => BridgeImportCandidateHead;
    summary: subscribe_import_candidate_summary => BridgeCandidateDraftSummary,
    album_artists: subscribe_import_candidate_album_artists => BridgeArtistField,
    tracks: subscribe_import_candidate_tracks => BridgeCandidateTracks,
    files: subscribe_import_candidate_files => BridgeCandidateUnplayedFiles,
    images: subscribe_import_candidate_images => BridgeCandidateImages,
    filed_album: subscribe_import_candidate_filed_album => BridgeDraftAlbum,
    left_out: subscribe_import_candidate_left_out => BridgeLeftOutAudio,
}

candidate_pane! {
    InvalidCandidateSelectionObservation, InvalidFolder, FirstInvalidFolder, InvalidCandidateQueries;
    keeps {};
    head: subscribe_invalid_candidate_head => BridgeInvalidCandidate;
    files: subscribe_invalid_candidate_files => BridgeInvalidCandidateFiles,
    images: subscribe_invalid_candidate_images => BridgeCandidateImages,
}

impl ImportSelectionObservation {
    /// What the pane holds of the candidate it shows: where the person moved it and what they
    /// typed. None while it shows none.
    pub fn state(&self) -> Option<&Entity<CandidatePaneState>> {
        self.state.as_ref().map(|(_, state)| state)
    }

    fn state_of(&self, key: &[u8]) -> Option<Entity<CandidatePaneState>> {
        self.state.as_ref().filter(|(shown, _)| shown == key).map(|(_, state)| state.clone())
    }

    fn head_arrived(
        &mut self,
        key: &[u8],
        head: Option<&BridgeImportCandidateHead>,
        cx: &mut Context<Self>,
    ) {
        let audio = head.map(|head| head.candidate.file_metadata_identity.clone());
        cx.emit(CandidateHeadArrived { key: key.to_vec(), audio });
    }

    /// Keep the pane's own state for a candidate the selection left and came back to before
    /// another returned; another candidate starts with none.
    fn published(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        if self.state_of(&shown.key).is_none() {
            self.state = Some((shown.key.clone(), cx.new(|_| CandidatePaneState::default())));
        }
    }

    fn cleared(&mut self) {
        self.state = None;
    }
}

impl InvalidCandidateSelectionObservation {
    fn head_arrived(
        &mut self,
        _key: &[u8],
        _head: Option<&BridgeInvalidCandidate>,
        _cx: &mut Context<Self>,
    ) {
    }

    fn published(&mut self, _cx: &mut Context<Self>) {}

    fn cleared(&mut self) {}
}
