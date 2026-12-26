import Foundation
import Testing

@testable import StorageCells

@Suite("Storage table layout")
struct StorageTableLayoutTests {
    /// Widths `0` and `-0` are equal numbers that JSON writes differently, so
    /// layouts that differ in nothing else are equal only when the comparison
    /// reads their columns and not their stored text.
    @Test("layouts are equal when their columns are")
    func layoutsOfEqualColumnsAreEqual() throws {
        func layout(releaseWidth: CGFloat) throws -> StorageTableLayout {
            var columns = StorageTableLayout.standard.columns
            columns[0].width = releaseWidth
            return try #require(StorageTableLayout(holding: columns))
        }
        let zero = try layout(releaseWidth: 0)
        let negativeZero = try layout(releaseWidth: -0.0)

        #expect(zero.columns == negativeZero.columns)
        #expect(zero.rawValue != negativeZero.rawValue)
        #expect(zero == negativeZero)
    }
}
