import BaeKit

extension BridgeRawLabelEdit {
    /// A fixture's label row, whose id names what it opened with.
    init(name: String, catalogNumber: String) {
        self.init(
            id: "label \(name) \(catalogNumber)",
            name: name,
            catalogNumber: catalogNumber
        )
    }
}

extension BridgeLabelRow {
    /// The only label row of a pressing.
    static func alone(name: String, catalogNumber: String) -> BridgeLabelRow {
        BridgeLabelRow(
            label: BridgeRawLabelEdit(name: name, catalogNumber: catalogNumber),
            place: .filledAlone,
            removalName: name
        )
    }

    /// The rows of `labels`, each in its place in the list.
    static func rows(_ labels: [BridgeRawLabelEdit]) -> [BridgeLabelRow] {
        labels.enumerated()
            .map { index, label in
                BridgeLabelRow(
                    label: label,
                    place: .inList(at: index, count: labels.count),
                    // Core names a row with no label by its number.
                    removalName: label.name.isEmpty
                        ? label.catalogNumber : label.name
                )
            }
    }
}
