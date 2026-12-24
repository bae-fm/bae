use std::{future::Future, rc::Rc};

use bae_bridge_albums::BridgeAlbums;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    BridgeAlbumDetailRequest, BridgeAlbumHead, BridgeAlbumReleaseChoices, BridgeAlbumTrackList,
    BridgeError,
};
use bae_gpui_bae_kit_store::{
    AlbumDetail, Delivery, ReleaseDetail, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, Context, Entity, EventEmitter};

use crate::{KeyedDetailQuery, KeyedDetailReader, LibraryProjectionState};

/// The reads answered that the library has no such album. The page keeps what it showed, and
/// its owner closes it.
pub struct AlbumGone;

impl EventEmitter<AlbumGone> for AlbumPageReader {}

macro_rules! album_reads {
    ($album_id:ident, $request:ident; $($field:ident, $id:ty, $key:ident, $subscribe:ident => $answer:ty),+ $(,)?) => {
        pub trait AlbumPageReads: Send + Sync + 'static {
            $(fn $subscribe(&self, id: $id) -> Result<KeyedDetailQuery<$id, $answer>, BridgeError>;)+
        }

        impl AlbumPageReads for BridgeAlbums {
            $(
                fn $subscribe(&self, id: $id) -> Result<KeyedDetailQuery<$id, $answer>, BridgeError> {
                    crate::people_reads::detail!(BridgeAlbums::$subscribe(self), id)
                }
            )+
        }

        /// What each live read of the page answered so far. A read keeps its failure
        /// until it answers again, and its last value through a failure.
        #[derive(Default)]
        struct Answers {
            $($field: LibraryProjectionState<$answer>,)+
        }

        impl Answers {
            /// Why a read that has not answered since it failed did so.
            fn failure(&self) -> Option<DisplayError> {
                [$(self.$field.error()),+].into_iter().flatten().next().cloned()
            }
        }

        /// Follows the current album and release selection while the page shows.
        pub struct AlbumPageReader {
            count: UnansweredCount,
            strings: Entity<Strings>,
            on_cancel_error: Rc<dyn Fn(BridgeError)>,
            request: Option<BridgeAlbumDetailRequest>,
            active: bool,
            /// The deletes that the page asked for and that have not answered. A read
            /// answers with what a delete leaves before the delete returns, so while one
            /// is unanswered the page shows what it showed.
            deletes: usize,
            answers: Answers,
            state: LibraryProjectionState<AlbumDetail>,
            $($field: KeyedDetailReader<$id, $answer>,)+
        }

        impl AlbumPageReader {
            pub fn new(
                count: UnansweredCount,
                strings: Entity<Strings>,
                on_cancel_error: impl Fn(BridgeError) + 'static,
            ) -> Self {
                Self {
                    count,
                    strings,
                    on_cancel_error: Rc::new(on_cancel_error),
                    request: None,
                    active: false,
                    deletes: 0,
                    answers: Answers::default(),
                    state: LibraryProjectionState::default(),
                    $($field: KeyedDetailReader::default(),)+
                }
            }

            pub fn state(&self) -> &LibraryProjectionState<AlbumDetail> {
                &self.state
            }

            pub fn show(
                &mut self,
                reads: &impl AlbumPageReads,
                $request: BridgeAlbumDetailRequest,
                cx: &mut Context<Self>,
            ) {
                let previous = self.request.as_ref();
                if self.active && previous == Some(&$request) {
                    return;
                }
                let $album_id = $request.album_id.clone();
                if previous != Some(&$request) {
                    let same_album = previous.is_some_and(|old| old.album_id == $album_id);
                    // The head's read goes on for another release of the same album, with
                    // what it answered and whether it failed.
                    let head = same_album.then(|| std::mem::take(&mut self.answers.head));
                    self.answers = Answers { head: head.unwrap_or_default(), ..Answers::default() };
                    if !same_album && self.state != LibraryProjectionState::default() {
                        self.state = LibraryProjectionState::default();
                        cx.notify();
                    } else if self.set_error(self.answers.failure()) == Delivery::Changed {
                        cx.notify();
                    }
                }
                self.request = Some($request.clone());
                self.active = true;
                $(
                    let on_cancel_error = self.on_cancel_error.clone();
                    let opened = self.$field.show_with_context(
                        $key.clone(),
                        |id| reads.$subscribe(id.clone()),
                        &self.count,
                        cx,
                        |page, _, answer, cx| {
                            match answer {
                                Ok(value) => page.answers.$field.apply(Ok(value)),
                                Err(error) => {
                                    let error = page.display_error(error, cx);
                                    page.answers.$field.set_error(error);
                                }
                            }
                            page.publish(cx)
                        },
                        move |error| on_cancel_error(error),
                    );
                    if let Err(error) = opened {
                        let error = self.display_error(error, cx);
                        self.answers.$field.set_error(error);
                        if self.publish(cx) == Delivery::Changed {
                            cx.notify();
                        }
                    }
                )+
            }

            pub fn retry(&mut self, reads: &impl AlbumPageReads, cx: &mut Context<Self>) {
                if let Some(request) = self.request.clone().filter(|_| self.active) {
                    self.close();
                    if self.set_error(None) == Delivery::Changed {
                        cx.notify();
                    }
                    self.show(reads, request, cx);
                }
            }

            pub fn close(&mut self) -> [SubscriptionEnd; 4] {
                self.active = false;
                self.answers = Answers::default();
                [$(self.$field.close(),)+]
            }
        }
    }
}

album_reads! {
    album_id, request;
    head, String, album_id, subscribe_album_head => BridgeAlbumHead,
    choices, BridgeAlbumDetailRequest, request, subscribe_album_release_choices => BridgeAlbumReleaseChoices,
    release, BridgeAlbumDetailRequest, request, subscribe_album_release => ReleaseDetail,
    track_list, BridgeAlbumDetailRequest, request, subscribe_album_track_list => BridgeAlbumTrackList,
}

impl Answers {
    fn page(&self) -> Option<Option<AlbumDetail>> {
        let (Some(head), Some(choices), Some(release), Some(track_list)) = (
            self.head.answer(),
            self.choices.answer(),
            self.release.answer(),
            self.track_list.answer(),
        ) else {
            return None;
        };
        let (Some(head), Some(choices), Some(release), Some(track_list)) =
            (head, choices, release, track_list)
        else {
            return Some(None);
        };
        Some(Some(AlbumDetail {
            head: head.clone(),
            choices: choices.clone(),
            release: release.clone(),
            track_list: track_list.clone(),
        }))
    }
}

impl AlbumPageReader {
    fn display_error(&self, error: BridgeError, cx: &App) -> Option<DisplayError> {
        error.display_error(self.strings.read(cx))
    }

    fn set_error(&mut self, error: Option<DisplayError>) -> Delivery {
        if self.state.error() == error.as_ref() {
            return Delivery::Unchanged;
        }
        self.state.set_error(error);
        Delivery::Changed
    }

    /// Run `write`, which deletes the album or the release that the page shows, and give
    /// `answered` what it returns, also when the page has closed by then. A delete that
    /// succeeds ends the reads, so the page keeps what it showed. One that fails shows what
    /// the reads answered once no delete is unanswered.
    pub fn delete(
        &mut self,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        answered: impl FnOnce(Result<(), BridgeError>, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.deletes += 1;
        let mut command = self.count.command();
        cx.spawn(async move |page, cx| {
            let result = command.run(write).await;
            let settled = page.update(cx, |page, cx| {
                page.deletes -= 1;
                if result.is_ok() {
                    page.close();
                } else if page.publish(cx) == Delivery::Changed {
                    cx.notify();
                }
            });
            if settled.is_err() {
                tracing::debug!("The page closed before its delete answered");
            }
            cx.update(|cx| answered(result, cx));
            drop(command);
        })
        .detach();
    }

    /// Show what the reads answered: the page once each has answered, and the failure of a
    /// read that has not answered since it failed. While a delete is unanswered the page stays
    /// as it is. An answer that there is no such album leaves the page too, and emits
    /// [`AlbumGone`].
    fn publish(&mut self, cx: &mut Context<Self>) -> Delivery {
        let mut delivery = Delivery::Unchanged;
        if self.deletes == 0 {
            match self.answers.page() {
                Some(Some(page)) if self.state.answer() != Some(Some(&page)) => {
                    self.state.apply(Ok(Some(page)));
                    delivery = Delivery::Changed;
                }
                Some(None) => cx.emit(AlbumGone),
                Some(Some(_)) | None => {}
            }
        }
        // `apply` clears the error, so the reads' failure is set after it.
        if self.set_error(self.answers.failure()) == Delivery::Changed {
            delivery = Delivery::Changed;
        }
        delivery
    }
}
