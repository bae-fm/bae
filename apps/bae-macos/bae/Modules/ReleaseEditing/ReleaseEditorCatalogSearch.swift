import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The catalog search under a library release's key: picking a pressing
/// applies it to the session at once and goes back to the draft.
struct ReleaseEditorCatalogSearch: View {
    @CountsBody(ReleaseEditorCatalogSearch.self)
    private var countsBody

    let session: ReleaseMetadataEditSession
    /// The section the search is open on.
    let section: FindOnlineSection
    /// The key core runs the release's catalog search under.
    let searchKey: Data
    let onOpenSection: (FindOnlineSection) -> Void
    let onBack: () -> Void

    @Environment(Importer.self)
    private var importer
    @Environment(ImportStore.self)
    private var importStore
    @Environment(\.openSettingsWindow)
    private var openSettings
    @Environment(SettingsNavigation.self)
    private var settingsNavigation
    @Environment(BugReports.self)
    private var bugReports

    /// The search is of one release, so it has a follower of its own.
    @State
    private var follower = CandidateIdentifyFollower()

    var body: some View {
        Group {
            if let candidate = importStore.reIdentifyCandidates[searchKey] {
                CandidateRuntimeReader(
                    candidate: candidate,
                    follower: follower
                ) { shown, read, _ in
                    MacImportIdentify.buildSearchPane(
                        services: MacImportIdentify.ImportServices(
                            importer: importer,
                            importStore: importStore,
                            bugReporter: bugReports
                        ),
                        input: MacImportIdentify.SearchPaneInput(
                            candidate: shown,
                            key: shown.key,
                            read: read,
                            openSection: section,
                            onOpenSection: onOpenSection,
                            // A library release has no folder draft to keep.
                            onKeepOwnDraft: nil,
                            // Nor a folder to link to an album.
                            onLinkSharedAlbum: nil,
                            // Its runs start straight away, never waiting on
                            // the identification queue.
                            onCancelIdentification: nil,
                            // Nor picks anything whose cover is fetched.
                            onRetryCover: nil
                        ),
                        openSettings: {
                            settingsNavigation.open(
                                .import,
                                present: { openSettings() }
                            )
                        },
                        onBack: onBack,
                        onSelect: { pressing in
                            onBack()
                            session.apply(pressing.link)
                        }
                    )
                }
                // A search is of one release: another key starts a new pane.
                .id(searchKey)
                .frame(maxWidth: .infinity)
                .card()
            }
        }
        .countsLayout(countsBody)
    }
}
