//! The works the library lacks whose pages someone opened (§2.3, "A lacked work's page"):
//! what bae keeps of what MusicBrainz says of each.

use super::lacked_downloads::LackedFailure;
use super::*;
use bae_catalogs::source_release::{PartDirection, SourceWork, SourceWorkEvent};
use bae_store::WriteStatements as _;

coven::read!(
    LackedWorkKept(work_key: &'p str) { kept: bool },
    "SELECT EXISTS (SELECT 1 FROM lacked_works WHERE work_key = :work_key) AS kept"
);

coven::write!(
    InsertLackedWork(work_key: &'p str, title: &'p str, work_type: Option<&'p str>),
    r#"
    INSERT INTO lacked_works (work_key, title, work_type)
    VALUES (:work_key, :title, :work_type)
"#
);

coven::write!(
    InsertLackedWorkPerson(
        work_key: &'p str,
        position: i64,
        person_id: &'p str,
        name: Option<&'p str>,
        role: &'p str,
        role_words: Option<&'p str>,
        qualifiers: &'p str,
    ),
    r#"
    INSERT INTO lacked_work_people (
        work_key, position, person_id, name, role, role_words, qualifiers
    ) VALUES (
        :work_key, :position, :person_id, :name, :role, :role_words, :qualifiers
    )
"#
);

coven::write!(
    InsertLackedWorkPart(work_key: &'p str, position: i64, part_key: &'p str, title: &'p str),
    r#"
    INSERT INTO lacked_work_parts (work_key, position, part_key, title)
    VALUES (:work_key, :position, :part_key, :title)
"#
);

coven::write!(
    ClearLackedWorkFailure(work_key: &'p str),
    "DELETE FROM lacked_work_failures WHERE work_key = :work_key"
);

coven::write!(
    FailLackedWork(work_key: &'p str, failure: &'p str),
    r#"
    INSERT INTO lacked_work_failures (work_key, failure)
    VALUES (:work_key, :failure)
    ON CONFLICT (work_key) DO UPDATE SET failure = excluded.failure
"#
);

impl Records {
    /// Whether bae keeps the page of the lacked work `work_key`.
    pub async fn lacked_work_kept(&self, work_key: &str) -> Result<bool, DbError> {
        let work_key = work_key.to_string();
        self.store.read(move |sql| kept_on(&sql, &work_key)).await
    }

    /// Forget that the last read of the lacked work `work_key` failed.
    pub(super) async fn clear_lacked_work_failure(&self, work_key: &str) -> Result<(), DbError> {
        let work_key = work_key.to_string();
        self.store
            .call_sql(move |sql| {
                sql.run(&ClearLackedWorkFailureParams { work_key: &work_key })?;
                Ok(())
            })
            .await
    }

    /// Say that the last read of the lacked work `work_key` failed, and why.
    pub(super) async fn fail_lacked_work(
        &self,
        work_key: &str,
        failure: LackedFailure,
    ) -> Result<(), DbError> {
        let work_key = work_key.to_string();
        self.store
            .call_sql(move |sql| {
                let failure = failure.column();
                sql.run(&FailLackedWorkParams { work_key: &work_key, failure })?;
                Ok(())
            })
            .await
    }

    /// Keep what the page of the lacked work `work_key` shows of `work`, as MusicBrainz
    /// states it, with its writers as artists of the library. A page kept already stays as
    /// it is.
    pub async fn save_lacked_work(
        &self,
        work_key: &str,
        work: SourceWork,
    ) -> Result<(), IdentityWriteError> {
        let work_key = work_key.to_string();
        let now = self.store.now_utc();
        let ids = self.ids.clone();
        self.store
            .write(move |sql| {
                if kept_on(&sql, &work_key)? {
                    return Ok(());
                }
                write_lacked_work(&sql, &work_key, &work, &*ids, now)
            })
            .await
    }
}

fn kept_on<Q: bae_store::ReadStatements>(sql: &Q, work_key: &str) -> Result<bool, DbError> {
    let read = bae_store::statement_optional(sql, &LackedWorkKeptParams { work_key })?;
    Ok(read.is_some_and(|row| row.kept))
}

fn write_lacked_work(
    sql: &WriteContext<'_>,
    work_key: &str,
    work: &SourceWork,
    ids: &dyn coven::IdSource,
    now: time::UtcDateTime,
) -> Result<(), IdentityWriteError> {
    sql.run(&InsertLackedWorkParams {
        work_key,
        title: &work.title,
        work_type: work.work_type.as_deref().filter(|work_type| !work_type.is_empty()),
    })?;

    let mut writers = Vec::new();
    let mut parts = Vec::new();
    for event in &work.events {
        match event {
            SourceWorkEvent::Credit { artist, role } => writers.push((artist, role)),
            SourceWorkEvent::Part { direction: PartDirection::Forward, work: part } => {
                parts.push(part)
            }
            // The work this one is a part of.
            SourceWorkEvent::Part { direction: PartDirection::Backward, .. } => {}
        }
    }
    for (part, position) in parts.iter().zip(0i64..) {
        sql.run(&InsertLackedWorkPartParams {
            work_key,
            position,
            part_key: &part.musicbrainz_work_id,
            title: &part.title,
        })?;
    }

    // Each mention is resolved in one go, so that two mentions of one artist name one.
    let people: Vec<DbPerson> =
        writers.iter().map(|(artist, _)| DbPerson::of_credit(artist, ids, now)).collect();
    let resolved =
        PersonCredits { credits: &people, picked: &[] }.resolve_on(sql, GonePicked::Refuse)?;
    resolved.write_on(sql)?;
    for (((artist, role), person_id), position) in writers.iter().zip(&resolved.ids).zip(0i64..) {
        let columns = role.columns();
        sql.run(&InsertLackedWorkPersonParams {
            work_key,
            position,
            person_id,
            name: artist.credited_as.as_deref(),
            role: columns.role,
            role_words: columns.role_words.as_deref(),
            qualifiers: &columns.qualifiers,
        })?;
    }
    Ok(())
}

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// One read of the lacked work `work_key` that fails, and the next try, which forgets
    /// that it did.
    pub async fn fail_and_retry_lacked_work_for_test(&self, work_key: &str) -> Result<(), DbError> {
        self.fail_lacked_work(work_key, LackedFailure::MayPass).await?;
        self.clear_lacked_work_failure(work_key).await
    }
}

#[cfg(test)]
coven::read!(
    LackedWorkRows { writers: i64, parts: i64, people: i64 },
    r#"
    SELECT (SELECT COUNT(*) FROM lacked_work_people) AS writers,
           (SELECT COUNT(*) FROM lacked_work_parts) AS parts,
           (SELECT COUNT(*) FROM people) AS people
"#
);

#[cfg(test)]
#[path = "lacked_works_tests.rs"]
mod tests;
