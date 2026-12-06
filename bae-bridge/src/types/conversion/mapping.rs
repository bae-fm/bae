use super::super::*;

mirror_enum! {
    BridgeSheetBindingOffer = bae_import::folder_scanner::SheetBindingOffer,
    from_core: pub(crate) fn,
    variants: { Offered, RefusedCodec { codec }, RefusedTiming, RefusedUnreadable },
}

mirror_struct! {
    BridgeSheetBindingOption = bae_import::folder_scanner::SheetBindingOption,
    from_core: pub(crate) fn,
    fields: { file_id, name, offer: (BridgeSheetBindingOffer) },
}

mirror_struct! {
    BridgeSheetReferenceOptions = bae_import::folder_scanner::SheetReferenceOptions,
    from_core: pub(crate) fn,
    fields: {
        file_reference,
        bound: (opt BridgeMappingContainer),
        options: (each BridgeSheetBindingOption),
    },
}

impl BridgePressingEdit {
    pub(super) fn from_core(pressing: bae_types::pressing::Pressing) -> Self {
        let bae_types::pressing::Pressing { typed, facts } = pressing;
        let bae_types::pressing::TypedPressing { year, labels, barcodes } = typed;
        Self {
            year,
            labels: labels.into_iter().map(BridgeReleaseLabel::from_core).collect(),
            barcodes,
            facts: BridgePressingFacts::from_core(facts),
        }
    }
}

mirror_enum! {
    BridgeAudioFile = bae_import::AudioFile,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: {
        Standalone { file_id },
        SheetSlice { file_id, sheet_id, index },
    },
}

mirror_struct! {
    BridgeMediumSide = bae_types::mediums::MediumSide,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { medium, side },
}

impl BridgeSheetPlace {
    pub(crate) fn into_core(self) -> bae_import::folder_scanner::SheetPlace {
        use bae_import::folder_scanner::SheetPlace;
        match self {
            Self::On { side } => SheetPlace::On(side.into_core()),
            Self::Ignored => SheetPlace::Ignored,
        }
    }
}

mirror_struct! {
    BridgeSheetSideChoice = bae_records::DbSheetSideChoice,
    from_core: pub(crate) fn,
    fields: { side: (BridgeMediumSide), heading: (BridgeTrackSide) },
}

mirror_enum! {
    BridgeMappingRole = bae_import::MappingRole,
    from_core: fn,
    variants: {
        Audio,
        Document,
        Image,
        DamagedImage,
        DamagedAudio { damage: (crate::types::BridgeAudioDamage) },
        Other,
    },
}

impl BridgeMappingFile {
    pub(crate) fn from_core(file: bae_import::MappingFile) -> Self {
        let bae_import::MappingFile { file_id, name, size, audition, role } = file;
        BridgeMappingFile {
            role: BridgeMappingRole::from_core(role),
            audition: audition.map(BridgeFileAudition::from_core),
            file_id,
            name,
            size,
        }
    }
}

impl BridgeFileAudition {
    fn from_core(audition: bae_import::FileAudition) -> Self {
        let bae_import::FileAudition { target, previewing } = audition;
        BridgeFileAudition { target: BridgePreviewTarget::from_core(target), previewing }
    }
}

mirror_struct! {
    BridgeMappingContainer = bae_import::MappingContainer,
    from_core: fn,
    fields: { file_id, name },
}

impl BridgeSheetGroup {
    fn from_core(sheet: bae_import::SheetGroup) -> Self {
        let bae_import::SheetGroup {
            sheet_id,
            name,
            bound,
            bound_audio,
            unbound_references,
            assigned,
            side_choices,
        } = sheet;
        BridgeSheetGroup {
            sheet_id,
            name,
            bound: BridgeSheetBound::from_core(bound),
            bound_audio: BridgeSheetBoundAudio::from_core(bound_audio),
            unbound_references: unbound_references.map(|references| {
                references.into_iter().map(BridgeSheetReferenceOptions::from_core).collect()
            }),
            assigned: assigned.map(BridgeSheetSideChoice::from_core),
            side_choices: side_choices.into_iter().map(BridgeSheetSideChoice::from_core).collect(),
        }
    }
}

mirror_enum! {
    BridgeSheetBoundAudio = bae_import::SheetBoundAudio,
    from_core: fn,
    variants: {
        None,
        One(reference: (BridgeSheetReferenceOptions)),
        Several(references: (each BridgeSheetReferenceOptions)),
    },
}

mirror_enum! {
    BridgeSheetBound = bae_import::SheetBound,
    from_core: fn,
    variants: {
        Describes(container: (BridgeMappingContainer)),
        DescribesFiles { audio_file_count },
        Unresolved { requested },
        RefusedCodec { codec },
        RefusedTiming,
    },
}

impl BridgeMappingImage {
    pub(crate) fn from_core(image: bae_import::MappingImage) -> Self {
        let bae_import::MappingImage { file_id, name, file } = image;
        BridgeMappingImage { file_id, name, file: BridgeFileVersion::from_core(file) }
    }
}

impl BridgeTrackTableRow {
    fn from_core(row: bae_import::TrackTableRow) -> Self {
        let bae_import::TrackTableRow {
            track,
            source,
            audition,
            position,
            length_ms,
            listed_length_ms,
            artist,
        } = row;
        BridgeTrackTableRow {
            track: BridgeRawTrackEdit::from_core(track),
            source: match source {
                bae_import::TrackSource::File { name } => BridgeTrackSource::File { name },
                bae_import::TrackSource::SheetSlice { start_ms } => BridgeTrackSource::SheetSlice {
                    start: BridgeDurationClock::of_length(start_ms),
                },
            },
            audition: match audition {
                bae_import::TrackAudition::Preview(audition) => BridgeTrackAudition::Preview {
                    audition: BridgeFileAudition::from_core(audition),
                },
                bae_import::TrackAudition::LibraryTrack => BridgeTrackAudition::LibraryTrack,
                bae_import::TrackAudition::Unsaved => BridgeTrackAudition::Unsaved,
            },
            position,
            length: BridgeDurationClock::of_length(length_ms),
            listed_length: listed_length_ms.map(BridgeDurationClock::of_length),
            artist: BridgeTrackArtistDisplay::from_core(artist),
        }
    }
}

mirror_enum! {
    BridgeTrackArtistDisplay = bae_import::TrackArtistDisplay,
    from_core: fn,
    variants: {
        Own(field: (BridgeArtistField)),
        AlbumArtist,
        Empty,
    },
}

mirror_enum! {
    BridgeTrackTableRun = bae_import::TrackTableRun,
    from_core: fn,
    variants: {
        Track(row: (BridgeTrackTableRow)),
        Sheet {
            sheet: (BridgeSheetGroup),
            rows: (each BridgeTrackTableRow),
        },
    },
}

mirror_struct! {
    BridgeTrackTableSide = bae_import::TrackTableSide,
    from_core: pub(crate) fn,
    fields: {
        side: (BridgeTrackSide),
        runs: (each BridgeTrackTableRun),
    },
}

mirror_enum! {
    BridgeMappingFileRow = bae_import::MappingFileRow,
    from_core: pub(crate) fn,
    variants: {
        File(file: (BridgeMappingFile)),
        Sheet(sheet: (BridgeSheetGroup)),
    },
}
