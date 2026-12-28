use std::{collections::HashMap, ops::Range, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{bridge_musicbrainz_busy_line, SourceNamed, SourceNames},
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeAskingSources, BridgePersonPicture, BridgePersonSourcePictures,
    BridgePictureSectionState, BridgePictureTurn, BridgeSourcePicture,
};
use bae_gpui_bae_kit_services::{
    AsyncSubscriptionReader, ImageCore, PersonEditorReads, PersonSources, PersonWrites,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, view_work_counter::ViewWorkCounter, ButtonAction,
    ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiSpinner, VirtualRows,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiDiscogsDataNotice, GpuiModalHeader, OpenWebPage, PictureTile,
    PictureTileChip,
};
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, ElementId, Entity,
    FocusHandle, IntoElement, ParentElement, Pixels, Render, SharedString, Styled, Window,
};
use url::Url;

use crate::{
    kept_pictures::kept_face,
    picture_viewer::{GpuiPictureViewer, PickRemoved, COLUMN},
    picture_writer::PictureAdded,
    KeptPictures, PictureDialog, PicturePick, PictureServices, PictureWriter, RemotePicture,
};

/// The sheet's size in a window that holds it.
/// The size the sections take in a window that has room for it.
pub const PICTURE_SECTIONS_WIDTH: Pixels = px(1100.);
pub const PICTURE_SECTIONS_HEIGHT: Pixels = px(760.);
/// The side of a tile, kept or from a source.
const TILE: Pixels = px(112.);
/// How far past the view the list lays out rows.
const OVERDRAW: Pixels = px(136.);

/// Takes the sheet away.
type CloseSheet = Rc<dyn Fn(&mut Window, &mut App)>;

/// One row of the sections, which the list draws only while it is in view.
#[derive(PartialEq)]
enum Row {
    Heading {
        title: SharedString,
        count: u32,
    },
    /// Tiles of the kept pictures, or of the source section `section`.
    Tiles {
        section: Option<usize>,
        tiles: Range<usize>,
        first: bool,
    },
    NeedsKey {
        title: SharedString,
    },
    /// Discogs' data notice at the end of the Discogs section.
    DiscogsNotice {
        page: Url,
    },
    /// The sources have not answered.
    Waiting,
    Note {
        line: SharedString,
        asking: bool,
    },
}

/// A person's pictures sheet: the kept pictures, then a section for each linked source that
/// offers pictures, which bae fetches as the sheet opens and never stores. Beside the sections
/// the viewer shows the picked picture.
pub struct GpuiPictureSections<S, H> {
    services: PictureServices<S, H>,
    kept: Entity<KeptPictures>,
    sources: AsyncSubscriptionReader<BridgePersonSourcePictures>,
    writer: Entity<PictureWriter<S, H>>,
    viewer: Entity<GpuiPictureViewer<S, H>>,
    open_web_page: OpenWebPage,
    pick: Option<PicturePick>,
    /// The picture the person added with Add picture…, which carries a chip.
    added: Option<String>,
    dialog: PictureDialog,
    close: CloseSheet,
    rows: VirtualRows<Row>,
    tile_focus: HashMap<String, FocusHandle>,
    add_focus: FocusHandle,
    done_focus: FocusHandle,
}

impl<S, H> GpuiPictureSections<S, H>
where
    S: PersonEditorReads + PersonSources + PersonWrites,
    H: ImageCore,
{
    /// The sheet for the person `person_id`, whose `kept` pictures its caller also shows. `dialog`
    /// opens the picture dialog, `open_web_page` opens the page of a Discogs data notice, and
    /// `close` takes the sheet away.
    pub fn new(
        services: PictureServices<S, H>,
        kept: Entity<KeptPictures>,
        person_id: String,
        person_name: String,
        dialog: PictureDialog,
        open_web_page: OpenWebPage,
        close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let writer = cx.new(|_| PictureWriter::new(services.clone(), person_id.clone()));
        let viewer = cx.new(|cx| {
            GpuiPictureViewer::new(
                services.clone(),
                person_id.clone(),
                person_name,
                writer.clone(),
                open_web_page.clone(),
                cx,
            )
        });
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&kept, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&writer, |sheet, _, added: &PictureAdded, cx| {
            sheet.show_added(added.0.clone(), cx);
        })
        .detach();
        cx.subscribe(&viewer, |sheet, _, _: &PickRemoved, cx| {
            sheet.pick = None;
            cx.notify();
        })
        .detach();

        let mut sources = AsyncSubscriptionReader::default();
        let failures = services.clone();
        let window = window.window_handle().window_id();
        sources.open(
            services.people.clone().source_pictures(person_id),
            &services.unanswered,
            cx,
            |sheet: &mut Self| &mut sheet.sources,
            move |_, error, cx| failures.show_error(window, &error, cx),
            services.cancel_failed(),
        );
        Self {
            services,
            kept,
            sources,
            writer,
            viewer,
            open_web_page,
            pick: None,
            added: None,
            dialog,
            close: Rc::new(close),
            rows: VirtualRows::new(OVERDRAW),
            tile_focus: HashMap::new(),
            add_focus: cx.focus_handle(),
            done_focus: cx.focus_handle(),
        }
    }

    /// The control that takes the keys as the sheet opens.
    pub fn first_focus(&self) -> FocusHandle {
        self.done_focus.clone()
    }

    /// Show `pick` in the viewer and ring its tile.
    pub fn pick(&mut self, pick: PicturePick, window: &mut Window, cx: &mut Context<Self>) {
        self.pick = Some(pick.clone());
        self.viewer.update(cx, |viewer, cx| viewer.show(Some(pick), window, cx));
        cx.notify();
    }

    /// Mark the kept picture `picture_id` as the one the person added from a file.
    pub fn show_added(&mut self, picture_id: String, cx: &mut Context<Self>) {
        self.added = Some(picture_id);
        cx.notify();
    }

    fn sections(&self, columns: usize, cx: &App) -> Vec<Row> {
        let Some(kept) = self.kept.read(cx).pictures() else { return Vec::new() };
        let strings = self.services.strings.read(cx);
        let mut rows = Vec::new();
        let section = |rows: &mut Vec<Row>, title, count, section, tiles: usize| {
            rows.push(Row::Heading { title, count });
            rows.extend((0..tiles).step_by(columns).map(|first| Row::Tiles {
                section,
                tiles: first..tiles.min(first + columns),
                first: first == 0,
            }));
        };
        let title = text!(strings, Localizable, "Kept").into_owned().into();
        section(&mut rows, title, kept.count, None, kept.pictures.len());
        let Some(sources) = self.sources.value() else {
            rows.push(Row::Waiting);
            return rows;
        };
        for (index, source) in sources.sections.iter().enumerate() {
            let title = source.source.name(strings).into_owned().into();
            match &source.state {
                BridgePictureSectionState::NeedsKey => rows.push(Row::NeedsKey { title }),
                BridgePictureSectionState::Pictures { pictures, count, discogs_page } => {
                    section(&mut rows, title, *count, Some(index), pictures.len());
                    let notice = discogs_page.clone().map(|page| Row::DiscogsNotice { page });
                    rows.extend(notice);
                }
            }
        }
        if let Some(asking) = &sources.asking {
            let line = match asking {
                BridgeAskingSources::Named { sources } => {
                    let names = sources.named_together(strings);
                    text!(strings, Localizable, "Fetching pictures from %@…", names)
                }
                BridgeAskingSources::MusicBrainzBusy => {
                    strings.message(&bridge_musicbrainz_busy_line())
                }
            };
            rows.push(Row::Note { line: line.into_owned().into(), asking: true });
        }
        if let Some(unreachable) = &sources.unreachable {
            let names = unreachable.named(strings);
            let line = text!(
                strings,
                Localizable,
                "bae cannot reach %@ offline, so only kept pictures show.",
                names
            );
            rows.push(Row::Note { line: line.into_owned().into(), asking: false });
        }
        rows
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let last = index + 1 == self.rows.rows().len();
        let row =
            div().w_full().px(ThemeSpace::SECTION).when(last, |row| row.pb(ThemeSpace::SECTION));
        match &self.rows.rows()[index] {
            Row::Heading { title, count } => {
                let count = self.services.strings.read(cx).ungrouped_integer((*count).into());
                row.pt(ThemeSpace::SECTION)
                    .pb(ThemeSpace::RELATED)
                    .flex()
                    .items_baseline()
                    .gap(ThemeSpace::COMPACT)
                    .child(
                        GpuiThemeTextStyle::HEADING
                            .styled_div(true)
                            .child(shown_text(title.clone(), cx)),
                    )
                    .child(
                        GpuiThemeTextStyle::HEADING
                            .styled_div(true)
                            .font_weight(GpuiThemeTextStyle::BODY.weight)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shown_text(count, cx)),
                    )
                    .into_any_element()
            }
            Row::Tiles { section, tiles, first } => {
                let (section, tiles) = (*section, tiles.clone());
                let top = if *first { ThemeSpace::INLINE } else { ThemeSpace::SECTION };
                let tiles = match section {
                    None => self.kept_tiles(tiles, theme, window, cx),
                    Some(section) => self.source_tiles(section, tiles, theme, window, cx),
                };
                row.pt(top).flex().gap(ThemeSpace::EDGE).children(tiles).into_any_element()
            }
            Row::NeedsKey { title } => {
                let strings = self.services.strings.read(cx);
                let needs = text!(strings, Localizable, "Needs a key").into_owned();
                row.pt(ThemeSpace::SECTION)
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::RELATED)
                    .child(
                        GpuiThemeTextStyle::ROW_TITLE
                            .styled_div(true)
                            .child(shown_text(title.clone(), cx)),
                    )
                    .child(note(needs.into(), theme, cx))
                    .into_any_element()
            }
            Row::DiscogsNotice { page } => {
                let notice = GpuiDiscogsDataNotice {
                    id: "picture-sections-discogs-data-notice".into(),
                    page: page.clone(),
                    on_stage: false,
                    theme,
                    open: self.open_web_page.clone(),
                };
                row.pt(ThemeSpace::RELATED + ThemeSpace::INLINE).child(notice).into_any_element()
            }
            Row::Waiting => {
                let strings = self.services.strings.read(cx);
                row.pt(ThemeSpace::SECTION)
                    .flex()
                    .child(GpuiSpinner::unnamed(strings, theme))
                    .into_any_element()
            }
            Row::Note { line, asking } => {
                let strings = self.services.strings.read(cx);
                row.pt(ThemeSpace::SECTION)
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .when(*asking, |row| row.child(GpuiSpinner::unnamed(strings, theme)))
                    .child(note(line.clone(), theme, cx))
                    .into_any_element()
            }
        }
    }

    fn kept_tiles(
        &mut self,
        tiles: Range<usize>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let pictures: Vec<BridgePersonPicture> = self
            .kept
            .read(cx)
            .pictures()
            .expect("the kept rows are built from the pictures")
            .pictures[tiles]
            .to_vec();
        pictures.into_iter().map(|picture| self.kept_tile(picture, theme, window, cx)).collect()
    }

    fn kept_tile(
        &mut self,
        picture: BridgePersonPicture,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = picture.picture_id.clone();
        let chip = if picture.is_main {
            Some(PictureTileChip::Main)
        } else {
            (self.added.as_ref() == Some(&id)).then_some(PictureTileChip::FromComputer)
        };
        let face = kept_face(
            &self.services,
            ElementId::Name(format!("kept-picture-face:{id}").into()),
            &picture,
            tile_style(theme),
            BridgePictureTurn::Visible,
            window,
            cx,
        );
        let pick = PicturePick::Kept { picture_id: id.clone() };
        let label =
            text!(self.services.strings.read(cx), Localizable, "Kept in your library").into_owned();
        self.tile(format!("kept-picture:{id}"), label, pick, chip, face, theme, cx)
    }

    fn source_tiles(
        &mut self,
        section: usize,
        tiles: Range<usize>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let section =
            &self.sources.value().expect("a source's rows are built from the sections").sections
                [section];
        let source = section.source;
        let BridgePictureSectionState::Pictures { pictures, discogs_page, .. } = &section.state
        else {
            unreachable!("only a section with pictures has rows of tiles")
        };
        let discogs_page = discogs_page.clone();
        let pictures: Vec<BridgeSourcePicture> = pictures[tiles].to_vec();
        let name = source.name(self.services.strings.read(cx)).into_owned();
        pictures
            .into_iter()
            .map(|picture| {
                let url = picture.url;
                let key = format!("source-picture:{name}:{url}");
                let face = RemotePicture::element(
                    &self.services,
                    ElementId::Name(format!("{key}:face").into()),
                    &url,
                    tile_style(theme),
                    window,
                    cx,
                );
                let chip = picture.kept.then_some(PictureTileChip::Kept);
                let pick = PicturePick::Source { source, url, discogs_page: discogs_page.clone() };
                self.tile(key, name.clone(), pick, chip, face, theme, cx)
            })
            .collect()
    }

    /// The button of one picture, named `label`, with its chip as its value.
    fn tile(
        &mut self,
        key: String,
        label: String,
        pick: PicturePick,
        chip: Option<PictureTileChip>,
        face: AnyElement,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = self.tile_focus.entry(key.clone()).or_insert_with(|| cx.focus_handle()).clone();
        let artwork = Artwork { selected: self.pick.as_ref() == Some(&pick), ..tile_style(theme) };
        let sheet = cx.weak_entity();
        PictureTile { artwork, chip }.button(
            Control::new(ElementId::Name(key.into()), label, &focus),
            move |_| face,
            move |window, cx| {
                sheet.update_unless_released(cx, |sheet, cx| sheet.pick(pick.clone(), window, cx));
            },
            self.services.strings.read(cx),
            cx,
        )
    }

    fn header(&self, theme: GpuiTheme, cx: &Context<Self>) -> GpuiModalHeader {
        let strings = self.services.strings.read(cx);
        let add = Control::new(
            "pictures-add",
            text!(strings, Localizable, "Add picture…"),
            &self.add_focus,
        );
        let done =
            Control::new("pictures-done", text!(strings, Localizable, "Done"), &self.done_focus);
        let (writer, dialog) = (self.writer.clone(), self.dialog.clone());
        let close = self.close.clone();
        GpuiModalHeader {
            title: text!(strings, Localizable, "Pictures").into_owned().into(),
            subtitle: None,
            large: true,
            actions: vec![
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        add,
                        theme,
                        ButtonAction::Press,
                        move |window, cx| {
                            writer.update(cx, |writer, cx| writer.add_picture(&dialog, window, cx));
                        },
                        cx,
                    ),
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        done,
                        theme,
                        ButtonAction::Press,
                        move |window, cx| close(window, cx),
                        cx,
                    ),
            ],
            theme,
        }
    }
}

/// A tile's picture, without the ring of a picked one.
fn tile_style(theme: GpuiTheme) -> Artwork {
    Artwork { mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK), ..Artwork::square(TILE, theme) }
}

fn note(line: SharedString, theme: GpuiTheme, cx: &App) -> impl IntoElement {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .min_w_0()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(shown_text(line, cx))
}

impl<S, H> Render for GpuiPictureSections<S, H>
where
    S: PersonEditorReads + PersonSources + PersonWrites,
    H: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme.read(cx).theme();
        let viewport = window.viewport_size();
        let width = PICTURE_SECTIONS_WIDTH.min(viewport.width);
        // Tiles keep their size, so a narrower sheet has fewer of them to a row.
        let across = width - COLUMN - ThemeSpace::SECTION * 2.;
        let columns = ((across + ThemeSpace::EDGE) / (TILE + ThemeSpace::EDGE)).floor() as usize;
        let rows = self.sections(columns.max(1), cx);
        self.rows.lay_out(rows);
        let loaded = self.kept.read(cx).pictures().is_some();
        let header = self.header(theme, cx);
        // A sheet that a short window makes shorter keeps the sections inside it.
        let height = PICTURE_SECTIONS_HEIGHT.min(viewport.height);
        div().w(width).h(height).max_h_full().flex().flex_col().child(header).child(
            div().flex_1().min_h_0().flex().when(loaded, |body| {
                body.child(
                    div().flex_1().min_w_0().h_full().child(
                        list(
                            self.rows.list().clone(),
                            cx.processor(|sheet, index, window, cx| sheet.row(index, window, cx)),
                        )
                        .size_full(),
                    ),
                )
                .child(GpuiPictureViewer::column(self.viewer.clone()))
            }),
        )
    }
}
