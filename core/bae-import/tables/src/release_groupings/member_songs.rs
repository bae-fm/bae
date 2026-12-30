//! The tags of the tracks of the releases a grouping takes in, as their scans
//! stored them, for the release the grouping makes up.

use crate::folder_scans;
use bae_import_base::file_tag_snapshot::{
    DistinctPictures, EmbeddedPictureFact, FileTagFact, FileTagSnapshot,
};
use bae_import_base::folder_scanner::FolderCandidate;
use bae_store::DbError;
use bae_store::WriteContext;
use std::collections::HashMap;
use std::path::PathBuf;

/// What the scans read of the tags of the tracks a grouping takes in, each by
/// its file's path on disk, with the pictures they embed.
pub(super) struct MemberSongs {
    facts: HashMap<PathBuf, FileTagFact>,
    pictures: Vec<EmbeddedPictureFact>,
}

impl MemberSongs {
    /// The tags of `release`'s tracks, which are the members', each under the
    /// name the release gives its file.
    pub(super) fn reading_of(&self, release: &FolderCandidate) -> FileTagSnapshot {
        let mut pictures = DistinctPictures::default();
        let files = release
            .files
            .audio()
            .map(|file| {
                let mut fact = self
                    .facts
                    .get(&file.version.path)
                    .expect("a combined release's tracks are its members'")
                    .clone();
                fact.observation.relative_path = file.relative_path.clone();
                for place in &fact.pictures {
                    let picture = self
                        .pictures
                        .iter()
                        .find(|picture| picture.hash == place.hash)
                        .expect("a member's reading holds the pictures its files embed");
                    pictures.add(picture);
                }
                fact
            })
            .collect();
        FileTagSnapshot { files, pictures: pictures.into_pictures() }
    }
}

/// The tags `members`' rows hold of their tracks. A scan stores them with
/// each release, so a member without them is a store no scan wrote.
pub(super) fn member_songs(
    sql: &WriteContext<'_>,
    members: &[FolderCandidate],
) -> Result<MemberSongs, DbError> {
    let mut songs = MemberSongs { facts: HashMap::new(), pictures: Vec::new() };
    for member in members {
        let missing = |of: &str| {
            DbError::unreadable(format!("the stored tags of {}", member.key()), of.to_string())
        };
        let reading = folder_scans::tag_snapshot::load_file_tag_snapshot(sql, &member.key())?
            .ok_or_else(|| missing("no reading"))?;
        for file in member.files.audio() {
            let fact = reading
                .files
                .iter()
                .find(|fact| fact.observation.relative_path == file.relative_path)
                .ok_or_else(|| missing(&file.relative_path))?;
            songs.facts.insert(file.version.path.clone(), fact.clone());
        }
        songs.pictures.extend(reading.pictures);
    }
    Ok(songs)
}
