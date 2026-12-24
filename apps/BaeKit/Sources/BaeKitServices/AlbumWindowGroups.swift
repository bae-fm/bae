import BaeKit
import Observation

/// The artists' groups that the rows of the album list's window are in, as
/// the list's view last named them. A view observes them apart from the
/// list's rows.
@MainActor
@Observable
public final class AlbumWindowGroups {
    /// Empty before a view answers.
    public private(set) var named: [BridgeAlbumGridWindowGroup] = []

    public init() {}

    /// The groups that an answer of the view names.
    public func take(_ groups: [BridgeAlbumGridWindowGroup]) {
        if named != groups {
            named = groups
        }
    }
}
