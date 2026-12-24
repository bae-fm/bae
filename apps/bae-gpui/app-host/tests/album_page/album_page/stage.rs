//! A window with the album header over the window's presentations, on a fake
//! library whose Details answer as a test sets them.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_album_page::{
    AlbumPageActions, GpuiAlbumHeader, GpuiAlbumMenu, GpuiReleaseDetailsContainer, HeaderUnder,
    ReleaseDetailsParts,
};
use bae_gpui_album_tracks::{CreditsParts, OpenLink, OpenWork};
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeAlbumHeadDetail, BridgeAlbumRating, BridgeCreditLine, BridgeCreditRole,
    BridgeCreditedName, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork,
    BridgeNameLink, BridgeOtherDevice, BridgePersonLink, BridgeReleaseChoice, BridgeReleaseDetails,
    BridgeReleaseHead, BridgeReleaseName, BridgeReleasePlayability, BridgeTermLabel,
    BridgeWorksHeading,
};
use bae_gpui_bae_kit_services::{ImageStore, LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{fake_album_page, FakeAnswers, FakeImages, FakeLibrary};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{LibraryPage, UiStore},
};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window, WindowAppearance,
};

use crate::{
    component_window::ComponentWindow,
    pictures::{cover, png},
    test_strings::english,
};

pub(super) type Details = FakeAnswers<String, Option<BridgeReleaseDetails>>;

/// What the person's presses asked the header's host for.
pub(super) type Asked = Rc<RefCell<Vec<String>>>;

pub(super) struct Host {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    header: Option<Header>,
}

type Header = Box<dyn Fn(&mut Window, &mut gpui::App) -> gpui::AnyElement>;

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let header = self.header.as_ref().map(|header| header(window, cx));
        let content = div().size_full().children(header).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// How the header of the test album is drawn.
#[derive(Clone, Copy)]
pub(super) struct Album {
    pub(super) rating: fn() -> BridgeAlbumRating,
    /// Only the computer of another person can play the release.
    pub(super) unplayable: bool,
}

impl Default for Album {
    fn default() -> Self {
        Self { rating: || BridgeAlbumRating::Hidden, unplayable: false }
    }
}

/// Opens the Details sheet of the release with this id.
type OpenDetails = Rc<dyn Fn(&str, &mut Window, &mut gpui::App)>;

pub(super) struct Stage {
    pub(super) window: ComponentWindow<Host>,
    pub(super) ui: Entity<UiStore>,
    pub(super) asked: Asked,
    open_details: OpenDetails,
}

impl Stage {
    /// The header of an album with two releases, whose Details opens the sheet
    /// of `release` over the answers `details`.
    pub(super) async fn open(album: Album, release: &'static str, details: Details) -> Self {
        let window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
            let theme = GpuiWindowTheme::fixed(theme, cx);
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            window.focus(&root, cx);
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings, true, window, cx)
            });
            Host { root, stack, theme, header: None }
        })
        .await;
        let mut fake = FakeLibrary::new("details");
        fake.albums.details = Arc::new(details);
        let library = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let reads = library.album_page_reads();
        let asked = Asked::default();
        let asks = asked.clone();
        let view = window.window;
        let line = window.app.host.line.clone();
        let (ui, open_details) = window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |host, _, cx| {
                    let alert = cx.new(AppErrorAlert::new);
                    let ui = cx.new(|cx| UiStore::new(alert, cx));
                    let strings = cx.new(|_| english());
                    let pictures = FakeImages::new(line);
                    pictures.answer_image(&cover("sheet-cover", "v1"), 300, Ok(Some(png())));
                    let images =
                        ImageStore::new(Arc::new(pictures), cx.background_executor().clone());
                    // The header's artist and the sheet's names open the same pages.
                    let open_link: OpenLink = {
                        let ui = ui.clone();
                        Rc::new(move |link, _, cx| ui.update(cx, |ui, cx| ui.open_link(link, cx)))
                    };
                    let (stack, theme) = (host.stack.clone(), host.theme.clone());
                    let unanswered = UnansweredCount::default();
                    let open_details: OpenDetails = {
                        let strings = strings.clone();
                        let (stack, theme) = (stack.clone(), theme.clone());
                        let opened_pages = asks.clone();
                        let open_link = open_link.clone();
                        let open_work: OpenWork = {
                            let ui = ui.clone();
                            Rc::new(move |work, _, cx| {
                                ui.update(cx, |ui, cx| ui.open_work(work, cx))
                            })
                        };
                        Rc::new(move |release, window, cx| {
                            let opened_pages = opened_pages.clone();
                            let parts = ReleaseDetailsParts {
                                credits: CreditsParts {
                                    stack: stack.clone(),
                                    theme: theme.clone(),
                                    strings: strings.clone(),
                                    open_link: open_link.clone(),
                                    open_work: open_work.clone(),
                                    on_cancel_error: Rc::new(|error| panic!("{error}")),
                                },
                                open_record: Rc::new(move |record, _, _| {
                                    opened_pages.borrow_mut().push(format!("open {}", record.url))
                                }),
                            };
                            GpuiReleaseDetailsContainer::open(
                                &*reads,
                                images.clone(),
                                release.into(),
                                parts,
                                &unanswered,
                                window,
                                cx,
                            );
                        })
                    };
                    let opened = open_details.clone();
                    let header_strings = strings.clone();
                    let open_artist = open_link.clone();
                    host.header = Some(Box::new(move |window, cx| {
                        let theme = theme.read(cx).theme();
                        let opened = opened.clone();
                        header(
                            album,
                            open_artist.clone(),
                            asks.clone(),
                            Rc::new(move |window, cx| opened(release, window, cx)),
                            stack.clone(),
                        )(theme, &header_strings, window, cx)
                    }));
                    cx.notify();
                    (ui, open_details)
                })
            })
            .unwrap();
        window.app.settle().unwrap();
        Self { window, ui, asked, open_details }
    }

    /// Open the Details of `release`, without waiting for its read.
    pub(super) fn open_release(&mut self, release: &str) {
        let open_details = self.open_details.clone();
        self.window.input.visual.update(|window, cx| open_details(release, window, cx));
    }

    /// Close the window, with any sheet still open over it.
    pub(super) fn finish(self) {
        // The opener keeps the window's presentations, and their sheets' reads.
        drop(self.open_details);
        self.window.finish();
    }

    pub(super) fn page(&self) -> Option<LibraryPage> {
        self.window.app.cx.read(|cx| self.ui.read(cx).library_pages().last().cloned())
    }

    pub(super) fn shows(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    pub(super) fn painted(&mut self) -> Vec<String> {
        self.window.input.painted_texts().into_iter().map(|(text, _)| text).collect()
    }

    pub(super) fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.asked.borrow_mut())
    }
}

/// The header's drawing, for a theme and the strings of the window.
fn header(
    album: Album,
    open_artist: OpenLink,
    asked: Asked,
    show_details: bae_gpui_bae_kit_views::WindowAction,
    stack: Entity<Presentations>,
) -> impl FnOnce(
    GpuiTheme,
    &Entity<bae_gpui_bae_kit::strings::Strings>,
    &mut Window,
    &mut gpui::App,
) -> gpui::AnyElement {
    move |theme, strings, window, cx| {
        let mut page = fake_album_page("album", "release-1");
        page.choices.releases = ["release-1", "release-2"]
            .into_iter()
            .map(|id| BridgeReleaseChoice {
                id: id.into(),
                name: BridgeReleaseName::Named { name: format!("Edition {id}") },
                holds_current_track: false,
            })
            .collect();
        page.choices.shows_release_choices = true;
        if album.unplayable {
            let device = BridgeOtherDevice::Active { name: "Ana’s Mac".into() };
            page.release.playability = BridgeReleasePlayability::OnOtherDevice { device };
        }
        let ask = |what: &'static str| -> bae_gpui_bae_kit_views::WindowAction {
            let asked = asked.clone();
            Rc::new(move |_, _| asked.borrow_mut().push(what.into()))
        };
        let rated = asked.clone();
        let hearted = asked.clone();
        let menu = GpuiAlbumMenu {
            offers_set_as_primary: true,
            rating: (album.rating)(),
            rate: Rc::new(move |stars, _, _| rated.borrow_mut().push(format!("rate {stars:?}"))),
            set_hearted: Rc::new(move |on, _, _| hearted.borrow_mut().push(format!("heart {on}"))),
            shuffle: ask("shuffle"),
            play_next: ask("play next"),
            add_to_queue: ask("add to queue"),
            edit: ask("edit"),
            manage_storage: ask("manage storage"),
            export: ask("export"),
            save_as: ask("save as"),
            set_as_primary: ask("set as primary"),
            delete_release: ask("delete release"),
            delete_album: ask("delete album"),
        };
        let selected = asked.clone();
        let artists = BridgeCreditLine {
            names: vec![BridgeCreditedName {
                name: "Mara Quill".into(),
                join: None,
                link: Some(BridgePersonLink::Artist { id: "artist".into() }),
            }],
        };
        let actions = AlbumPageActions {
            release: &page.release,
            choices: &page.choices,
            head_detail: BridgeAlbumHeadDetail::Less,
            select_release: Rc::new(move |release, _, _| {
                selected.borrow_mut().push(format!("select {release}"))
            }),
            play: ask("play"),
            show_details,
            menu,
            stack,
        };
        GpuiAlbumHeader {
            title: "Low Tide Hours",
            artists: &artists,
            year: Some(1992),
            open_artist,
            under: HeaderUnder::Page(Box::new(actions)),
        }
        .element(theme, strings, window, cx)
    }
}

/// The Details of a release titled `title`, with `person` on the piano and one work.
pub(super) fn details(title: &str, person: &str) -> BridgeReleaseDetails {
    let name = BridgeNameLink {
        name: person.into(),
        link: BridgePersonLink::Artist { id: "artist".into() },
        picture: None,
    };
    BridgeReleaseDetails {
        album_id: "album".into(),
        title: title.into(),
        artist_line: BridgeCreditLine { names: Vec::new() },
        cover: None,
        head: BridgeReleaseHead {
            year: Some(1992),
            edition: None,
            phone_edition: None,
            copy: None,
            audio: None,
            catalogs: None,
        },
        credit_sections: vec![
            BridgeCreditsSection::Musicians {
                credits: vec![BridgeDetailsCredit {
                    role: BridgeCreditRole {
                        role: BridgeTermLabel::Verbatim { text: "Piano".into() },
                        qualifiers: Vec::new(),
                    },
                    people: vec![name],
                    picture: None,
                    tracks: None,
                }],
            },
            BridgeCreditsSection::Works {
                heading: BridgeWorksHeading::Work,
                works: vec![BridgeDetailsWork {
                    work_id: "work".into(),
                    title: "Low Tide Suite".into(),
                    depth: 0,
                    page_work_id: "work".into(),
                    composers: None,
                    tracks: None,
                }],
            },
        ],
    }
}

/// The answers of one release: `details`, in order.
pub(super) fn answering(release: &str, details: Vec<Option<BridgeReleaseDetails>>) -> Details {
    let mut answers = Details::default();
    answers.set(release.into(), details.into_iter().map(Ok).collect());
    answers
}
