use std::{collections::HashMap, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{SourceNamed, SourceNames},
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCoverImageSource, BridgePersonPicture, BridgePersonSourcePictures,
    BridgePictureSectionState, BridgeSourcePicture, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    AsyncSubscriptionReader, ImageContent, ImageCore, PersonEditorReads, PersonSources,
    PersonWrites,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
    GpuiButton, GpuiDivider, GpuiSpinner,
};
use bae_gpui_components::{Artwork, ArtworkMask, GpuiModalHeader, PictureTile, PictureTileChip};
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, ElementId, Entity,
    FocusHandle, IntoElement, ListAlignment, ListState, ParentElement, Pixels, Render,
    SharedString, Styled, Window,
};

use crate::{
    picture_viewer::{GpuiPictureViewer, PickRemoved},
    picture_writer::PictureAdded,
    KeptPictures, PictureDialog, PicturePick, PictureServices, PictureWriter, RemotePicture,
};

/// The sheet's size in a window that holds it.
const WIDTH: Pixels = px(1100.);
const HEIGHT: Pixels = px(760.);
/// The side of a tile, kept or from a source.
const TILE: Pixels = px(112.);
/// The width the picked picture takes beside the sections, with the divider before it.
const VIEWER: Pixels = px(449.);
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
    pick: Option<PicturePick>,
    /// The picture the person added with Add picture…, which carries a chip.
    added: Option<String>,
    dialog: PictureDialog,
    close: CloseSheet,
    list: ListState,
    rows: Vec<Row>,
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
    /// opens the picture dialog, and `close` takes the sheet away.
    pub fn new(
        services: PictureServices<S, H>,
        kept: Entity<KeptPictures>,
        person_id: String,
        person_name: String,
        dialog: PictureDialog,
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
            pick: None,
            added: None,
            dialog,
            close: Rc::new(close),
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
            rows: Vec::new(),
            tile_focus: HashMap::new(),
            add_focus: cx.focus_handle(),
            done_focus: cx.focus_handle(),
        }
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
                BridgePictureSectionState::Pictures { pictures, count } => {
                    section(&mut rows, title, *count, Some(index), pictures.len())
                }
            }
        }
        if let Some(asking) = &sources.asking {
            let names = asking.named_together(strings);
            let line = text!(strings, Localizable, "Fetching pictures from %@…", names);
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

    /// Give the list `rows`, keeping its place and the rows that did not change.
    fn lay_out(&mut self, rows: Vec<Row>) {
        if rows == self.rows {
            return;
        }
        let before = self.rows.iter().zip(&rows).take_while(|(old, new)| old == new).count();
        let after = self.rows[before..]
            .iter()
            .rev()
            .zip(rows[before..].iter().rev())
            .take_while(|(old, new)| old == new)
            .count();
        self.list.splice(before..self.rows.len() - after, rows.len() - before - after);
        self.rows = rows;
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let last = index + 1 == self.rows.len();
        let row =
            div().w_full().px(ThemeSpace::SECTION).when(last, |row| row.pb(ThemeSpace::SECTION));
        match &self.rows[index] {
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
                            .child(shot_text(title.clone(), cx)),
                    )
                    .child(
                        GpuiThemeTextStyle::HEADING
                            .styled_div(true)
                            .font_weight(GpuiThemeTextStyle::BODY.weight)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shot_text(count, cx)),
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
                            .child(shot_text(title.clone(), cx)),
                    )
                    .child(note(needs.into(), theme, cx))
                    .into_any_element()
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
        let style = tile_style(theme);
        let face = match picture.image {
            Some(image) => {
                let source = ImageContent::Picture(BridgeCoverImageSource::Library { image });
                let images = self.services.images.clone();
                let key = ElementId::Name(format!("kept-picture-face:{id}").into());
                self.services.strings.update(cx, |strings, cx| {
                    style.load(key, Some(source), ImageTurn::Visible, &images, strings, window, cx)
                })
            }
            None => style.face(None, None, cx),
        };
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
        let BridgePictureSectionState::Pictures { pictures, .. } = &section.state else {
            unreachable!("only a section with pictures has rows of tiles")
        };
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
                let pick = PicturePick::Source { source, url };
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
                drop(sheet.update(cx, |sheet, cx| sheet.pick(pick.clone(), window, cx)));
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
                GpuiButton::default().element(
                    add,
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        writer.update(cx, |writer, cx| writer.add_picture(&dialog, window, cx));
                    },
                    cx,
                ),
                GpuiButton::default().element(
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
        .child(shot_text(line, cx))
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
        let width = WIDTH.min(viewport.width);
        // Tiles keep their size, so a narrower sheet has fewer of them to a row.
        let across = width - VIEWER - ThemeSpace::SECTION * 2.;
        let columns = ((across + ThemeSpace::EDGE) / (TILE + ThemeSpace::EDGE)).floor() as usize;
        let rows = self.sections(columns.max(1), cx);
        self.lay_out(rows);
        let loaded = self.kept.read(cx).pictures().is_some();
        let header = self.header(theme, cx);
        div().w(width).h(HEIGHT.min(viewport.height)).flex().flex_col().child(header).child(
            div().flex_1().min_h_0().flex().when(loaded, |body| {
                body.child(
                    div().flex_1().min_w_0().h_full().child(
                        list(
                            self.list.clone(),
                            cx.processor(|sheet, index, window, cx| sheet.row(index, window, cx)),
                        )
                        .size_full(),
                    ),
                )
                .child(GpuiDivider::vertical().element(theme, window))
                .child(self.viewer.clone())
            }),
        )
    }
}
