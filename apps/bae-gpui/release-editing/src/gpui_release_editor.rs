//! The one release editor, in the import pane and in the Edit release sheet alike: the card with
//! the identify bar, the action row and the release's header, then the release's images, its
//! track table and its files. The two hosts differ in the action row.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiWindowTheme, ThemeRadius, ThemeSpace},
    BridgeArtistField, BridgeCoverImageSource, BridgeDraftAlbum, BridgeMappingFileRow,
    BridgePressingOffers, BridgeRawReleaseEdit, BridgeSourceAudioSummary, BridgeTrackTableSide,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, PersonSources};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, Window,
};

use crate::{
    AlbumSearchServices, CoverWellCommands, GpuiImportImages, GpuiImportTable, GpuiReleaseFiles,
    ImportImageList, LinkedRecords, PeoplePickerServices, ReleaseEditorActionRow,
    ReleaseEditorCommands, ReleaseEditorContent, ReleaseFieldsSetup, ReleaseFileList,
    TrackTableSetup,
};

mod release_editor_card;

use release_editor_card::ReleaseEditorCard;

/// What an editor is built from, apart from what it shows.
pub struct ReleaseEditorSetup<S, H> {
    /// How the fields send their edits, and the window's menus, strings and theme.
    fields: ReleaseFieldsSetup,
    people: PeoplePickerServices<S, H>,
    albums: AlbumSearchServices,
    images: ImageStore<H>,
}

impl<S, H> ReleaseEditorSetup<S, H> {
    pub fn new(
        fields: ReleaseFieldsSetup,
        people: PeoplePickerServices<S, H>,
        albums: AlbumSearchServices,
        images: ImageStore<H>,
    ) -> Self {
        Self { fields, people, albums, images }
    }
}

pub struct GpuiReleaseEditor<S, H> {
    setup: Rc<ReleaseEditorSetup<S, H>>,
    table_setup: TrackTableSetup<S, H>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    card: Entity<ReleaseEditorCard<S, H>>,
    /// The values and album artists that the card's header takes together.
    values: BridgeRawReleaseEdit,
    offers: BridgePressingOffers,
    album_artists: Option<BridgeArtistField>,
    images: Option<ImportImageList>,
    table: Option<Entity<GpuiImportTable<S, H>>>,
    files: Option<Rc<[BridgeMappingFileRow]>>,
    /// The host's search, which takes the card's place while the person searches.
    search: Option<AnyView>,
    editable: bool,
}

impl<S: PersonSources, H: ImageCore> GpuiReleaseEditor<S, H> {
    pub fn new(
        setup: ReleaseEditorSetup<S, H>,
        commands: ReleaseEditorCommands,
        mut content: ReleaseEditorContent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let setup = Rc::new(setup);
        let theme = setup.fields.theme.clone();
        let strings = setup.people.strings().clone();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        // A command that stores the fields first also waits for the changes of the presses.
        setup.fields.writer.follow(&setup.fields.commands, cx);
        let table_setup = TrackTableSetup::new(
            setup.fields.writer.clone(),
            setup.fields.commands.clone(),
            commands.tracks.clone(),
            setup.people.clone(),
            setup.fields.stack.clone(),
        );
        let commands = Rc::new(commands);
        let images = content.images.take();
        let files = content.files.take();
        let tracks = content.tracks.take();
        let values = content.values.clone();
        let offers = content.offers.clone();
        let album_artists = content.album_artists.clone();
        let card = {
            let setup = setup.clone();
            cx.new(|cx| ReleaseEditorCard::new(setup, commands, content, window, cx))
        };
        let mut editor = Self {
            setup,
            table_setup,
            theme,
            strings,
            card,
            values,
            offers,
            album_artists,
            images,
            table: None,
            files,
            search: None,
            editable: true,
        };
        editor.set_tracks(tracks, window, cx);
        editor
    }

    /// Takes the form's values after a change.
    pub fn set_values(
        &mut self,
        values: BridgeRawReleaseEdit,
        offers: BridgePressingOffers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.values = values;
        self.offers = offers;
        self.show_header(window, cx);
    }

    pub fn set_album_artists(
        &mut self,
        album_artists: Option<BridgeArtistField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.album_artists = album_artists;
        self.show_header(window, cx);
    }

    fn show_header(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (values, offers) = (self.values.clone(), self.offers.clone());
        let album_artists = self.album_artists.clone();
        self.card.update(cx, |card, cx| card.set_values(values, offers, album_artists, window, cx));
    }

    /// Takes the release's cover and what it does, the summary of its audio and its catalog
    /// records.
    pub fn set_head(
        &mut self,
        cover: Option<BridgeCoverImageSource>,
        cover_commands: Option<CoverWellCommands>,
        source_audio: Option<BridgeSourceAudioSummary>,
        records: Option<LinkedRecords>,
        cx: &mut Context<Self>,
    ) {
        self.card
            .update(cx, |card, cx| card.set_head(cover, cover_commands, source_audio, records, cx));
    }

    pub fn set_album(&mut self, album: Option<BridgeDraftAlbum>, cx: &mut Context<Self>) {
        self.card.update(cx, |card, cx| card.set_album(album, cx));
    }

    pub fn set_actions(&mut self, actions: ReleaseEditorActionRow, cx: &mut Context<Self>) {
        self.card.update(cx, |card, cx| card.set_actions(actions, cx));
    }

    pub fn set_can_identify(&mut self, can_identify: bool, cx: &mut Context<Self>) {
        self.card.update(cx, |card, cx| card.set_can_identify(can_identify, cx));
    }

    /// Turns the controls of the card, the table and the files on or off; the records' links
    /// stay on.
    pub fn set_editable(&mut self, editable: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.editable == editable {
            return;
        }
        self.editable = editable;
        self.card.update(cx, |card, cx| card.set_editable(editable, window, cx));
        if let Some(table) = &self.table {
            table.update(cx, |table, cx| table.set_enabled(editable, window, cx));
        }
        cx.notify();
    }

    /// The table takes a new answer's rows, and the card stays as it was.
    pub fn set_tracks(
        &mut self,
        sides: Option<Vec<BridgeTrackTableSide>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (&self.table, sides) {
            (Some(table), Some(sides)) => {
                table.update(cx, |table, cx| table.set_sides(sides, window, cx));
            }
            (None, None) => {}
            (Some(_), None) => {
                self.table = None;
                cx.notify();
            }
            (None, Some(sides)) => {
                let (setup, editable) = (self.table_setup.clone(), self.editable);
                self.table = Some(cx.new(|cx| {
                    let mut table = GpuiImportTable::new(setup, sides, window, cx);
                    table.set_enabled(editable, window, cx);
                    table
                }));
                cx.notify();
            }
        }
    }

    pub fn set_files(&mut self, files: Option<Rc<[BridgeMappingFileRow]>>, cx: &mut Context<Self>) {
        self.files = files;
        cx.notify();
    }

    pub fn set_images(&mut self, images: Option<ImportImageList>, cx: &mut Context<Self>) {
        self.images = images;
        cx.notify();
    }

    /// Shows `search` in the card's place, or the card again.
    pub fn set_search(&mut self, search: Option<AnyView>, cx: &mut Context<Self>) {
        self.search = search;
        cx.notify();
    }
}

impl<S: PersonSources, H: ImageCore> GpuiReleaseEditor<S, H> {
    /// The card, which GPUI keeps as it drew it while another part changes.
    fn card(&self, cx: &App) -> AnyElement {
        let room = StyleRefinement::default().w_full();
        self.card.read(cx).height().cached(&self.card, room)
    }
}

impl<S: PersonSources, H: ImageCore> Render for GpuiReleaseEditor<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let top = match &self.search {
            // Find online takes the card's place, on a card of its own.
            Some(search) => div()
                .w_full()
                .overflow_hidden()
                .rounded(ThemeRadius::CARD)
                .bg(theme.surfaces().surface)
                .child(search.clone())
                .into_any_element(),
            None => self.card(cx),
        };
        let pictured = self.images.clone().filter(|images| !images.is_empty());
        let images = pictured.map(|images| {
            GpuiImportImages::new(images, self.setup.images.clone(), self.strings.clone(), theme)
        });
        let listed = self.files.clone().filter(|rows| !rows.is_empty());
        let files = listed.map(|rows| GpuiReleaseFiles {
            list: ReleaseFileList::Release {
                rows,
                sheets: self.table_setup.actions().sheet_caption.clone(),
            },
            stack: self.setup.fields.stack.clone(),
            strings: self.strings.clone(),
            theme,
            enabled: self.editable,
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .child(top)
            .children(images)
            .children(self.table.clone())
            .children(files)
    }
}
