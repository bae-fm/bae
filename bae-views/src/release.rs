//! Tests of what a release's rows give: its tracks, files and credits.

// The credit rows of the release `release`'s Details, from records' sections.
#[cfg(test)]
coven::read!(
    CreditRowsOf(release: String) { credit_rows: String },
    r#"
    SELECT sections.credit_rows
    FROM @bae_records::records::work_fragments::ReleaseSections(
        release: :release,
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @crate::person_pages::PersonPages AS page)) AS sections
    WHERE sections.sections_release_id = :release
"#
);

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
