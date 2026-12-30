//! Identify's states and progress as the JSON an MCP client reads: a field
//! copy of core's `IdentifyStateView`. Not `Serialize` derives on core's
//! types, because some of their leaves already serialize in a format of
//! their own, which differs from this one.

use super::*;

mirror_enum! {
    #[cfg(desktop)]
    AutomationNotAskedReason = bae_identify::NotAskedReason,
    from_core: pub(crate) fn,
    variants: { LeftOut, NoCatalog },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationLookupState = bae_identify::LookupView,
    from_core: pub(crate) fn,
    variants: {
        Queued,
        NotAsked { reason: (AutomationNotAskedReason) },
        LookingUp,
        Found { count, groups: (each AutomationReleaseGroup) },
        NoMatch,
        Failed { failure: (AutomationLookupFailure) },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationMediumConflict = bae_identify::MediumConflict,
    from_core: pub(crate) fn,
    variants: { CdRip, NotCdAudio },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationFolderCheck = bae_identify::FolderCheck,
    from_core: pub(crate) fn,
    variants: {
        SourceTracksUnknown,
        MediumDisagrees { folder: (AutomationMediumConflict) },
    },
}

mirror_struct! {
    #[cfg(desktop)]
    AutomationProviderCell = bae_identify::ProviderCell,
    from_core: pub(crate) fn,
    fields: { source: (AutomationLookupCatalog), lookup: (AutomationLookupState) },
}

mirror_struct! {
    #[cfg(desktop)]
    AutomationSignalValueRow = bae_identify::SignalValueRow,
    from_core: pub(crate) fn,
    fields: {
        value,
        excluded,
        cells: (each AutomationProviderCell),
    },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationDiscIdStep = bae_identify::DiscIdStepView,
    from_core: pub(crate) fn,
    variants: {
        Reading,
        Absent,
        NotCdAudio,
        Read { discs: (each AutomationDiscIdRow) },
    },
}

mirror_struct! {
    #[cfg(desktop)]
    AutomationDiscIdRow = bae_identify::DiscIdRow,
    from_core: pub(crate) fn,
    fields: {
        disc_id,
        lookup: (AutomationLookupState),
    },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationBarcodeStep = bae_identify::BarcodeStepView,
    from_core: pub(crate) fn,
    variants: {
        Absent,
        NoCodes,
        Rows { scanning, rows: (each AutomationSignalValueRow) },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationIsrcStep = bae_identify::IsrcStepView,
    from_core: pub(crate) fn,
    variants: {
        Reading,
        Absent,
        Read { shown, more_count, isrcs, lookup: (AutomationLookupState) },
    },
}

mirror_struct! {
    #[cfg(desktop)]
    AutomationCatalogCandidate = bae_identify::CatalogCandidateView,
    from_core: pub(crate) fn,
    fields: { value },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationCatalogStep = bae_identify::CatalogStepView,
    from_core: pub(crate) fn,
    variants: {
        NoneFound,
        Numbers {
            scanning,
            rows: (each AutomationSignalValueRow),
            candidates: (each AutomationCatalogCandidate),
            candidate_count,
        },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    AutomationSearchStep = bae_identify::SearchStepView,
    from_core: pub(crate) fn,
    variants: {
        NotNeeded,
        Waiting { album, artist },
        Searched { album, artist, cells: (each AutomationProviderCell) },
    },
}

mirror_struct! {
    #[cfg(desktop)]
    AutomationIdentifyRun = bae_identify::IdentifyRunView,
    from_core: pub(crate) fn,
    fields: {
        providers: (each AutomationLookupCatalog),
        disc_id: (AutomationDiscIdStep),
        barcode: (AutomationBarcodeStep),
        catalog: (AutomationCatalogStep),
        isrc: (AutomationIsrcStep),
        search: (AutomationSearchStep),
        artwork_image: (opt AutomationArtworkImageNumber),
    },
}

mirror_struct! {
    #[cfg(desktop)]
    AutomationArtworkImageNumber = bae_identify::signals::ArtworkImageNumber,
    from_core: pub(crate) fn,
    fields: { position, total },
}

impl AutomationCoverFailure {
    #[cfg(desktop)]
    pub(crate) fn from_core(failure: bae_identify::CoverFailure) -> Self {
        match failure {
            bae_identify::CoverFailure::Lookup(failure) => Self::Lookup {
                source: failure.source.into(),
                failure: AutomationLookupFailure::from_core(failure.failure),
            },
            bae_identify::CoverFailure::Other(error) => Self::Other { error: error.into() },
        }
    }
}

impl AutomationIdentifyFailure {
    /// Names core's one `SourceFailure` payload as two fields.
    #[cfg(desktop)]
    pub(crate) fn from_core(failure: bae_identify::IdentifyFailure) -> Self {
        use bae_identify::IdentifyFailure;
        match failure {
            IdentifyFailure::DiscId(failure) => {
                Self::DiscId { failure: AutomationLookupFailure::from_core(failure) }
            }
            IdentifyFailure::Barcode(failure) => Self::Barcode {
                source: failure.source.into(),
                failure: AutomationLookupFailure::from_core(failure.failure),
            },
            IdentifyFailure::Catalog(failure) => Self::Catalog {
                source: failure.source.into(),
                failure: AutomationLookupFailure::from_core(failure.failure),
            },
            IdentifyFailure::Search(failure) => Self::Search {
                source: failure.source.into(),
                failure: AutomationLookupFailure::from_core(failure.failure),
            },
            IdentifyFailure::Isrc(failure) => {
                Self::Isrc { failure: AutomationLookupFailure::from_core(failure) }
            }
            IdentifyFailure::Pressing(failure) => Self::Pressing {
                source: failure.source.into(),
                failure: AutomationLookupFailure::from_core(failure.failure),
            },
            IdentifyFailure::Album(failure) => Self::Album {
                source: failure.source.into(),
                failure: AutomationLookupFailure::from_core(failure.failure),
            },
        }
    }
}

impl AutomationAgreements {
    pub(crate) fn from_core(agreements: bae_identify::RowAgreements) -> Self {
        let bae_identify::RowAgreements { fields, notes } = agreements;
        let notes = notes
            .into_iter()
            .flatten()
            .map(|statement| AutomationNote {
                note: statement.value,
                catalogs: statement
                    .catalogs
                    .into_iter()
                    .map(AutomationLookupCatalog::from_core)
                    .collect(),
            })
            .collect();
        let bae_identify::Agreements {
            disc_id,
            barcode,
            catalog,
            label,
            year,
            country,
            title,
            artist,
        } = fields;
        Self { disc_id, barcode, catalog, label, year, country, title, artist, notes }
    }
}

/// Every release `view` offers or sets aside, as the library check reads it.
#[cfg(desktop)]
pub(crate) fn library_checks(
    view: &bae_identify::IdentifyStateView,
) -> Vec<bae_records::LibraryCheck> {
    use bae_identify::IdentifyStateView;
    let groups = match view {
        IdentifyStateView::Triangulating { cards, .. }
        | IdentifyStateView::Found { cards, .. }
        | IdentifyStateView::Failed { cards, .. } => cards.groups.as_slice(),
        IdentifyStateView::Idle
        | IdentifyStateView::NotFoundAnywhere { .. }
        | IdentifyStateView::ManualOnly { .. }
        | IdentifyStateView::Error { .. } => &[],
    };
    groups
        .iter()
        .flat_map(|group| group.pressings().chain(group.narrowed_out()))
        .flat_map(|pressing| &pressing.releases)
        .map(bae_records::LibraryCheck::from)
        .collect()
}

/// Mirror [`bae_identify::IdentifyStateView`] into the JSON enum, with
/// `library_statuses`, the live library check of every release it names.
#[cfg(desktop)]
pub(crate) fn automation_identify_state(
    view: bae_identify::IdentifyStateView,
    library_statuses: Vec<bae_records::LibraryStatus>,
) -> AutomationIdentifyState {
    use bae_identify::IdentifyStateView;
    match view {
        IdentifyStateView::Idle => AutomationIdentifyState::Idle,
        IdentifyStateView::Triangulating { run, cards, narrowed_out_count } => {
            AutomationIdentifyState::Triangulating {
                run: AutomationIdentifyRun::from_core(run),
                groups: cards.groups.into_iter().map(AutomationReleaseGroup::from_core).collect(),
                library_statuses: library_statuses
                    .into_iter()
                    .map(AutomationLibraryStatus::from_core)
                    .collect(),
                narrowed_out_count,
            }
        }
        IdentifyStateView::Found {
            run,
            cards,
            track_count,
            narrowed_out_count,
            decision,
            offers_shared_album,
            cover_failure,
        } => AutomationIdentifyState::Found {
            run: run.map(AutomationIdentifyRun::from_core),
            groups: cards.groups.into_iter().map(AutomationReleaseGroup::from_core).collect(),
            library_statuses: library_statuses
                .into_iter()
                .map(AutomationLibraryStatus::from_core)
                .collect(),
            track_count,
            narrowed_out_count,
            folder_check: decision.folder_check().cloned().map(AutomationFolderCheck::from_core),
            unattended_pick: decision.pick().map(str::to_string),
            offers_shared_album,
            cover_failure: cover_failure.map(AutomationCoverFailure::from_core),
        },
        IdentifyStateView::NotFoundAnywhere { run } => AutomationIdentifyState::NotFoundAnywhere {
            run: run.map(AutomationIdentifyRun::from_core),
        },
        IdentifyStateView::ManualOnly { track_count, run } => AutomationIdentifyState::ManualOnly {
            track_count,
            run: run.map(AutomationIdentifyRun::from_core),
        },
        IdentifyStateView::Error { failure } => AutomationIdentifyState::Error {
            failure: AutomationInternalFailure::from_core(failure),
        },
        IdentifyStateView::Failed {
            run,
            failure_lines,
            cards,
            narrowed_out_count,
            offers_shared_album,
        } => AutomationIdentifyState::Failed {
            run: run.map(AutomationIdentifyRun::from_core),
            // Automation lists every failure. A page that offers releases
            // decides how to split them.
            failure_lines: failure_lines
                .into_iter()
                .flat_map(|lines| lines.all)
                .map(AutomationIdentifyFailure::from_core)
                .collect(),
            groups: cards.groups.into_iter().map(AutomationReleaseGroup::from_core).collect(),
            library_statuses: library_statuses
                .into_iter()
                .map(AutomationLibraryStatus::from_core)
                .collect(),
            narrowed_out_count,
            offers_shared_album,
        },
    }
}

#[cfg(test)]
#[path = "identify_tests.rs"]
mod tests;
