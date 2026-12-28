use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeAlbumHead, BridgeError, BridgeLackedAlbum, BridgeLackedWork, BridgePersonHead,
    BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::{
    AlbumDetailsReads, AlbumPageReads, KeyedDetailQuery, KeyedDetailReader, Library,
    LibrarySessionHandle, PersonReads, WorkPageReads,
};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_library_kit::LibraryBackTarget;
use bae_gpui_services::ui_store::LibraryPage;
use gpui::{App, Context};

/// Logs a failure of the named operation and shows it to the person.
type Report = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;
/// Logs a failure to cancel a read of the named kind.
type CancelFailed = Rc<dyn Fn(&'static str, &BridgeError)>;
type OpenHead<V> = Box<dyn Fn(String) -> Result<KeyedDetailQuery<String, V>, BridgeError>>;

/// The read of one kind of head, which moves from one item of its kind to the next.
struct HeadRead<V> {
    open: OpenHead<V>,
    reader: KeyedDetailReader<String, V>,
}

impl<V: 'static> HeadRead<V> {
    fn new(
        open: impl Fn(String) -> Result<KeyedDetailQuery<String, V>, BridgeError> + 'static,
    ) -> Self {
        Self { open: Box::new(open), reader: KeyedDetailReader::default() }
    }

    fn show(
        &mut self,
        id: &str,
        title: fn(V) -> String,
        unanswered: &UnansweredCount,
        report: &Report,
        cancel_failed: &CancelFailed,
        cx: &mut Context<BackTitleReader>,
    ) {
        let open = &self.open;
        let cancel_failed = cancel_failed.clone();
        let shown = self.reader.show_with_context(
            id.to_string(),
            |id| open(id.clone()),
            unanswered,
            cx,
            move |titles: &mut BackTitleReader, _, answer, cx| {
                titles.answered(answer.map(|head| head.map(title)), cx)
            },
            move |error| cancel_failed("Cancel the Back button's title read", &error),
        );
        if let Err(error) = shown {
            report("Read the Back button's title", &error, cx);
        }
    }

    fn close(&mut self) {
        drop(self.reader.close());
    }
}

/// The live read of the title of the place the Library's Back goes to: the person's name, the
/// work's title or the album's title, which follows the database while Back shows it. The work
/// and the album are ones the library holds or ones it lacks. A target that is a view's name
/// has its title already and reads nothing.
pub(crate) struct BackTitleReader {
    target: Option<LibraryBackTarget>,
    title: Option<String>,
    person: HeadRead<BridgePersonHead>,
    work: HeadRead<BridgeWorkSummary>,
    album: HeadRead<BridgeAlbumHead>,
    lacked_album: HeadRead<BridgeLackedAlbum>,
    lacked_work: HeadRead<BridgeLackedWork>,
    unanswered: UnansweredCount,
    report: Report,
    cancel_failed: CancelFailed,
}

impl BackTitleReader {
    pub(crate) fn new<H: LibrarySessionHandle>(
        library: &Library<H>,
        unanswered: UnansweredCount,
        report: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        cancel_failed: impl Fn(&'static str, &BridgeError) + 'static,
    ) -> Self {
        let people = library.person_reads();
        let works = library.work_page_reads();
        let albums = library.album_page_reads();
        let lacked = albums.clone();
        let lacked_works = works.clone();
        Self {
            target: None,
            title: None,
            person: HeadRead::new(move |id| people.person_head(id)),
            work: HeadRead::new(move |id| works.subscribe_work_head(id)),
            album: HeadRead::new(move |id| albums.subscribe_album_head(id)),
            lacked_album: HeadRead::new(move |id| lacked.lacked_album(id)),
            lacked_work: HeadRead::new(move |id| lacked_works.lacked_work(id)),
            unanswered,
            report: Rc::new(report),
            cancel_failed: Rc::new(cancel_failed),
        }
    }

    /// The title of the page or album the read is on, once it has answered.
    pub(crate) fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Reads the title of `target`, ending the read of the target before.
    pub(crate) fn show(&mut self, target: Option<&LibraryBackTarget>, cx: &mut Context<Self>) {
        if self.target.as_ref() == target {
            return;
        }
        self.target = target.cloned();
        self.title = None;
        let Self {
            person,
            work,
            album,
            lacked_album,
            lacked_work,
            unanswered,
            report,
            cancel_failed,
            ..
        } = self;
        match target {
            Some(LibraryBackTarget::Page(LibraryPage::Person(id))) => {
                work.close();
                album.close();
                lacked_album.close();
                lacked_work.close();
                person.show(id, |head| head.name, unanswered, report, cancel_failed, cx);
            }
            Some(LibraryBackTarget::Page(LibraryPage::Work(id))) => {
                person.close();
                album.close();
                lacked_album.close();
                lacked_work.close();
                work.show(id, |head| head.title, unanswered, report, cancel_failed, cx);
            }
            Some(LibraryBackTarget::Page(LibraryPage::LackedAlbum(id))) => {
                person.close();
                work.close();
                album.close();
                lacked_work.close();
                lacked_album.show(id, |page| page.title, unanswered, report, cancel_failed, cx);
            }
            Some(LibraryBackTarget::Page(LibraryPage::LackedWork(id))) => {
                person.close();
                work.close();
                album.close();
                lacked_album.close();
                lacked_work.show(id, |page| page.title, unanswered, report, cancel_failed, cx);
            }
            Some(LibraryBackTarget::Album(id)) => {
                person.close();
                work.close();
                lacked_album.close();
                lacked_work.close();
                album.show(id, |head| head.album.title, unanswered, report, cancel_failed, cx);
            }
            Some(LibraryBackTarget::View(_)) | None => {
                person.close();
                work.close();
                album.close();
                lacked_album.close();
                lacked_work.close();
            }
        }
    }

    fn answered(
        &mut self,
        answer: Result<Option<String>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(title) if title != self.title => {
                self.title = title;
                Delivery::Changed
            }
            Ok(_) => Delivery::Unchanged,
            Err(error) => {
                (self.report)("Read the Back button's title", &error, cx);
                Delivery::Unchanged
            }
        }
    }
}
