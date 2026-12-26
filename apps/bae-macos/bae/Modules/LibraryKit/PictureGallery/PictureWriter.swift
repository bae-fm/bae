import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import MacComponents
import MacServices
import SwiftUI
import UniformTypeIdentifiers

/// Runs the writes of one person's pictures. A write runs to its end, also
/// after the view that started it closes. A failed write shows its error.
@MainActor
public enum PictureWriter {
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

    /// Run `body` on `person`, counted in `commandCount` from now.
    public static func write(
        _ person: Person,
        _ uiStore: UiStore,
        counting commandCount: UnansweredCount?,
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await body(person.writes, person.id)
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    /// The picture file the person chooses in the system's picker, or `nil`
    /// when they cancel.
    private static func choosePicture(
        _ panels: any FilePanelPresenter,
        reportingTo bugReporter: any BridgeBugReporter
    ) throws -> URL? {
        let panel = panels.makeOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        return try panel.runModal(reportingTo: bugReporter)
    }

    /// The picture file the person chooses joins the kept pictures, and
    /// `onAdded` gets its id.
    public static func addPicture(
        _ person: Person,
        _ uiStore: UiStore,
        counting commandCount: UnansweredCount?,
        choosingIn panels: any FilePanelPresenter,
        reportingTo bugReporter: any BridgeBugReporter,
        onAdded: @escaping @MainActor (String) -> Void = { _ in }
    ) {
        guard
            let url = uiStore.chosen({
                try choosePicture(panels, reportingTo: bugReporter)
            })
        else { return }
        write(person, uiStore, counting: commandCount) { writes, personId in
            onAdded(
                try await writes.keepPicture(
                    personId,
                    try Data(contentsOf: url)
                )
            )
        }
    }
}
