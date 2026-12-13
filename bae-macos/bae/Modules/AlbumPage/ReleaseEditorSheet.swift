import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import ReleaseEditing
import SwiftUI

/// The library's presentation of the one release editor, opened by the album
/// detail's Edit… item.
struct ReleaseEditorSheet: View {
    @CountsBody(ReleaseEditorSheet.self)
    private var countsBody

    let displayName: String
    let onClose: @MainActor @Sendable () -> Void
    /// The save landed; receives the album the release is on after it.
    let onSaved: @MainActor @Sendable (String) -> Void

    @State
    private var session: ReleaseMetadataEditSession
    @Environment(Playback.self)
    private var playback

    init(
        releaseId: String,
        displayName: String,
        opened: OpenedReleaseEdit,
        commands: ReleaseEditCommands,
        onSaved: @escaping @MainActor @Sendable (String) -> Void,
        onClose: @escaping @MainActor @Sendable () -> Void
    ) {
        self.init(
            session: ReleaseMetadataEditSession(
                releaseId: releaseId,
                opened: opened,
                commands: commands
            ),
            displayName: displayName,
            onSaved: onSaved,
            onClose: onClose
        )
    }

    /// The sheet over `session`, the editor of the release `displayName`
    /// names.
    init(
        session: ReleaseMetadataEditSession,
        displayName: String,
        onSaved: @escaping @MainActor @Sendable (String) -> Void,
        onClose: @escaping @MainActor @Sendable () -> Void
    ) {
        self.displayName = displayName
        self.onClose = onClose
        self.onSaved = onSaved
        _session = State(initialValue: session)
    }

    var body: some View {
        VStack(spacing: 0) {
            header
            ScrollView {
                ReleaseEditorView(
                    session: session,
                    displayName: displayName,
                    onPlayTrack: playTrack,
                    images: .release,
                    onSaved: onSaved
                )
                .padding(ThemeSpace.section)
            }
        }
        // When someone deletes the release while its editor is open, the
        // sheet closes.
        .onChange(of: session.releaseGone) { _, gone in
            if gone { onClose() }
        }
        // However the sheet goes, its work stops; what it did not save goes
        // with its session.
        .onDisappear { session.cancelTasks() }
        .background(Theme.surfaceElevated)
        .countsLayout(countsBody)
    }

    /// Play the release from `trackId`, as a row of its album does.
    private func playTrack(_ trackId: String) {
        playback.playRelease(session.releaseId, trackId, false)
    }

    /// How much narrower and shorter than its host the sheet sits.
    nonisolated private static let hostMargin: CGFloat = 80

    /// The sheet's size on a window of size `host`.
    nonisolated static func sheetSize(in host: CGSize) -> CGSize {
        CGSize(
            width: min(
                host.width,
                min(1_100, max(760, host.width - hostMargin))
            ),
            height: min(
                host.height,
                min(1_000, max(600, host.height - hostMargin))
            )
        )
    }

    private var header: some View {
        MacModalHeader(title: "Edit release", subtitle: displayName) {
            MacButton("Close") { onClose() }
                .keyboardShortcut(.cancelAction)
        }
    }
}
