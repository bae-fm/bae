import BaeKit

/// The places a scene states for the rows of a list.
extension BridgeListPlace {
    /// The only row of a list, holding a value.
    static let filledAlone = BridgeListPlace(labelled: true, addsRow: true)
    /// The first of several rows.
    static let first = BridgeListPlace(labelled: true, addsRow: false)
    /// The last of several rows.
    static let last = BridgeListPlace(labelled: false, addsRow: true)

    /// The row's controls after a preview form adds or removes a row.
    static func inList(at index: Int, count: Int) -> BridgeListPlace {
        BridgeListPlace(labelled: index == 0, addsRow: index == count - 1)
    }
}
