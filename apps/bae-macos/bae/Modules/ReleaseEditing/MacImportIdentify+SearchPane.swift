import BaeKit
import BaeKitStore
import MacServices
import SwiftUI

extension MacImportIdentify {
    // MARK: - Shared search pane builder

    /// The import-flow services a search pane drives: search and identify on
    /// `importer`, candidate state on `importStore`. The opening surface owns
    /// what selecting a result does.
    struct ImportServices {
        let importer: Importer
        let importStore: ImportStore
        let bugReporter: BugReports
    }

    /// Which candidate a search pane renders. Core marks the pane's row that
    /// holds the release it linked the candidate to.
    struct SearchPaneInput {
        let candidate: Candidate
        let key: Data
        /// What is in flight for this key: the run whose verdict and ledger
        /// the pane shows. `nil` when nothing is running for it.
        let read: CandidateIdentifyRead?
        /// Which section is open: a folder candidate's as core's session
        /// says, the release editor's own.
        let openSection: FindOnlineSection
        /// Open one section: for a folder candidate, a move core makes.
        let onOpenSection: (FindOnlineSection) -> Void
        /// Keep the folder's own draft over what its lookup offered; `nil`
        /// for a library release, which has no folder draft to keep.
        let onKeepOwnDraft: (() -> Void)?
        /// Link the folder to the album the offered pressings are of, its
        /// pressing unknown; `nil` for a library release, which has no folder
        /// to link.
        let onLinkSharedAlbum: (() -> Void)?
        /// Take the candidate off the identification queue and leave the
        /// pane; `nil` for a library release, which is never queued.
        let onCancelIdentification: (() -> Void)?
        /// Fetch again the cover of the pick, whose fetch failed; `nil` for a
        /// library release, whose identification picks no cover.
        let onRetryCover: (() -> Void)?
    }

    /// `onSelect` owns what picking a pressing means for the surface that
    /// opened the pane. Import applies it to the candidate draft; the release
    /// editor applies it to the form it holds for the library release.
    ///
    /// `onBack` is the pane's way out, back to the draft it was opened from.
    @MainActor
    @ViewBuilder
    static func buildSearchPane(
        services: ImportServices,
        input: SearchPaneInput,
        openSettings: @escaping () -> Void,
        onBack: (() -> Void)?,
        onSelect: @escaping (Pressing) -> Void
    ) -> some View {
        let key = input.key
        let importStore = services.importStore
        let state = searchPaneState(
            input: input,
            importStore: importStore,
            reportingTo: services.bugReporter
        )

        MacFindOnlineContainer { showsDiscogsBar, onDismissDiscogsBar in
            findOnline(
                PaneWiring(
                    services: services,
                    input: input,
                    state: state,
                    openSettings: openSettings,
                    onBack: onBack,
                    onSelect: onSelect
                ),
                showsDiscogsBar: showsDiscogsBar,
                onDismissDiscogsBar: onDismissDiscogsBar
            )
        }
        // The pane's own view state — the form's focus, the set-aside rows —
        // is this candidate's: another candidate's pane starts on its own.
        .id(key)
    }

    /// What the pane is built from: the candidate's input, its state, and the
    /// surface's own ways out and of picking a pressing.
    private struct PaneWiring {
        let services: ImportServices
        let input: SearchPaneInput
        let state: ImportSearchState
        let openSettings: () -> Void
        let onBack: (() -> Void)?
        let onSelect: (Pressing) -> Void
    }

    /// The candidate the pane's controls act on, by its key and source, and
    /// the services they act through.
    private struct PaneTarget {
        let services: ImportServices
        let key: Data
        let source: CandidateSource
    }

    /// The pane, with what each of its controls does for this candidate.
    @MainActor
    private static func findOnline(
        _ wiring: PaneWiring,
        showsDiscogsBar: Bool,
        onDismissDiscogsBar: @escaping () -> Void
    ) -> MacFindOnline {
        let (services, input, state, openSettings, onBack, onSelect) = (
            wiring.services, wiring.input, wiring.state,
            wiring.openSettings, wiring.onBack, wiring.onSelect
        )
        // The controls' closures capture the candidate's key and source, never
        // the candidate: SwiftUI compares what a closure captures to find
        // whether a view's inputs changed, and copies of one candidate can
        // compare as changed.
        let target = PaneTarget(
            services: services,
            key: input.key,
            source: input.candidate.source
        )
        let (key, importStore) = (target.key, services.importStore)
        return MacFindOnline(
            state: state,
            onBack: onBack,
            onCancelIdentification: input.onCancelIdentification,
            form: input.candidate.search,
            onCommitForm: { form in
                importStore.commitSearchForm(form, forKey: key)
            },
            onSearch: { form in
                startSearch(
                    importer: services.importer,
                    importStore: importStore,
                    key: key,
                    form: form
                )
            },
            onRetrySearch: {
                retrySearch(
                    importer: services.importer,
                    importStore: importStore,
                    key: key
                )
            },
            onOpenSettings: openSettings,
            // The chip acts on one identifier; that change goes to core, and
            // the run that reads the changed choices starts from there.
            onToggleLookup: { edit in
                editLookupChoices(edit, on: target)
            },
            // Re-asking what failed is asking for the run again: it reads
            // its inputs afresh, and the response cache answers the lookups
            // that had already succeeded. Where those inputs live is what
            // differs — the same split `onToggleLookup` makes.
            onRetryFailed: {
                rerunIdentification(target)
            },
            onRetryCover: input.onRetryCover,
            // The words go to core as a change to what the candidate's
            // identification searches by, and the run that reads them starts
            // from there.
            onEditTitleSearch: { album, artist in
                editTitleSearch(album: album, artist: artist, on: target)
            },
            onSelect: onSelect,
            onKeepOwnDraft: input.onKeepOwnDraft,
            onLinkSharedAlbum: input.onLinkSharedAlbum,
            openSection: input.openSection,
            onOpenSection: input.onOpenSection,
            showsDiscogsBar: showsDiscogsBar,
            onDismissDiscogsBar: onDismissDiscogsBar
        )
    }

    /// Search by the words the person left in the title chip, in place of
    /// what the draft calls the release.
    @MainActor
    private static func editTitleSearch(
        album: String,
        artist: String,
        on target: PaneTarget
    ) {
        editLookupChoices(
            .searchBy(album: album, artist: artist),
            on: target
        )
    }

    /// Run identification again from the choices core holds: a folder's stored
    /// ones, or a library release's for its session.
    @MainActor
    private static func rerunIdentification(_ target: PaneTarget) {
        let (services, key) = (target.services, target.key)
        let (importStore, source) = (services.importStore, target.source)
        UnansweredCommand.task(counting: services.importer.unanswered) {
            do {
                switch source {
                case .releaseReIdentify(let releaseId):
                    try await services.importer.autoIdentifyRelease(releaseId)
                case .folder:
                    try await services.importer.rerunIdentifyForCandidate(key)
                }
            }
            catch is CancellationError {}
            catch { importStore.reportFailure(error) }
        }
    }

    /// Send one change to what this candidate's identification asks about
    /// and counts; core makes it to the choices it holds and starts the run
    /// that reads them. A folder's choices are stored with it; a library
    /// release's are held for its re-identify session, and each change runs
    /// it again. Striking a number out asks nothing of a folder's providers;
    /// the same answers come back ranked by it.
    @MainActor
    private static func editLookupChoices(
        _ edit: BridgeLookupChoiceEdit,
        on target: PaneTarget
    ) {
        let (services, key) = (target.services, target.key)
        let importStore = services.importStore
        switch target.source {
        case .releaseReIdentify(let releaseId):
            UnansweredCommand.task(counting: services.importer.unanswered) {
                do {
                    try await services.importer.editReleaseLookupChoices(
                        releaseId,
                        edit
                    )
                }
                catch is CancellationError {}
                catch { importStore.reportFailure(error) }
            }
        case .folder:
            // Core states a failure on the pane; one it could not store is
            // told here.
            UnansweredCommand.task(counting: services.importer.unanswered) {
                do {
                    _ = try await services.importer.editCandidateLookupChoices(
                        key,
                        edit
                    )
                }
                catch is CancellationError {}
                catch { importStore.reportFailure(error) }
            }
        }
    }

    /// The pane's read-only state snapshot from the candidate and the pick the
    /// store is reading for it.
    @MainActor
    private static func searchPaneState(
        input: SearchPaneInput,
        importStore: ImportStore,
        reportingTo bugReporter: BugReports
    ) -> ImportSearchState {
        let candidate = input.candidate
        let isActionable =
            switch candidate.source {
            case .folder: candidate.head?.actionable == true
            // A library release has no folder to be kept from.
            case .releaseReIdentify: true
            }
        // Before the reader has values, none of the five reads has answered.
        let read = input.read ?? CandidateIdentifyRead()
        return ImportSearchState(
            identification: read.runtime.map {
                Identification(
                    state: IdentifyState(shown: $0.identifyState),
                    hasGroups: $0.hasGroups,
                    musicBrainzBusy: $0.musicbrainzBusy
                )
            },
            matches: read.cards.map {
                $0.groups.map {
                    ReleaseGroup(bridge: $0, reportingTo: bugReporter)
                }
            },
            error: candidate.error,
            search: read.typedSearch,
            loadingPick: importStore.loadingPick(forKey: input.key),
            releaseSelectionFailure: importStore.releaseSelectionFailure(
                forKey: input.key
            ),
            isImporting: candidate.head?.takesPicks == false,
            isActionable: isActionable,
            // The signals the search head carries — the run's while one
            // reads the folder, else the stored ones — feed the form's
            // suggestion pools and its scanning indicator.
            signals: read.searchHead.value?.signals
                .map(Signals.init(bridge:)),
            artworkImage: read.searchHead.value?.artworkImage,
            needsYou: candidate.live?.needsYou,
        )
    }
}
