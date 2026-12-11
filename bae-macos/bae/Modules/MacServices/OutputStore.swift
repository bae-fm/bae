import BaeKit
import BaeKitStore
import SwiftUI

/// The stream of the percent each exporting release has reached. The stream
/// hands each new percent, up to four a second, to the native view drawing
/// that release's export, so a step runs no SwiftUI update. The queue's entries are the Storage Manager
/// inspector's, read for one release in core.
@MainActor
@Observable
public final class OutputStore {
    /// The latest percent of each exporting release.
    nonisolated let percents: LatestStream<UInt8>

    /// A store whose stream the subscription fills, or, for a shot, a
    /// stream holding fixed percents.
    public init(percents: LatestStream<UInt8> = .exportPercents()) {
        self.percents = percents
    }

    /// The percent of an exporting release, which the stream hands the native
    /// views.
    public nonisolated func exportProgress(forRelease releaseId: String)
        -> LatestSource<UInt8>
    {
        percents.source(for: releaseId)
    }
}
