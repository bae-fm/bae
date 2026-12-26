import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import MacComponents
import MacServices
import SwiftUI
import UniformTypeIdentifiers

/// Runs the writes of one person's pictures for the view that shows them and
/// stops them when that view goes away. A failed write shows its error.
@MainActor
public final class PictureWriter {
    public init() {}

    /// The person whose pictures a write changes, and the writes that change
    /// them.
    public struct Person {
        let writes: PersonWrites
        let id: String

        public init(_ writes: PersonWrites, _ id: String) {
            self.writes = writes
            self.id = id
        }
    }

    private var tasks: [Task<Void, Never>] = []

    /// Run `body` on `person`, counted in `commandCount` from now.
    public func write(
        _ person: Person,
        _ uiStore: UiStore,
        counting commandCount: UnansweredCount?,
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        tasks.append(
            UnansweredCommand.task(counting: commandCount) {
                do {
                    try await body(person.writes, person.id)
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

    /// The picture file the person chooses in the system's picker, or `nil`
    /// when they cancel.
    private static func choosePicture(
        _ panels: any FilePanelPresenter,
        reportingTo bugReporter: any BridgeBugReporter
    ) throws -> URL? {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        return try panels.runModal(panel, reportingTo: bugReporter)
    }

    /// The picture file the person chooses joins the kept pictures, and
    /// `onAdded` gets its id.
    public func addPicture(
        _ person: Person,
        _ uiStore: UiStore,
        counting commandCount: UnansweredCount?,
        choosingIn panels: any FilePanelPresenter,
        reportingTo bugReporter: any BridgeBugReporter,
        onAdded: @escaping @MainActor (String) -> Void = { _ in }
    ) {
        do {
            guard
                let url = try Self.choosePicture(
                    panels,
                    reportingTo: bugReporter
                )
            else { return }
            write(person, uiStore, counting: commandCount) {
                writes,
                personId in
                onAdded(
                    try await writes.keepPicture(
                        personId,
                        try Data(contentsOf: url)
                    )
                )
            }
        }
        catch {
            uiStore.showError(error)
        }
    }

    public func cancel() {
        for task in tasks { task.cancel() }
        tasks = []
    }
}
