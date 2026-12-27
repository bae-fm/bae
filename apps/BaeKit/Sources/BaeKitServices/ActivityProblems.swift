import BaeKit

/// Which problems the Activity panel or sheet lists and which of them the
/// person has dismissed: the app's own, then a failure to read sync's state,
/// then sync's failure, then a full disk that stopped a write, then the
/// Subsonic server not running. A dismissed problem stays out of the list and
/// the button's warning while it stays listed.
public struct ActivityProblems: Equatable {
    /// Every problem listed, in the panel's order.
    public let listed: [ActivityProblemID]
    /// The listed problems the person hasn't dismissed.
    public let shown: [ActivityProblemID]

    /// `subsonic` is nil on a device that runs no Subsonic server.
    public init(
        app: [AppProblem],
        indicator: BridgeSyncIndicator?,
        error: DisplayError?,
        subsonic: BridgeSubsonicStatus?,
        dismissed: Set<ActivityProblemID>
    ) {
        var listed = app.map(\.id)
        if error != nil {
            listed.append(.syncStatusUnread)
        }
        if indicator?.failure.flatMap({ DisplayError($0) }) != nil {
            listed.append(.syncFailure)
        }
        if indicator?.fullDisk.flatMap({ DisplayError($0) }) != nil {
            listed.append(.fullDisk)
        }
        if case .notRunning? = subsonic {
            listed.append(.subsonicNotRunning)
        }
        self.listed = listed
        shown = listed.filter { !dismissed.contains($0) }
    }

    public var needsAttention: Bool {
        !shown.isEmpty
    }
}
