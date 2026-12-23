//! A table of notes by topic and a statement that counts a topic's notes, on
//! which this crate's tests read and write.

use crate::Schema;
use coven::{Returning, Statement};

pub(crate) static LIBRARY: &Schema = {
    static SCHEMA: Schema = Schema::new(&[&[crate::NOTES_TABLE]]);
    &SCHEMA
};

/// The footprint sqlive-compose's compiler builds of `sql` against `LIBRARY`,
/// which each read written here ships as a generated read does.
pub(crate) fn footprint_of(sql: &str) -> Vec<u8> {
    let schema: Vec<String> = LIBRARY.sql().map(str::to_owned).collect();
    let probe = sqlive_reads::SchemaProbe::open(&schema, &[], &[]).unwrap();
    probe.compiled_footprint(sql).unwrap().expect("sqlive analyzes the read").encode()
}

/// `Read` for a statement written here, whose footprint is built the first
/// time a test runs it.
macro_rules! read_with_built_footprint {
    ($statement:ident) => {
        impl coven::Read for $statement {
            fn footprint(&self) -> &'static [u8] {
                static FOOTPRINT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
                FOOTPRINT.get_or_init(|| $crate::test_notes::footprint_of(self.sql()))
            }
        }
    };
}
pub(crate) use read_with_built_footprint;

/// What a request for the notes of one topic binds.
#[derive(Clone, PartialEq)]
pub(crate) struct Topic {
    pub(crate) topic: String,
}

/// How many notes a topic has.
pub(crate) struct Count {
    topic: String,
}

impl From<&Topic> for Count {
    fn from(request: &Topic) -> Self {
        Self { topic: request.topic.clone() }
    }
}

impl Statement for Count {
    fn sql(&self) -> &'static str {
        "SELECT COUNT(*) AS notes FROM notes AS n WHERE n.topic = :topic"
    }

    fn params(&self) -> Vec<(&'static str, &dyn rusqlite::ToSql)> {
        vec![(":topic", &self.topic)]
    }
}

impl Returning for Count {
    type Row = i64;

    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<i64> {
        row.get("notes")
    }
}

read_with_built_footprint!(Count);

pub(crate) fn topic(name: &str) -> Topic {
    Topic { topic: name.to_owned() }
}

pub(crate) async fn add_note(store: &crate::Store, topic: &str, body: &str) {
    let (topic, body) = (topic.to_owned(), body.to_owned());
    store
        .call_sql(move |sql| {
            sql.sql.execute("INSERT INTO notes (topic, body) VALUES (?1, ?2)", (&topic, &body))?;
            Ok(())
        })
        .await
        .expect("the note is written");
}

pub(crate) async fn notes_store() -> (crate::Store, impl Sized) {
    crate::test_fixtures::temp_db(LIBRARY).await
}
