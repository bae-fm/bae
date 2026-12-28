import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The release editor's save shows no spinner while it waits on local work,
/// and an apply, which can wait on the network, shows the step the apply's
/// row holds to name what it waits on. The save that reads audio files names
/// them beside a spinner, which the `mac.album.edit.reading-file` shot shows.
@MainActor
@Suite("Release editor waits")
struct ReleaseEditorWaitTests {
    @Test("a save shows no spinner")
    func savingShowsNoSpinner() async throws {
        let session = heldSession()
        try await hosted(session) { host in
            session.save(presence: ScreenPresence(), uiStore: UiStore()) { _ in
            }
            try await Wait.until { session.isBusy }
            try await SnapshotTestSupport.settle(host)
            let spinners = SnapshotTestSupport.descendants(of: host)
                .filter { $0 is NSProgressIndicator }
            #expect(spinners.isEmpty, "drew \(spinners)")
            session.cancelTasks()
        }
    }

    @Test("an apply shows its step")
    func applyingFollowsItsSteps() async throws {
        let session = heldSession()
        try await hosted(session) { host in
            #expect(!showsStep(host))

            session.apply(MappingFixtures.link)
            try await Wait.until { session.isBusy }
            // The step reaches the line through its subscription, after
            // the apply starts, so the test waits for the line to draw it.
            try await Wait.untilLaidOut(host) { showsStep(host) }
            session.cancelTasks()
        }
    }

    @Test("an apply says MusicBrainz is busy")
    func applyingSaysMusicBrainzIsBusy() async throws {
        let session = heldSession(step: .musicBrainzBusy)
        try await hosted(session) { host in
            session.apply(MappingFixtures.link)
            let window = try #require(host.window)
            try await Wait.untilLaidOut(host) { showsStep(host) }
            try await SnapshotTestSupport.settle(host)
            let words =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the editor"
                )
                .nodes.compactMap(\.textWords)
            #expect(
                words.contains("MusicBrainz is busy. Waiting…"),
                "the editor shows \(words)"
            )
            session.cancelTasks()
        }
    }

    /// A session whose save and apply never finish, so the editor stays on
    /// its wait, with each apply at `step`.
    private func heldSession(
        step: BridgeCatalogApplyStep = .fetchingCover(catalog: .discogs)
    ) -> ReleaseMetadataEditSession {
        let release = PreviewData.releaseEdit(trackCount: 2)
        let values = release.values
        let held = ReleaseEditFormCommands(
            setField: { _, _ in values },
            changeLabels: { _ in values },
            changeBarcodes: { _ in values },
            setPressingFact: { _ in values },
            editAlbumPeople: { _ in values },
            changeTrack: { _, _ in values },
            apply: { _, _ in try await Task.neverAnswers() },
            applyFileTags: { values },
            clear: { values },
            unlink: {},
            setAlbum: { _ in },
            setSheetPlace: { _, _ in },
            setSheetFile: { _, _, _ in },
            facts: { release.draft.facts },
            formDelivered: {},
            cancel: { values },
            save: { _ in try await Task.neverAnswers() }
        )
        let opened = OpenedReleaseEdit(
            values: values,
            facts: release.draft.facts,
            parts: PreviewReleaseEditSession(release: release).parts(),
            form: held
        )
        return ReleaseMetadataEditSession(
            releaseId: "release-test",
            opened: opened,
            commands: ReleaseEditCommands(
                open: { _ in opened },
                albumSearch: { _ in .fixed([]) },
                catalogApply: {
                    FixedCatalogApply(step: step)
                }
            )
        )
    }

    private func hosted(
        _ session: ReleaseMetadataEditSession,
        _ body: @MainActor (NSView) async throws -> Void
    ) async throws {
        let size = NSSize(width: 1_000, height: 700)
        try await AppHostedWindow.with(
            ReleaseEditorView(
                session: session,
                displayName: "Album Title",
                images: .release,
                onSaved: { _ in }
            )
            .frame(width: size.width, height: size.height)
            // The session opens no release of the library, so the library
            // answers its artist assignments from the preview's rows.
            .environment(PreviewData.artistAssignmentsLibrary()),
            in: .mainWindow,
            size: size
        ) { _, host in
            // The editor draws nothing until the reads send each part of the
            // session.
            try await Wait.until { session.isLoaded }
            try await SnapshotTestSupport.settle(host)
            try await body(host)
        }
    }

    /// Whether the editor shows an apply's step: the step's bar.
    private func showsStep(_ host: NSView) -> Bool {
        SnapshotTestSupport.descendants(of: host)
            .contains { $0 is ProgressTrackNSView && !$0.visibleRect.isEmpty }
    }
}
