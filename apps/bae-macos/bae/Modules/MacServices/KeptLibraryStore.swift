import BaeKit
import Foundation

/// Whether this Mac keeps the open library, and how it serves it, as core last
/// said. It is written by the value subscription alone, and read by the Sync
/// page.
@MainActor
@Observable
public final class KeptLibraryStore {
    /// Nil before core's first word.
    public private(set) var kept: BridgeKeptLibrary?

    public init(kept: BridgeKeptLibrary? = nil) {
        self.kept = kept
    }

    func apply(_ kept: BridgeKeptLibrary) {
        guard self.kept != kept else { return }
        self.kept = kept
    }
}
