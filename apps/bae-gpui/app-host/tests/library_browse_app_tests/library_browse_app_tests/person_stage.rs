//! A person's page in a window of its own over a fake library: the Library's Back over the page,
//! or over the page of a work opened from it, and the window's menus and alerts.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiWindowTheme, BridgeAlbum, BridgeAlbumAppearance, BridgeCreditLine,
    BridgeError, BridgeImageRef, BridgeLibraryImageType, BridgePeopleList, BridgePeopleListRows,
    BridgePersonHead, BridgePersonSection, BridgePersonSectionKind, BridgePersonSections,
    BridgePersonShownText, BridgePersonWork, BridgeTrackCredits, BridgeWebLink, BridgeWorkSummary,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageStore, LibraryProjectionStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus, shot_elements::Role, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_fake_core::{
    FakeAlbumCommands, FakeAnswers, FakeAppHandle, FakeImages, FakeLibrary, FakeOutputs,
    FakePeople, FakePeopleFixtures,
};
use bae_gpui_library_browse::{
    GpuiLibraryPersonMerge, GpuiPersonPage, GpuiWorkPage, LibraryPagePlace, LibraryPageServices,
    PersonPageActions, PersonToMerge,
};
use bae_gpui_page_heading::{GpuiLibraryBack, LibraryPageScrolls};
use bae_gpui_picture_gallery::{PictureChosen, PictureServices};
use bae_gpui_services::{
    header_collapse::HeaderCollapse,
    ui_store::{LibraryBrowserMode, LibraryPage, UiStore},
    web_links::WebLinkError,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Pixels, Point, Render, Styled, TestAppContext, Window, WindowHandle,
};

use crate::{
    browse::Browse,
    stage::theme,
    test_strings::english,
    track_actions::{Actions, TrackActionsFixture},
};

pub(super) type Page = GpuiPersonPage<FakePeople, FakeImages>;
type WorkPage = GpuiWorkPage<FakePeople, FakeImages, FakeAppHandle, FakeOutputs, FakeAlbumCommands>;

pub(super) const PERSON: &str = "person-1";

/// What the page's menu asked its host to open.
pub(super) enum Asked {
    Merge { person_id: String, name: String },
}

/// The Credits of each track that has some.
pub(super) type Credits = FakeAnswers<String, Option<BridgeTrackCredits>>;

/// What shows a work's page in place of the person's, as the Library does.
struct Works {
    services: LibraryPageServices<FakePeople, FakeImages>,
    projections: Entity<LibraryProjectionStore>,
    actions: Actions,
    page: Option<Entity<WorkPage>>,
}

impl Works {
    fn follow(&mut self, ui: &Entity<UiStore>, window: &mut Window, cx: &mut App) {
        let shown = ui.read(cx).library_pages().last().cloned();
        match (shown, &self.page) {
            (Some(LibraryPage::Work(work_id)), Some(page)) => {
                page.update(cx, |page, cx| page.show(work_id, cx));
            }
            (Some(LibraryPage::Work(work_id)), None) => {
                let (services, projections, actions) =
                    (self.services.clone(), self.projections.clone(), self.actions.clone());
                self.page =
                    Some(cx.new(|cx| {
                        WorkPage::new(work_id, services, projections, actions, window, cx)
                    }));
            }
            _ => self.page = None,
        }
    }
}

struct Root {
    back: Entity<GpuiLibraryBack>,
    /// The person's page, none once it left the window.
    page: Option<Entity<Page>>,
    works: Option<Works>,
    stack: Entity<Presentations>,
    focus: FocusHandle,
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let work = self.works.as_ref().and_then(|works| works.page.clone());
        let page = match work {
            Some(work) => Some(work.into_any_element()),
            None => self.page.clone().map(|page| page.into_any_element()),
        };
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.back.clone())
            .child(div().flex_1().min_h_0().children(page))
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.focus), cx)
    }
}

pub(super) struct PersonStage {
    handle: WindowHandle<Root>,
    pub(super) browse: Browse,
    pub(super) window: HarnessWindow,
    pub(super) page: Entity<Page>,
    pub(super) people: Arc<FakePeople>,
    pub(super) strings: Entity<Strings>,
    store: ImageStore<FakeImages>,
    pub(super) work: ViewWorkCounter,
    pub(super) asked: Rc<RefCell<Vec<Asked>>>,
    /// The answers of the picture dialogs still open.
    pub(super) chosen: Rc<RefCell<Vec<PictureChosen>>>,
    /// The addresses the browser was asked to open, each once its start is over.
    pub(super) opened: Rc<RefCell<Vec<String>>>,
    /// Whether the browser fails to start.
    pub(super) refuses: Rc<Cell<bool>>,
    /// How long the browser takes to start, on the test's clock.
    pub(super) takes: Rc<Cell<Duration>>,
}

impl PersonStage {
    /// The page of [`PERSON`], picked beside the artists list, over `fixtures`.
    pub(super) fn open(fixtures: FakePeopleFixtures, cx: &mut TestAppContext) -> Self {
        Self::open_with(fixtures, |_| {}, cx)
    }

    /// [`PersonStage::open`], with the pictures `pictures` answers.
    pub(super) fn open_with(
        fixtures: FakePeopleFixtures,
        pictures: impl FnOnce(&FakeImages),
        cx: &mut TestAppContext,
    ) -> Self {
        Self::build(fixtures, pictures, None, false, cx)
    }

    /// [`PersonStage::open`], whose *Merge…* opens the merge sheet.
    pub(super) fn open_merging(fixtures: FakePeopleFixtures, cx: &mut TestAppContext) -> Self {
        Self::build(fixtures, |_| {}, None, true, cx)
    }

    /// [`PersonStage::open`], which shows the page of each work the Library opens.
    pub(super) fn open_with_works(
        fixtures: FakePeopleFixtures,
        credits: Credits,
        cx: &mut TestAppContext,
    ) -> Self {
        Self::build(fixtures, |_| {}, Some(credits), false, cx)
    }

    fn build(
        fixtures: FakePeopleFixtures,
        pictures: impl FnOnce(&FakeImages),
        works: Option<Credits>,
        opens_merge: bool,
        cx: &mut TestAppContext,
    ) -> Self {
        let fixtures = Arc::new(fixtures);
        let mut preset = None;
        let configure = |fake: &mut FakeLibrary| {
            if let Some(credits) = works {
                // Back reads the title of the work it returns to.
                fake.people = fixtures.clone();
                fake.albums.credits = Arc::new(credits);
                let seed = fake.seed.as_ref().expect("the fake library has a seed");
                preset = Some(seed.saving.last_save_preset.clone());
            } else {
                // Back reads the person's name over a whole list.
                let people = Arc::get_mut(&mut fake.people).expect("nothing else has the fixtures");
                people.head.set(PERSON.into(), vec![Ok(Some(head(PERSON, "Person Name")))]);
            }
        };
        let browse = Browse::configured(&[], configure, cx);
        browse.ui.update(cx, |ui, cx| {
            ui.set_library_browser_mode(LibraryBrowserMode::Artists, cx);
        });
        browse.session().update(cx, |session, cx| session.select_artist(PERSON.into(), cx));
        cx.update(|cx| {
            focus::bind_keys(cx);
            cx.set_reduce_motion(true);
        });
        let work = cx.update(ViewWorkCounter::install);
        let images = Arc::new(FakeImages::new(browse.line.clone()));
        pictures(&images);
        let store = ImageStore::new(images.clone(), cx.executor());
        let people = Arc::new(FakePeople::new(browse.line.clone(), fixtures.clone()));
        let asked = Rc::<RefCell<Vec<Asked>>>::default();
        let chosen = Rc::<RefCell<Vec<PictureChosen>>>::default();
        let dialogs = chosen.clone();
        let opened = Rc::<RefCell<Vec<String>>>::default();
        let refuses = Rc::new(Cell::new(false));
        let takes = Rc::new(Cell::new(Duration::ZERO));
        let (library, session) = (browse.library.clone(), browse.session().clone());
        let (ui, count, reports) =
            (browse.ui.clone(), browse.count.clone(), browse.reports.clone());
        let read = people.clone();
        let (shown, merges) = (store.clone(), asked.clone());
        let (addresses, refused, slow) = (opened.clone(), refuses.clone(), takes.clone());
        let strings = cx.new(|_| english());
        let words = strings.clone();
        let (app, host, alert, unanswered) = (
            browse.handle.clone(),
            browse.host.clone(),
            browse.alert.clone(),
            browse.count.clone(),
        );
        let handle = cx.add_window(move |window, cx| {
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let strings = words;
            let focus_handle = cx.focus_handle();
            window.focus(&focus_handle, cx);
            let stack = cx.new(|cx| {
                Presentations::new(
                    focus_handle.clone(),
                    window_theme.clone(),
                    strings.clone(),
                    true,
                    window,
                    cx,
                )
            });
            let pictures = PictureServices::new(
                read,
                shown,
                ui.clone(),
                strings.clone(),
                window_theme.clone(),
                Arc::new(RecordingBugReporter::default()),
                Rc::new(|error| panic!("a read did not cancel: {error}")),
                // The settle wait counts what the fake still owes: a read the editor opens
                // waits on the fake's own answer.
                UnansweredCount::default(),
            );
            let merge_pictures = opens_merge.then(|| pictures.clone());
            let merge_stack = stack.clone();
            let services = LibraryPageServices::new(
                pictures,
                session.clone(),
                cx.new(|_| {
                    LibraryPageScrolls::new(Rc::new(RefCell::new(HeaderCollapse::default())))
                }),
                stack.clone(),
                Rc::new(move |url, _, cx| {
                    let (addresses, failed, takes) = (addresses.clone(), refused.get(), slow.get());
                    cx.spawn(async move |cx| {
                        if !takes.is_zero() {
                            cx.background_executor().timer(takes).await;
                        }
                        addresses.borrow_mut().push(url.to_string());
                        if failed {
                            return Err(WebLinkError::Failed);
                        }
                        Ok(())
                    })
                }),
                Rc::new(move |answer, _, _| {
                    dialogs.borrow_mut().push(answer);
                    Ok(())
                }),
            );
            let actions = PersonPageActions {
                merge: Box::new(move |person, window, cx| {
                    let PersonToMerge { person_id, name } = person;
                    merges
                        .borrow_mut()
                        .push(Asked::Merge { person_id: person_id.clone(), name: name.clone() });
                    if let Some(pictures) = &merge_pictures {
                        let person = PersonToMerge { person_id, name };
                        let (pictures, stack) = (pictures.clone(), merge_stack.clone());
                        GpuiLibraryPersonMerge::open(person, pictures, stack, window, cx);
                    }
                }),
            };
            let works = preset.map(|preset| {
                let fixture = TrackActionsFixture::over(
                    ui.clone(),
                    alert,
                    unanswered,
                    app,
                    host,
                    preset,
                    Rc::new(|_, _, _, _, _| None),
                    stack.clone(),
                    window_theme.clone(),
                    cx,
                );
                cx.observe_in(&ui, window, |root: &mut Root, ui, window, cx| {
                    if let Some(works) = &mut root.works {
                        works.follow(&ui, window, cx);
                        cx.notify();
                    }
                })
                .detach();
                Works {
                    services: services.clone(),
                    projections: fixture.projections,
                    actions: fixture.actions,
                    page: None,
                }
            });
            let page = cx.new(|cx| {
                let place = LibraryPagePlace::InPlace;
                Page::new(PERSON.into(), place, services, actions, window, cx)
            });
            let back = cx.new(|cx| {
                GpuiLibraryBack::new(
                    &library,
                    session,
                    ui,
                    strings,
                    window_theme,
                    count,
                    move |operation, _: &BridgeError, _: &mut App| {
                        reports.borrow_mut().push(operation)
                    },
                    |operation, error: &BridgeError| panic!("{operation}: {error}"),
                    cx,
                )
            });
            Root { back, page: Some(page), works, stack, focus: focus_handle }
        });
        let page = handle
            .update(cx, |root, _, _| root.page.clone())
            .expect("the window is open")
            .expect("the window starts with the page");
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.set_viewport();
        // As the window's error box does, so the alert gives the window its errors.
        let alert = browse.alert.clone();
        window.visual.update(|window, cx| {
            let window = window.window_handle().window_id();
            alert.update(cx, |alert, cx| alert.place_pending(window, cx));
        });
        window.resize(size(px(1000.), px(700.)));
        let mut stage = Self {
            handle,
            browse,
            window,
            page,
            people,
            strings,
            store,
            work,
            asked,
            chosen,
            opened,
            refuses,
            takes,
        };
        stage.settle(cx);
        stage
    }

    /// Answer each read the page and its covers asked, and draw what follows.
    pub(super) fn settle(&mut self, cx: &TestAppContext) {
        let store = self.store.clone();
        let count = self.browse.count.clone();
        self.browse
            .settling
            .wait(cx, |_| count.value() + store.unanswered_images())
            .expect("the page settles");
        self.window.visual.run_until_parked();
    }

    /// The words the window paints, in paint order.
    pub(super) fn words(&mut self) -> Vec<String> {
        self.window.painted_words()
    }

    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        self.browse
            .line
            .calls()
            .into_iter()
            .filter(|call| call.name == name)
            .map(|call| call.arguments)
            .collect()
    }

    /// The middle of the one control of `role` that paints `name`.
    pub(super) fn control(&mut self, role: Role, name: &str) -> Point<Pixels> {
        let painted = self.window.painted_elements();
        let mut found =
            painted.iter().filter(|(painted, label, _)| *painted == role && label == name);
        let (_, _, bounds) = found.next().unwrap_or_else(|| panic!("no {name} among {painted:?}"));
        assert!(found.next().is_none(), "more than one {name} among {painted:?}");
        bounds.center()
    }

    pub(super) fn click_at(&mut self, at: Point<Pixels>, cx: &TestAppContext) {
        self.window.visual.simulate_click(at, Default::default());
        self.settle(cx);
    }

    pub(super) fn press(&mut self, role: Role, name: &str, cx: &TestAppContext) {
        let at = self.control(role, name);
        self.click_at(at, cx);
    }

    /// [`PersonStage::press`], whose work from the click on stays within `budget`.
    pub(super) fn click_within(
        &mut self,
        role: Role,
        name: &str,
        budget: WorkBudget,
        cx: &TestAppContext,
    ) {
        let at = self.control(role, name);
        self.work.take();
        self.click_at(at, cx);
        budget.check(&self.work.take()).unwrap();
    }

    /// The error the window's alert shows, which the person then dismisses.
    pub(super) fn take_error(&mut self) -> Option<String> {
        let alert = self.browse.alert.clone();
        self.window.visual.update(|window, cx| {
            let window = window.window_handle().window_id();
            alert.update(cx, |alert, cx| {
                let id = alert.shown(window)?.id;
                let line = alert.shown_error(window)?.line.clone();
                alert.dismiss(id, cx);
                Some(line)
            })
        })
    }

    /// Take the page out of the window.
    pub(super) fn release_page(&mut self, cx: &mut TestAppContext) {
        let released = self.handle.update(cx, |root, _, cx| {
            root.page = None;
            cx.notify();
        });
        released.expect("the window is open");
        self.settle(cx);
    }

    pub(super) fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}

pub(super) fn section(
    kind: BridgePersonSectionKind,
    count: u64,
    shown: u64,
) -> BridgePersonSection {
    BridgePersonSection { kind, count, shown, shows_see_all: count > shown }
}

pub(super) fn head(person_id: &str, name: &str) -> BridgePersonHead {
    BridgePersonHead {
        person_id: person_id.into(),
        name: name.into(),
        picture: None,
        also_known_as: None,
        linked: Vec::new(),
        unlinked: Vec::new(),
    }
}

/// A library that holds [`PERSON`] with `sections` and `links`, and answers any count of tiles.
pub(super) fn fixtures(
    sections: Vec<BridgePersonSection>,
    links: Vec<BridgeWebLink>,
) -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    add_person(&mut fixtures, PERSON, "Person Name", sections, links);
    fixtures
}

pub(super) fn add_person(
    fixtures: &mut FakePeopleFixtures,
    person_id: &str,
    name: &str,
    sections: Vec<BridgePersonSection>,
    links: Vec<BridgeWebLink>,
) {
    fixtures.head.set(person_id.into(), vec![Ok(Some(head(person_id, name)))]);
    let text = BridgePersonShownText { bio: None, links: Some(links) };
    fixtures.shown_text.set((person_id.into(), "en-US".into()), vec![Ok(text)]);
    for tiles in 1..=12 {
        let sections = BridgePersonSections { sections: sections.clone() };
        fixtures.sections.set((person_id.into(), tiles), vec![Ok(sections)]);
    }
}

/// The key of the list of `section` on the page of [`PERSON`].
pub(super) fn list_key(section: BridgePersonSectionKind) -> String {
    format!("{:?}", BridgePeopleList::PersonSection { person_id: PERSON.into(), section })
}

pub(super) fn albums(count: usize) -> BridgePeopleListRows {
    let rows = (0..count)
        .map(|number| BridgeAlbumAppearance {
            album: BridgeAlbum {
                id: format!("album-{number}"),
                title: format!("Album Title {number}"),
                year: None,
                is_compilation: false,
                artist_line: BridgeCreditLine { names: Vec::new() },
                primary_release_id: format!("release-{number}"),
                cover: None,
            },
            primary_release_unplayable: false,
            display_artist_line: None,
        })
        .collect();
    BridgePeopleListRows::Albums { rows }
}

/// `count` works, each with a cover of its own when `covered`.
pub(super) fn works(count: usize, covered: bool) -> BridgePeopleListRows {
    let rows = (0..count)
        .map(|number| BridgePersonWork {
            id: number as i64,
            work: BridgeWorkSummary {
                work_id: format!("work-{number}"),
                title: format!("Work Title {number}"),
                composer_names: Some("Person Name".into()),
                representative_cover: covered.then(|| cover(number)),
            },
            part: false,
            page_work_id: format!("work-{number}"),
        })
        .collect();
    BridgePeopleListRows::PersonWorks { rows }
}

pub(super) fn cover(number: usize) -> BridgeImageRef {
    BridgeImageRef {
        id: format!("cover-{number}"),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}
