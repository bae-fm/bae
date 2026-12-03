//! The library's languages: the `library_languages` rows, which the library's
//! first write sets to English and which only an admin changes. coven refuses
//! anyone else's write on every device (an admin-only table).

use super::*;
use bae_store::WriteStatements;

/// The language the library's first write sets.
const FIRST_LANGUAGE: &str = "en";

/// The library's languages in order, as Library settings shows them to this
/// member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryLanguagesSettings {
    /// The languages in the admin's order.
    pub languages: Vec<LibraryLanguageName>,
    pub can_change: bool,
    /// Whether a person editor shows its language control: the library has
    /// a second language to switch to.
    pub shows_language_control: bool,
}

/// A library language: its tag, and its name in its own language, which a
/// language menu lists ("Svenska").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryLanguageName {
    /// The language tag, in its canonical form.
    pub tag: String,
    pub name: String,
}

impl LibraryLanguageName {
    /// The language `tag`, a canonical tag, with its name in its own language.
    pub fn of(tag: String) -> Result<Self, DbError> {
        let name = bae_util::language_name::own_name(&tag)
            .map_err(|error| DbError::unreadable("a library language", error.to_string()))?;
        Ok(Self { tag, name })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LibraryLanguageError {
    /// The person using this device is not an admin of the library, so coven
    /// refused the write.
    #[error("only an admin can change the library's languages")]
    NotAdmin,
    #[error("the library needs at least one language")]
    Empty,
    #[error(transparent)]
    Tags(#[from] bae_util::name_key::TagListError),
    #[error(transparent)]
    Database(bae_store::DbError),
}

impl From<DbError> for LibraryLanguageError {
    fn from(error: DbError) -> Self {
        match &error {
            DbError::Coven(coven)
                if matches!(
                    **coven,
                    coven::CovenError::Database(coven::DbError::NotAdmin { .. })
                ) =>
            {
                Self::NotAdmin
            }
            _ => Self::Database(error),
        }
    }
}

impl LibraryLanguageError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::NotAdmin => C::Membership,
            Self::Empty | Self::Tags(_) => C::Config,
            Self::Database(error) => bae_diagnostics::database_category(error),
        }
    }
}

/// The library's languages as its first write sets them: English.
pub(crate) fn write_first_library_languages(
    sql: &bae_store::MemberContext<'_>,
) -> rusqlite::Result<()> {
    sql.run(&InsertLibraryLanguageParams { code: FIRST_LANGUAGE, position: 0 })?;
    Ok(())
}

coven::write!(
    InsertLibraryLanguage(code: &'p str, position: i64),
    r#"INSERT INTO library_languages (code, position) VALUES (:code, :position)"#
);

coven::write!(DeleteLibraryLanguages(), r#"DELETE FROM library_languages"#);

// Each of the library's languages and its place in the library's order.
coven::fragment!(
    LibraryLanguage { language_code: String, language_position: i64 },
    r#"
    SELECT language.code AS language_code, language.position AS language_position
    FROM library_languages AS language
"#
);

impl LibraryLanguage {
    /// The language's tag, in its canonical form.
    pub fn into_tag(self) -> String {
        self.language_code
    }
}

// The library's languages in order, with whether the member using this device
// may change them and whether there is more than one.
coven::read!(
    writer LibraryLanguagesToChange { several: bool },
    r#"
    SELECT language.code, COUNT(*) OVER () > 1 AS several, viewer.*
    FROM library_languages AS language
    JOIN @crate::membership::fragments::SelfIsAdmin AS viewer ON 1
    ORDER BY language.position
"#
);

impl People {
    /// The library's languages, live: the first value at once, then one after
    /// each change, with the permission to change them.
    pub fn subscribe_library_languages(
        &self,
    ) -> coven::LiveQuery<LibraryLanguagesSettings, DbError> {
        self.inner.store.subscribe(LibraryLanguagesToChangeParams {}).process(|rows| {
            // The library's first write inserted a language, and every write
            // leaves at least one.
            let Some(first) = rows.first() else {
                return Err(DbError::unreadable("the library's languages", "no language"));
            };
            let can_change = first.viewer.self_is_admin;
            let shows_language_control = first.several;
            let languages: Vec<LibraryLanguageName> = rows
                .into_iter()
                .map(|row| LibraryLanguageName::of(row.code))
                .collect::<Result<_, DbError>>()?;
            Ok(LibraryLanguagesSettings { shows_language_control, languages, can_change })
        })
    }

    /// The library's languages in order, read once.
    pub async fn library_languages(&self) -> Result<Vec<String>, DbError> {
        let rows = self.inner.store.read_rows(LibraryLanguagesToChangeParams {}).await?;
        Ok(rows.into_iter().map(|row| row.code).collect())
    }

    /// Make `tags` the library's languages, in that order, for everyone. A tag
    /// is stored in its canonical form. The write replaces the whole list.
    pub async fn set_library_languages(
        &self,
        tags: Vec<String>,
    ) -> Result<(), LibraryLanguageError> {
        if tags.is_empty() {
            return Err(LibraryLanguageError::Empty);
        }
        let codes = bae_util::name_key::canonical_tags(tags.iter().map(String::as_str))?;
        self.inner
            .store
            .call(move |sql| {
                sql.run(&DeleteLibraryLanguagesParams {})?;
                for (position, code) in codes.iter().enumerate() {
                    sql.run(&InsertLibraryLanguageParams { code, position: position as i64 })?;
                }
                Ok(())
            })
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "library_languages_tests.rs"]
mod tests;
