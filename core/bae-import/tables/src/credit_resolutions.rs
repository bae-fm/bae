//! Which library artists each artist credit of a candidate's draft names, as
//! the records' rule decides it (`bae_records::records::credit_rule::CreditAnswers`), stored
//! per distinct credit (its folded name and its two catalog ids, all the rule
//! reads of it).
//!
//! The SQL file beside this one holds the tables and the triggers that mark a
//! credit due when a write changes the credit or an artist the rule can name
//! for it, in this device's writes and in the ones coven applies from another
//! device alike. `answer_due_credits`, the part's before-commit function,
//! runs last in every such transaction: it answers each due credit with the
//! rule, deletes the answer of a credit no draft holds any more, and empties
//! the list. The import pane's reads join the stored answers
//! (`person_standings`). A release editor's form is in no table, since what
//! the person types is view state, so its draft's read applies the same
//! rule to the form's credits.

use bae_store::{statement_rows, WriteStatements};

pub mod row_fragments;

coven::read!(
    DueCredit { name_key: String, held: bool },
    r#"
    SELECT DISTINCT due.name_key, due.musicbrainz_artist_id, due.discogs_artist_id,
           (EXISTS (SELECT 1
                   FROM @crate::import_state::row_fragments::AlbumCreditNames AS held
                   WHERE held.name_key = due.name_key
                     AND held.musicbrainz_artist_id IS due.musicbrainz_artist_id
                     AND held.discogs_artist_id IS due.discogs_artist_id)
            OR EXISTS (SELECT 1
                   FROM @crate::import_state::row_fragments::TrackCreditNames AS held
                   WHERE held.name_key = due.name_key
                     AND held.musicbrainz_artist_id IS due.musicbrainz_artist_id
                     AND held.discogs_artist_id IS due.discogs_artist_id)) AS held
    FROM import_credit_resolution_due AS due
"#
);

coven::read!(
    ChangedCreditAnswer(credits: String) {
        name_key: String,
        musicbrainz_artist_id: Option<String>,
        discogs_artist_id: Option<String>,
        artist: Option<String>,
        stored_id: Option<i64>,
    },
    r#"
    SELECT fresh.name_key, fresh.musicbrainz_artist_id, fresh.discogs_artist_id,
           fresh.artist, r.id AS stored_id
    FROM @bae_records::records::credit_rule::CreditAnswers(credits: (
        SELECT j.value ->> 'name_key' AS name_key,
               j.value ->> 'musicbrainz_artist_id' AS musicbrainz_artist_id,
               j.value ->> 'discogs_artist_id' AS discogs_artist_id
        FROM json_each(:credits) AS j)) AS fresh
    LEFT JOIN import_credit_resolution AS r
        ON json_array(r.name_key, r.musicbrainz_artist_id, r.discogs_artist_id)
           = json_array(fresh.name_key, fresh.musicbrainz_artist_id, fresh.discogs_artist_id)
    WHERE r.id IS NULL
       OR (SELECT json_object(
                      'person_id', a.person_id, 'name', a.name, 'sort_name', a.sort_name,
                      'musicbrainz_artist_id', a.musicbrainz_artist_id,
                      'discogs_artist_id', a.discogs_artist_id)
           FROM import_credit_resolution_person AS a
           WHERE a.resolution = r.id) IS NOT fresh.artist
"#
);

coven::write!(
    DeleteCreditAnswer(name_key: &'p str, musicbrainz: Option<&'p str>, discogs: Option<&'p str>),
    r#"
    DELETE FROM import_credit_resolution
    WHERE name_key = :name_key AND musicbrainz_artist_id IS :musicbrainz
      AND discogs_artist_id IS :discogs
"#
);

coven::write!(
    InsertCreditAnswer(name_key: &'p str, musicbrainz: Option<&'p str>, discogs: Option<&'p str>),
    r#"
    INSERT INTO import_credit_resolution (name_key, musicbrainz_artist_id, discogs_artist_id)
    VALUES (:name_key, :musicbrainz, :discogs)
    RETURNING id
"#
);

coven::write!(
    DeleteCreditAnswerPerson(resolution: i64),
    r#"DELETE FROM import_credit_resolution_person WHERE resolution = :resolution"#
);

// The artist of the JSON object `:artist`, as the answer `:resolution`'s.
coven::write!(
    InsertCreditAnswerPerson(resolution: i64, artist: &'p str),
    r#"
    INSERT INTO import_credit_resolution_person (
        resolution, person_id, name, sort_name, musicbrainz_artist_id, discogs_artist_id)
    SELECT :resolution, j.value ->> 'person_id', j.value ->> 'name',
        j.value ->> 'sort_name', j.value ->> 'musicbrainz_artist_id',
        j.value ->> 'discogs_artist_id'
    FROM json_each(json_array(json(:artist))) AS j
"#
);

coven::write!(DeleteDueCredits, r#"DELETE FROM import_credit_resolution_due"#);

/// Answer every credit the transaction's writes marked due and empty the
/// list: each one a draft still holds gets the rule's answer, written where
/// it differs from the stored one, and each one none holds loses its answer.
pub(crate) fn answer_due_credits(sql: &bae_store::CommitContext<'_>) -> Result<(), coven::DbError> {
    let due = statement_rows(sql, &DueCreditParams {})?;
    if due.is_empty() {
        return Ok(());
    }
    let mut held = Vec::new();
    for credit in due {
        if credit.held {
            held.push(serde_json::json!({
                "name_key": credit.name_key,
                "musicbrainz_artist_id": credit.musicbrainz_artist_id,
                "discogs_artist_id": credit.discogs_artist_id,
            }));
        } else {
            sql.run(&DeleteCreditAnswerParams {
                name_key: &credit.name_key,
                musicbrainz: credit.musicbrainz_artist_id.as_deref(),
                discogs: credit.discogs_artist_id.as_deref(),
            })?;
        }
    }
    let request = ChangedCreditAnswerParams { credits: serde_json::Value::Array(held).to_string() };
    for answer in statement_rows(sql, &request)? {
        let resolution = if let Some(stored_id) = answer.stored_id {
            sql.run(&DeleteCreditAnswerPersonParams { resolution: stored_id })?;
            stored_id
        } else {
            let inserted = sql.returning(&InsertCreditAnswerParams {
                name_key: &answer.name_key,
                musicbrainz: answer.musicbrainz_artist_id.as_deref(),
                discogs: answer.discogs_artist_id.as_deref(),
            })?;
            let inserted = bae_store::exactly_one::<InsertCreditAnswerParams<'_>, _>(inserted)
                .map_err(|error| {
                    coven::task::Bug::new(
                        "write a credit answer",
                        format!("{}: {error}", answer.name_key),
                    )
                })?;
            inserted.id
        };
        if let Some(artist) = &answer.artist {
            sql.run(&InsertCreditAnswerPersonParams { resolution, artist })?;
        }
    }
    sql.run(&DeleteDueCreditsParams {})?;
    Ok(())
}

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    /// Plant damage for a test: each answered credit of the library under
    /// `directory` is due an answer again, as none is once a write commits.
    /// The next write answers them.
    pub async fn leave_credits_due_for_test(directory: &std::path::Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_credit_resolution_due",
                "INSERT INTO import_credit_resolution_due \
                 (name_key, musicbrainz_artist_id, discogs_artist_id) \
                 SELECT name_key, musicbrainz_artist_id, discogs_artist_id \
                 FROM import_credit_resolution;",
            )
        })
        .await;
    }
}

// Every credit a draft holds, once for each folded name and pair of catalog
// ids, under the first of its names.
#[cfg(test)]
coven::read!(
    HeldCreditNames { name: String },
    r#"
    SELECT MIN(held.name) AS name, held.musicbrainz_artist_id, held.discogs_artist_id
    FROM @crate::import_state::row_fragments::DraftCreditRows(
        keys: (SELECT scan.candidate_key
               FROM @crate::folder_scans::row_fragments::ScanContent AS scan)) AS held
    WHERE held.assignment_kind = 'credit'
    GROUP BY bae_person_name_key(held.name), held.musicbrainz_artist_id, held.discogs_artist_id
"#
);

// Every stored answer, with its artist as JSON.
#[cfg(test)]
coven::read!(
    EveryCreditAnswer { artist: Option<String> },
    r#"
    SELECT answer.name_key, answer.musicbrainz_artist_id, answer.discogs_artist_id,
           answer.artist
    FROM @crate::credit_resolutions::row_fragments::StoredCreditAnswers AS answer
"#
);

// How many credits wait for an answer.
#[cfg(test)]
coven::read!(
    DueCreditCount { waiting: i64 },
    r#"SELECT COUNT(*) AS waiting FROM import_credit_resolution_due AS due"#
);

#[cfg(test)]
#[path = "credit_resolutions_tests.rs"]
pub mod tests;
