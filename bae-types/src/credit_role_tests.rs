use super::*;

#[test]
fn the_writing_roles_are_the_first_eight() {
    let writing: Vec<_> = CreditRoleKind::writing().map(CreditRoleKind::key).collect();
    assert_eq!(
        writing,
        [
            "writer",
            "composer",
            "lyricist",
            "librettist",
            "translator",
            "reviser",
            "scriptwriter",
            "reconstructor"
        ]
    );
    for kind in [
        CreditRoleKind::Arranger,
        CreditRoleKind::Producer,
        CreditRoleKind::Engineer,
        CreditRoleKind::Mixer,
        CreditRoleKind::Mastering,
    ] {
        assert!(!kind.is_writing(), "{kind:?}");
    }
}

#[test]
fn the_writing_keys_stand_in_a_sql_list() {
    assert_eq!(
        CreditRoleKind::writing_keys_sql(),
        "'writer', 'composer', 'lyricist', 'librettist', 'translator', 'reviser', \
         'scriptwriter', 'reconstructor'"
    );
}

#[test]
fn a_credit_is_what_its_columns_hold() {
    let named = CreditedAs {
        role: CreditRole::Kind(CreditRoleKind::Arranger),
        qualifiers: vec![
            RoleQualifier::Kind(QualifierKind::Co),
            RoleQualifier::Stated("lead vocals".to_string()),
        ],
    };
    let columns = named.columns();
    assert_eq!(columns.role, "arranger");
    assert_eq!(columns.role_words, None);
    assert_eq!(columns.qualifiers, r#"[{"kind":"co"},{"stated":"lead vocals"}]"#);
    assert_eq!(
        CreditedAs::from_columns(columns.role, columns.role_words, &columns.qualifiers).unwrap(),
        named
    );

    let stated = CreditedAs { role: CreditRole::Stated("adapter".to_string()), qualifiers: vec![] };
    let columns = stated.columns();
    assert_eq!((columns.role, columns.role_words.as_deref()), ("stated", Some("adapter")));
    assert_eq!(columns.qualifiers, "[]");
    assert_eq!(
        CreditedAs::from_columns(columns.role, columns.role_words, &columns.qualifiers).unwrap(),
        stated
    );
}

#[test]
fn a_performer_holds_its_part_in_the_columns() {
    let bass = Instrument::from_name("bass guitar").unwrap();
    for (part, role, words) in [
        (None, "performer", None),
        (Some(Part::Words("tin whistle".to_string())), "performer", Some("tin whistle")),
        (Some(Part::Instrument(bass)), "instrument", Some(bass.id())),
        (
            Some(Part::Voice(Voice::from_name("lead vocals").unwrap())),
            "voice",
            Some("8e2a3255-87c2-4809-a174-98cb3704f1a5"),
        ),
    ] {
        let performer = CreditedAs {
            role: CreditRole::Performer(part),
            qualifiers: vec![RoleQualifier::Kind(QualifierKind::Guest)],
        };
        let columns = performer.columns();
        assert_eq!((columns.role, columns.role_words.as_deref()), (role, words));
        assert_eq!(
            CreditedAs::from_columns(columns.role, columns.role_words, &columns.qualifiers)
                .unwrap(),
            performer
        );
    }
}

#[test]
fn a_part_the_lists_do_not_hold_is_refused() {
    assert!(matches!(
        CreditedAs::from_columns("instrument", Some("not-an-id".to_string()), "[]"),
        Err(CreditColumnsError::UnknownInstrument(_))
    ));
    assert!(matches!(
        CreditedAs::from_columns("voice", Some("falsetto".to_string()), "[]"),
        Err(CreditColumnsError::UnknownVoice(_))
    ));
    assert!(matches!(
        CreditedAs::from_columns("instrument", None, "[]"),
        Err(CreditColumnsError::PartWithoutKey(_))
    ));
    assert!(matches!(
        CreditedAs::from_columns("voice", None, "[]"),
        Err(CreditColumnsError::PartWithoutKey(_))
    ));
}

#[test]
fn columns_that_contradict_each_other_are_refused() {
    assert!(matches!(
        CreditedAs::from_columns("stated", None, "[]"),
        Err(CreditColumnsError::StatedWithoutWords)
    ));
    assert!(matches!(
        CreditedAs::from_columns("composer", Some("words".to_string()), "[]"),
        Err(CreditColumnsError::WordsWithKey(_))
    ));
    assert!(matches!(
        CreditedAs::from_columns("conductor", None, "[]"),
        Err(CreditColumnsError::UnknownRole(_))
    ));
    assert!(matches!(
        CreditedAs::from_columns("composer", None, "[\"co\"]"),
        Err(CreditColumnsError::Qualifiers(..))
    ));
}

#[test]
fn a_credit_sorts_into_musicians_production_or_other() {
    let section = |credit: CreditedAs| credit.section();
    for performer in [
        CreditRole::Performer(None),
        CreditRole::Performer(Some(Part::Words("kazoo".to_string()))),
        CreditRole::Performer(Some(Part::Instrument(Instrument::all().next().unwrap()))),
    ] {
        assert_eq!(
            section(CreditedAs { role: performer.clone(), qualifiers: vec![] }),
            CreditSection::Musicians,
            "{performer:?}"
        );
    }
    for kind in [
        CreditRoleKind::Producer,
        CreditRoleKind::Engineer,
        CreditRoleKind::Mixer,
        CreditRoleKind::Arranger,
        CreditRoleKind::Mastering,
    ] {
        assert_eq!(section(CreditedAs::of(kind)), CreditSection::Production, "{kind:?}");
    }
    // The catalog's own words, and the writing roles a release or track
    // states, which no work names its composers by.
    assert_eq!(
        section(CreditedAs {
            role: CreditRole::Stated("liner notes".to_string()),
            qualifiers: vec![]
        }),
        CreditSection::Other
    );
    for kind in CreditRoleKind::writing() {
        assert_eq!(section(CreditedAs::of(kind)), CreditSection::Other, "{kind:?}");
    }
}

#[test]
fn a_section_names_the_stored_role_keys_it_holds() {
    let mut keys = Vec::new();
    for section in CreditSection::ALL {
        keys.extend(section.stored_role_keys().into_iter().map(|key| (key, section)));
    }
    let every_key = CreditRoleKind::ALL.iter().map(|kind| kind.key()).chain([
        PERFORMER_ROLE_KEY,
        INSTRUMENT_ROLE_KEY,
        VOICE_ROLE_KEY,
        STATED_ROLE_KEY,
    ]);
    for key in every_key {
        let held: Vec<_> = keys.iter().filter(|(held, _)| *held == key).collect();
        assert_eq!(held.len(), 1, "{key} is in one section: {held:?}");
    }
    // Each key sorts as the credit it stands for does.
    for (key, section) in &keys {
        let words =
            matches!(*key, "performer" | "instrument" | "voice" | "stated").then(|| match *key {
                "instrument" => Instrument::all().next().unwrap().id().to_string(),
                "voice" => Voice::general().id().to_string(),
                _ => "words".to_string(),
            });
        let credited = CreditedAs::from_columns(key, words, "[]").unwrap();
        assert_eq!(credited.section(), *section, "{key}");
    }
}
