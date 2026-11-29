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
/// before asking (`onAsk`), removing it once the person confirmed, and
/// running again what a failed removal stopped at, listing the libraries
/// again (`relist`) after each removal. A removal that left the store but
/// not this iPhone's files for it goes to `onFilesRemain`.
@MainActor
struct ClosedLibraryRemoval {
    let removals: LibraryRemovals
    let relist: () async -> Void
    let onAsk: (PendingRemoval) -> Void
    let onFilesRemain: (DisplayError?) -> Void

    /// Read what removing `library` would lose, then ask. A library that
    /// opens is opened to count and closed again; one that can't open loses
    /// what it hasn't sent, uncounted. A failed count shows as the
    /// removals' failure.
    func ask(_ library: BridgeLibrary) {
        Task {
            guard let loss = await removals.loss(closedLibrary: library) else {
                return
            }
            onAsk(PendingRemoval(library: library, loss: loss))
        }
    }

    /// Remove the library once the person confirmed what it loses.
    func remove(_ confirmed: PendingRemoval) {
        Task {
            await withCheckedContinuation { finished in
                removals.remove(
                    closedLibrary: confirmed.library,
                    losing: confirmed.loss
                ) {
                    finished.resume()
                }
            }
            await relist()
            if removals.failed == nil, let unfinished = removals.unfinishedError {
                onFilesRemain(unfinished)
            }
        }
    }

    /// Run again what `failed` stopped at: the count, the removal the person
    /// confirmed, or the finishing of one that stopped partway.
    func retry(_ failed: FailedRemoval) {
        removals.dismissFailure()
        switch failed.retry {
        case .ask:
            ask(failed.library)
        case .remove(let loss):
            remove(PendingRemoval(library: failed.library, loss: loss))
        case .finish:
            Task {
                await withCheckedContinuation { finished in
                    removals.finishRemoving(library: failed.library) {
                        finished.resume()
                    }
                }
                await relist()
            }
        }
    }
}
