//! A work's detail: its title above its parts, the releases that perform it and
//! its recordings, in one virtual list.

use std::collections::HashMap;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeTrackList,
};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibrarySessionHandle, WorkPageReads, WorkPageValue,
};
use bae_gpui_bae_kit_views::{
    shot_elements::shown_text, view_work_counter::ViewWorkCounter, VirtualRows,
};
use bae_gpui_library_kit::{
    listed_track_item, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowShown, ListedTrackActions, PageTrackRow,
};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, list, AnyElement, AppContext, Context, ElementId, Entity, InteractiveElement, IntoElement,
    ListState, ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement,
    Styled, Window,
};

use crate::{page_parts::row_press, GpuiLibraryPage, GpuiListHeading, LibraryPageServices};

/// How far beyond the viewport the list builds its rows.
const OVERDRAW: Pixels = gpui::px(200.);

/// One item of the detail's list.
#[derive(Clone, PartialEq)]
enum Row {
    Title(String),
    Heading(Section),
    Part(usize),
    Release(usize),
    Recording(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Works,
    Releases,
    Recordings,
}

impl Section {
    fn title(self, strings: &Strings) -> SharedString {
        match self {
            Self::Works => text!(strings, Localizable, "Works"),
            Self::Releases => text!(strings, Localizable, "Releases"),
            Self::Recordings => text!(strings, Localizable, "Recordings"),
        }
        .into_owned()
        .into()
    }
}

type RecordingRow<H, C, E, I> = Entity<PageTrackRow<H, C, E, I>>;

/// The work's title, then each section it has: its parts, its releases and its
/// recordings.
pub struct GpuiWorkDetail<S, I, H, C, E>
where
    S: WorkPageReads,
    I: ImageCore,
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
{
    services: LibraryPageServices<S, I>,
    actions: ListedTrackActions<H, C, E>,
    work: WorkPageValue,
    rows: VirtualRows<Row>,
    /// The row of each of the work's recordings, in their order.
    recordings: Vec<RecordingRow<H, C, E, I>>,
}

impl<S, I, H, C, E> GpuiWorkDetail<S, I, H, C, E>
where
    S: WorkPageReads,
    I: ImageCore,
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    pub fn new(
        services: LibraryPageServices<S, I>,
        actions: ListedTrackActions<H, C, E>,
        work: WorkPageValue,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(services.pictures.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
        let mut detail = Self {
            services,
            actions,
            work,
            rows: VirtualRows::new(OVERDRAW),
            recordings: Vec::new(),
        };
        detail.follow_tracks(cx);
        detail.lay_out();
        detail
    }

    /// The list that scrolls the detail.
    pub(crate) fn list(&self) -> &ListState {
        self.rows.list()
    }

    /// Show the work's next answer.
    pub(crate) fn show(&mut self, work: WorkPageValue, cx: &mut Context<Self>) {
        if self.work == work {
            return;
        }
        self.work = work;
        self.follow_tracks(cx);
        self.lay_out();
        cx.notify();
    }

    /// Keep the row of each track that stays, and make one for each that arrived.
    fn follow_tracks(&mut self, cx: &mut Context<Self>) {
        let mut shown: HashMap<String, RecordingRow<H, C, E, I>> =
            std::mem::take(&mut self.recordings)
                .into_iter()
                .map(|row| (row.read(cx).track_id().to_owned(), row))
                .collect();
        let list = BridgeTrackList::Work { work_id: self.work.work.work_id.clone() };
        self.recordings = self
            .work
            .tracks
            .iter()
            .map(|track| match shown.remove(&track.track.track_id) {
                Some(row) => {
                    row.update(cx, |row, cx| row.show(track, cx));
                    row
                }
                None => {
                    let actions = self.actions.clone();
                    let images = self.services.pictures.images().clone();
                    let (list, track) = (list.clone(), track.clone());
                    cx.new(|cx| PageTrackRow::new(actions, images, list, track, cx))
                }
            })
            .collect();
    }

    /// The sections core counts rows in, in their order under the title.
    fn lay_out(&mut self) {
        let sections = &self.work.sections;
        let mut rows = vec![Row::Title(self.work.work.title.clone())];
        if sections.child_work_count > 0 {
            rows.push(Row::Heading(Section::Works));
            rows.extend((0..self.work.parts.len()).map(Row::Part));
        }
        if sections.release_count > 0 {
            rows.push(Row::Heading(Section::Releases));
            rows.extend((0..self.work.releases.len()).map(Row::Release));
        }
        if sections.track_count > 0 {
            rows.push(Row::Heading(Section::Recordings));
            rows.extend((0..self.recordings.len()).map(Row::Recording));
        }
        self.rows.lay_out(rows);
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let row = self.rows.rows()[index].clone();
        let last = index + 1 == self.rows.rows().len();
        // The space above the row: a section's parts stand a group apart, the rows of
        // parts and releases a hairline, and the recordings touch.
        let (above, content) = match row {
            Row::Title(title) => (GpuiLibraryPage::INSET, self.title(title.into(), cx)),
            Row::Heading(section) => (ThemeSpace::GROUP, self.heading(section, cx)),
            Row::Part(at) => (gap(at, ThemeSpace::HAIRLINE), self.part(at, window, cx)),
            Row::Release(at) => (gap(at, ThemeSpace::HAIRLINE), self.release(at, window, cx)),
            Row::Recording(at) => (gap(at, gpui::px(0.)), listed_track_item(&self.recordings[at])),
        };
        let frame = div().w_full().px(GpuiLibraryPage::INSET).pt(above).child(content);
        let frame = if last { frame.pb(GpuiLibraryPage::INSET) } else { frame };
        frame.into_any_element()
    }

    fn title(&self, title: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        GpuiThemeTextStyle::TITLE
            .styled_div(true)
            .id("work-title")
            .role(Role::Heading)
            .aria_label(title.clone())
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .line_clamp(2)
            .child(shown_text(title, cx))
            .into_any_element()
    }

    fn heading(&self, section: Section, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        let strings = self.services.pictures.strings().read(cx);
        let direction = TextDirection::translated(strings);
        let title = section.title(strings);
        let heading = GpuiListHeading { title, count: None, see_all: None, direction };
        heading.element(theme, cx).into_any_element()
    }

    fn part(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let part = self.work.parts[at].clone();
        let id = ElementId::Name(format!("part:{}", part.work_id).into());
        let ui = self.services.pictures.ui().clone();
        let work_id = part.work_id;
        let press = row_press(&id, window, cx, move |_, cx| {
            ui.update(cx, |ui, cx| ui.open_work(work_id.clone(), cx));
        });
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(part.representative_cover),
            title: part.title.into(),
            subtitle: part.composer_names.map(Into::into),
            chip: None,
            action: LibraryRowAction::Opens(press),
            selected: false,
            dropping: false,
            not_in_library: false,
        };
        let face = LibraryRowFace::Shown(shown);
        self.services.library_row(id, face, LibraryRowPlace::Page, window, cx)
    }

    fn release(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let release = self.work.releases[at].clone();
        let id = ElementId::Name(format!("release:{}", release.release_id).into());
        let subtitle = release.text(self.services.pictures.strings().read(cx));
        let ui = self.services.pictures.ui().clone();
        let (album_id, release_id) = (release.album_id, release.release_id);
        let press = row_press(&id, window, cx, move |_, cx| {
            let (album, release) = (album_id.clone(), release_id.clone());
            ui.update(cx, |ui, cx| ui.navigate_to_album(album, None, Some(release), cx));
        });
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(release.cover),
            title: release.album_title.into(),
            subtitle: Some(subtitle.into()),
            chip: None,
            action: LibraryRowAction::Opens(press),
            selected: false,
            dropping: false,
            not_in_library: false,
        };
        let face = LibraryRowFace::Shown(shown);
        self.services.library_row(id, face, LibraryRowPlace::Page, window, cx)
    }
}

/// The space above the row at `at` of a section: a group under the heading, else
/// `between` the rows.
fn gap(at: usize, between: Pixels) -> Pixels {
    if at == 0 {
        ThemeSpace::GROUP
    } else {
        between
    }
}

impl<S, I, H, C, E> Render for GpuiWorkDetail<S, I, H, C, E>
where
    S: WorkPageReads,
    I: ImageCore,
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let detail = cx.entity();
        let rows = list(self.rows.list().clone(), move |index, window, cx| {
            detail.update(cx, |detail, cx| detail.row(index, window, cx))
        });
        div().size_full().tab_group().child(rows.size_full())
    }
}
