use std::rc::Rc;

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
use gpui::Context;

use crate::{KeyedDetailQuery, KeyedDetailReader, LibraryProjectionState};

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

        #[derive(Default)]
        struct Answers {
            $($field: Option<Option<$answer>>,)+
        }

        /// Follows the current album and release selection while the page shows.
        pub struct AlbumPageReader {
            count: UnansweredCount,
            strings: Rc<Strings>,
            on_cancel_error: Rc<dyn Fn(BridgeError)>,
            request: Option<BridgeAlbumDetailRequest>,
            active: bool,
            answers: Answers,
            state: LibraryProjectionState<AlbumDetail>,
            $($field: KeyedDetailReader<$id, $answer>,)+
        }

        impl AlbumPageReader {
            pub fn new(
                count: UnansweredCount,
                strings: Rc<Strings>,
                on_cancel_error: impl Fn(BridgeError) + 'static,
            ) -> Self {
                Self {
                    count,
                    strings,
                    on_cancel_error: Rc::new(on_cancel_error),
                    request: None,
                    active: false,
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
                    let head = same_album.then(|| self.answers.head.take()).flatten();
                    self.answers = Answers { head, ..Answers::default() };
                    if !same_album && self.state != LibraryProjectionState::default() {
                        self.state = LibraryProjectionState::default();
                        cx.notify();
                    } else if self.set_error(None) == Delivery::Changed {
                        cx.notify();
                    }
                }
                self.request = Some($request.clone());
                self.active = true;
                $(
                    let on_cancel_error = self.on_cancel_error.clone();
                    let opened = self.$field.show_filtered(
                        $key.clone(),
                        |id| reads.$subscribe(id.clone()),
                        &self.count,
                        cx,
                        |page, _, answer| match answer {
                            Ok(value) => {
                                page.answers.$field = Some(value);
                                page.publish()
                            }
                            Err(error) => {
                                let error = page.display_error(error);
                                page.set_error(error)
                            }
                        },
                        move |error| on_cancel_error(error),
                    );
                    if let Err(error) = opened {
                        let error = self.display_error(error);
                        if self.set_error(error) == Delivery::Changed {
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
        let (Some(head), Some(choices), Some(release), Some(track_list)) =
            (&self.head, &self.choices, &self.release, &self.track_list)
        else {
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
    fn display_error(&self, error: BridgeError) -> Option<DisplayError> {
        error.display_error(&self.strings)
    }

    fn set_error(&mut self, error: Option<DisplayError>) -> Delivery {
        if self.state.error() == error.as_ref() {
            return Delivery::Unchanged;
        }
        self.state.set_error(error);
        Delivery::Changed
    }

    fn publish(&mut self) -> Delivery {
        let Some(page) = self.answers.page() else { return Delivery::Unchanged };
        if self.state.answer() == Some(page.as_ref()) {
            return Delivery::Unchanged;
        }
        let error = self.state.error().cloned();
        self.state.apply(Ok(page));
        self.state.set_error(error);
        Delivery::Changed
    }
}
