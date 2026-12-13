import BaeKit

extension BridgeBarcodeRow {
    /// The only barcode row of a pressing.
    static func alone(_ barcode: String) -> BridgeBarcodeRow {
        BridgeBarcodeRow(barcode: barcode, place: .filledAlone)
    }

    /// The rows of `barcodes`, each in its place in the list.
    static func rows(_ barcodes: [String]) -> [BridgeBarcodeRow] {
        barcodes.enumerated()
            .map { index, barcode in
                BridgeBarcodeRow(
                    barcode: barcode,
                    place: .inList(at: index, count: barcodes.count)
                )
            }
    }
}
