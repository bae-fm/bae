//! The Save as pane: the formats, the names and the extras, each written through `Outputs` and
//! read back from config.

use std::{future::Future, pin::Pin, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, text, text_direction::TextDirection, theme::GpuiTheme, BridgeError,
    BridgeSaveExtras, BridgeSaveFilenamePiece, BridgeSaveFolderPiece, BridgeSaveNameNote,
    BridgeSavePreset, BridgeSavePresetWrite, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, view_work_counter::ViewWorkCounter, AlertAnswer,
    AlertButtonRole, AlertRequest, ButtonAction, GpuiButton, GpuiMenuItem, GpuiRow, GpuiSection,
    MenuEntry, RowPress, RowPressKind,
};
use bae_gpui_components::{
    BoxRow, FileNameAdd, GpuiBox, GpuiFileNameField, GpuiMoreMenu, GpuiSheetFooter, MoreMenuLook,
    SaveNameField,
};
use bae_gpui_services::outputs::{OutputCalls, Outputs};
use gpui::{
    AnyView, App, AppContext, Context, ElementId, Entity, FocusHandle, IntoElement, Render,
    SharedString, Subscription, WeakEntity, Window,
};

use crate::{
    name_pieces::{self, NamePiece},
    pane_column::pane_column,
    save_preset_editor::{named_taken_line, SavePresetEditor},
    setting_toggle_row::SettingToggleRow,
    settings_pane_parts::SettingsPaneParts,
};

/// One of the switches that say what bae adds to saved files.
#[derive(Clone, Copy)]
enum Extra {
    EmbedCover,
    CoverFile,
    LoudnessTags,
}

impl Extra {
    fn stored(self, extras: &BridgeSaveExtras) -> bool {
        match self {
            Self::EmbedCover => extras.embed_cover,
            Self::CoverFile => extras.cover_file,
            Self::LoudnessTags => extras.loudness_tags,
        }
    }
}

/// The write of one of the name patterns.
type SavePattern<C, P> = fn(&Outputs<C>, Vec<P>) -> PatternWrite;

type PatternWrite = Pin<Box<dyn Future<Output = Result<(), BridgeError>>>>;

pub(crate) struct GpuiSettingsSaveAs<C: OutputCalls> {
    file_name: Entity<SaveNameField>,
    folder_name: Entity<SaveNameField>,
    parts: SettingsPaneParts,
    store: ConfigStore,
    outputs: Entity<Outputs<C>>,
    /// The switches' positions while their writes have not returned.
    extras: [Option<HeldWhileWriting<bool>>; 3],
    add: FocusHandle,
    /// The sheet of the format being edited, which the window's stack keeps.
    editor: Option<WeakEntity<SavePresetEditor<C>>>,
    _subscriptions: [Subscription; 7],
}

impl<C: OutputCalls> GpuiSettingsSaveAs<C> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        store: ConfigStore,
        outputs: Entity<Outputs<C>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let file_name = name_field(
            "save-name-file",
            &store.filename_pattern().read(cx).pieces.clone(),
            |outputs: &Outputs<C>, pieces| Box::pin(outputs.set_filename_pieces(pieces)),
            (&parts, &outputs),
            window,
            cx,
        );
        let folder_name = name_field(
            "save-name-folder",
            &store.folder_pattern().read(cx).pieces.clone(),
            |outputs: &Outputs<C>, pieces| Box::pin(outputs.set_folder_pieces(pieces)),
            (&parts, &outputs),
            window,
            cx,
        );
        let subscriptions = [
            cx.observe_in(&parts.strings, window, |pane: &mut Self, _, _, cx| {
                pane.word_names(cx);
                cx.notify();
            }),
            cx.observe_in(store.filename_pattern(), window, |pane: &mut Self, _, window, cx| {
                pane.show_names(window, cx)
            }),
            cx.observe_in(store.folder_pattern(), window, |pane: &mut Self, _, window, cx| {
                pane.show_names(window, cx)
            }),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe(store.save_presets(), |_, _, cx| cx.notify()),
            cx.observe(store.can_delete_save_preset(), |_, _, cx| cx.notify()),
        ];
        // A pane that is left takes its sheet with it, and the sheet still writes what was typed.
        cx.on_release_in(window, |pane, window, cx| {
            if let Some(editor) = pane.editor.take().and_then(|editor| editor.upgrade()) {
                editor.update(cx, |editor, cx| editor.close(window, cx));
            }
        })
        .detach();
        let mut pane = Self {
            file_name,
            folder_name,
            parts,
            store,
            outputs,
            extras: Default::default(),
            add: cx.focus_handle(),
            editor: None,
            _subscriptions: subscriptions,
        };
        pane.word_names(cx);
        pane.show_names(window, cx);
        pane
    }

    /// Gives the name fields their names and their chips' words.
    fn word_names(&mut self, cx: &mut Context<Self>) {
        let strings = self.parts.strings.read(cx);
        let file = text!(strings, Localizable, "File name").into_owned().into();
        let file_chips = name_pieces::chips::<BridgeSaveFilenamePiece>(strings);
        let folder = text!(strings, Localizable, "Folder name").into_owned().into();
        let folder_chips = name_pieces::chips::<BridgeSaveFolderPiece>(strings);
        self.file_name.update(cx, |field, cx| field.set_words(file, file_chips, cx));
        self.folder_name.update(cx, |field, cx| field.set_words(folder, folder_chips, cx));
    }

    /// Hands the name fields the stored patterns and marks the ones that can't make a name.
    fn show_names(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let file = self.store.filename_pattern().read(cx);
        let folder = self.store.folder_pattern().read(cx);
        let shown = [
            (
                self.file_name.clone(),
                name_pieces::field_pieces(&file.pieces),
                matches!(file.note, BridgeSaveNameNote::Invalid { .. }),
            ),
            (
                self.folder_name.clone(),
                name_pieces::field_pieces(&folder.pieces),
                matches!(folder.note, BridgeSaveNameNote::Invalid { .. }),
            ),
        ];
        for (field, pieces, invalid) in shown {
            field.update(cx, |field, cx| {
                field.update_stored(pieces, window, cx);
                field.editor().update(cx, |editor, cx| editor.set_invalid(invalid, cx));
            });
        }
        cx.notify();
    }

    fn edit(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let editor =
            SavePresetEditor::present(id, self.parts.clone(), self.outputs.clone(), window, cx);
        self.editor = Some(editor.downgrade());
    }

    /// Adds the format that core makes, and opens its sheet once core has saved it.
    fn add_format(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let presets = self.store.save_presets().read(cx).clone();
        let preset =
            match self.outputs.read(cx).new_save_preset(presets, self.parts.strings.read(cx)) {
                Ok(preset) => preset,
                Err(error) => return (self.parts.report)("Make a save format", &error, cx),
            };
        let (id, name) = (preset.id.clone(), preset.name.clone());
        let write = self.outputs.update(cx, |outputs, cx| outputs.add_save_preset(preset, cx));
        let mut sent = self.parts.command();
        let (report, ui, strings) =
            (self.parts.report.clone(), self.parts.ui.clone(), self.parts.strings.clone());
        let window_handle = window.window_handle();
        cx.spawn(async move |pane, cx| {
            match sent.run(write).await {
                // A closed window or pane has nothing to open the sheet over.
                Ok(BridgeSavePresetWrite::Saved) => {
                    drop(window_handle.update(cx, |_, window, cx| {
                        pane.update(cx, |pane, cx| pane.edit(id, window, cx))
                    }))
                }
                Ok(BridgeSavePresetWrite::NameTaken) => cx.update(|cx| {
                    let line = named_taken_line(strings.read(cx), &name);
                    let window = window_handle.window_id();
                    let error = DisplayError::new(line);
                    ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
                }),
                Err(error) => cx.update(|cx| report("Add a save format", &error, cx)),
            }
            drop(sent);
        })
        .detach();
    }

    /// Asks before the format `preset` is deleted.
    fn ask_to_delete(
        &mut self,
        preset: &BridgeSavePreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Delete the %@ format?", preset.name.as_str());
        let delete = text!(strings, Localizable, "Delete").into_owned().into();
        let cancel = text!(strings, Localizable, "Cancel").into_owned().into();
        let title: SharedString = title.into_owned().into();
        let pane = cx.weak_entity();
        let id = preset.id.clone();
        let request = AlertRequest {
            title,
            message: None,
            details: None,
            suppression: None,
            answers: vec![
                AlertAnswer {
                    label: delete,
                    role: AlertButtonRole::Destructive,
                    choose: Rc::new(move |_, cx| {
                        let id = id.clone();
                        // A pane that was left deletes nothing.
                        drop(pane.update(cx, |pane, cx| pane.delete(id, cx)));
                    }),
                },
                AlertAnswer {
                    label: cancel,
                    role: AlertButtonRole::Cancel,
                    choose: Rc::new(|_, _| ()),
                },
            ],
            states_failure: false,
            scrim: true,
        };
        self.parts.presentations.update(cx, |presentations, cx| {
            presentations.open_alert(request, window, cx);
        });
    }

    fn delete(&mut self, id: String, cx: &mut Context<Self>) {
        let write = self.outputs.read(cx).delete_save_preset(id);
        self.send("Delete a save format", write, cx);
    }

    /// Sends core a write whose only answer to show is its failure.
    fn send(
        &self,
        operation: &'static str,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        cx: &mut Context<Self>,
    ) {
        let mut sent = self.parts.command();
        let report = self.parts.report.clone();
        cx.spawn(async move |_, cx| {
            if let Err(error) = sent.run(write).await {
                cx.update(|cx| report(operation, &error, cx));
            }
            drop(sent);
        })
        .detach();
    }

    fn set_extra(&mut self, extra: Extra, on: bool, cx: &mut Context<Self>) {
        let held = &mut self.extras[extra as usize];
        HeldWhileWriting::start(held, on);
        let outputs = self.outputs.read(cx);
        let write: std::pin::Pin<Box<dyn Future<Output = Result<(), BridgeError>>>> = match extra {
            Extra::EmbedCover => Box::pin(outputs.set_save_embed_cover(on)),
            Extra::CoverFile => Box::pin(outputs.set_save_cover_file(on)),
            Extra::LoudnessTags => Box::pin(outputs.set_save_loudness_tags(on)),
        };
        let mut sent = self.parts.command();
        let report = self.parts.report.clone();
        cx.spawn(async move |pane, cx| {
            if let Err(error) = sent.run(write).await {
                cx.update(|cx| report("Save an extra of saved files", &error, cx));
            }
            // A closed pane has no switch left to release.
            drop(pane.update(cx, |pane, cx| {
                let held = &mut pane.extras[extra as usize];
                let chosen = held.as_ref().map(|held| *held.value());
                // The switch already shows a choice that the read has answered.
                if HeldWhileWriting::end(held)
                    && chosen != Some(extra.stored(&pane.parts.config.read(cx).save_extras))
                {
                    cx.notify();
                }
            }));
            drop(sent);
        })
        .detach();
        cx.notify();
    }

    fn format_row(
        &self,
        preset: &BridgeSavePreset,
        can_delete: bool,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> BoxRow {
        let row_id = ElementId::Name(format!("save-format-{}", preset.id).into());
        let focus = kept_focus((row_id.clone(), "press"), window, cx);
        let menu_focus = kept_focus((row_id.clone(), "menu"), window, cx);
        let strings = self.parts.strings.read(cx);
        let options: SharedString = text!(strings, Localizable, "More").into_owned().into();
        let edit_title: SharedString = text!(strings, Localizable, "Edit…").into_owned().into();
        let delete_title: SharedString = text!(strings, Localizable, "Delete…").into_owned().into();
        let pane = cx.weak_entity();
        let id = preset.id.clone();
        let edit = {
            let (pane, id) = (pane.clone(), id.clone());
            move |window: &mut Window, cx: &mut gpui::App| {
                // A pane that was left edits nothing.
                drop(pane.update(cx, |pane, cx| pane.edit(id.clone(), window, cx)));
            }
        };
        let preset_to_delete = preset.clone();
        let entries = {
            let edit = edit.clone();
            Rc::new(move |_: &mut gpui::App| {
                let (pane, preset) = (pane.clone(), preset_to_delete.clone());
                let edit = edit.clone();
                vec![
                    MenuEntry::Item(GpuiMenuItem::new(edit_title.clone(), move |window, cx| {
                        edit(window, cx)
                    })),
                    MenuEntry::Item(
                        GpuiMenuItem::new(delete_title.clone(), move |window, cx| {
                            // A pane that was left deletes nothing.
                            drop(
                                pane.update(cx, |pane, cx| pane.ask_to_delete(&preset, window, cx)),
                            );
                        })
                        .enabled(can_delete),
                    ),
                ]
            })
        };
        let menu = GpuiMoreMenu {
            control: Control::new(
                ElementId::Name(format!("save-format-more-{}", preset.id).into()),
                options,
                &menu_focus,
            ),
            look: MoreMenuLook::Plain,
            concealed: false,
            entries,
            stack: self.parts.presentations.clone(),
            theme,
        };
        let mut row = GpuiRow::new(preset.name.clone());
        row.press = Some(RowPress {
            kind: RowPressKind::Label { shows_chevron: false },
            id: row_id,
            focus,
            perform: Rc::new(edit),
        });
        row.controls.push(menu.into_any_element());
        BoxRow::Row(Box::new(row))
    }

    /// One name pattern's field with its preview and the values it can add.
    #[expect(clippy::too_many_arguments, reason = "each is one part of the field")]
    fn name_row<P: NamePiece>(
        &self,
        id: &'static str,
        label: SharedString,
        field: &Entity<SaveNameField>,
        note: &BridgeSaveNameNote,
        add_values: Option<&[P::NameValue]>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> BoxRow {
        let values: Vec<_> = add_values.into_iter().flatten().copied().collect();
        let strings = self.parts.strings.read(cx);
        let note = name_pieces::note_words(note, strings);
        let add: Vec<_> = values
            .into_iter()
            .map(|value| {
                let chip = P::chip(value, strings);
                (chip, name_pieces::chip_index::<P>(value))
            })
            .collect();
        let add = add
            .into_iter()
            .map(|(chip, index)| {
                let key = ElementId::Name(format!("{id}-add-{}", chip.kind).into());
                let focus = kept_focus(key.clone(), window, cx);
                let field = field.downgrade();
                FileNameAdd {
                    control: Control::new(key, chip.name, &focus),
                    add: Rc::new(move |window: &mut Window, cx: &mut App| {
                        // A pane that was left adds nothing.
                        drop(field.update(cx, |field, cx| field.add(index, window, cx)));
                    }),
                }
            })
            .collect();
        let strings = self.parts.strings.read(cx);
        let field = AnyView::from(field.clone()).into_any_element();
        BoxRow::Control(
            GpuiFileNameField { id, label, field, note, add }.element(theme, strings, cx),
        )
    }

    fn names(&self, theme: GpuiTheme, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Names").into_owned().into();
        let file_label = text!(strings, Localizable, "File name").into_owned().into();
        let folder_label = text!(strings, Localizable, "Folder name").into_owned().into();
        let file = self.store.filename_pattern().read(cx).clone();
        let folder = self.store.folder_pattern().read(cx).clone();
        let file = self.name_row::<BridgeSaveFilenamePiece>(
            "save-name-file",
            file_label,
            &self.file_name,
            &file.note,
            file.add_values.as_deref(),
            theme,
            window,
            cx,
        );
        let folder = self.name_row::<BridgeSaveFolderPiece>(
            "save-name-folder",
            folder_label,
            &self.folder_name,
            &folder.note,
            folder.add_values.as_deref(),
            theme,
            window,
            cx,
        );
        let strings = self.parts.strings.read(cx);
        let rows =
            GpuiBox { rows: vec![file, folder], empty: None }.element(theme, strings, window, cx);
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: rows.into_any_element(),
            footer: None,
        }
    }

    fn formats(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let presets = self.store.save_presets().read(cx).clone();
        let can_delete = *self.store.can_delete_save_preset().read(cx);
        let rows = presets
            .iter()
            .map(|preset| self.format_row(preset, can_delete, theme, window, cx))
            .collect();
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Formats").into_owned().into();
        let add: SharedString = text!(strings, Localizable, "Add format…").into_owned().into();
        let rows = GpuiBox { rows, empty: None }.element(theme, strings, window, cx);
        let pane = cx.weak_entity();
        let add = GpuiButton::default().element(
            Control::new("save-format-add", add, &self.add),
            theme,
            ButtonAction::Press,
            move |window, cx| {
                // A pane that was left adds nothing.
                drop(pane.update(cx, |pane, cx| pane.add_format(window, cx)));
            },
            cx,
        );
        let footer =
            GpuiSheetFooter { leading: Vec::new(), trailing: vec![add.into_any_element()] };
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: rows.into_any_element(),
            footer: Some(footer.into_any_element()),
        }
    }

    fn extras(&self, theme: GpuiTheme, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let extras = self.parts.config.read(cx).save_extras.clone();
        let switches = [
            (
                Extra::EmbedCover,
                "save-embed-cover",
                text!(strings, Localizable, "Embed cover art").into_owned(),
                None,
                Extra::EmbedCover.stored(&extras),
            ),
            (
                Extra::CoverFile,
                "save-cover-file",
                text!(strings, Localizable, "Cover image in the folder").into_owned(),
                Some(text!(strings, Core, "ui.gpui.settings.save_as.cover_file_note").into_owned()),
                Extra::CoverFile.stored(&extras),
            ),
            (
                Extra::LoudnessTags,
                "save-loudness-tags",
                text!(strings, Localizable, "Loudness tags").into_owned(),
                Some(text!(strings, Core, "ui.gpui.settings.save_as.loudness_note").into_owned()),
                Extra::LoudnessTags.stored(&extras),
            ),
        ];
        let rows = switches.map(|(extra, id, title, note, stored)| {
            let focus = kept_focus(id, window, cx);
            let on = self.extras[extra as usize].as_ref().map_or(stored, |held| *held.value());
            let pane = cx.weak_entity();
            let row = SettingToggleRow {
                control: Control::new(id, title, &focus),
                note: note.map(Into::into),
                info: None,
                on,
            }
            .row(
                move |on, _, cx| {
                    // A pane that was left switches nothing.
                    drop(pane.update(cx, |pane, cx| pane.set_extra(extra, on, cx)));
                },
                direction,
                theme,
                cx,
            );
            BoxRow::Row(Box::new(row))
        });
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Extras").into_owned().into();
        let rows = GpuiBox { rows: rows.into(), empty: None }.element(theme, strings, window, cx);
        GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: rows.into_any_element(),
            footer: None,
        }
    }
}

impl<C: OutputCalls> Render for GpuiSettingsSaveAs<C> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let formats = self.formats(theme, window, cx);
        let names = self.names(theme, window, cx);
        let extras = self.extras(theme, window, cx);
        pane_column("settings-pane-save-as", vec![formats, names, extras], theme, cx)
    }
}

/// A name pattern's field, which writes its pieces with `save` and reports a failure.
fn name_field<C: OutputCalls, P: NamePiece>(
    id: &'static str,
    stored: &[P],
    save: SavePattern<C, P>,
    (parts, outputs): (&SettingsPaneParts, &Entity<Outputs<C>>),
    window: &mut Window,
    cx: &mut Context<GpuiSettingsSaveAs<C>>,
) -> Entity<SaveNameField> {
    let stored = name_pieces::field_pieces(stored);
    let chips = name_pieces::chips::<P>(parts.strings.read(cx));
    let (parts, outputs) = (parts.clone(), outputs.clone());
    let theme = parts.theme.clone();
    let write = move |pieces, cx: &mut App| {
        let write = save(outputs.read(cx), name_pieces::pattern_pieces(pieces));
        let mut sent = parts.command();
        let report = parts.report.clone();
        cx.spawn(async move |cx| {
            if let Err(error) = sent.run(write).await {
                cx.update(|cx| report("Save a name pattern", &error, cx));
            }
            drop(sent);
        })
    };
    cx.new(|cx| {
        SaveNameField::new(id, SharedString::default(), chips, stored, theme, write, window, cx)
    })
}
