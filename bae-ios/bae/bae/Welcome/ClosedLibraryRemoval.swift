import BaeKit
import SwiftUI

/// A library the person is asked to remove, with what removing it loses.
struct PendingRemoval: Identifiable {
    let library: BridgeLibrary
    let loss: RemovalLoss

    var id: String { library.id }
}

/// Removing a library that isn't open from where libraries are listed,
/// through the process's removals: counting what removing it would lose
/// before asking, removing it once the person confirmed, and running again
/// what a failed removal stopped at, listing the libraries again
/// (`relist`) after each removal. A removal that left the store but not
/// this iPhone's files for it goes to `onFilesRemain`.
@MainActor
struct ClosedLibraryRemoval {
    let removals: LibraryRemovals
    let relist: () async -> Void
    let onFilesRemain: (DisplayError?) -> Void

    /// What removing `library` would lose, for the person to confirm. A
    /// library that opens is opened to count and closed again; one that
    /// can't open loses what it hasn't sent, uncounted. Nil after a failed
    /// count, which shows as the removals' failure, or when the caller
    /// stopped waiting.
    func ask(_ library: BridgeLibrary) async -> PendingRemoval? {
        guard let loss = await removals.loss(closedLibrary: library),
            !Task.isCancelled
        else {
            return nil
        }
        return PendingRemoval(library: library, loss: loss)
    }

    /// Remove the library once the person confirmed what it loses. The
    /// removal runs to its end even when the screen that asked goes.
    func remove(_ confirmed: PendingRemoval) async {
        await removals.remove(closedLibrary: confirmed.library, losing: confirmed.loss).value
        await relist()
        if removals.failed == nil, let unfinished = removals.unfinishedError {
            onFilesRemain(unfinished)
        }
    }

    /// Run again what `failed` stopped at: the count, which `ask` runs,
    /// the removal the person confirmed, or the finishing of one that
    /// stopped partway.
    func retry(_ failed: FailedRemoval, ask: (BridgeLibrary) -> Void) {
        removals.dismissFailure()
        switch failed.retry {
        case .ask:
            ask(failed.library)
        case .remove(let loss):
            Task { await remove(PendingRemoval(library: failed.library, loss: loss)) }
        case .finish:
            Task {
                await removals.finishRemoving(library: failed.library).value
                await relist()
            }
        }
    }
}
