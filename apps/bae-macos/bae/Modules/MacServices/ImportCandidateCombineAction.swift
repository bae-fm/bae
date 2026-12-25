import BaeKit
import Foundation

/// Combining the folders selected at the press into one release. The order the
/// folders play in, their disc layout and the release name are core's — all
/// three become the combined candidate's own draft, which the pane edits and
/// "Keep as Separate Releases" undoes. The folders that go in are those of
/// `keys` the list shows.
///
/// ImportSelection selects the combined release, and the action reveals it
/// while the person is still in Import.
/// A failure leaves the selection as it was, for another attempt.
@MainActor
public struct ImportCandidateCombineAction {
    let selection: ImportSelection
    let keys: Set<Data>
    let uiStore: UiStore

    public init(
        selection: ImportSelection,
        keys: Set<Data>,
        uiStore: UiStore
    ) {
        self.selection = selection
        self.keys = keys
        self.uiStore = uiStore
    }

    public func run() async {
        do {
            let key = try await selection.combine(keys)
            try Task.checkCancellation()
            uiStore.revealImportCandidateIfImporting(key)
        }
        catch is CancellationError {}
        catch {
            uiStore.showError(error)
        }
    }
}
