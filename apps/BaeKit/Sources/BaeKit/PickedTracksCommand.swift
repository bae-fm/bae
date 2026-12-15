/// What a command on tracks a person picked does: it takes the list they were
/// picked in and their ids in no order, and core puts the tracks in the order
/// the list shows them.
public typealias PickedTracksCommand =
    @Sendable (_ list: BridgeTrackList, _ trackIds: [String]) -> Void
