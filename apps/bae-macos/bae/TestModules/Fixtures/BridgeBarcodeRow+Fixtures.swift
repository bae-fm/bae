import BaeKit

extension BridgeRawBarcodeEdit {
    /// A fixture's barcode row, whose id names what it opened with.
    init(code: String) {
        self.init(id: "barcode \(code)", code: code)
    }
}

extension BridgeBarcodeRow {
    /// The only barcode row of a pressing.
    static func alone(_ code: String) -> BridgeBarcodeRow {
        BridgeBarcodeRow(
            barcode: BridgeRawBarcodeEdit(code: code),
            place: .filledAlone
        )
    }

    /// The rows of `barcodes`, each in its place in the list.
    static func rows(_ barcodes: [BridgeRawBarcodeEdit]) -> [BridgeBarcodeRow] {
        barcodes.enumerated()
            .map { index, barcode in
                BridgeBarcodeRow(
                    barcode: barcode,
                    place: .inList(at: index, count: barcodes.count)
                )
            }
    }
}
