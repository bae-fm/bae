import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI
import UniformTypeIdentifiers

/// The Picture row of You: this person's picture, or their initials while
/// they have none, with Choose…, which opens the system's panel for picking an
/// image, and Remove, shown while they have a picture. The picked file's bytes
/// go to bae, which makes the avatar from them; the row keeps drawing the
/// current picture until the write returns.
///
/// Core does not keep the order of two picture writes, so the app writes them
/// one at a time, in the order the person made them, after the pane closes
/// too.
struct PictureRow: View {
    @CountsBody(PictureRow.self)
    private var countsBody

    let profile: BridgeProfile
    /// Whether another change of the page is still running.
    let busy: Bool
    /// Runs a write of the page, which shows its failure.
    let run: (@escaping () async throws -> Void) -> Void

    @Environment(\.filePanels)
    private var filePanels
    @Environment(BugReports.self)
    private var bugReports
    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Picture") {
            HStack(spacing: ThemeSpace.related) {
                if profile.avatarVersion != nil {
                    MacButton("Remove") { write { nil } }
                        .disabled(busy)
                }
                MacButton("Choose…") { choose() }
                    .disabled(busy)
            }
        }
        .lead { Avatar(profile: profile, size: 28) }
    }

    private func choose() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        panel.canChooseDirectories = false
        do {
            guard
                let url = try filePanels.runModal(
                    panel,
                    reportingTo: bugReports
                )
            else {
                return
            }
            write {
                try await Task.detached { try Data(contentsOf: url) }.value
            }
        }
        catch {
            run { throw error }
        }
    }

    /// Write the picture `read` returns, or clear it with none.
    private func write(_ read: @escaping @Sendable () async throws -> Data?) {
        let (sync, commandCount) = (sync, commandCount)
        run {
            try await sync.pictureWrites.perform(counting: commandCount) {
                try await sync.setAvatar(try await read())
            }
        }
    }
}
