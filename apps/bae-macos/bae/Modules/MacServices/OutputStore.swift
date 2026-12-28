import BaeKit
import BaeKitStore
import SwiftUI

/// The streams of how far the writing of files has got: the percent each
/// exporting release has reached, and the share of each running save of one
/// track. A stream hands each new value, up to four a second, to the native
/// view drawing it, so a step runs no SwiftUI update. The queue's entries are
/// the Storage Manager inspector's, read for one release in core.
@MainActor
@Observable
public final class OutputStore {
    /// The latest percent of each exporting release.
    nonisolated let percents: LatestStream<UInt8>
    /// The share each running save of one track has written, by track id,
    /// which the rows of the track show.
    public nonisolated let trackSaves: LatestStream<Double>

    /// A store whose streams the subscription fills, or, for a shot,
    /// streams holding fixed values.
    public init(
        percents: LatestStream<UInt8> = .exportPercents(),
        trackSaves: LatestStream<Double> = .trackSaveShares()
    ) {
        self.percents = percents
        self.trackSaves = trackSaves
    }

    /// The percent of an exporting release, which the stream hands the native
    /// views.
    public nonisolated func exportProgress(forRelease releaseId: String)
        -> LatestSource<UInt8>
    {
        percents.source(for: releaseId)
    }
}
