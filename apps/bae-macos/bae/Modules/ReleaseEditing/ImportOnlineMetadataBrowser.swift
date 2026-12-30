import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// Find online for the candidate, with what is in flight for it: the run whose
/// state it shows while one is live, and the search's answers.
struct ImportOnlineMetadataBrowser: View, Equatable {
    @CountsBody(ImportOnlineMetadataBrowser.self)
    private var countsBody

    let candidate: Candidate
    /// The store the candidate comes from, which its form and picks write.
    let importStore: ImportStore
    /// The window's follower of identification, which keeps the previous
    /// candidate's results while this one's reads are out.
    let identifyFollower: CandidateIdentifyFollower
    let endEditing: @MainActor (Data) async -> Task<CommitAnswer, Never>
    /// Move the pane of the candidate with this key as the person asked.
    let onMovePane: (Data, PaneMove) -> Void

    @Environment(Importer.self)
    private var importer
    @Environment(\.openSettingsWindow)
    private var openSettings
    @Environment(SettingsNavigation.self)
    private var settingsNavigation
    @Environment(BugReports.self)
    private var bugReports

    /// Whether the two pages show the same of the same candidate: each value
    /// of the candidate that `MacImportIdentify.buildSearchPane` reads is
    /// compared here. The page does not show the candidate's draft, so a change
    /// to the draft, as the pick of a pressing makes before the page closes,
    /// runs no body here. The page's actions act on the candidate's key,
    /// through services that stay while the window shows.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        let (one, other) = (lhs.candidate, rhs.candidate)
        return one.key == other.key
            && one.source == other.source
            && one.panePosition.findOnlineSection
                == other.panePosition.findOnlineSection
            && one.search == other.search
            && one.error == other.error
            && one.head?.takesPicks == other.head?.takesPicks
            && one.head?.actionable == other.head?.actionable
            && one.live?.needsYou == other.live?.needsYou
    }

    var body: some View {
        // The pane's closures capture these and the candidate's key, never
        // this view with its candidate: SwiftUI compares what a closure
        // captures to find whether a view's inputs changed, and copies of one
        // candidate can compare as changed.
        let actions = Actions(
            importer: importer,
            importStore: importStore,
            endEditing: endEditing,
            onMovePane: onMovePane
        )
        let (importer, importStore, bugReports) = (
            importer, importStore, bugReports
        )
        let (settingsNavigation, openSettings) = (
            settingsNavigation, openSettings
        )
        return CandidateRuntimeReader(
            candidate: candidate,
            follower: identifyFollower
        ) {
            shown,
            read,
            isPrevious in
            // The previous candidate's pane stays until this one's reads
            // have answered. The store no longer holds that candidate, so
            // its buttons stay inert.
            let shownKey = shown.key
            MacImportIdentify.buildSearchPane(
                services: MacImportIdentify.ImportServices(
                    importer: importer,
                    importStore: importStore,
                    bugReporter: bugReports
                ),
                input: MacImportIdentify.SearchPaneInput(
                    candidate: shown,
                    key: shownKey,
                    read: read,
                    openSection: shown.panePosition.findOnlineSection,
                    onOpenSection: {
                        actions.onMovePane(shownKey, .openSection($0))
                    },
                    onKeepOwnDraft: {
                        actions.apply(.keepOwnDraft, to: shownKey)
                    },
                    onLinkSharedAlbum: {
                        actions.apply(.linkSharedAlbum, to: shownKey)
                    },
                    onCancelIdentification: {
                        actions.cancelIdentification(shownKey)
                    },
                    onRetryCover: {
                        actions.retryCover(shownKey)
                    }
                ),
                openSettings: {
                    settingsNavigation.open(
                        .import,
                        present: { openSettings() }
                    )
                },
                onBack: { actions.onMovePane(shownKey, .back) },
                onSelect: { pressing in
                    actions.apply(.pick(pressing.link), to: shownKey)
                }
            )
            .disabled(isPrevious)
        }
        .frame(maxWidth: .infinity)
        .card()
        .countsLayout(countsBody)
    }

    /// What the page's controls do to the candidate with a key, through
    /// services that stay while the window shows.
    private struct Actions {
        let importer: Importer
        let importStore: ImportStore
        let endEditing: @MainActor (Data) async -> Task<CommitAnswer, Never>
        let onMovePane: (Data, PaneMove) -> Void

        /// Answer the candidate's lookup with `application`.
        @MainActor
        func apply(
            _ application: MetadataApplication,
            to candidateKey: Data
        ) {
            MacImportIdentify.applyMetadata(
                importer: importer,
                importStore: importStore,
                endEditing: endEditing,
                key: candidateKey,
                application: application
            )
        }

        /// Fetch again the cover of the candidate's pick. A command that
        /// fails is stated on the pane from what core stored.
        @MainActor
        func retryCover(_ candidateKey: Data) {
            UnansweredCommand.task(counting: importer.unanswered) {
                do {
                    _ = try await importer.retryCandidateCover(candidateKey)
                }
                catch is CancellationError {}
                catch { importStore.reportFailure(error) }
            }
        }

        /// Take the candidate off the identification queue, and go back to
        /// the draft once it is off, as Back does.
        @MainActor
        func cancelIdentification(_ candidateKey: Data) {
            UnansweredCommand.task(counting: importer.unanswered) {
                do {
                    try await importer.cancelCandidateIdentification(
                        candidateKey
                    )
                    onMovePane(candidateKey, .back)
                }
                catch is CancellationError {}
                catch { importStore.reportFailure(error) }
            }
        }
    }
}
