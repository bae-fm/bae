import AppKit
import BaeKit
import BaeKitServices
import MacComponents
import MacServices
import SwiftUI
import UniformTypeIdentifiers

/// Runs the writes of one person's pictures for the view that shows them and
/// stops them when that view goes away. A failed write shows its error.
@MainActor
public final class PictureWriter {
    public init() {}

    private var tasks: [Task<Void, Never>] = []

    /// Run `body` on the person `personId`.
    public func write(
        _ writes: PersonWrites,
        _ personId: String,
        _ uiStore: UiStore,
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        tasks.append(
            Task {
                do {
                    try await body(writes, personId)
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
    public func addPicture(
        _ panels: any FilePanelPresenter,
        _ writes: PersonWrites,
        _ personId: String,
        _ uiStore: UiStore,
        onAdded: @escaping @MainActor (String) -> Void = { _ in }
    ) {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        guard panels.runModal(panel) == .OK, let url = panel.url
        else { return }
        write(writes, personId, uiStore) { writes, personId in
            onAdded(
                try await writes.keepPicture(
                    personId,
                    try Data(contentsOf: url)
                )
            )
        }
    }

    public func cancel() {
        for task in tasks { task.cancel() }
        tasks = []
    }
}
