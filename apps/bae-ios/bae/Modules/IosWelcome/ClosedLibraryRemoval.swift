import BaeKit
import BaeKitConcurrency
import BaeKitServices
import SwiftUI

/// A library the person is asked to remove, with what removing it loses.
struct PendingRemoval: Identifiable {
    let library: BridgeLibrary
    let loss: RemovalLoss

    var id: String { library.id }
}

/// The question before removing a library that isn't open, from where
/// libraries are listed: the count of what removing it would lose, which
/// the screen that asked stops when it goes (`stopCounting`), then the
/// question itself.
/// `IosWelcomeRemove` asks it and runs what the person answers.
@MainActor
@Observable
public final class ClosedLibraryRemoval {
    public init() {}

    /// The library the person is asked about, with what removing it loses.
    private(set) var pending: PendingRemoval?
    @ObservationIgnored
    private let counting = CancellableTaskSlot()

    /// Count what removing `library` would lose, then ask. A library that
    /// opens is opened to count and closed again; one that can't open loses
    /// what it hasn't sent, uncounted. A failed count shows as the
    /// removals' failure.
    public func ask(_ library: BridgeLibrary, in removals: LibraryRemovals) {
        counting.replace(
            "removal count of \(library.id)",
            counting: removals.unanswered
        ) {
            await removals.loss(closedLibrary: library)
        } then: { [weak self] loss in
            guard let loss else { return }
            self?.pending = PendingRemoval(library: library, loss: loss)
        }
    }

    /// The person answered the question.
    func answered() {
        pending = nil
    }

    /// Stop a count still running, as the screen that asked goes.
    public func stopCounting() {
        counting.cancel()
    }
}
