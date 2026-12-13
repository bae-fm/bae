use super::super::*;

mirror_enum! {
    BridgePersonStanding = bae_import::PersonStanding,
    from_core: fn,
    variants: {
        Library { image },
        New { suggested: (opt each BridgeSuggestedPerson) },
    },
}

mirror_enum! {
    BridgePeopleStanding = bae_import::PeopleStanding,
    from_core: fn,
    variants: {
        Library,
        New,
        SomeNew { count },
    },
}

mirror_struct! {
    BridgeArtistField = bae_import::ArtistField,
    from_core: pub(crate) fn,
    fields: { standing: (BridgePeopleStanding), credits: (each BridgeStandingCredit) },
}

mirror_struct! {
    BridgeSuggestedPerson = bae_import::SuggestedPerson,
    from_core: fn,
    fields: { artist: (BridgeExistingPerson), image },
}

mirror_struct! {
    BridgeStandingCredit = bae_import::StandingCredit,
    from_core: fn,
    fields: { credited: (BridgeCredited), standing: (BridgePersonStanding) },
}

mirror_struct! {
    BridgeTrackUserEdit = bae_import::TrackUserEdit,
    from_core: pub(crate) fn,
    into_core: fn,
    fields: {
        title,
        person_assignments: (BridgeTrackPersonAssignments),
        file: (opt BridgeAudioFile),
    },
}

/// Not a `mirror_struct`: the app reads the pressing as one record, which
/// core keeps as what is typed beside what the pressing is.
impl BridgeReleaseUserEdit {
    pub(crate) fn from_core(edit: bae_import::ReleaseUserEdit) -> Self {
        let pressing = edit.pressing();
        let metadata = edit.metadata;
        Self {
            album_title: metadata.album_title,
            album_person_assignments: metadata
                .album_person_assignments
                .into_iter()
                .map(BridgeCredited::from_core)
                .collect(),
            album_year: metadata.album_year,
            pressing: BridgePressingEdit::from_core(pressing),
            tracks: metadata.tracks.into_iter().map(BridgeTrackUserEdit::from_core).collect(),
        }
    }
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeReleaseImage = bae_import::ReleaseImage,
    from_core: pub(crate) fn,
    fields: { file_id, name, source: (BridgeGallerySource), key: (BridgeCoverKey) },
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeReleaseEditHead = bae_import::ReleaseEditHead,
    from_core: pub(crate) fn,
    fields: {
        cover,
        source_audio: (opt BridgeSourceAudioSummary),
        records: (opt each BridgeReleaseRecord),
    },
}
