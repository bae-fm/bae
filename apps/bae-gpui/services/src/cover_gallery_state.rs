use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::AppBug,
    strings::Strings,
    text, BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeCoverKey, BridgeError,
    BridgeErrorCategory, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
};
use bae_gpui_bae_kit_services::{ImportAnswer, KeyedDetailQuery, KeyedDetailReader};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use gpui::{Context, Entity, EventEmitter, Task};

use crate::gallery_content::GalleryContent;

type Open<R, V> = Rc<dyn Fn(R) -> Result<KeyedDetailQuery<R, V>, BridgeError>>;

/// Whose pictures a gallery shows, with the live read that returns them.
pub enum CoverGalleryOwner {
    Release { id: String, open: Open<BridgeReleaseGalleryRequest, BridgeReleaseGallery> },
    Candidate { key: Vec<u8>, open: Open<BridgeCoverGalleryRequest, BridgeCoverGallery> },
}

/// The owner of the shown gallery, with the reader of its live read.
enum Reading {
    Release {
        id: String,
        open: Open<BridgeReleaseGalleryRequest, BridgeReleaseGallery>,
        reader: KeyedDetailReader<BridgeReleaseGalleryRequest, BridgeReleaseGallery>,
    },
    Candidate {
        key: Vec<u8>,
        open: Open<BridgeCoverGalleryRequest, BridgeCoverGallery>,
        reader: KeyedDetailReader<BridgeCoverGalleryRequest, BridgeCoverGallery>,
    },
}

/// One live read of the gallery failed. Each failed read emits it, one after another failed read
/// included.
pub struct ReadFailed;

impl EventEmitter<ReadFailed> for CoverGalleryState {}

/// A lookup of the catalogs' pictures failed, with why.
pub struct LookupFailed(pub DisplayError);

impl EventEmitter<LookupFailed> for CoverGalleryState {}

/// The gallery that core's live query returns for a library release or a candidate, the picture
/// the person focused, and the state of the lookup of the catalogs' pictures. A lookup writes the
/// library, so the query delivers a new value; focusing another picture is a new request on the
/// same query. Dropping the state closes the query and cancels the lookup.
pub struct CoverGalleryState {
    reading: Reading,
    /// None until the first gallery arrives or when the owner is gone.
    content: Option<GalleryContent>,
    /// Why the live read failed.
    read_failure: Option<DisplayError>,
    /// Why the last lookup of the catalogs' pictures failed.
    failure: Option<DisplayError>,
    /// The picture the person focused last; none until they focus one, which core answers
    /// with the owner's own cover.
    focused: Option<BridgeCoverKey>,
    refresh: Rc<dyn Fn() -> ImportAnswer<()>>,
    refreshing: Option<Task<()>>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    /// Takes the internal errors of the read and of the lookup, which are bugs in bae.
    report_bug: Box<dyn Fn(AppBug)>,
}

impl CoverGalleryState {
    /// Follow the owner's gallery, shown on `focus` when given, and look the catalogs up with
    /// `refresh`.
    pub fn new(
        owner: CoverGalleryOwner,
        focus: Option<BridgeCoverKey>,
        refresh: impl Fn() -> ImportAnswer<()> + 'static,
        strings: Entity<Strings>,
        unanswered: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        report_bug: impl Fn(AppBug) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let reading = match owner {
            CoverGalleryOwner::Release { id, open } => {
                Reading::Release { id, open, reader: Default::default() }
            }
            CoverGalleryOwner::Candidate { key, open } => {
                Reading::Candidate { key, open, reader: Default::default() }
            }
        };
        let mut state = Self {
            reading,
            content: None,
            read_failure: None,
            failure: None,
            focused: focus,
            refresh: Rc::new(refresh),
            refreshing: None,
            strings,
            unanswered,
            on_cancel_error: Rc::new(on_cancel_error),
            report_bug: Box::new(report_bug),
        };
        state.show(cx);
        state.look_up(cx);
        state
    }

    pub fn content(&self) -> Option<&GalleryContent> {
        self.content.as_ref()
    }

    /// Whether a picture is in view.
    pub fn shows_picture(&self) -> bool {
        self.content.as_ref().is_some_and(|content| content.shown.is_some())
    }

    pub fn read_failure(&self) -> Option<&DisplayError> {
        self.read_failure.as_ref()
    }

    pub fn failure(&self) -> Option<&DisplayError> {
        self.failure.as_ref()
    }

    pub fn is_refreshing(&self) -> bool {
        self.refreshing.is_some()
    }

    /// Show the picture `key` names. A read that failed is made again, for the picture already
    /// asked for too.
    pub fn focus(&mut self, key: BridgeCoverKey, cx: &mut Context<Self>) {
        let failed = self.read_failure.is_some();
        if failed || self.focused.as_ref() != Some(&key) {
            self.focused = Some(key);
            if failed {
                self.retry_read(cx);
            } else {
                self.show(cx);
            }
        }
    }

    /// Show the picture after the one in view, or the one before it, as core names them, and
    /// answer its key. None where the picture in view has no neighbours.
    pub fn step(&mut self, forward: bool, cx: &mut Context<Self>) -> Option<BridgeCoverKey> {
        let neighbors = self.content.as_ref()?.shown.as_ref()?.neighbors.clone()?;
        let key = if forward { neighbors.next } else { neighbors.previous };
        self.focus(key.clone(), cx);
        Some(key)
    }

    /// Read the gallery again, after its read failed.
    pub fn retry_read(&mut self, cx: &mut Context<Self>) {
        match &mut self.reading {
            Reading::Release { reader, .. } => drop(reader.close()),
            Reading::Candidate { reader, .. } => drop(reader.close()),
        }
        self.read_failure = None;
        self.show(cx);
        cx.notify();
    }

    /// Look the catalogs up again, after a lookup failed.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        self.look_up(cx);
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        let on_cancel_error = self.on_cancel_error.clone();
        let on_cancel_error = move |error| on_cancel_error(error);
        let shown = match &mut self.reading {
            Reading::Release { id, open, reader } => {
                let open = open.clone();
                reader.show_with_context(
                    BridgeReleaseGalleryRequest {
                        release_id: id.clone(),
                        focus: self.focused.clone(),
                    },
                    |request| open(request.clone()),
                    &self.unanswered,
                    cx,
                    |state: &mut Self, _, answer, cx| {
                        let strings = state.strings.read(cx);
                        let answer = answer.map(|gallery| {
                            gallery.map(|gallery| GalleryContent::release(gallery, strings))
                        });
                        state.receive(answer, cx)
                    },
                    on_cancel_error,
                )
            }
            Reading::Candidate { key, open, reader } => {
                let open = open.clone();
                reader.show_with_context(
                    BridgeCoverGalleryRequest {
                        candidate_key: key.clone(),
                        focus: self.focused.clone(),
                    },
                    |request| open(request.clone()),
                    &self.unanswered,
                    cx,
                    |state: &mut Self, _, answer, cx| {
                        let strings = state.strings.read(cx);
                        let answer = answer.map(|gallery| {
                            gallery.map(|gallery| GalleryContent::candidate(gallery, strings))
                        });
                        state.receive(answer, cx)
                    },
                    on_cancel_error,
                )
            }
        };
        if let Err(error) = shown {
            self.receive(Err(error), cx);
        }
    }

    /// Take the gallery core read; none means the owner is gone, which the person is told.
    fn receive(
        &mut self,
        answer: Result<Option<GalleryContent>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(content) => {
                self.read_failure = content.is_none().then(|| {
                    let line = text!(
                        self.strings.read(cx),
                        Localizable,
                        "This release is no longer in the library."
                    )
                    .into_owned();
                    // Reading again cannot bring it back.
                    DisplayError { offers_retry: false, ..DisplayError::new(line) }
                });
                self.content = content;
            }
            Err(error) => {
                self.record_failure("The cover gallery's read failed", &error);
                self.read_failure = error.display_error(self.strings.read(cx));
            }
        }
        if self.read_failure.is_some() {
            cx.emit(ReadFailed);
        }
        cx.notify();
        Delivery::Changed
    }

    fn look_up(&mut self, cx: &mut Context<Self>) {
        self.failure = None;
        let lookup = (self.refresh)();
        self.refreshing = Some(cx.spawn(async move |state, cx| {
            let answer = lookup.await;
            let settled = state.update(cx, |state, cx| state.looked_up(answer, cx));
            if settled.is_err() {
                tracing::debug!("The gallery closed before its lookup ended");
            }
        }));
        cx.notify();
    }

    fn looked_up(&mut self, answer: Result<(), BridgeError>, cx: &mut Context<Self>) {
        self.refreshing = None;
        if let Err(error) = answer {
            self.record_failure("The cover gallery's lookup failed", &error);
            let strings = self.strings.read(cx);
            self.failure = error.display_error(strings).map(|failure| {
                failure.rewording(|line| {
                    text!(strings, Localizable, "Failed to load covers: %@", line).into_owned()
                })
            });
            if let Some(failure) = &self.failure {
                cx.emit(LookupFailed(failure.clone()));
            }
        }
        cx.notify();
    }

    /// Logs `error`, which `failure` names. An internal error is a bug in bae, so it goes to the
    /// crash reporter too.
    fn record_failure(&self, failure: &'static str, error: &BridgeError) {
        match error {
            BridgeError::Cancelled | BridgeError::ShuttingDown => {}
            BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, .. } => {
                (self.report_bug)(AppBug::of_error(failure, error));
            }
            BridgeError::Diagnostic { .. } | BridgeError::NotFound { .. } => {
                tracing::warn!(%error, "{failure}");
            }
        }
    }
}
