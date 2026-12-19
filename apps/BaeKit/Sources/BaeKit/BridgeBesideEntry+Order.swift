extension BridgeBesideEntry {
    /// `rows` with `moved` at this place, or nil when `rows` lacks the entry
    /// the place is beside. `rows` need not contain `moved`.
    public func order(
        _ rows: [BridgePlaylistEntryRow],
        moving moved: BridgePlaylistEntryRow
    ) -> [BridgePlaylistEntryRow]? {
        var order = rows.filter { $0.positionId != moved.positionId }
        let (beside, offset) =
            switch self {
            case .before(let positionId): (positionId, 0)
            case .after(let positionId): (positionId, 1)
            }
        guard let at = order.firstIndex(where: { $0.positionId == beside })
        else { return nil }
        order.insert(moved, at: at + offset)
        return order
    }
}
