import BaeKit

extension BridgeRawTrackEdit {
    /// The track with `change` made to it. A change of its artists leaves it
    /// as it is: the row's artist field has them.
    func applying(_ change: BridgeTrackChange) -> BridgeRawTrackEdit {
        var track = self
        if case .title(let title) = change {
            track.title = title
        }
        return track
    }
}
