//! A library release's files' own tags, as its editor applies them: read from
//! each audio file at the path coven records for its original, or through coven
//! on the computer that keeps the library where it records none, and from its
//! CUE sheets through coven.

use super::ImportServiceHandle;
use crate::file_tag_reader::{read_stored_tags, FileTagReader, StoredTagFailure, TagReadFailure};
use crate::file_tag_snapshot::TagReading;
use crate::ImportError;
use bae_records::ReleaseOriginal;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Where one audio file of a release is read from on this device.
enum AudioOriginal {
    /// At the path coven records for its original here.
    Recorded(PathBuf),
    /// Through coven, which has the stored file on the computer that keeps the
    /// library.
    Kept(coven::FileId),
}

impl ImportServiceHandle {
    /// What `form`'s release's audio files and CUE sheets say about each of
    /// its tracks, read as the import reads a folder's (§3.6). Refused with
    /// [`crate::ImportError::FileNotOnThisDevice`] when this device has neither
    /// the original of an audio file nor, as the computer that keeps the
    /// library, the file in the shared copy, and
    /// [`crate::ImportError::MetadataTrackCount`] when the files describe another
    /// number of tracks than a file holds.
    pub async fn release_file_tag_values(
        &self,
        form: &crate::ReleaseEditForm,
    ) -> Result<crate::LibraryDraft, crate::ImportError> {
        let release_id = form.release_id.as_str();
        let records = &self.services.records;
        let files = records.release_audio_and_sheet_originals(release_id).await?;
        let decisions = self.services.tables.load_release_sheet_decisions(release_id).await?;
        let names: HashMap<String, String> = files
            .iter()
            .map(|(file, _)| (file.id.clone(), file.original_filename.clone()))
            .collect();
        let lease = bae_store::lease_one(&self.services.files).await;
        let sheet = |file: &bae_records::DbFile| crate::rip_reading::opens_library_file(&file.role);
        let sheets: Vec<_> = files.iter().map(|(file, _)| file).filter(|f| sheet(f)).collect();
        let documents =
            crate::library_documents::LibraryDocuments::read(records, &lease, &sheets).await?;
        let originals = files
            .iter()
            .filter(|(file, _)| !sheet(file))
            .map(|(file, original)| {
                let name = file.original_filename.clone();
                let original = match original {
                    ReleaseOriginal::Recorded(path) => AudioOriginal::Recorded(path.clone()),
                    ReleaseOriginal::Kept => AudioOriginal::Kept(file.file),
                    ReleaseOriginal::Elsewhere => {
                        return Err(ImportError::FileNotOnThisDevice { name })
                    }
                };
                Ok((name, original))
            })
            .collect::<Result<HashMap<_, _>, _>>()?;
        let library_files: Vec<_> = files
            .into_iter()
            .map(|(file, _)| crate::extraction::release::library_file(file))
            .collect();
        let reader = self.services.file_tags.clone();
        let stop = self.tasks.stop_token();
        let records = records.clone();
        let runtime = tokio::runtime::Handle::current();
        let (values, units) = self
            .services
            .diagnostics
            .blocking("read a release's file tags", move || {
                let categorized = crate::folder_scanner::categorize_library_files(
                    library_files,
                    &documents,
                    decisions,
                );
                // One file at a time: each read gives the lease's one place
                // back before the next opens.
                let mut readings = Vec::new();
                for file in categorized.audio() {
                    crate::file_tag_snapshot::unless_cancelled(&stop)?;
                    let tags = match &originals[&file.relative_path] {
                        AudioOriginal::Recorded(path) => {
                            let mut file = file.clone();
                            file.version.path = path.clone();
                            let (_, read) = crate::file_tag_snapshot::read_observed(
                                &file,
                                reader.as_ref(),
                                lease.place_blocking(),
                            )?;
                            TagReading::of(read.map(|read| read.tags))
                        }
                        AudioOriginal::Kept(id) => {
                            let open = bae_store::ReleaseFileSource::open(&records, *id, &lease);
                            let stream = runtime.block_on(open).map_err(|error| {
                                ImportError::of_release_file(file.relative_path.clone(), error)
                            })?;
                            let source = stream.into_blocking_reader(runtime.clone());
                            read_kept(reader.as_ref(), &file.relative_path, source)?
                        }
                    };
                    readings.push((file.relative_path.clone(), tags));
                }
                let values = crate::file_tag_mapper::file_metadata_values(
                    &categorized,
                    readings.iter().map(|(relative_path, tags)| crate::file_tag_mapper::PathTags {
                        relative_path,
                        tags,
                    }),
                    None,
                )?;
                Ok::<_, crate::ImportError>((
                    values,
                    crate::audio_layout::audio_units(&categorized),
                ))
            })
            .await??;
        let order = tracks_by_unit(form, &names, &units)?;
        Ok(crate::reading_draft::library_draft(
            in_release_order(values, &order),
            form.edit.tracks.iter().map(|track| track.id.clone()).collect(),
        ))
    }
}

/// What the tags of the release file `name`, read from `source`, were read as.
fn read_kept(
    reader: &dyn FileTagReader,
    name: &str,
    mut source: bae_store::BlockingFileReader,
) -> Result<TagReading, ImportError> {
    match read_stored_tags(reader, Path::new(name), &mut source) {
        Ok(read) => Ok(TagReading::of(Ok(read.tags))),
        Err(StoredTagFailure::Tags(TagReadFailure::Unparseable(reason))) => {
            Ok(TagReading::of(Err(reason)))
        }
        Err(StoredTagFailure::Tags(TagReadFailure::Fault { detail, .. })) => {
            Err(ImportError::FileTags { detail })
        }
        Err(StoredTagFailure::Read(error)) => {
            Err(ImportError::FileRead { name: name.to_string(), error: Box::new(error) })
        }
    }
}

/// For each of the form's tracks, in order, the index of the unit it plays
/// among `units`: a file's tracks pair with its units in play order, by start.
/// Refused when a file's units and its tracks differ in number.
fn tracks_by_unit(
    form: &crate::ReleaseEditForm,
    names: &HashMap<String, String>,
    units: &[crate::AudioFile],
) -> Result<Vec<usize>, crate::ImportError> {
    let mut units_of: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, unit) in units.iter().enumerate() {
        units_of.entry(unit.file_id()).or_default().push(index);
    }
    let tracks = &form.opened.display.tracks;
    let mut tracks_of: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, track) in tracks.iter().enumerate() {
        let name = names.get(&track.source.file_id).map(String::as_str).ok_or_else(|| {
            crate::ImportError::Internal {
                detail: format!(
                    "release {} holds no file {}",
                    form.release_id, track.source.file_id
                ),
            }
        })?;
        tracks_of.entry(name).or_default().push(index);
    }
    let count_differs = || crate::ImportError::MetadataTrackCount {
        folder_tracks: tracks.len() as u32,
        release_tracks: units.len() as u32,
    };
    if units_of.len() != tracks_of.len() {
        return Err(count_differs());
    }
    let mut order = vec![0; tracks.len()];
    for (name, mut track_indexes) in tracks_of {
        let unit_indexes = units_of.get(name).ok_or_else(count_differs)?;
        if unit_indexes.len() != track_indexes.len() {
            return Err(count_differs());
        }
        track_indexes.sort_by_key(|&index| tracks[index].start_ms);
        for (track, unit) in track_indexes.into_iter().zip(unit_indexes) {
            order[track] = *unit;
        }
    }
    Ok(order)
}

/// `values` with its tracks, one per unit, in the form's order (`order[i]`).
fn in_release_order(
    mut values: bae_catalogs::release_values::ReleaseValues,
    order: &[usize],
) -> bae_catalogs::release_values::ReleaseValues {
    let mut by_unit: Vec<_> = values.tracks.drain(..).map(Some).collect();
    values.tracks = order
        .iter()
        .map(|&unit| by_unit[unit].take().expect("each unit pairs with one track"))
        .collect();
    values
}
