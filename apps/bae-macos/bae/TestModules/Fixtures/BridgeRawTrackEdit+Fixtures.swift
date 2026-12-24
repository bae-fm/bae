import BaeKit

extension BridgeRawTrackEdit {
    /// The row with `change` made to it, as core changes a row.
    func applying(_ change: BridgeTrackChange) -> BridgeRawTrackEdit {
        var track = self
        switch change {
        case .title(let title):
            track.title = title
        case .artists(let edit):
            let own: [BridgeCredited] =
                if case .explicit(let assignments) = personAssignments {
                    assignments
                }
                else { [] }
            track.personAssignments = .explicit(
                assignments: bridgeCreditsAfter(credits: own, edit: edit)
            )
        }
        return track
    }
}
