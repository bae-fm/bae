use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::outputs::SaveChoiceRows;

use crate::session_read::SessionRead;
use crate::{FakeAnswers, OwedAnswers, PullQueue, RecordedCall};

pub struct FakeStoredSettings {
    line: OwedAnswers,
    saving: Arc<Mutex<Saving>>,
    /// The format that core would make for an add, by the digit zero it writes numbers from.
    pub new_presets: Mutex<FakeAnswers<String, BridgeSavePreset>>,
    pub formats: Mutex<FakeAnswers<(String, BridgeSaveFormat), BridgeSavePreset>>,
    pub filenames: Mutex<FakeAnswers<Vec<BridgeSaveFilenamePiece>, BridgeSaveFilenamePattern>>,
    pub folders: Mutex<FakeAnswers<Vec<BridgeSaveFolderPiece>, BridgeSaveFolderPattern>>,
    pub previews: Mutex<FakeAnswers<BridgeSaveCodec, BridgeSaveFilenamePattern>>,
}

struct Saving {
    read: SessionRead<BridgeSaving>,
    presets: Vec<(String, Weak<PullQueue<Option<BridgeSavePreset>>>)>,
    choices: Vec<Weak<Choice>>,
}

struct Choice {
    selected: Mutex<String>,
    rows: Arc<PullQueue<Vec<BridgeSaveChoiceRow>>>,
}

impl FakeStoredSettings {
    pub fn new(line: OwedAnswers, saving: Result<BridgeSaving, BridgeError>) -> Self {
        Self {
            line,
            saving: Arc::new(Mutex::new(Saving {
                read: SessionRead::new(saving),
                presets: Vec::new(),
                choices: Vec::new(),
            })),
            new_presets: Mutex::default(),
            formats: Mutex::default(),
            filenames: Mutex::default(),
            folders: Mutex::default(),
            previews: Mutex::default(),
        }
    }

    pub async fn get_saving(&self) -> Result<BridgeSaving, BridgeError> {
        self.line.call("get_saving", "", || self.saving.lock().unwrap().read.get()).await
    }

    pub fn subscribe_saving(&self) -> Arc<PulledValues<BridgeSaving>> {
        self.saving.lock().unwrap().read.subscribe(&self.line, "subscribe_saving")
    }

    pub fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        let mut saving = self.saving.lock().unwrap();
        let read = PullQueue::with_arguments(&self.line, "subscribe_save_preset", &id);
        read.owe(saving.read.get().map(|saving| preset(&saving, &id)));
        saving.presets.push((id, Arc::downgrade(&read)));
        PulledValues::map(read, std::convert::identity)
    }

    pub fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRows {
        let mut saving = self.saving.lock().unwrap();
        let rows = PullQueue::with_arguments(&self.line, "subscribe_save_choice", &selected);
        rows.owe(saving.read.get().map(|saving| choices(&saving, &selected)));
        let choice = Arc::new(Choice { selected: Mutex::new(selected), rows: rows.clone() });
        saving.choices.push(Arc::downgrade(&choice));
        let line = self.line.clone();
        let state = self.saving.clone();
        SaveChoiceRows {
            rows: PulledValues::map(rows, std::convert::identity),
            select: Box::new(move |id| {
                line.record(&RecordedCall::new("save_choice.select", &id))?;
                let saving = state.lock().unwrap();
                *choice.selected.lock().unwrap() = id.clone();
                choice.rows.expect_answer();
                choice.rows.owe(saving.read.get().map(|saving| choices(&saving, &id)));
                Ok(())
            }),
        }
    }

    /// Answer each open read of the formats with none marked chosen, which core never does.
    pub fn mark_no_format_chosen(&self) {
        let mut saving = self.saving.lock().unwrap();
        let current = saving.read.get();
        saving.choices.retain(|weak| {
            let Some(choice) = weak.upgrade() else { return false };
            let selected = choice.selected.lock().unwrap();
            choice.rows.owe(current.clone().map(|saving| {
                let mut rows = choices(&saving, &selected);
                rows.iter_mut().for_each(|row| row.chosen = false);
                rows
            }));
            true
        });
    }

    pub async fn add_new_save_preset(&self, zero_digit: String) -> Result<String, BridgeError> {
        self.write("add_new_save_preset", &zero_digit, |saving| {
            let added =
                self.new_presets.lock().unwrap().first("add_new_save_preset", &zero_digit)?;
            if preset(saving, &added.id).is_some()
                || saving.save_presets.iter().any(|old| old.name == added.name)
            {
                return Err(BridgeError::config("The new save preset is already stored"));
            }
            let id = added.id.clone();
            saving.save_presets.push(added);
            Ok(id)
        })
        .await
    }

    pub async fn rename_save_preset(
        &self,
        id: String,
        name: String,
    ) -> Result<BridgeSavePresetWrite, BridgeError> {
        self.write("rename_save_preset", &format!("{id}, {name}"), |saving| {
            if saving.save_presets.iter().any(|old| old.id != id && old.name == name) {
                return Ok(BridgeSavePresetWrite::NameTaken);
            }
            let changed = BridgeSavePreset { name, ..stored(saving, &id)? };
            replace(saving, changed)?;
            Ok(BridgeSavePresetWrite::Saved)
        })
        .await
    }

    pub async fn change_save_preset_quality(
        &self,
        id: String,
        quality: BridgeSaveQuality,
    ) -> Result<(), BridgeError> {
        self.write("change_save_preset_quality", &format!("{id}, {quality:?}"), |saving| {
            let preset = stored(saving, &id)?;
            let codec = with_quality(preset.codec, quality)?;
            replace(saving, BridgeSavePreset { codec, ..preset })
        })
        .await
    }

    pub async fn change_save_preset_format(
        &self,
        id: String,
        format: BridgeSaveFormat,
        zero_digit: String,
    ) -> Result<(), BridgeError> {
        self.write(
            "change_save_preset_format",
            &format!("{id}, {format:?}, {zero_digit}"),
            |saving| {
                let changed = self
                    .formats
                    .lock()
                    .unwrap()
                    .first("change_save_preset_format", &(id.clone(), format))?;
                if changed.id != id {
                    return Err(BridgeError::internal(
                        "The format fixture must keep the preset id",
                    ));
                }
                replace(saving, changed)
            },
        )
        .await
    }

    pub async fn delete_save_preset(&self, id: String) -> Result<(), BridgeError> {
        self.write("delete_save_preset", &id, |saving| {
            if !saving.can_delete_save_preset {
                return Err(BridgeError::config("Keep at least one save preset"));
            }
            saving.save_presets.retain(|preset| preset.id != id);
            if saving.last_save_preset.id == id {
                saving.last_save_preset = saving.save_presets[0].clone();
            }
            Ok(())
        })
        .await
    }

    pub async fn set_filename_pieces(
        &self,
        pieces: Vec<BridgeSaveFilenamePiece>,
    ) -> Result<(), BridgeError> {
        self.write("set_filename_pieces", &format!("{pieces:?}"), |saving| {
            saving.filename_pattern =
                self.filenames.lock().unwrap().first("set_filename_pieces", &pieces)?;
            Ok(())
        })
        .await
    }

    pub async fn set_folder_pieces(
        &self,
        pieces: Vec<BridgeSaveFolderPiece>,
    ) -> Result<(), BridgeError> {
        self.write("set_folder_pieces", &format!("{pieces:?}"), |saving| {
            saving.folder_pattern =
                self.folders.lock().unwrap().first("set_folder_pieces", &pieces)?;
            Ok(())
        })
        .await
    }

    async fn write<R>(
        &self,
        name: &str,
        arguments: &str,
        change: impl FnOnce(&mut BridgeSaving) -> Result<R, BridgeError>,
    ) -> Result<R, BridgeError> {
        self.line
            .write(name, arguments, || {
                let mut state = self.saving.lock().unwrap();
                let old = state.read.get()?;
                let mut current = old.clone();
                let result = change(&mut current)?;
                current.can_delete_save_preset = current.save_presets.len() > 1;
                if current.last_save_preset.codec != old.last_save_preset.codec
                    && matches!(current.filename_pattern.note, BridgeSaveNameNote::Preview { .. })
                {
                    current.filename_pattern = self
                        .previews
                        .lock()
                        .unwrap()
                        .first(name, &current.last_save_preset.codec)?;
                }
                if current != old {
                    state.read.publish(current.clone());
                    state.presets.retain(|(id, weak)| {
                        let Some(read) = weak.upgrade() else { return false };
                        let next = preset(&current, id);
                        if next != preset(&old, id) {
                            let refusal = self.line.take_refusal("subscribe_save_preset");
                            read.owe(refusal.map_or(Ok(next), Err));
                        }
                        true
                    });
                    state.choices.retain(|weak| {
                        let Some(choice) = weak.upgrade() else { return false };
                        let selected = choice.selected.lock().unwrap();
                        let next = choices(&current, &selected);
                        if next != choices(&old, &selected) {
                            choice.rows.owe(Ok(next));
                        }
                        true
                    });
                }
                Ok(result)
            })
            .await
    }
}

fn stored(saving: &BridgeSaving, id: &str) -> Result<BridgeSavePreset, BridgeError> {
    preset(saving, id).ok_or_else(|| BridgeError::config(format!("No save preset with id {id}")))
}

/// `codec` at `quality`, which must be a quality of its kind.
fn with_quality(
    codec: BridgeSaveCodec,
    quality: BridgeSaveQuality,
) -> Result<BridgeSaveCodec, BridgeError> {
    use BridgeSaveCodec::{Aac, Aiff, Flac, Mp3, OpusOgg, Wav};
    use BridgeSaveQuality::{BitDepth, BitrateKbps};
    Ok(match (codec, quality) {
        (Flac { .. }, BitDepth { bit_depth }) => Flac { bit_depth },
        (Wav { .. }, BitDepth { bit_depth }) => Wav { bit_depth },
        (Aiff { .. }, BitDepth { bit_depth }) => Aiff { bit_depth },
        (Mp3 { .. }, BitrateKbps { bitrate_kbps }) => Mp3 { bitrate_kbps },
        (Aac { .. }, BitrateKbps { bitrate_kbps }) => Aac { bitrate_kbps },
        (OpusOgg { .. }, BitrateKbps { bitrate_kbps }) => OpusOgg { bitrate_kbps },
        (codec, quality) => {
            return Err(BridgeError::config(format!("{codec:?} has no {quality:?}")))
        }
    })
}

fn replace(saving: &mut BridgeSaving, changed: BridgeSavePreset) -> Result<(), BridgeError> {
    let old = saving
        .save_presets
        .iter_mut()
        .find(|old| old.id == changed.id)
        .ok_or_else(|| BridgeError::config(format!("No save preset with id {}", changed.id)))?;
    if saving.last_save_preset.id == changed.id {
        saving.last_save_preset = changed.clone();
    }
    *old = changed;
    Ok(())
}

fn preset(saving: &BridgeSaving, id: &str) -> Option<BridgeSavePreset> {
    saving.save_presets.iter().find(|row| row.id == id).cloned()
}

fn choices(saving: &BridgeSaving, selected: &str) -> Vec<BridgeSaveChoiceRow> {
    let id = if saving.save_presets.iter().any(|row| row.id == selected) {
        selected
    } else {
        &saving.last_save_preset.id
    };
    saving
        .save_presets
        .iter()
        .map(|preset| BridgeSaveChoiceRow { chosen: preset.id == id, preset: preset.clone() })
        .collect()
}
