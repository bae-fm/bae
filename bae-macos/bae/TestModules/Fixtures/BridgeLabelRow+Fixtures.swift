import BaeKit

extension BridgeLabelRow {
    /// The only label row of a pressing.
    static func alone(name: String, catalogNumber: String) -> BridgeLabelRow {
        BridgeLabelRow(
            label: BridgeRawLabelEdit(name: name, catalogNumber: catalogNumber),
            place: .filledAlone
        )
    }
}
