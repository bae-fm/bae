import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI
import UniformTypeIdentifiers

/// The Picture row of You: this person's picture, or their initials while
/// they have none, with Choose…, which opens the system's panel for picking an
/// image, and Remove, shown while they have a picture. The picked file's bytes
/// go to bae, which makes the avatar from them; the row keeps drawing the
/// current picture until the write returns.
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
    @Environment(Sync.self)
    private var sync

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Picture") {
            HStack(spacing: ThemeSpace.related) {
                if profile.avatarVersion != nil {
                    MacButton("Remove") {
                        run { try await sync.setAvatar(nil) }
                    }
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
        guard filePanels.runModal(panel) == .OK, let url = panel.url
        else { return }
        run {
            let bytes = try await Task.detached { try Data(contentsOf: url) }
                .value
            try await sync.setAvatar(bytes)
        }
    }
}
