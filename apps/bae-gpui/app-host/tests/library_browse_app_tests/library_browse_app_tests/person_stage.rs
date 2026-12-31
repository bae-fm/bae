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
    bridge_discogs_data_notice, diagnostics::BugReports, strings::Strings, theme::GpuiWindowTheme,
    BridgeAlbum, BridgeAlbumAppearance, BridgeCreditLine, BridgeError, BridgeListedAlbum,
    BridgeListedRows, BridgeListedWork, BridgePeopleListRows, BridgePersonSectionKind,
    BridgePersonShownText, BridgePersonWork, BridgeTrackCredits, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageStore, LibraryProjectionStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus, shot_elements::Role, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{
    FakeAlbumCommands, FakeAnswers, FakeAppHandle, FakeImages, FakeLibrary, FakeOutputs,
    FakePeople, FakePeopleFixtures, FakePictureText, WholeRows,
};
use bae_gpui_library_browse::{
    GpuiLibraryPersonMerge, GpuiPersonPage, GpuiWorkPage, LibraryPagePlace, LibraryPageServices,
    PersonPageActions,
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
    div, point, px, size, App, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, Point, Render, ScrollDelta, ScrollEvent, Styled, TestAppContext, Window,
};

pub(super) use bae_gpui_app_host::people_fixtures::{
    add_person, cover, credited_works, fixtures, head, list_key, listing, section, showing, works,
    works_from, PERSON,
};

use crate::{
    browse::Browse,
    stage::theme,
    test_strings::strings_in,
    track_actions::{Actions, TrackActionsFixture},
};

pub(super) type Page = GpuiPersonPage<FakePeople, FakeImages>;
type WorkPage = GpuiWorkPage<FakePeople, FakeImages, FakeAppHandle, FakeOutputs, FakeAlbumCommands>;

/// The width of the stage's window.
pub(super) const WIDTH: Pixels = px(1000.);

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
    page: Entity<Page>,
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
            None => Some(self.page.clone().into_any_element()),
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
    pub(super) browse: Browse,
    pub(super) window: HarnessWindow,
    pub(super) page: Entity<Page>,
    pub(super) people: Arc<FakePeople>,
    pub(super) strings: Entity<Strings>,
    store: ImageStore<FakeImages>,
    pub(super) work: ViewWorkCounter,
    /// The answers of the picture dialogs still open.
    pub(super) chosen: Rc<RefCell<Vec<PictureChosen>>>,
    /// The addresses the browser was asked to open, each once its start is over.
    pub(super) opened: Rc<RefCell<Vec<String>>>,
    /// Whether the browser fails to start.
    pub(super) refuses: Rc<Cell<bool>>,
    /// How long the browser takes to start, on the test's clock.
    pub(super) takes: Rc<Cell<Duration>>,
    stack: Entity<Presentations>,
    /// The window's error box, once [`PersonStage::show_errors`] added it.
    error_box: Option<Entity<ErrorAlert>>,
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
        Self::build("en-US", fixtures, pictures, None, false, cx)
    }

    /// [`PersonStage::open`], in Hebrew.
    pub(super) fn open_in_hebrew(
        mut fixtures: FakePeopleFixtures,
        cx: &mut TestAppContext,
    ) -> Self {
        let text = BridgePersonShownText { bio: None, links: Some(Vec::new()), discogs_page: None };
        fixtures.shown_text.set((PERSON.into(), "he".into()), vec![Ok(text)]);
        Self::build("he", fixtures, |_| {}, None, false, cx)
    }

    /// [`PersonStage::open`], whose *Merge…* opens the merge sheet.
    pub(super) fn open_merging(fixtures: FakePeopleFixtures, cx: &mut TestAppContext) -> Self {
        Self::build("en-US", fixtures, |_| {}, None, true, cx)
    }

    /// [`PersonStage::open`], which shows the page of each work the Library opens.
    pub(super) fn open_with_works(
        fixtures: FakePeopleFixtures,
        credits: Credits,
        cx: &mut TestAppContext,
    ) -> Self {
        Self::build("en-US", fixtures, |_| {}, Some(credits), false, cx)
    }

    fn build(
        language: &str,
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
        let chosen = Rc::<RefCell<Vec<PictureChosen>>>::default();
        let dialogs = chosen.clone();
        let opened = Rc::<RefCell<Vec<String>>>::default();
        let refuses = Rc::new(Cell::new(false));
        let takes = Rc::new(Cell::new(Duration::ZERO));
        let (library, session) = (browse.library.clone(), browse.session().clone());
        let (ui, count, reports) =
            (browse.ui.clone(), browse.count.clone(), browse.reports.clone());
        let read = people.clone();
        let shown = store.clone();
        let (addresses, refused, slow) = (opened.clone(), refuses.clone(), takes.clone());
        let strings = cx.update(|cx| strings_in(language).into_entity(cx));
        let words = strings.clone();
        let (app, alert, unanswered) =
            (browse.handle.clone(), browse.alert.clone(), browse.count.clone());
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
                BugReports::new(Arc::new(RecordingBugReporter::default())),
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
                Arc::new(FakePictureText::default()),
            );
            let actions = PersonPageActions {
                merge: Box::new(move |person_id, head, window, cx| {
                    if let Some(pictures) = &merge_pictures {
                        let (pictures, stack) = (pictures.clone(), merge_stack.clone());
                        GpuiLibraryPersonMerge::open(person_id, head, pictures, stack, window, cx);
                    }
                }),
            };
            let works = preset.map(|preset| {
                let fixture = TrackActionsFixture::over(
                    ui.clone(),
                    alert,
                    unanswered,
                    app,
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
            Root { back, page, works, stack, focus: focus_handle }
        });
        let (page, stack) = handle
            .update(cx, |root, _, _| (root.page.clone(), root.stack.clone()))
            .expect("the window is open");
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.set_viewport();
        // As the window's error box does, so the alert gives the window its errors.
        let alert = browse.alert.clone();
        window.visual.update(|window, cx| {
            let window = window.window_handle().window_id();
            alert.update(cx, |alert, cx| alert.place_pending(window, cx));
        });
        window.resize(size(WIDTH, px(700.)));
        let mut stage = Self {
            browse,
            window,
            page,
            people,
            strings,
            store,
            work,
            chosen,
            opened,
            refuses,
            takes,
            stack,
            error_box: None,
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
        self.browse.line.arguments(name)
    }

    /// The middle of the one control of `role` that paints `name`.
    pub(super) fn control(&mut self, role: Role, name: &str) -> Point<Pixels> {
        control_of(&mut self.window, role, name)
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

    /// How many times the window paints Discogs' data notice.
    pub(super) fn discogs_notices(&mut self) -> usize {
        let notice = bridge_discogs_data_notice();
        self.words().iter().filter(|word| **word == notice).count()
    }

    /// Click the link of Discogs' data notice, whose work stays within `budget`.
    pub(super) fn press_discogs_notice(&mut self, budget: WorkBudget, cx: &TestAppContext) {
        self.click_within(Role::Link, &bridge_discogs_data_notice(), budget, cx);
    }

    /// Turn the wheel until the page is `by` further down, and answer what follows. The page's
    /// list scrolls no further than the rows it has measured, so the wheel turns in steps.
    pub(super) fn scroll_down(&mut self, mut by: Pixels, cx: &TestAppContext) {
        while by > px(0.) {
            let step = by.min(px(150.));
            self.window.visual.simulate_event(ScrollEvent {
                position: point(px(400.), px(400.)),
                delta: ScrollDelta::Pixels(point(px(0.), -step)),
                ..Default::default()
            });
            self.settle(cx);
            by -= step;
        }
    }

    /// The top of each text that starts with `prefix`, from the highest.
    pub(super) fn tops(&mut self, prefix: &str) -> Vec<(String, Pixels)> {
        self.window.placed_texts(prefix)
    }

    /// The first position of the last report of the rows on screen of the section `kind`, and
    /// whether that report says the screen keeps its top row.
    pub(super) fn reported(&self, kind: BridgePersonSectionKind) -> (usize, bool) {
        let list = format!("({:?}, ", list_key(kind));
        let report = self
            .calls("people_list_view.set_visible")
            .into_iter()
            .rev()
            .find_map(|report| report.strip_prefix(&list).map(str::to_owned))
            .unwrap_or_else(|| panic!("no report of {list}"));
        let first = report.split(", ").next().expect("a report names its first row");
        (first.parse().expect("a position"), report.ends_with(", keeps"))
    }

    /// The list of the section `kind` now has `rows`, which its live count and window hear, and
    /// core says it moved the top row of the screen `moved_by` rows further down.
    pub(super) fn list_changed<R: WholeRows>(
        &mut self,
        kind: BridgePersonSectionKind,
        rows: R,
        moved_by: i64,
        cx: &TestAppContext,
    ) {
        self.people.answer_count(&list_key(kind.clone()), Ok(FakePeople::count_of(&rows)));
        self.window_answers(kind, rows, moved_by, cx);
    }

    /// The window of the list of the section `kind` answers `rows`, its top row moved
    /// `moved_by` rows further down, while its count does not answer yet.
    pub(super) fn window_answers<R: WholeRows>(
        &mut self,
        kind: BridgePersonSectionKind,
        rows: R,
        moved_by: i64,
        cx: &TestAppContext,
    ) {
        self.people.set_section_list(PERSON, &kind, vec![Ok(rows.clone())]);
        self.people.answer_section_window(PERSON, &kind, rows, moved_by);
        self.settle(cx);
    }

    /// Add the box that shows each of the window's errors in an alert, as the app's windows
    /// have. Only the alert's buttons take such an alert down.
    pub(super) fn show_errors(&mut self) {
        let (alert, stack, strings) =
            (self.browse.alert.clone(), self.stack.clone(), self.strings.clone());
        self.error_box =
            Some(self.window.visual.update(|window, cx| {
                cx.new(|cx| ErrorAlert::new(alert, stack, strings, window, cx))
            }));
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

    pub(super) fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}

/// The middle of the one control of `role` that `window` paints as `name`.
pub(super) fn control_of(window: &mut HarnessWindow, role: Role, name: &str) -> Point<Pixels> {
    box_of(window, role, name).center()
}

/// The box of the one element of `role` that `window` paints as `name`.
pub(super) fn box_of(window: &mut HarnessWindow, role: Role, name: &str) -> Bounds<Pixels> {
    let painted = window.painted_elements();
    let mut found = painted.iter().filter(|(painted, label, _)| *painted == role && label == name);
    let (_, _, bounds) = found.next().unwrap_or_else(|| panic!("no {name} among {painted:?}"));
    assert!(found.next().is_none(), "more than one {name} among {painted:?}");
    *bounds
}

/// `rows` with the rows of `arrived` above them. A works list shows as many rows from its top as
/// `rows` did.
pub(super) fn below(arrived: BridgeListedRows, rows: BridgeListedRows) -> BridgeListedRows {
    use BridgeListedRows::{Albums, Works};
    match (arrived, rows) {
        (Albums { rows: mut above, count: added, .. }, Albums { rows, count, discogs_page }) => {
            above.extend(rows);
            Albums { rows: above, count: added + count, discogs_page }
        }
        (Works { rows: mut above, .. }, Works { rows, shown }) => {
            above.extend(rows);
            Works { rows: above, shown }
        }
        (arrived, rows) => panic!("rows of two sections: {arrived:?} {rows:?}"),
    }
}

/// `rows` of a membership section with the rows of `arrived` above them.
pub(super) fn members_below(
    arrived: BridgePeopleListRows,
    rows: BridgePeopleListRows,
) -> BridgePeopleListRows {
    use BridgePeopleListRows::PersonMembers;
    match (arrived, rows) {
        (
            PersonMembers { rows: mut above, count: added, .. },
            PersonMembers { rows, count, discogs_pages },
        ) => {
            above.extend(rows);
            PersonMembers { rows: above, count: added + count, discogs_pages }
        }
        (arrived, rows) => panic!("not the rows of members: {arrived:?} {rows:?}"),
    }
}

/// The works of `list`, all of which the library holds.
pub(super) fn held_works(list: BridgeListedRows) -> Vec<BridgePersonWork> {
    let BridgeListedRows::Works { rows, .. } = list else {
        panic!("a list of works has no rows {list:?}");
    };
    let held = rows.into_iter().map(|row| match row {
        BridgeListedWork::Credited { work } => work,
        other => panic!("the library does not hold {other:?}"),
    });
    held.collect()
}

pub(super) fn albums(count: usize) -> BridgeListedRows {
    albums_from(0, count)
}

/// `count` albums numbered from `first` on.
pub(super) fn albums_from(first: usize, count: usize) -> BridgeListedRows {
    let rows = (first..first + count)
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
        .map(|album| BridgeListedAlbum::Held { album })
        .collect::<Vec<_>>();
    BridgeListedRows::Albums { count: rows.len() as u64, rows, discogs_page: None }
}
