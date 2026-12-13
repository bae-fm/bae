import BaeKit

extension BridgeBarcodeRow {
    /// The only barcode row of a pressing.
    static func alone(_ barcode: String) -> BridgeBarcodeRow {
        BridgeBarcodeRow(barcode: barcode, place: .filledAlone)
    }
}
