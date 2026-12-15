use super::super::*;

mirror_enum! {
    BridgePersonStanding = bae_import::PersonStanding,
    from_core: pub fn,
    variants: {
        Library { image },
        New { suggested: (opt each BridgeSuggestedPerson) },
    },
}

mirror_enum! {
    BridgePeopleStanding = bae_import::PeopleStanding,
    from_core: pub fn,
    variants: {
        Library,
        New,
        SomeNew { count },
    },
}

mirror_struct! {
    BridgeArtistField = bae_import::ArtistField,
    from_core: pub fn,
    fields: { standing: (BridgePeopleStanding), credits: (each BridgeStandingCredit) },
}

mirror_struct! {
    BridgeSuggestedPerson = bae_import::SuggestedPerson,
    from_core: pub fn,
    fields: { artist: (BridgeExistingPerson), image },
}

mirror_struct! {
    BridgeStandingCredit = bae_import::StandingCredit,
    from_core: pub fn,
    fields: { credited: (BridgeCredited), standing: (BridgePersonStanding) },
}
