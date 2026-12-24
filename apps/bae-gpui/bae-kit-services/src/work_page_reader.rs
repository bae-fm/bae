use std::rc::Rc;

use bae_bridge_people::{BridgePeople, BridgeWorkReleaseSummary, BridgeWorkSections};
use bae_bridge_shared::{BridgeError, BridgeTrackRow, BridgeWorkSummary};
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
};
use bae_gpui_bae_kit_store::{Delivery, SubscriptionEnd, UnansweredCount};
use gpui::{Context, EventEmitter};

use crate::{DetailReader, KeyedDetailQuery, LibraryProjectionState};

/// A read of the shown work failed, one like the last included.
#[derive(Clone, Debug)]
pub struct WorkReadFailed(pub DisplayError);

impl EventEmitter<WorkReadFailed> for WorkPageReader {}

macro_rules! work_reads {
    ($($field:ident, $open:ident => $value:ty),+ $(,)?) => {
        pub trait WorkPageReads: Send + Sync + 'static {
            $(fn $open(&self, id: String) -> Result<KeyedDetailQuery<String, $value>, BridgeError>;)+
        }

        impl WorkPageReads for BridgePeople {
            $(
                fn $open(&self, id: String) -> Result<KeyedDetailQuery<String, $value>, BridgeError> {
                    crate::people_reads::detail!(BridgePeople::$open(self), id)
                }
            )+
        }

        /// The five answers the selected work's page displays.
        #[derive(Debug, Clone, PartialEq)]
        pub struct WorkPageValue {
            pub work: BridgeWorkSummary,
            pub parts: Vec<BridgeWorkSummary>,
            pub releases: Vec<BridgeWorkReleaseSummary>,
            pub tracks: Vec<BridgeTrackRow>,
            pub sections: BridgeWorkSections,
        }

        #[derive(Default)]
        struct Answers {
            $($field: Option<Option<$value>>,)+
        }

        pub struct WorkPageReader {
            count: UnansweredCount,
            strings: Rc<Strings>,
            on_cancel_error: Rc<dyn Fn(BridgeError)>,
            id: Option<String>,
            active: bool,
            state: LibraryProjectionState<WorkPageValue>,
            answers: Answers,
            failure: Option<DisplayError>,
            $($field: DetailReader<$value>,)+
        }

        impl WorkPageReader {
            pub fn new(
                count: UnansweredCount,
                strings: Rc<Strings>,
                on_cancel_error: impl Fn(BridgeError) + 'static,
            ) -> Self {
                Self {
                    count, strings,
                    on_cancel_error: Rc::new(on_cancel_error),
                    id: None,
                    active: false,
                    state: LibraryProjectionState::default(),
                    answers: Answers::default(),
                    failure: None,
                    $($field: DetailReader::default(),)+
                }
            }

            pub fn state(&self) -> &LibraryProjectionState<WorkPageValue> {
                &self.state
            }

            pub fn show(&mut self, reads: &impl WorkPageReads, id: String, cx: &mut Context<Self>) {
                let moved = self.id.as_ref() != Some(&id);
                if moved {
                    self.answers = Answers::default();
                    self.failure = None;
                    if self.state != LibraryProjectionState::default() {
                        self.state = LibraryProjectionState::default();
                        cx.notify();
                    }
                } else if self.active {
                    return;
                }
                self.id = Some(id.clone());
                self.active = true;
                $(
                    let cancel_error = self.on_cancel_error.clone();
                    let result = self.$field.show_with_context(
                        id.clone(),
                        |id| reads.$open(id.clone()),
                        &self.count,
                        cx,
                        |page, _, answer, cx| {
                            match answer {
                                Ok(value) => page.answers.$field = Some(value),
                                Err(error) => page.read_failed(error, cx),
                            }
                            page.publish(cx)
                        },
                        move |error| cancel_error(error),
                    );
                    if let Err(error) = result {
                        self.read_failed(error, cx);
                    }
                )+
                if self.publish(cx) == Delivery::Changed {
                    cx.notify();
                }
            }

            pub fn retry(&mut self, reads: &impl WorkPageReads, cx: &mut Context<Self>) {
                if let Some(id) = self.id.clone().filter(|_| self.active) {
                    self.close();
                    self.show(reads, id, cx);
                }
            }

            /// Suspend pulls and return the cancellations for library teardown.
            pub fn close(&mut self) -> [SubscriptionEnd; 5] {
                self.active = false;
                self.answers = Answers::default();
                self.failure = None;
                [$(self.$field.close(),)+]
            }
        }
    };
}

work_reads! {
    head, subscribe_work_head => BridgeWorkSummary,
    parts, subscribe_work_parts => Vec<BridgeWorkSummary>,
    releases, subscribe_work_releases => Vec<BridgeWorkReleaseSummary>,
    tracks, subscribe_work_tracks => Vec<BridgeTrackRow>,
    sections, subscribe_work_sections => BridgeWorkSections,
}

impl Answers {
    fn page(&self) -> Result<Option<Option<WorkPageValue>>, BridgeError> {
        let (Some(head), Some(parts), Some(releases), Some(tracks), Some(sections)) =
            (&self.head, &self.parts, &self.releases, &self.tracks, &self.sections)
        else {
            return Ok(None);
        };
        let Some(work) = head else { return Ok(Some(None)) };
        let (Some(parts), Some(releases), Some(tracks), Some(sections)) =
            (parts, releases, tracks, sections)
        else {
            return Err(BridgeError::internal(format!(
                "A dependent read returned no value for work {}",
                work.work_id
            )));
        };
        Ok(Some(Some(WorkPageValue {
            work: work.clone(),
            parts: parts.clone(),
            releases: releases.clone(),
            tracks: tracks.clone(),
            sections: sections.clone(),
        })))
    }
}

impl WorkPageReader {
    pub(crate) fn install_strings(&mut self, strings: Rc<Strings>) {
        self.strings = strings;
    }

    fn read_failed(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        if let Some(error) = error.display_error(&self.strings) {
            self.failure = Some(error.clone());
            cx.emit(WorkReadFailed(error));
        }
    }

    fn publish(&mut self, cx: &mut Context<Self>) -> Delivery {
        let mut changed = false;
        let invalid = match self.answers.page() {
            Ok(Some(page)) => {
                if self.state.answer() != Some(page.as_ref()) {
                    self.state.apply(Ok(page));
                    changed = true;
                }
                None
            }
            Ok(None) => None,
            Err(error) => error.display_error(&self.strings),
        };
        let error = invalid.clone().or_else(|| self.failure.clone());
        if self.state.error() != error.as_ref() {
            if let Some(invalid) = invalid {
                cx.emit(WorkReadFailed(invalid));
            }
            self.state.set_error(error);
            changed = true;
        }
        if changed {
            Delivery::Changed
        } else {
            Delivery::Unchanged
        }
    }
}
