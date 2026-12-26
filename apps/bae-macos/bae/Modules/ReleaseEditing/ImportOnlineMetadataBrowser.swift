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
        CandidateRuntimeReader(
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
                        onMovePane(shownKey, .openSection($0))
                    },
                    onKeepOwnDraft: { keepOwnDraft(shownKey) },
                    onLinkSharedAlbum: { linkSharedAlbum(shownKey) },
                    onCancelIdentification: {
                        cancelIdentification(shownKey)
                    }
                ),
                openSettings: {
                    settingsNavigation.open(
                        .import,
                        present: { openSettings() }
                    )
                },
                onBack: { onMovePane(shownKey, .back) },
                onSelect: { pressing in
                    MacImportIdentify.applyMetadata(
                        importer: importer,
                        importStore: importStore,
                        endEditing: endEditing,
                        key: shownKey,
                        application: .pick(pressing.link)
                    )
                }
            )
            .disabled(isPrevious)
        }
        .frame(maxWidth: .infinity)
        .card()
        .countsLayout(countsBody)
    }

    /// Keep the candidate's own draft over what its lookup offered.
    private func keepOwnDraft(_ candidateKey: Data) {
        answerLookup(candidateKey) {
            try await importer.keepCandidateDraft(candidateKey)
        }
    }

    /// Take the candidate off the identification queue, and go back to the
    /// draft once it is off, as Back does.
    private func cancelIdentification(_ candidateKey: Data) {
        UnansweredCommand.task(counting: importer.unanswered) {
            do {
                try await importer.cancelCandidateIdentification(candidateKey)
                onMovePane(candidateKey, .back)
            }
            catch is CancellationError {}
            catch { importStore.reportFailure(error) }
        }
    }

    /// Link the candidate to the album the offered pressings are of, its
    /// pressing unknown.
    private func linkSharedAlbum(_ candidateKey: Data) {
        answerLookup(candidateKey) {
            try await importer.linkCandidateSharedAlbum(candidateKey)
        }
    }

    /// Answer the candidate's lookup with `write`, a pane command, and go back
    /// to the draft once core holds it. Its failure is stated on the pane,
    /// from what core stored.
    private func answerLookup(
        _ candidateKey: Data,
        _ write:
            @escaping @MainActor () async throws -> BridgePaneOutcome
    ) {
        importer.draftChangeTasks(of: candidateKey)
            .start(
                counting: importer.unanswered
            ) {
                do {
                    if try await importer.writeDraft(
                        candidateKey,
                        after: endEditing,
                        write
                    ) == .done {
                        onMovePane(candidateKey, .picked)
                    }
                }
                catch is CancellationError {}
                catch { importStore.reportFailure(error) }
            }
    }
}
