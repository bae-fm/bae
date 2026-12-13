//! The language this device orders names in, which the reads that order by
//! name join.

coven::fragment!(
    NameOrder { language: sql },
    r#"
    SELECT sort.language
    FROM @bae_records::records::name_sort::NameSortLanguage AS sort
"#
);
