//! The sheet that edits one save format, drawn from the format's own live read. Each control
//! writes as the person changes it, and the sheet closes when the format no longer exists.

use std::{cell::RefCell, collections::HashMap, future::Future, rc::Rc};

use bae_gpui_bae_kit::unless_released::{UpdateUnlessClosed, UpdateUnlessReleased};
use bae_gpui_bae_kit::{
    bridge_save_codec_format, bridge_save_format_bitrates_kbps, bridge_save_format_groups,
    bridge_save_format_name,
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::warn_save_formats,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::ThemeSpace,
    BridgeError, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSaveFormat, BridgeSavePreset,
    BridgeSavePresetWrite, BridgeSaveQuality, HeldWhileWriting,
};
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription};
use bae_gpui_bae_kit_views::{
    control::Control, pop_up_entries, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind,
    ButtonSize, ButtonTone, EntitySheet, FailedReadNotice, GpuiButton, GpuiPopUpButton, GpuiRow,
    PopUpChoose, PopUpEntry, PopUpOption, WindowAction,
};
use bae_gpui_components::{
    BoxRow, FieldNote, FieldRowLabel, GpuiBox, GpuiFieldRow, GpuiSheet, GpuiSheetFooter,
    GpuiTextField, SheetLayout,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::{
    outputs::{OutputCalls, Outputs},
    serial_commands::SerialCommands,
    ui_store::UiStore,
};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, SharedString, Styled, Subscription, WeakEntity, Window,
    WindowId,
};

use crate::{
    row_pop_up::row_pop_up,
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

/// The width of the name row's label column.
const LABEL_WIDTH: f32 = 90.;

/// A codec's one quality setting, as a change of quality takes it.
fn quality_of(codec: &BridgeSaveCodec) -> BridgeSaveQuality {
    use BridgeSaveCodec::{Aac, Aiff, Flac, Mp3, OpusOgg, Wav};
    match *codec {
        Flac { bit_depth } | Wav { bit_depth } | Aiff { bit_depth } => {
            BridgeSaveQuality::BitDepth { bit_depth }
        }
        Mp3 { bitrate_kbps } | Aac { bitrate_kbps } | OpusOgg { bitrate_kbps } => {
            BridgeSaveQuality::BitrateKbps { bitrate_kbps }
        }
    }
}

/// Where the format's name stands between the field and core.
#[derive(Default)]
struct NameWrites {
    /// The name that was sent last, while core has not stored or refused it.
    sent: Option<SentName>,
    /// The name core last refused because another format has it.
    refused: Option<String>,
    /// Counts the names sent, so that an answer to an older one marks nothing.
    count: u64,
}

/// A name that was sent to core.
enum SentName {
    /// Its write has not returned, so it is not sent again.
    Unanswered(String),
    /// Its write failed, so Return, leaving the field, choosing a format and *Done* send it
    /// again.
    Failed(String),
}

/// What the sheet presents of its format's codec apart from the quality itself.
#[derive(Clone, Copy, PartialEq)]
struct PresentedFormat {
    format: BridgeSaveFormat,
    /// The quality row takes no choice. Core resets the quality when it writes a chosen format,
    /// so until that write returns the row shows the quality from before, and a pick from it would
    /// undo the format or be lost.
    holds_quality: bool,
}

impl PresentedFormat {
    /// What the sheet presents of the read's `codec` while no write of a format is unanswered.
    fn read(codec: &BridgeSaveCodec) -> Self {
        Self { format: bridge_save_codec_format(codec), holds_quality: false }
    }
}

/// The editor of each save format that has one, by the format's id, which the library's
/// Settings windows share. A format's unanswered writes keep its editor, so a sheet opened again
/// meanwhile shows what the person chose there, and its writes wait for those.
pub struct SavePresetEditors<C: OutputCalls>(EditorsById<C>);

type EditorsById<C> = Rc<RefCell<HashMap<String, WeakEntity<SavePresetEditor<C>>>>>;

impl<C: OutputCalls> Clone for SavePresetEditors<C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<C: OutputCalls> Default for SavePresetEditors<C> {
    fn default() -> Self {
        Self(Rc::default())
    }
}

pub(crate) struct SavePresetEditor<C: OutputCalls> {
    /// The parts of the window of the sheet opened last.
    parts: SettingsPaneParts,
    outputs: Entity<Outputs<C>>,
    /// The window the sheet is over.
    window: AnyWindowHandle,
    id: String,
    /// The format as the read last answered it, none before the first answer.
    preset: Option<BridgeSavePreset>,
    /// Why the read of the format failed.
    failed: Option<DisplayError>,
    read: ScreenSubscription,
    name: Entity<TextEditor>,
    names: NameWrites,
    /// Sends the sheet's writes of the format one at a time, in the order the person made them.
    writes: SerialCommands,
    /// The format chosen here, while its write has not returned. No read answers with the quality
    /// row held, so the sheet draws again when the last write returns, also when the read already
    /// has the format.
    chosen_format: Option<HeldWhileWriting<PresentedFormat>>,
    /// The quality chosen here, while its write has not returned.
    chosen_quality: Option<HeldWhileWriting<BridgeSaveQuality>>,
    sheet: Option<EntitySheet>,
    /// The subscriptions to the name field and to the words and colours of the sheet's window.
    followed: Vec<Subscription>,
    done: FocusHandle,
    format_focus: FocusHandle,
    quality_focus: FocusHandle,
}

impl<C: OutputCalls> SavePresetEditor<C> {
    /// Opens the sheet of the format with the id `id` over the window, on the editor that
    /// `editors` has of the format, or on a new one.
    pub(crate) fn present(
        editors: &SavePresetEditors<C>,
        id: String,
        parts: SettingsPaneParts,
        outputs: Entity<Outputs<C>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let kept = editors.0.borrow().get(&id).and_then(WeakEntity::upgrade);
        // The person can open a format they added from its row before core answers the add.
        if let Some(editor) = kept.as_ref().filter(|editor| editor.read(cx).is_over(window, cx)) {
            return editor.clone();
        }
        let label = text!(parts.strings.read(cx), Localizable, "Name").into_owned();
        let options = EditorOptions {
            id: "save-format-name".into(),
            label: label.into(),
            placeholder: SharedString::default(),
            input: InputKind::Text,
        };
        let text = kept.as_ref().map_or_else(String::new, |editor| editor.read(cx).latest_name());
        let name = BoxedField::editor(
            options,
            text,
            parts.strings.clone(),
            parts.theme.clone(),
            window,
            cx,
        );
        name.update(cx, |name, _| name.set_submit_handler());
        let presentations = parts.presentations.clone();
        let handle = window.window_handle();
        let editor = match kept {
            Some(editor) => {
                editor.update(cx, |editor, _| {
                    (editor.parts, editor.window, editor.name) = (parts, handle, name);
                });
                editor
            }
            None => {
                let editor = cx.new(|cx: &mut Context<Self>| {
                    let mut editor = Self {
                        parts,
                        outputs,
                        window: handle,
                        id: id.clone(),
                        preset: None,
                        failed: None,
                        read: ScreenSubscription::default(),
                        name,
                        names: NameWrites::default(),
                        writes: SerialCommands::default(),
                        chosen_format: None,
                        chosen_quality: None,
                        sheet: None,
                        followed: Vec::new(),
                        done: cx.focus_handle(),
                        format_focus: cx.focus_handle(),
                        quality_focus: cx.focus_handle(),
                    };
                    editor.follow(cx);
                    editor
                });
                editors.0.borrow_mut().insert(id, editor.downgrade());
                editor
            }
        };
        editor.update(cx, |editor, cx| editor.follow_window(window, cx));
        let focus = editor.read(cx).done.clone();
        let sheet =
            EntitySheet::open(&presentations, &editor, focus, Self::face, Self::close, window, cx);
        editor.update(cx, |editor, _| editor.sheet = Some(sheet));
        editor
    }

    /// Whether the editor's sheet is open over `window`.
    fn is_over(&self, window: &Window, cx: &App) -> bool {
        self.window == window.window_handle()
            && self.sheet.as_ref().is_some_and(|sheet| sheet.is_open(cx))
    }

    /// The name a new sheet's field starts with: the one core is writing, else the stored one,
    /// which is empty until the read answers.
    fn latest_name(&self) -> String {
        match (&self.names.sent, &self.preset) {
            (Some(SentName::Unanswered(name)), _) => name.clone(),
            (_, Some(preset)) => preset.name.clone(),
            (_, None) => String::new(),
        }
    }

    /// Follows the name field and the words and colours of the sheet's window.
    fn follow_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.followed = vec![
            cx.subscribe_in(&self.name, window, |editor, _, event: &EditorEvent, window, cx| {
                match event {
                    EditorEvent::Edited { .. } => cx.notify(),
                    EditorEvent::Submitted => editor.commit_name(window, cx),
                    EditorEvent::Blurred => editor.name_left(window, cx),
                    EditorEvent::Escaped => {}
                }
            }),
            // The field's text changes as the person types and as the read answers.
            cx.observe(&self.name, |editor, _, cx| editor.mark_name(cx)),
            cx.observe(&self.parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&self.parts.theme, |_, _, cx| cx.notify()),
        ];
    }

    /// Follows the live read of the format, which closes the sheet once the format is gone.
    fn follow(&mut self, cx: &mut Context<Self>) {
        self.failed = None;
        let source = self.outputs.read(cx).subscribe_save_preset(self.id.clone());
        let unanswered = self.parts.unanswered().clone();
        self.read.start_with_context(
            source,
            &unanswered,
            cx,
            |editor: &mut Self, answer, cx| editor.answered(answer, cx),
            |_| {},
            |error| warn_save_formats(&format!("Cancel a read of a format: {error:?}")),
        );
    }

    fn answered(
        &mut self,
        answer: Result<Option<BridgeSavePreset>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(Some(preset)) => {
                // The field keeps what the person typed while a name is being written, and
                // while it shows a name that core refused or could not store: a change of
                // codec renames a format whose stored name is still the default.
                let keeps_typed = matches!(self.names.sent, Some(SentName::Unanswered(_)))
                    || self.name_refused(cx)
                    || self.name_failed_to_store(cx);
                if !keeps_typed
                    && self.preset.as_ref().map(|shown| &shown.name) != Some(&preset.name)
                {
                    self.show_name(preset.name.clone(), cx);
                }
                self.preset = Some(preset);
            }
            Ok(None) => {
                // The stack is updated outside a read's answer, which holds this view.
                let editor = cx.entity().downgrade();
                let window = self.window;
                cx.defer(move |cx| {
                    window.update_unless_closed(cx, |window, cx| {
                        editor.update_unless_released(cx, |editor, cx| editor.withdraw(window, cx));
                    });
                });
            }
            Err(error) => {
                (self.parts.report)("Read a save format", &error, cx);
                self.failed = error.display_error(self.parts.strings.read(cx));
            }
        }
        Delivery::Changed
    }

    /// Puts the stored name in the name field.
    fn show_name(&self, name: String, cx: &mut Context<Self>) {
        let (field, window) = (self.name.clone(), self.window);
        cx.defer(move |cx| {
            window.update_unless_closed(cx, |window, cx| {
                field.update(cx, |field, cx| field.set_text(name, window, cx))
            });
        });
    }

    /// Writes the typed name as the focus leaves the field, except a name whose write failed
    /// while an alert takes the focus: the alert that reports the failure would send it again.
    fn name_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.name_failed_to_store(cx) && self.parts.presentations.read(cx).alert_is_open() {
            return;
        }
        self.commit_name(window, cx);
    }

    /// Writes the typed name, unless it is blank, core has refused it, or it is the name core is
    /// writing or, with no write unanswered, the name core has.
    fn commit_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(preset) = &self.preset else { return };
        let name = self.name.read(cx).text().to_owned();
        let latest = match &self.names.sent {
            Some(SentName::Unanswered(sent)) => sent,
            Some(SentName::Failed(_)) | None => &preset.name,
        };
        if !self.name_is_usable(cx) || name == *latest {
            return;
        }
        self.names.sent = Some(SentName::Unanswered(name.clone()));
        self.names.count += 1;
        let count = self.names.count;
        let typed = name.clone();
        let write = self.in_turn(
            move |editor, cx| editor.outputs.read(cx).rename_save_preset(editor.id.clone(), typed),
            cx,
        );
        let mut sent = self.parts.command();
        let (report, ui, strings) =
            (self.parts.report.clone(), self.parts.ui.clone(), self.parts.strings.clone());
        let window = window.window_handle().window_id();
        cx.spawn(async move |editor, cx| {
            match sent.run(write).await {
                Ok(written) => {
                    let taken = written == BridgeSavePresetWrite::NameTaken;
                    // A sheet that has closed shows the refusal in the window's alert.
                    let marked = editor
                        .update(cx, |editor, cx| editor.name_answered(name, taken, count, cx))
                        .unwrap_or(false);
                    if taken && !marked {
                        cx.update(|cx| {
                            let line = name_taken_line(strings.read(cx));
                            show_refused_name(&ui, window, line, cx);
                        });
                    }
                }
                Err(error) => {
                    // The failure is marked before the alert takes the focus from the field.
                    editor.update_unless_released(cx, |editor, _| editor.name_failed(name, count));
                    cx.update(|cx| report("Rename a save format", &error, cx));
                }
            }
            drop(sent);
        })
        .detach();
        cx.notify();
    }

    /// Sends the write that `write` builds once the format's writes before it have returned, so
    /// that core ends with what the person did last. The answer keeps the editor until the write
    /// returns, so the write also runs once the sheet or its window has closed, and a sheet of
    /// the format opened meanwhile uses this editor.
    fn in_turn<T: 'static, E: 'static, W>(
        &self,
        write: impl FnOnce(&Self, &App) -> W + 'static,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = Result<T, E>> + 'static
    where
        W: Future<Output = Result<T, E>> + 'static,
    {
        let editor = cx.entity();
        let kept = editor.clone();
        let answer = self.writes.push_answering(move |cx| write(editor.read(cx), cx), cx);
        async move {
            let answered = answer.await;
            drop(kept);
            answered
        }
    }

    /// Takes core's answer to the name numbered `count`, and answers whether the sheet shows
    /// what it says.
    fn name_answered(
        &mut self,
        name: String,
        taken: bool,
        count: u64,
        cx: &mut Context<Self>,
    ) -> bool {
        // A newer name has the field.
        if count != self.names.count {
            return true;
        }
        self.names.sent = None;
        if !self.sheet.as_ref().is_some_and(|sheet| sheet.is_open(cx)) {
            return false;
        }
        let refused = taken.then_some(name);
        if self.names.refused != refused {
            self.names.refused = refused;
            self.mark_name(cx);
            cx.notify();
        }
        true
    }

    /// Takes the failure of the write of `name`, numbered `count`, which the field keeps.
    fn name_failed(&mut self, name: String, count: u64) {
        // A newer name has the field.
        if count == self.names.count {
            self.names.sent = Some(SentName::Failed(name));
        }
    }

    /// The format as the read last answered it, which a write changes.
    fn read_preset(&self) -> &BridgeSavePreset {
        self.preset.as_ref().expect("the format is written once it has been read")
    }

    fn choose_format(
        &mut self,
        format: BridgeSaveFormat,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(preset) = &self.preset else { return };
        // Picking the chosen line changes nothing, and core would reset the quality.
        if format == self.presented_format(preset).format {
            return;
        }
        // A name whose write failed is sent again, ahead of the change of codec.
        self.commit_name(window, cx);
        let setting = SettingWrite {
            held: |editor: &mut Self| &mut editor.chosen_format,
            stored: |editor: &Self, _| PresentedFormat::read(&editor.read_preset().codec),
        };
        let write = self.in_turn(
            move |editor, cx| {
                let strings = editor.parts.strings.read(cx);
                editor.outputs.read(cx).change_save_preset_format(
                    editor.id.clone(),
                    format,
                    strings,
                )
            },
            cx,
        );
        let parts = self.parts.clone();
        let chosen = PresentedFormat { format, holds_quality: true };
        setting.save(self, chosen, "Change a save format", write, &parts, cx);
    }

    /// The quality that the row of `codec` shows: the one chosen here while its write runs and
    /// `codec` takes it, else the codec's own. A read that fails leaves the sheet with the codec
    /// from before a change, so the person can choose from that codec's list a quality that the
    /// codec of a later read does not take.
    fn presented_quality(&self, codec: &BridgeSaveCodec) -> BridgeSaveQuality {
        let own = quality_of(codec);
        let chosen = held_or(&self.chosen_quality, own);
        let rates = bridge_save_format_bitrates_kbps(bridge_save_codec_format(codec));
        let taken = match (chosen, rates) {
            (BridgeSaveQuality::BitDepth { .. }, None) => true,
            (BridgeSaveQuality::BitrateKbps { bitrate_kbps }, Some(rates)) => {
                rates.contains(&bitrate_kbps)
            }
            (BridgeSaveQuality::BitDepth { .. }, Some(_))
            | (BridgeSaveQuality::BitrateKbps { .. }, None) => false,
        };
        if taken {
            chosen
        } else {
            own
        }
    }

    fn choose_quality(&mut self, quality: BridgeSaveQuality, cx: &mut Context<Self>) {
        let Some(preset) = &self.preset else { return };
        if quality == self.presented_quality(&preset.codec) {
            return;
        }
        let setting = SettingWrite {
            held: |editor: &mut Self| &mut editor.chosen_quality,
            stored: |editor: &Self, _| quality_of(&editor.read_preset().codec),
        };
        let write = self.in_turn(
            move |editor, cx| {
                editor.outputs.read(cx).change_save_preset_quality(editor.id.clone(), quality)
            },
            cx,
        );
        let parts = self.parts.clone();
        setting.save(self, quality, "Change a save format", write, &parts, cx);
    }

    /// Writes a typed name and closes the sheet, as *Done* and Escape do and as leaving the pane
    /// does.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // An editor whose sheet has closed lives on while its writes run, with nothing to close.
        if self.sheet.is_none() {
            return;
        }
        self.commit_name(window, cx);
        self.withdraw(window, cx);
    }

    fn withdraw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = self.sheet.take() {
            sheet.withdraw(window, cx);
        }
    }

    /// Whether the field has a name that core may be sent and *Done* may close the sheet on: not
    /// blank, and not one core has refused.
    fn name_is_usable(&self, cx: &App) -> bool {
        let name = self.name.read(cx).text();
        !name.trim().is_empty() && !self.name_refused(cx)
    }

    fn presented_format(&self, preset: &BridgeSavePreset) -> PresentedFormat {
        held_or(&self.chosen_format, PresentedFormat::read(&preset.codec))
    }

    fn format_row(&self, preset: &BridgeSavePreset, editor: &Entity<Self>, cx: &App) -> BoxRow {
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let format = self.presented_format(preset).format;
        let target = editor.downgrade();
        let choose: PopUpChoose<BridgeSaveFormat> = Rc::new(move |&format, window, cx| {
            // A closed sheet has no format to change.
            target
                .update_unless_released(cx, |editor, cx| editor.choose_format(format, window, cx));
        });
        let label: SharedString = text!(strings, Localizable, "Format").into_owned().into();
        let mut row = GpuiRow::new(label.clone());
        // Its lines fall into core's groups, which a settings row's pop-up has no dividers for.
        let pop_up = GpuiPopUpButton {
            control: Control::new("save-format-format", label, &self.format_focus),
            value: bridge_save_format_name(format).into(),
            entries: Rc::new(move |_| pop_up_entries(format_choices(), &format, choose.clone())),
            native: false,
            width: None,
            stack: self.parts.presentations.clone(),
            theme,
        };
        row.controls.push(pop_up.into_any_element());
        BoxRow::Row(Box::new(row))
    }

    fn quality_row(&self, preset: &BridgeSavePreset, editor: &Entity<Self>, cx: &App) -> BoxRow {
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let waits = self.presented_format(preset).holds_quality;
        let target = editor.downgrade();
        let choose = move |quality: BridgeSaveQuality, cx: &mut App| {
            // A closed sheet has no format to change.
            target.update_unless_released(cx, |editor, cx| editor.choose_quality(quality, cx));
        };
        let (label, control): (SharedString, _) = match self.presented_quality(&preset.codec) {
            BridgeSaveQuality::BitDepth { bit_depth: depth } => {
                let label: SharedString =
                    text!(strings, Localizable, "Bit depth").into_owned().into();
                let titles = [BridgeSaveBitDepth::SameAsSource, BridgeSaveBitDepth::Bits16]
                    .map(|depth| (depth, bit_depth_title(depth, strings)));
                let choose: PopUpChoose<BridgeSaveBitDepth> = Rc::new(move |&bit_depth, _, cx| {
                    choose(BridgeSaveQuality::BitDepth { bit_depth }, cx)
                });
                let control = row_pop_up(
                    Control::new("save-format-bit-depth", label.clone(), &self.quality_focus)
                        .held(waits),
                    titles.into(),
                    depth,
                    choose,
                    self.parts.presentations.clone(),
                    theme,
                );
                (label, control)
            }
            BridgeSaveQuality::BitrateKbps { bitrate_kbps: kbps } => {
                let label: SharedString =
                    text!(strings, Localizable, "Bitrate").into_owned().into();
                let accepted =
                    bridge_save_format_bitrates_kbps(bridge_save_codec_format(&preset.codec))
                        .expect("a lossy format lists its bitrates");
                let titles = accepted
                    .into_iter()
                    .map(|kbps| (kbps, bitrate_title(kbps, strings)))
                    .collect::<Vec<_>>();
                let choose: PopUpChoose<u32> = Rc::new(move |&bitrate_kbps, _, cx| {
                    choose(BridgeSaveQuality::BitrateKbps { bitrate_kbps }, cx)
                });
                let control = row_pop_up(
                    Control::new("save-format-bitrate", label.clone(), &self.quality_focus)
                        .held(waits),
                    titles,
                    kbps,
                    choose,
                    self.parts.presentations.clone(),
                    theme,
                );
                (label, control)
            }
        };
        let mut row = GpuiRow::new(label);
        row.controls.push(control);
        BoxRow::Row(Box::new(row))
    }

    /// Whether core has refused the name that the field shows.
    fn name_refused(&self, cx: &App) -> bool {
        self.names.refused.as_deref() == Some(self.name.read(cx).text())
    }

    /// Whether the write of the name that the field shows failed.
    fn name_failed_to_store(&self, cx: &App) -> bool {
        let typed = self.name.read(cx).text();
        matches!(&self.names.sent, Some(SentName::Failed(name)) if name == typed)
    }

    fn mark_name(&self, cx: &mut Context<Self>) {
        let refused = self.name_refused(cx);
        self.name.update(cx, |name, cx| name.set_invalid(refused, cx));
    }

    fn name_row(&self, cx: &App) -> BoxRow {
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let direction = TextDirection::translated(strings);
        let field = GpuiTextField {
            label: None,
            editor: self.name.clone(),
            note: self.name_refused(cx).then(|| FieldNote::Error(name_taken_line(strings).into())),
        }
        .element(None, direction, theme, cx);
        let label: SharedString = text!(strings, Localizable, "Name").into_owned().into();
        let label = FieldRowLabel::Shown { text: label, width: px(LABEL_WIDTH) };
        let row = GpuiFieldRow { label, field, after: None }.element(direction, theme, cx);
        BoxRow::Control(row.into_any_element())
    }

    fn face(&self, editor: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let target = editor.downgrade();
        let done = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new(
                    "save-format-done",
                    text!(strings, Localizable, "Done").into_owned(),
                    &self.done,
                )
                .enabled(self.preset.is_some() && self.name_is_usable(cx)),
                theme,
                ButtonAction::Default,
                move |window, cx| {
                    // A released sheet has closed.
                    target.update_unless_released(cx, |editor, cx| editor.close(window, cx));
                },
                cx,
            );
        GpuiSheet {
            width: px(480.),
            layout: SheetLayout::Content(None),
            content: editor.clone().into_any_element(),
            footer: Some(
                GpuiSheetFooter { leading: Vec::new(), trailing: vec![done.into_any_element()] }
                    .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}

/// The controls of the sheet, as one view so that a failed read's notice can keep its state.
impl<C: OutputCalls> Render for SavePresetEditor<C> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let editor = cx.entity();
        let mut rows = Vec::new();
        if let Some(preset) = &self.preset {
            rows.push(self.name_row(cx));
            rows.push(self.format_row(preset, &editor, cx));
            rows.push(self.quality_row(preset, &editor, cx));
        }
        if let Some(error) = self.failed.clone() {
            let target = editor.downgrade();
            rows.push(BoxRow::Notice(
                FailedReadNotice {
                    id: "save-format-read-failed",
                    error,
                    retry: Rc::new(move |_, cx| {
                        target.update_unless_released(cx, |editor, cx| editor.follow(cx));
                    }),
                }
                .element(
                    &self.parts.presentations,
                    &self.parts.strings,
                    theme,
                    window,
                    cx,
                ),
            ));
        }
        let strings = self.parts.strings.read(cx);
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .child(GpuiBox { rows, empty: None }.element(theme, strings, window, cx))
    }
}

/// The pop-up's lines for the formats, in core's order and groups.
fn format_choices() -> Vec<PopUpEntry<BridgeSaveFormat>> {
    let mut entries = Vec::new();
    for (group, formats) in bridge_save_format_groups().into_iter().enumerate() {
        if group > 0 {
            entries.push(PopUpEntry::Divider);
        }
        entries.extend(formats.into_iter().map(|format| {
            PopUpEntry::Option(PopUpOption {
                title: bridge_save_format_name(format).into(),
                value: format,
                detail: None,
            })
        }));
    }
    entries
}

fn bit_depth_title(depth: BridgeSaveBitDepth, strings: &Strings) -> SharedString {
    match depth {
        BridgeSaveBitDepth::SameAsSource => text!(strings, Localizable, "Same as source"),
        BridgeSaveBitDepth::Bits16 => text!(strings, Localizable, "16-bit"),
    }
    .into_owned()
    .into()
}

fn bitrate_title(kbps: u32, strings: &Strings) -> SharedString {
    text!(strings, Localizable, "%lld kbps", i64::from(kbps)).into_owned().into()
}

/// Why the name field is refused.
fn name_taken_line(strings: &Strings) -> String {
    text!(strings, Localizable, "Another format has this name.").into_owned()
}

/// Shows in the window's alert why a name was refused, where no field can say so.
fn show_refused_name(ui: &Entity<UiStore>, window: WindowId, line: String, cx: &mut App) {
    let error = DisplayError::new(line);
    ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
}
