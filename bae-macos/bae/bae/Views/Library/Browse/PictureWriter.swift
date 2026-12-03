import AppKit
import BaeKit
import SwiftUI
import UniformTypeIdentifiers

/// Runs the writes of one person's pictures for the view that shows them and
/// stops them when that view goes away. A failed write shows its error.
@MainActor
final class PictureWriter {
    private var tasks: [Task<Void, Never>] = []

    /// Run `body` on the person `artistId`.
    func write(
        _ writes: PersonWrites,
        _ artistId: String,
        _ uiStore: UiStore,
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        tasks.append(
            Task {
                do {
                    try await body(writes, artistId)
                }
                catch is CancellationError {
                    return
                }
                catch {
                    uiStore.showError(error)
                }
            }
        )
    }

    /// Open the system's picker; the picked file joins the kept pictures, and
    /// `onAdded` gets its id.
    func addPicture(
        _ writes: PersonWrites,
        _ artistId: String,
        _ uiStore: UiStore,
        onAdded: @escaping @MainActor (String) -> Void = { _ in }
    ) {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else { return }
        write(writes, artistId, uiStore) { writes, artistId in
            onAdded(
                try await writes.keepPicture(
                    artistId,
                    try Data(contentsOf: url)
                )
            )
        }
    }

    func cancel() {
        for task in tasks { task.cancel() }
        tasks = []
    }
}
