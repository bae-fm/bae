//! Albums opened, closed and revealed from elsewhere in the app, and the details that show.

use gpui::px;

use super::GridFixture;
use crate::test_detail::{TestDetail, DETAIL_HEIGHT};

impl GridFixture {
    /// The album whose detail the app is to show.
    pub(crate) fn open_album(&self) -> Option<String> {
        self.read(|cx| self.ui.read(cx).album_request().map(|request| request.album_id))
    }

    /// The id of the detail that `card` opens, a card of an album in no section.
    pub(crate) fn detail_of(card: &str) -> &'static str {
        let album = card
            .strip_prefix("album-card-")
            .and_then(|card| card.strip_suffix('-'))
            .expect("a card of an album in no section is named after its album");
        format!("test-detail-{album}").leak()
    }

    /// List `tracks` tracks in each detail built from now on.
    pub(crate) fn list_tracks(&self, tracks: usize) {
        self.details.tracks.set(tracks);
    }

    /// Reveal `album`, and the track `track` of it, as the app's other places
    /// do.
    pub(crate) fn reveal(&mut self, album: &str, track: Option<usize>) {
        self.ask_to_reveal(album, track);
        self.settle();
    }

    /// Reveal as [`Self::reveal`] does, and stop at the first draw with every
    /// answer it asks for, before any frame of a motion.
    pub(crate) fn reveal_to_first_draw(&mut self, album: &str, track: Option<usize>) {
        self.ask_to_reveal(album, track);
        self.answer_before_any_frame();
    }

    /// Reveal `album` as [`Self::reveal`] does, and draw before the library
    /// answers the reads the reveal starts.
    pub(crate) fn reveal_before_answers(&mut self, album: &str) {
        self.ask_to_reveal(album, None);
        self.app.cx.run_until_parked();
    }

    fn ask_to_reveal(&mut self, album: &str, track: Option<usize>) {
        self.app.cx.update(|cx| {
            let track = track.map(|track| format!("{album}-track-{track}"));
            self.ui.update(cx, |ui, cx| ui.navigate_to_album(album.into(), track, None, cx));
        });
    }

    /// The tracks flashed since this was last asked.
    pub(crate) fn flashed(&self) -> Vec<String> {
        self.flashes.take()
    }

    /// Leave each detail built from now on with its album to read.
    pub(crate) fn hold_details(&self) {
        self.details.unread.set(true);
    }

    /// The detail of `album` reads it.
    pub(crate) fn read_detail(&mut self, album: &str) {
        self.change_detail(album, |detail| detail.height = Some(px(DETAIL_HEIGHT)));
    }

    /// The detail of `album` lists `tracks` tracks from now on, as when the
    /// person picks another release of it.
    pub(crate) fn detail_lists(&mut self, album: &str, tracks: usize) {
        self.change_detail(album, |detail| detail.tracks = tracks);
    }

    fn change_detail(&mut self, album: &str, change: impl FnOnce(&mut TestDetail)) {
        self.app.cx.update(|cx| {
            self.details.newest(album, cx).update(cx, |detail, cx| {
                change(detail);
                cx.notify();
            });
        });
        self.settle();
    }

    /// Open `album` from elsewhere than its card, as a search result does.
    pub(crate) fn open_elsewhere(&mut self, album: &str) {
        let ui = self.ui.clone();
        let album = album.to_owned();
        self.app.cx.update(|cx| ui.update(cx, |ui, cx| ui.select_album(Some(album), cx)));
        self.settle();
    }

    /// Close the open album from elsewhere than its card, as Escape does.
    pub(crate) fn close_elsewhere(&mut self) {
        let ui = self.ui.clone();
        self.app.cx.update(|cx| ui.update(cx, |ui, cx| ui.select_album(None, cx)));
        self.settle();
    }
}
