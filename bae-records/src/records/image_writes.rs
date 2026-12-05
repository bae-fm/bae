//! The rows of artist images, covers and file previews, and the coven files
//! their writes stage.

use super::*;
use bae_store::WriteStatements as _;

coven::write!(
    InsertPersonImage(
        id: &'p str,
        person_id: &'p str,
        file: &'p coven::FileId,
        content_type: &'p str,
        origin_url: Option<&'p str>,
    ),
    r#"
    INSERT INTO person_images (id, person_id, file, content_type, origin_url, position)
    VALUES (:id, :person_id, :file, :content_type, :origin_url,
            (SELECT COALESCE(MAX(kept.position) + 1, 0)
             FROM person_images AS kept
             WHERE kept.person_id = :person_id))
"#
);

coven::write!(
    KeepMainPicture(person_id: &'p str, picture_id: &'p str),
    r#"
    INSERT INTO person_main_pictures (id, picture_id) VALUES (:person_id, :picture_id)
    ON CONFLICT (id) DO NOTHING
"#
);

coven::write!(
    SetMainPicture(person_id: &'p str, picture_id: &'p str),
    r#"
    INSERT INTO person_main_pictures (id, picture_id) VALUES (:person_id, :picture_id)
    ON CONFLICT (id) DO UPDATE SET picture_id = excluded.picture_id
"#
);

coven::write!(
    DeletePersonPicture(picture_id: &'p str),
    "DELETE FROM person_images WHERE id = :picture_id"
);

// The earliest kept picture of the artist `person_id`; no row when it keeps none.
coven::read!(
    writer EarliestPersonPicture(artist: String) { id: String },
    r#"
    SELECT image.id
    FROM person_images AS image
    WHERE image.person_id = :artist
    ORDER BY image.position, image.id
    LIMIT 1
"#
);

// The artists among the JSON array `people` that keep a picture.
coven::read!(
    writer PeopleKeepingPictures(people: String) { person_id: String },
    r#"
    SELECT DISTINCT image.person_id
    FROM person_images AS image
    WHERE image.person_id IN (SELECT asked.value FROM json_each(:people) AS asked)
"#
);

/// The artists among `people` that keep a picture.
pub(super) fn people_keeping_pictures<'a>(
    sql: &impl bae_store::WriterRead,
    people: impl Iterator<Item = &'a str>,
) -> Result<Vec<String>, DbError> {
    let people = serde_json::to_string(&people.collect::<Vec<_>>())
        .expect("a list of ids serializes as JSON");
    Ok(bae_store::statement_rows(sql, &PeopleKeepingPicturesParams { people })?
        .into_iter()
        .map(|row| row.person_id)
        .collect())
}

/// Whether the artist `artist` keeps a picture.
pub(super) fn keeps_person_picture(
    sql: &impl bae_store::WriterRead,
    artist: &str,
) -> Result<bool, DbError> {
    let earliest = EarliestPersonPictureParams { artist: artist.to_owned() };
    Ok(bae_store::statement_optional(sql, &earliest)?.is_some())
}

/// Keep a picture for the artist `image.person_id`, in the coven file its
/// write staged, under the id `id`, naming the source picture it copies
/// when it copies one. The artist's first picture is its main picture.
pub fn keep_person_picture_row(
    conn: &WriteContext<'_>,
    id: &str,
    image: &DbPersonImage,
    file: &coven::FileId,
) -> Result<(), DbError> {
    conn.run(&InsertPersonImageParams {
        id,
        person_id: &image.person_id,
        file,
        content_type: image.content_type.as_str(),
        origin_url: image.origin_url.as_deref(),
    })?;
    conn.run(&KeepMainPictureParams { person_id: &image.person_id, picture_id: id })?;
    Ok(())
}

/// Make the kept picture `picture_id` the main picture of `person_id`.
pub fn set_main_picture_row(
    conn: &WriteContext<'_>,
    person_id: &str,
    picture_id: &str,
) -> Result<(), DbError> {
    conn.run(&SetMainPictureParams { person_id, picture_id })?;
    Ok(())
}

/// Delete the kept picture `picture_id` of `person_id`; when it was the main
/// picture, the artist's earliest remaining picture becomes the main one. Its
/// coven file goes with its last reference.
pub fn delete_person_picture_row(
    conn: &WriteContext<'_>,
    person_id: &str,
    picture_id: &str,
) -> Result<(), DbError> {
    let was_main = bae_store::statement_optional(
        conn,
        &MainPictureOfPersonParams { artist: person_id.to_owned() },
    )?
    .is_some_and(|main| main.picture_id == picture_id);
    conn.run(&DeletePersonPictureParams { picture_id })?;
    if was_main {
        let next = bae_store::statement_optional(
            conn,
            &EarliestPersonPictureParams { artist: person_id.to_owned() },
        )?;
        if let Some(next) = next {
            conn.run(&SetMainPictureParams { person_id, picture_id: &next.id })?;
        }
    }
    Ok(())
}

// The id of the picture that is the main picture of the artist `artist`; no
// row when it has none.
coven::read!(
    writer MainPictureOfPerson(artist: String) { picture_id: String },
    r#"
    SELECT main.picture_id
    FROM person_main_pictures AS main
    WHERE main.id = :artist
"#
);

/// The coven files a cover's write staged, which its row references.
#[derive(Debug, Clone)]
pub struct StagedCover {
    pub browse: coven::FileId,
    pub large: coven::FileId,
    /// The kept original; `None` when the cover is made from a file of the
    /// release.
    pub original: Option<coven::FileId>,
}

/// Stage a cover's copies, and its original when it keeps one, as coven
/// files for the cloud, each in its own namespace.
pub fn stage_cover(w: &mut coven::WriteBatch<'_>, cover: &NewCover) -> StagedCover {
    let browse = w.put_file(
        crate::synced::COVER_BROWSE_NAMESPACE,
        cover.copies.browse.clone(),
        coven::Place::Cloud,
    );
    let large = w.put_file(
        crate::synced::COVER_LARGE_NAMESPACE,
        cover.copies.large.clone(),
        coven::Place::Cloud,
    );
    let original = match &cover.picture {
        NewCoverPicture::ReleaseFile { .. } | NewCoverPicture::Embedded { .. } => None,
        NewCoverPicture::Original { bytes, .. } => Some(w.put_file(
            crate::synced::COVER_ORIGINALS_NAMESPACE,
            bytes.clone(),
            coven::Place::Cloud,
        )),
    };
    StagedCover { browse, large, original }
}

coven::write!(
    UpsertCover(
        release_id: &'p str,
        source_file: Option<&'p str>,
        embedded_picture: Option<&'p str>,
        original_file: Option<&'p coven::FileId>,
        original_catalog: Option<&'static str>,
        original_url: Option<&'p str>,
        browse_file: &'p coven::FileId,
        large_file: &'p coven::FileId,
        content_type: &'p str,
    ),
    r#"
    INSERT INTO covers
        (id, source_file, embedded_picture, original_file, original_catalog, original_url,
         browse_file, large_file, content_type)
    VALUES
        (:release_id, :source_file, :embedded_picture, :original_file, :original_catalog,
         :original_url, :browse_file, :large_file, :content_type)
    ON CONFLICT (id) DO UPDATE SET
        source_file = excluded.source_file,
        embedded_picture = excluded.embedded_picture,
        original_file = excluded.original_file,
        original_catalog = excluded.original_catalog,
        original_url = excluded.original_url,
        browse_file = excluded.browse_file,
        large_file = excluded.large_file,
        content_type = excluded.content_type
"#
);

/// Write a cover's row, pointing it at the files its write staged.
pub fn upsert_cover_row(
    conn: &WriteContext<'_>,
    cover: &NewCover,
    staged: &StagedCover,
) -> Result<(), DbError> {
    let (source_file, embedded_picture, original) = match &cover.picture {
        NewCoverPicture::ReleaseFile { file_id } => (Some(file_id.as_str()), None, None),
        NewCoverPicture::Embedded { picture_id } => (None, Some(picture_id.as_str()), None),
        NewCoverPicture::Original { catalog, url, .. } => {
            (None, None, Some((catalog.as_str(), url.as_str())))
        }
    };
    conn.run(&UpsertCoverParams {
        release_id: &cover.release_id,
        source_file,
        embedded_picture,
        original_file: staged.original.as_ref(),
        original_catalog: original.map(|(catalog, _)| catalog),
        original_url: original.map(|(_, url)| url),
        browse_file: &staged.browse,
        large_file: &staged.large,
        content_type: cover.copies.content_type.as_str(),
    })?;
    Ok(())
}

/// Stage a release image's preview as a coven file for the cloud.
pub fn stage_preview(w: &mut coven::WriteBatch<'_>, preview: &NewReleasePreview) -> coven::FileId {
    w.put_file(
        crate::synced::RELEASE_PREVIEWS_NAMESPACE,
        preview.bytes.clone(),
        coven::Place::Cloud,
    )
}

coven::write!(
    InsertReleaseFilePreview(
        release_file_id: &'p str,
        file: &'p coven::FileId,
        content_type: &'p str,
    ),
    r#"
    INSERT INTO release_file_previews (id, file, content_type)
    VALUES (:release_file_id, :file, :content_type)
"#
);

/// Write a release file's preview row, pointing it at `file`, the coven file
/// its write staged.
pub fn insert_preview_row(
    conn: &WriteContext<'_>,
    preview: &NewReleasePreview,
    file: &coven::FileId,
) -> Result<(), DbError> {
    conn.run(&InsertReleaseFilePreviewParams {
        release_file_id: &preview.release_file_id,
        file,
        content_type: preview.content_type.as_str(),
    })?;
    Ok(())
}

/// The coven files an embedded picture's write staged, which its row
/// references.
#[derive(Debug, Clone)]
pub struct StagedEmbeddedPicture {
    pub original: coven::FileId,
    /// The made preview's file, or the original's own when it is its own
    /// preview.
    pub preview: coven::FileId,
}

/// Stage an embedded picture's original, and its preview when it is not the
/// original, as coven files for the cloud, each in its own namespace.
pub fn stage_embedded_picture(
    w: &mut coven::WriteBatch<'_>,
    picture: &NewEmbeddedPicture,
) -> StagedEmbeddedPicture {
    let original = w.put_file(
        crate::synced::EMBEDDED_PICTURES_NAMESPACE,
        picture.original.clone(),
        coven::Place::Cloud,
    );
    let preview = match &picture.preview {
        NewEmbeddedPreview::Original => original,
        NewEmbeddedPreview::Made { bytes, .. } => w.put_file(
            crate::synced::RELEASE_PREVIEWS_NAMESPACE,
            bytes.clone(),
            coven::Place::Cloud,
        ),
    };
    StagedEmbeddedPicture { original, preview }
}

coven::write!(
    InsertEmbeddedPicture(
        id: &'p str,
        release_id: &'p str,
        hash: &'p str,
        position: i64,
        picture_type: &'static str,
        original_file: &'p coven::FileId,
        original_content_type: &'p str,
        preview_file: &'p coven::FileId,
        preview_content_type: &'p str,
    ),
    r#"
    INSERT INTO release_embedded_pictures
        (id, release_id, hash, position, picture_type, original_file, original_content_type,
         preview_file, preview_content_type)
    VALUES (:id, :release_id, :hash, :position, :picture_type, :original_file,
            :original_content_type, :preview_file, :preview_content_type)
"#
);

coven::write!(
    InsertEmbeddedPictureFile(picture_id: &'p str, release_file_id: &'p str),
    r#"
    INSERT INTO release_embedded_picture_files (picture_id, release_file_id)
    VALUES (:picture_id, :release_file_id)
"#
);

/// Write an embedded picture's row and the rows naming the audio files that
/// hold it, pointing the row at the files its write staged.
pub fn insert_embedded_picture_rows(
    conn: &WriteContext<'_>,
    picture: &NewEmbeddedPicture,
    staged: &StagedEmbeddedPicture,
) -> Result<(), DbError> {
    let preview_content_type = match &picture.preview {
        NewEmbeddedPreview::Original => &picture.original_content_type,
        NewEmbeddedPreview::Made { content_type, .. } => content_type,
    };
    conn.run(&InsertEmbeddedPictureParams {
        id: &picture.id,
        release_id: &picture.release_id,
        hash: &picture.hash,
        position: i64::from(picture.position),
        picture_type: picture.picture_type.key(),
        original_file: &staged.original,
        original_content_type: picture.original_content_type.as_str(),
        preview_file: &staged.preview,
        preview_content_type: preview_content_type.as_str(),
    })?;
    for release_file_id in &picture.release_file_ids {
        conn.run(&InsertEmbeddedPictureFileParams { picture_id: &picture.id, release_file_id })?;
    }
    Ok(())
}
