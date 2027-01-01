//! The editor's card: the identify bar with the action row, their notices, the release's header
//! and the catalog records with *Unlink*.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, FolderCheckWords, StatusTone},
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeOpacity, ThemeRadius,
        ThemeSpace,
    },
    BridgeArtistField, BridgeCoverImageSource, BridgeDraftAlbum, BridgePressingOffers,
    BridgeRawReleaseEdit, BridgeSourceAudioSummary,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore, PersonSources};
use bae_gpui_bae_kit_store::{FastValueArrival, RingShare};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::shown_text,
    view_work_counter::ViewWorkCounter,
    AlertButtonRole, AlertRequest, FailureNotice, GpuiDivider, GpuiNotice, MeasuredHeight,
    NoticeAction, NoticeHeading, NoticeLook, NoticeRow,
};
use bae_gpui_components::{
    GpuiDiscogsDataNotice, GpuiProgressContainer, GpuiProgressRing, GpuiRecordLinks, ProgressLook,
    ProgressStep,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, AppContext, Context, Div, Empty, Entity,
    FocusHandle, IntoElement, ParentElement, Render, Role, SharedString, Styled, Window,
};

use super::ReleaseEditorSetup;
use crate::{
    BarWait, CoverWellActions, CoverWellCommands, GpuiAlbumPicker, GpuiIdentifyBar,
    GpuiImportDestination, GpuiReleaseMetadataHeader, IdentifyBarEnd, ImportAction, ImportCommit,
    ImportCommitControls, LinkedRecords, MetadataAction, ReleaseCoverWell, ReleaseEditorActionRow,
    ReleaseEditorCatalogs, ReleaseEditorCommands, ReleaseEditorContent, ReleaseFormCommand,
    ReleaseIdentitySlots, ReleaseMetadataCommand, ReleaseMetadataLayout, SourceAudioLine,
};

/// What the header's slots read, apart from the form's values.
struct Slots<H> {
    cover: Option<BridgeCoverImageSource>,
    cover_commands: Option<CoverWellCommands>,
    source_audio: Option<BridgeSourceAudioSummary>,
    picker: Option<Entity<GpuiAlbumPicker>>,
    editable: bool,
    images: ImageStore<H>,
    commands: Rc<ReleaseEditorCommands>,
}

impl<H: ImageCore> Slots<H> {
    /// Takes the album the release files under, keeping its picker while it names one.
    fn set_album<S: PersonSources>(
        &mut self,
        album: Option<BridgeDraftAlbum>,
        setup: &ReleaseEditorSetup<S, H>,
        cx: &mut Context<Self>,
    ) {
        match (&self.picker, album) {
            (Some(picker), Some(album)) => {
                picker.update(cx, |picker, cx| picker.set_album(album, cx));
                return;
            }
            (None, None) => return,
            (Some(_), None) => self.picker = None,
            (None, Some(album)) => {
                let picker = album_picker(setup, &self.commands, album, cx);
                let editable = self.editable;
                picker.update(cx, |picker, cx| picker.set_enabled(editable, cx));
                self.picker = Some(picker);
            }
        }
        cx.notify();
    }
}

pub(crate) struct ReleaseEditorCard<S, H> {
    setup: Rc<ReleaseEditorSetup<S, H>>,
    commands: Rc<ReleaseEditorCommands>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    slots: Entity<Slots<H>>,
    header: Entity<GpuiReleaseMetadataHeader<S, H>>,
    catalogs: ReleaseEditorCatalogs,
    actions: ReleaseEditorActionRow,
    /// The step of the catalog apply that runs, or the busy line of a save that waits.
    applying: Entity<GpuiProgressContainer>,
    /// The ring of a save that measures the release's audio.
    save_ring: Entity<GpuiProgressRing>,
    editable: bool,
    /// Off while a source's metadata is being read into the release.
    can_identify: bool,
    height: MeasuredHeight,
    unlink_focus: FocusHandle,
    destination_focus: FocusHandle,
    notice_focus: FocusHandle,
    details_focus: FocusHandle,
}

impl<S: PersonSources, H: ImageCore> ReleaseEditorCard<S, H> {
    pub(crate) fn new(
        setup: Rc<ReleaseEditorSetup<S, H>>,
        commands: Rc<ReleaseEditorCommands>,
        content: ReleaseEditorContent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let theme = setup.fields.theme.clone();
        let strings = setup.people.strings().clone();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let picker = content.album.map(|album| album_picker(&setup, &commands, album, cx));
        let slots = cx.new(|_| Slots {
            cover: content.cover,
            cover_commands: content.cover_commands,
            source_audio: content.source_audio,
            picker,
            editable: true,
            images: setup.images.clone(),
            commands: commands.clone(),
        });
        let header = {
            let (fields, people) = (setup.fields.clone(), setup.people.clone());
            let slots = header_slots(&slots, strings.clone(), theme.clone());
            let (values, offers, artists) = (content.values, content.offers, content.album_artists);
            cx.new(|cx| {
                GpuiReleaseMetadataHeader::new(
                    fields, people, slots, values, offers, artists, window, cx,
                )
            })
        };
        header.update(cx, |header, cx| header.follow_slots(&slots, cx));
        let applying = cx.new(|cx| {
            let (strings, theme) = (strings.clone(), theme.clone());
            let idle = |_: &Strings, _: &App| Empty.into_any_element();
            GpuiProgressContainer::new(strings, theme, ProgressLook::Line, idle, cx)
        });
        let save_ring = cx.new(|cx| GpuiProgressRing::new(theme.clone(), cx));
        let mut card = Self {
            setup,
            commands,
            theme,
            strings,
            slots,
            header,
            catalogs: content.catalogs,
            actions: content.actions,
            applying,
            save_ring,
            editable: true,
            can_identify: content.can_identify,
            height: MeasuredHeight::default(),
            unlink_focus: cx.focus_handle(),
            destination_focus: cx.focus_handle(),
            notice_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
        };
        card.show_step(FastValueArrival::Current, cx);
        card.follow_save(cx);
        card
    }

    /// What the card's cached view takes as its height.
    pub(crate) fn height(&self) -> &MeasuredHeight {
        &self.height
    }

    pub(crate) fn set_values(
        &mut self,
        values: BridgeRawReleaseEdit,
        offers: BridgePressingOffers,
        album_artists: Option<BridgeArtistField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.header
            .update(cx, |header, cx| header.set_values(values, offers, album_artists, window, cx));
    }

    pub(crate) fn set_head(
        &mut self,
        cover: Option<BridgeCoverImageSource>,
        cover_commands: Option<CoverWellCommands>,
        source_audio: Option<BridgeSourceAudioSummary>,
        catalogs: ReleaseEditorCatalogs,
        cx: &mut Context<Self>,
    ) {
        self.slots.update(cx, |slots, cx| {
            slots.cover = cover;
            slots.cover_commands = cover_commands;
            slots.source_audio = source_audio;
            cx.notify();
        });
        self.catalogs = catalogs;
        cx.notify();
    }

    pub(crate) fn set_album(&mut self, album: Option<BridgeDraftAlbum>, cx: &mut Context<Self>) {
        let setup = self.setup.clone();
        self.slots.update(cx, |slots, cx| slots.set_album(album, &setup, cx));
    }

    pub(crate) fn set_actions(&mut self, actions: ReleaseEditorActionRow, cx: &mut Context<Self>) {
        let drawn = self.actions.draws_as(&actions);
        self.actions = actions;
        if !drawn {
            self.show_step(FastValueArrival::Pushed, cx);
            self.follow_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn set_editable(
        &mut self,
        editable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editable == editable {
            return;
        }
        self.editable = editable;
        self.header.update(cx, |header, cx| header.set_enabled(editable, window, cx));
        if let Some(picker) = self.slots.read(cx).picker.clone() {
            picker.update(cx, |picker, cx| picker.set_enabled(editable, cx));
        }
        self.slots.update(cx, |slots, cx| {
            slots.editable = editable;
            cx.notify();
        });
        cx.notify();
    }

    pub(crate) fn set_can_identify(&mut self, can_identify: bool, cx: &mut Context<Self>) {
        if self.can_identify != can_identify {
            self.can_identify = can_identify;
            cx.notify();
        }
    }

    fn show_step(&mut self, arrival: FastValueArrival, cx: &mut Context<Self>) {
        let step = match &self.actions {
            ReleaseEditorActionRow::Saving(row) => match row.command {
                ReleaseFormCommand::Applying(step) => Some(ProgressStep::catalog(step)),
                ReleaseFormCommand::Idle | ReleaseFormCommand::Running { .. } => None,
            },
            ReleaseEditorActionRow::Importing(_) => None,
        };
        self.applying.update(cx, |applying, cx| applying.show(step, arrival, cx));
    }

    /// Points the ring at the share of the save that runs, whose arc turns until it has one.
    fn follow_save(&mut self, cx: &mut Context<Self>) {
        let ReleaseEditorActionRow::Saving(row) = &self.actions else { return };
        let ReleaseFormCommand::Running { measuring: Some(measuring) } = &row.command else {
            return;
        };
        let content =
            RingShare::Followed { source: measuring.share.clone(), turns_without_share: true };
        self.save_ring.update(cx, |ring, cx| ring.show(content, cx));
    }

    fn identify_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let stack = self.setup.fields.stack.clone();
        let (wait, end) = match &self.actions {
            ReleaseEditorActionRow::Importing(commit) => {
                let commit = match commit {
                    Some(commit) => self.commit(commit, strings),
                    None => ImportCommit { untitled_tracks: 0, destination: None, action: None },
                };
                (None, IdentifyBarEnd::Import(commit))
            }
            ReleaseEditorActionRow::Saving(row) => {
                let wait = match &row.command {
                    ReleaseFormCommand::Running { measuring: Some(measuring) } => Some(BarWait {
                        ring: self.save_ring.clone().into(),
                        words: measuring.reading.clone(),
                    }),
                    ReleaseFormCommand::Idle
                    | ReleaseFormCommand::Running { measuring: None }
                    | ReleaseFormCommand::Applying(_) => None,
                };
                let enabled = self.editable && row.command.is_idle();
                (wait, IdentifyBarEnd::Save { save: row.save.clone(), enabled })
            }
        };
        let importing = self.actions.importing();
        let metadata = {
            let (run, stack, strings) =
                (self.commands.metadata.clone(), stack.clone(), self.strings.clone());
            Rc::new(move |command: ReleaseMetadataCommand, window: &mut Window, cx: &mut App| {
                let request = confirmation(command, importing, run.clone(), strings.read(cx));
                stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
            })
        };
        let bar = GpuiIdentifyBar {
            id: "release-editor-identify".into(),
            identify_enabled: self.editable && self.can_identify,
            wait,
            automatic: self.commands.identify_automatically.clone(),
            search: self.commands.search.clone(),
            metadata,
            stack,
            end,
            theme,
        };
        self.strings.update(cx, |strings, cx| bar.element(strings, window, cx))
    }

    fn commit(&self, commit: &ImportCommitControls, strings: &Strings) -> ImportCommit {
        let destination = commit.destination.as_ref().map(|choice| GpuiImportDestination {
            control: GpuiImportDestination::control(
                "release-editor-destination",
                &self.destination_focus,
                strings,
            )
            .enabled(self.editable),
            home: choice.home.clone(),
            destination: choice.destination,
            stack: self.setup.fields.stack.clone(),
            select: choice.select.clone(),
        });
        let retry = matches!(
            commit.import_status,
            Some(bae_gpui_bae_kit::BridgeCandidateImportStatus::Error { .. })
        );
        ImportCommit {
            untitled_tracks: commit.untitled_tracks,
            destination,
            action: Some(ImportAction {
                retry,
                enabled: self.editable,
                import: commit.import.clone(),
            }),
        }
    }

    /// What stops or qualifies the last command or the import, under the action row.
    fn notices(&self, cx: &App) -> Vec<AnyElement> {
        let theme = self.theme.read(cx).theme();
        match &self.actions {
            ReleaseEditorActionRow::Importing(commit) => {
                commit.iter().flat_map(|commit| self.import_notices(commit, theme, cx)).collect()
            }
            ReleaseEditorActionRow::Saving(row) => {
                let applying = matches!(row.command, ReleaseFormCommand::Applying(_))
                    .then(|| self.applying.clone().into_any_element());
                let notice = row.notice.as_ref().map(|failure| self.failure(failure, theme, cx));
                applying.into_iter().chain(notice).collect()
            }
        }
    }

    fn import_notices(
        &self,
        commit: &ImportCommitControls,
        theme: GpuiTheme,
        cx: &App,
    ) -> Vec<AnyElement> {
        let strings = self.strings.read(cx);
        let check =
            commit.folder_check.as_ref().and_then(|check| check.line(strings)).map(|line| {
                GpuiNotice::new(
                    "release-editor-folder-check",
                    NoticeHeading::Line(line.into()),
                    StatusTone::Warning,
                    NoticeLook::Filled(NoticeRow::default()),
                )
                .element(theme, strings, cx)
            });
        let left_out = commit.left_out_audio.as_ref().map(|left_out| {
            let advice = if left_out.file_count == 1 {
                text!(strings, Core, "ui.gpui.editor.audio_left_out_advice_one")
            } else {
                text!(strings, Core, "ui.gpui.editor.audio_left_out_advice_several")
            };
            let heading = NoticeHeading::Titled {
                title: text!(strings, Localizable, "Audio left out").into_owned().into(),
                advice: Some(advice.into_owned().into()),
                listed: left_out.files.iter().map(|file| file.clone().into()).collect(),
            };
            let mut notice = GpuiNotice::new(
                "release-editor-left-out",
                heading,
                StatusTone::Warning,
                NoticeLook::Filled(NoticeRow::default()),
            );
            let label = text!(strings, Localizable, "Pick another release…").into_owned();
            let control = Control::new("release-editor-pick-another", label, &self.notice_focus);
            let search = self.commands.search.clone();
            notice.action = Some(
                NoticeAction::new(control, move |window, cx| search(window, cx))
                    .enabled(self.editable),
            );
            notice.element(theme, strings, cx)
        });
        check.into_iter().chain(left_out).collect()
    }

    fn failure(&self, failure: &DisplayError, theme: GpuiTheme, cx: &App) -> AnyElement {
        FailureNotice {
            id: "release-editor-failure",
            title: None,
            error: failure,
            look: NoticeLook::Filled(NoticeRow::default()),
            retry: None,
            details_focus: self.details_focus.clone(),
        }
        .element(self.setup.fields.stack.downgrade(), &self.strings, theme, cx)
    }

    /// The records line and Discogs' data notice under it, below a rule; `None` while the
    /// release has neither.
    fn catalogs_block(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ReleaseEditorCatalogs { records, discogs_page } = self.catalogs.clone();
        if records.is_none() && discogs_page.is_none() {
            return None;
        }
        let line = records.map(|records| self.records_line(records, cx));
        let notice = discogs_page.map(|page| GpuiDiscogsDataNotice {
            id: "release-editor-discogs-data-notice".into(),
            page,
            on_stage: false,
            theme: self.theme.read(cx).theme(),
            open: self.commands.open_web_page.clone(),
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED)
                .child(GpuiDivider::horizontal().element(self.theme.read(cx).theme(), window))
                .children(line)
                .children(notice)
                .into_any_element(),
        )
    }

    fn records_line(&self, linked: LinkedRecords, cx: &mut Context<Self>) -> Div {
        let LinkedRecords { records, pressing_unknown } = linked;
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let unknown = pressing_unknown.then(|| {
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .flex_none()
                .whitespace_nowrap()
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(text!(strings, Localizable, "Pressing unknown").into_owned(), cx))
        });
        let label = text!(strings, Localizable, "Unlink").into_owned();
        let help: SharedString = text!(
            strings,
            Localizable,
            "Stop linking the release to these catalog records. The metadata stays as it is."
        )
        .into_owned()
        .into();
        let control = Control::new("release-editor-unlink", label.clone(), &self.unlink_focus)
            .enabled(self.editable);
        let words = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .whitespace_nowrap()
            .text_color(theme.accent())
            .when(!self.editable, |words| words.opacity(ThemeOpacity::OFF))
            .child(shown_text(label, cx));
        let unlink = self.commands.unlink.clone();
        let view = control.element(words, Role::Button, theme).help_tag(help, theme);
        let button = control.pressed_button(
            view,
            OnReturn::PassOn,
            move |window, cx| unlink(window, cx),
            cx,
        );
        let links = GpuiRecordLinks { records, theme, open: self.commands.open_web_page.clone() };
        div()
            .flex()
            .w_full()
            .items_center()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(links)
            .children(unknown)
            .child(div().flex_1().min_w(ThemeSpace::GROUP))
            .child(button)
    }
}

impl<S: PersonSources, H: ImageCore> Render for ReleaseEditorCard<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let bar = self.identify_bar(window, cx);
        let notices = self.notices(cx);
        let catalogs = self.catalogs_block(window, cx);
        let theme = self.theme.read(cx).theme();
        let measure = self.height.measure(cx);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ReleaseMetadataLayout::BLOCK_SPACING)
            .py(ThemeSpace::EDGE)
            .px(ThemeSpace::SECTION)
            .rounded(ThemeRadius::CARD)
            .bg(theme.surfaces().surface)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(bar)
            .children(notices)
            .child(self.header.clone())
            .children(catalogs)
            .child(measure.absolute().inset_0())
    }
}

fn album_picker<S: PersonSources, H: ImageCore>(
    setup: &ReleaseEditorSetup<S, H>,
    commands: &ReleaseEditorCommands,
    album: BridgeDraftAlbum,
    cx: &mut App,
) -> Entity<GpuiAlbumPicker> {
    let (services, stack) = (setup.albums.clone(), setup.fields.stack.clone());
    let pick = commands.pick_album.clone();
    cx.new(|cx| GpuiAlbumPicker::new(album, services, stack, pick, cx))
}

fn header_slots<H: ImageCore>(
    slots: &Entity<Slots<H>>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
) -> ReleaseIdentitySlots {
    let cover = {
        let (slots, strings, theme) = (slots.clone(), strings.clone(), theme.clone());
        Rc::new(move |window: &mut Window, cx: &mut App| {
            let theme = theme.read(cx).theme();
            let slots = slots.read(cx);
            let actions = slots
                .cover_commands
                .clone()
                .map(|commands| CoverWellActions { commands, enabled: slots.editable });
            let well = ReleaseCoverWell {
                id: "release-editor-cover".into(),
                cover: slots.cover.clone().map(ImageContent::from),
                actions,
                theme,
            };
            let images = slots.images.clone();
            strings.update(cx, |strings, cx| well.element(&images, strings, window, cx))
        })
    };
    let audio_facts = {
        let (slots, strings, theme) = (slots.clone(), strings, theme);
        Rc::new(move |_: &mut Window, cx: &mut App| {
            let source_audio = slots.read(cx).source_audio.clone()?;
            let theme = theme.read(cx).theme();
            let line = SourceAudioLine { id: "release-editor-audio".into(), source_audio, theme };
            Some(strings.update(cx, |strings, cx| line.element(strings, cx)))
        })
    };
    let album_row = {
        let slots = slots.clone();
        Rc::new(move |_: &mut Window, cx: &mut App| {
            slots.read(cx).picker.clone().map(IntoElement::into_any_element)
        })
    };
    ReleaseIdentitySlots { cover, audio_facts, album_row }
}

/// The question a Metadata command asks before it replaces values the person has. An import's
/// draft has nothing to go back to, so its answer is destructive there.
fn confirmation(
    command: ReleaseMetadataCommand,
    importing: bool,
    run: MetadataAction,
    strings: &Strings,
) -> AlertRequest {
    let (title, message) = match command {
        ReleaseMetadataCommand::ResetToFileMetadata => (
            text!(strings, Localizable, "Reset to file metadata?"),
            text!(
                strings,
                Localizable,
                "Replace metadata with what the files, sheets and folder say about the release. Tracks and audio assignments will remain unchanged."
            ),
        ),
        ReleaseMetadataCommand::ClearMetadata => (
            text!(strings, Localizable, "Clear metadata?"),
            text!(strings, Localizable, "The tracks and their audio files stay as they are."),
        ),
    };
    let role = if importing { AlertButtonRole::Destructive } else { AlertButtonRole::Action };
    AlertRequest::confirmation(
        title.into_owned().into(),
        Some(message.into_owned().into()),
        command.title(strings),
        role,
        strings,
        Rc::new(move |window, cx| run(command, window, cx)),
    )
}
