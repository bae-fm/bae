use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateDraftSummary, BridgeCandidateImages, BridgeCandidateTracks,
    BridgeCandidateUnplayedFiles, BridgeDraftAlbum, BridgeError, BridgeImportCandidateHead,
    BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeLeftOutAudio, BridgeSingleSelection,
};
use bae_gpui_bae_kit_services::{ImportCandidateReads, InvalidCandidateReads, KeyedDetailReader};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, Subscription};

use crate::import_selection::ImportSelection;

type ReportError = dyn Fn(BridgeError, &mut App);

/// Keep the panes on the one row the selection's read says is selected.
pub fn follow_selected_row(
    selection: &Entity<ImportSelection>,
    candidate_reads: Arc<impl ImportCandidateReads + 'static>,
    invalid_reads: Arc<impl InvalidCandidateReads + 'static>,
    candidate: Entity<ImportCandidatePane>,
    invalid: Entity<InvalidCandidatePane>,
    cx: &mut App,
) -> Subscription {
    cx.observe(selection, move |selection, cx| {
        let single = selection.read(cx).summary().and_then(|summary| summary.single.clone());
        let (folder, failed) = match single {
            Some(BridgeSingleSelection::Candidate { key }) => (Some(key), None),
            Some(BridgeSingleSelection::InvalidCandidate { key }) => (None, Some(key)),
            None => (None, None),
        };
        candidate.update(cx, |pane, cx| pane.select(&*candidate_reads, folder, cx));
        invalid.update(cx, |pane, cx| pane.select(&*invalid_reads, failed, cx));
    })
}

macro_rules! candidate_pane {
    (
        $pane:ident, $candidate:ident, $first:ident, $reads:ident;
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

            pub fn select(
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
    ImportCandidatePane, Candidate, FirstCandidate, ImportCandidateReads;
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
    InvalidCandidatePane, InvalidCandidate, FirstInvalidCandidate, InvalidCandidateReads;
    head: subscribe_invalid_candidate_head => BridgeInvalidCandidate;
    files: subscribe_invalid_candidate_files => BridgeInvalidCandidateFiles,
    images: subscribe_invalid_candidate_images => BridgeCandidateImages,
}
