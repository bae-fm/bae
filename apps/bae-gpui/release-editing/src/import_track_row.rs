//! One row of the release editor's track table: what plays the track, its place, and its title
//! and artists, which edit in place.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme,
        ThemeOpacity, ThemeSpace,
    },
    BridgeCreditsEdit, BridgeDurationClock, BridgeRawTrackEdit, BridgeTrackArtistDisplay,
    BridgeTrackAudition, BridgeTrackChange, BridgeTrackSource, BridgeTrackTableRow,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources, ReleaseFormChange};
use bae_gpui_bae_kit_views::{
    control::help_tip, shot_elements::shown_text, view_work_counter::ViewWorkCounter, GpuiDivider,
    Presentations,
};
use bae_gpui_components::{cut_words, EditingCommitCommands, LineCut};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use gpui::{
    div, prelude::FluentBuilder, px, App, AppContext, ClickEvent, Context, Entity,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::{
    track_columns::TrackColumnsLine, AlbumArtistFieldLook, AlbumArtistFieldWidth,
    AlbumArtistPlaceholder, AuditionActions, CreditsEditAction, GpuiAlbumArtistField,
    GpuiInlineField, InlineFieldOptions, PeoplePickerServices, ReleaseFieldWriter,
    SheetCaptionActions, SourceAudition, SourceAuditionButton,
};

/// The height of a track's row, the rule over it included.
pub(crate) const TRACK_ROW_HEIGHT: Pixels = px(41.);
const AUDITION_HEIGHT: Pixels = px(16.);

/// Plays the library release from the track this id names.
pub type PlayTrack = Rc<dyn Fn(String, &mut App)>;

/// What the track table's controls do, as its host runs them.
pub struct ReleaseTrackTableActions {
    pub sheet_caption: SheetCaptionActions,
    /// Plays a folder's row on the second player, and stops it.
    pub audition: AuditionActions,
    /// `None` where the host plays no library track.
    pub play_track: Option<PlayTrack>,
}

/// What the table and its rows are built from, apart from the answer they show.
pub struct TrackTableSetup<S, H> {
    /// Sends each title and artist that a row edits.
    writer: ReleaseFieldWriter,
    /// Commits the fields' text for the host.
    commands: EditingCommitCommands,
    actions: Rc<ReleaseTrackTableActions>,
    /// What a track's artist field reads while its picker is open, with the window's strings and
    /// theme.
    people: PeoplePickerServices<S, H>,
    /// Where the menus and the pickers open.
    stack: Entity<Presentations>,
}

impl<S, H> TrackTableSetup<S, H> {
    pub fn new(
        writer: ReleaseFieldWriter,
        commands: EditingCommitCommands,
        actions: Rc<ReleaseTrackTableActions>,
        people: PeoplePickerServices<S, H>,
        stack: Entity<Presentations>,
    ) -> Self {
        Self { writer, commands, actions, people, stack }
    }

    pub(crate) fn actions(&self) -> &Rc<ReleaseTrackTableActions> {
        &self.actions
    }

    pub(crate) fn theme(&self) -> &Entity<GpuiWindowTheme> {
        self.people.theme()
    }

    pub(crate) fn strings(&self) -> &Entity<Strings> {
        self.people.strings()
    }

    pub(crate) fn stack(&self) -> &Entity<Presentations> {
        &self.stack
    }
}

impl<S, H> Clone for TrackTableSetup<S, H>
where
    PeoplePickerServices<S, H>: Clone,
{
    fn clone(&self) -> Self {
        Self {
            writer: self.writer.clone(),
            commands: self.commands.clone(),
            actions: self.actions.clone(),
            people: self.people.clone(),
            stack: self.stack.clone(),
        }
    }
}

pub struct GpuiImportTrackRow<S, H> {
    setup: TrackTableSetup<S, H>,
    /// The row as the last answer has it. A change to the track is made from it when its turn to
    /// be sent comes, so it builds on the form that the change before it returned.
    shown: Entity<BridgeTrackTableRow>,
    title: Entity<GpuiInlineField>,
    artist: Entity<GpuiAlbumArtistField<S, H>>,
    /// Off while the release takes no change.
    enabled: bool,
    _observe: [Subscription; 2],
}

impl<S: PersonSources, H: ImageCore> GpuiImportTrackRow<S, H> {
    pub(crate) fn new(
        setup: TrackTableSetup<S, H>,
        row: BridgeTrackTableRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(setup.people.theme(), |_, _, cx| cx.notify()),
            cx.observe(setup.people.strings(), |_, _, cx| cx.notify()),
        ];
        let (value, artist, id) = (row.track.title.clone(), row.artist.clone(), &row.track.id);
        let id = id.clone();
        let shown = cx.new(|_| row);
        let title = title_field(&setup, &shown, &id, value, window, cx);
        let artist = artist_field(&setup, &shown, artist, cx);
        Self { setup, shown, title, artist, enabled: true, _observe: observe }
    }

    pub(crate) fn set_enabled(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        let added = matches!(self.shown.read(cx).audition, BridgeTrackAudition::Unsaved);
        self.title.update(cx, |title, cx| title.set_enabled(enabled, window, cx));
        self.artist.update(cx, |field, cx| field.set_enabled(enabled && !added, cx));
        cx.notify();
    }

    /// Takes the row of a new answer.
    pub(crate) fn set_row(
        &mut self,
        row: BridgeTrackTableRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if *self.shown.read(cx) == row {
            return;
        }
        let (value, artist) = (row.track.title.clone(), row.artist.clone());
        self.title.update(cx, |title, cx| title.set_value(value, window, cx));
        self.artist.update(cx, |field, cx| field.set_shown(artist, cx));
        self.shown.update(cx, |shown, _| *shown = row);
        cx.notify();
    }

    /// Whether the row's audio is the audio `track` plays.
    pub(crate) fn plays(&self, track: &BridgeRawTrackEdit, cx: &App) -> bool {
        self.shown.read(cx).track.file == track.file
    }

    /// Sends what was typed in the title of a row that leaves the table, which core refuses,
    /// so that the person hears that the text is not saved.
    pub(crate) fn leave(&self, window: &mut Window, cx: &mut App) {
        let field = self.title.read(cx).field().clone();
        field.update(cx, |field, cx| field.commit(window, cx));
    }

    /// The file or the CUE slice that supplies the track's audio, after the button that plays
    /// it. A double click on it plays a folder's row.
    fn source_cell(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let direction = self.setup.stack.read(cx).direction(cx);
        let row = self.shown.read(cx);
        let id = SharedString::from(row.track.id.clone());
        let strings = self.setup.people.strings().clone();
        let actions = &self.setup.actions;
        let enabled = self.enabled;
        let button = |audition: SourceAudition| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(AUDITION_HEIGHT)
                .child(SourceAuditionButton {
                    id: SharedString::from(format!("track-audition-{id}")).into(),
                    audition,
                    strings: strings.clone(),
                    theme,
                    enabled,
                })
                .into_any_element()
        };
        let play = match &row.audition {
            BridgeTrackAudition::Preview { audition } => {
                Some(button(actions.audition.action(audition)))
            }
            BridgeTrackAudition::LibraryTrack => actions.play_track.clone().map(|play| {
                let track = row.track.id.clone();
                button(SourceAudition {
                    playing: false,
                    perform: Rc::new(move |_, cx| play(track.clone(), cx)),
                })
            }),
            // A track that a save adds plays nothing yet. Its column stays, so its file name
            // starts where every other row's does.
            BridgeTrackAudition::Unsaved => Some(
                div()
                    .flex_none()
                    .w(GpuiThemeIcon::CHIP.symbol_size())
                    .h(AUDITION_HEIGHT)
                    .into_any_element(),
            ),
        };
        let source = match &row.source {
            BridgeTrackSource::File { name } => {
                let name = SharedString::from(name.clone());
                cut_words(name.clone(), LineCut::FileName, theme, GpuiThemeColor::TEXT_PRIMARY, cx)
                    .id("track-file")
                    .tooltip(help_tip(name, theme))
                    .into_any_element()
            }
            BridgeTrackSource::SheetSlice { start } => self
                .clock(*start, theme, cx)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .into_any_element(),
        };
        let preview = match &row.audition {
            BridgeTrackAudition::Preview { audition } => {
                enabled.then(|| (actions.audition.preview.clone(), audition.target.clone()))
            }
            BridgeTrackAudition::LibraryTrack | BridgeTrackAudition::Unsaved => None,
        };
        direction
            .row(div())
            .id("track-source")
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .children(play)
            .child(source)
            .when_some(preview, |cell, (preview, target)| {
                cell.on_click(move |click: &ClickEvent, _, cx| {
                    if click.click_count() == 2 {
                        preview(target.clone(), cx);
                    }
                })
            })
            .into_any_element()
    }

    /// The length the audio measures, then the one the source lists, in the warning color, where
    /// core found them apart.
    fn length_cell(&self, theme: GpuiTheme, cx: &App) -> gpui::AnyElement {
        let row = self.shown.read(cx);
        let listed = row.listed_length.map(|listed| {
            let strings = self.setup.people.strings().read(cx);
            let help: SharedString =
                text!(strings, Core, "ui.import.mapping.listed_length").into_owned().into();
            let words = strings.desktop_duration(listed);
            number(words.clone(), theme, cx)
                .text_color(theme.color(GpuiThemeColor::WARNING))
                .id("track-listed-length")
                .role(Role::Label)
                .aria_value(words)
                .aria_description(help.clone())
                .tooltip(help_tip(help, theme))
        });
        let direction = self.setup.stack.read(cx).direction(cx);
        // The length stands against the table's trailing edge.
        direction
            .row(div())
            .justify_end()
            .gap(ThemeSpace::LINE)
            .child(self.clock(row.length, theme, cx))
            .children(listed)
            .into_any_element()
    }

    fn clock(&self, clock: BridgeDurationClock, theme: GpuiTheme, cx: &App) -> gpui::Div {
        let words = self.setup.people.strings().read(cx).desktop_duration(clock);
        number(words, theme, cx)
    }
}

/// Words with figures that are all as wide as one another.
fn number(words: String, theme: GpuiTheme, cx: &App) -> gpui::Div {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .flex_none()
        .font(GpuiThemeTextStyle::BODY.tabular_font())
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .child(shown_text(SharedString::from(words), cx))
}

fn title_field<S: PersonSources, H: ImageCore>(
    setup: &TrackTableSetup<S, H>,
    shown: &Entity<BridgeTrackTableRow>,
    id: &str,
    value: String,
    window: &mut Window,
    cx: &mut Context<GpuiImportTrackRow<S, H>>,
) -> Entity<GpuiInlineField> {
    let strings: &Strings = setup.people.strings().read(cx);
    let options = InlineFieldOptions {
        editor: EditorOptions {
            id: format!("track-title-{id}").into(),
            label: text!(strings, Core, "ui.import.mapping.column.title").into_owned().into(),
            placeholder: text!(strings, Core, "ui.import.slots.untitled").into_owned().into(),
            input: InputKind::Text,
        },
        large: false,
        quiet: false,
        fits_value: false,
        empty_mark: false,
    };
    let (writer, shown) = (setup.writer.clone(), shown.clone());
    let save = move |title: String, window: &mut Window, cx: &mut App| {
        let track = &shown.read(cx).track;
        let (id, file) = (track.id.clone(), track.file.clone());
        let change = BridgeTrackChange::Title { title };
        writer.send(move |_| ReleaseFormChange::Track { id, file, change }, window, cx)
    };
    let theme = setup.people.theme().clone();
    cx.new(|cx| GpuiInlineField::new(options, value, theme, &setup.commands, save, window, cx))
}

fn artist_field<S: PersonSources, H: ImageCore>(
    setup: &TrackTableSetup<S, H>,
    shown: &Entity<BridgeTrackTableRow>,
    artist: BridgeTrackArtistDisplay,
    cx: &mut Context<GpuiImportTrackRow<S, H>>,
) -> Entity<GpuiAlbumArtistField<S, H>> {
    let editable = shown.read(cx).artist_editable;
    let (writer, shown) = (setup.writer.clone(), shown.clone());
    let on_edit: CreditsEditAction = Rc::new(move |edit: BridgeCreditsEdit, window, cx| {
        let track = &shown.read(cx).track;
        let (id, file) = (track.id.clone(), track.file.clone());
        let change = BridgeTrackChange::Artists { edit };
        drop(writer.send(move |_| ReleaseFormChange::Track { id, file, change }, window, cx));
    });
    let look = AlbumArtistFieldLook {
        placeholder: AlbumArtistPlaceholder::Artist,
        width: AlbumArtistFieldWidth::Column,
        secondary: false,
    };
    let (services, stack) = (setup.people.clone(), setup.stack.clone());
    cx.new(|cx| {
        let field = GpuiAlbumArtistField::new(artist, look, services, stack, on_edit, cx);
        if editable {
            field
        } else {
            field.disabled()
        }
    })
}

impl<S: PersonSources, H: ImageCore> Render for GpuiImportTrackRow<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.setup.people.theme().read(cx).theme();
        let row = self.shown.read(cx);
        let id = SharedString::from(row.track.id.clone());
        let position = row.position.clone();
        let previewing = matches!(
            &row.audition,
            BridgeTrackAudition::Preview { audition } if audition.previewing
        );
        let direction = self.setup.stack.read(cx).direction(cx);
        let cells = [
            self.source_cell(theme, cx),
            number(position, theme, cx).into_any_element(),
            self.title.clone().into_any_element(),
            self.artist.clone().into_any_element(),
            self.length_cell(theme, cx),
        ];
        // The rule over the row takes the first point of its height.
        let rule = GpuiDivider::horizontal().element(theme, window);
        div()
            .id(SharedString::from(format!("track-row-{id}")))
            .role(Role::Group)
            .w_full()
            .h(TRACK_ROW_HEIGHT)
            .flex()
            .flex_col()
            .when(previewing, |row| row.bg(theme.accent().opacity(ThemeOpacity::TINT)))
            .child(rule)
            .child(TrackColumnsLine::new(TRACK_ROW_HEIGHT - px(1.), direction, cells))
    }
}
