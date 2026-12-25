import BaeKit
import Foundation
import Testing

@testable import MacServices

@Suite("VisionArtworkAnalyzer")
struct VisionArtworkAnalyzerTests {
    private final class BundleToken {}

    private let analyzer = VisionArtworkAnalyzer()

    private func picture(
        _ name: String,
        _ fileExtension: String
    ) throws -> Data {
        let url = try #require(
            Bundle(for: BundleToken.self)
                .url(forResource: name, withExtension: fileExtension)
        )
        return try Data(contentsOf: url)
    }

    @Test
    func filtersTrimmedLinesByGraphemesInReadingOrder() {
        let three = String(repeating: "e\u{301}", count: 3)
        let eighty = String(repeating: "👨‍👩‍👦", count: 80)
        let eightyOne = String(repeating: "a", count: 81)

        let lines = VisionArtworkAnalyzer.importLines([
            "  ab ",
            "  \(three) ",
            eightyOne,
            "\t\(eighty)\n",
            " LBL-1001 ",
        ])

        #expect(lines == [three, eighty, "LBL-1001"])
    }

    @Test
    func appliesOrientationBeforeImportPreparation() throws {
        let turned = try #require(
            analyzer.decode(data: picture("oriented-code", "jpg"))
        )
        // Stored 500 by 900, and read a quarter turn clockwise: 900 by 500.
        #expect(turned.orientation == .right)
        let turnedPrepared = try #require(analyzer.prepared(turned.image))
        #expect(turnedPrepared.width == 500)
        #expect(turnedPrepared.height == 900)

        let small = try #require(
            analyzer.decode(data: picture("duplicate-codes", "png"))
        )
        let enlarged = try #require(analyzer.prepared(small.image))
        #expect(enlarged.width == 800)
        #expect(enlarged.height == 467)
    }

    @Test
    func distinguishesBlankAndUnreadableImages() throws {
        let blank = try analyzer.analyze(image: picture("blank", "png"))
        #expect(blank.textLines.isEmpty)
        #expect(blank.barcodes.isEmpty)

        #expect(
            throws: BridgeArtworkUnreadable.Unreadable(
                detail: "the image couldn't be decoded"
            )
        ) {
            try analyzer.analyze(image: Data([1, 2, 3]))
        }
    }

    @Test
    func sharesOneDecodeBetweenBarcodeAndTextReaders() throws {
        let analysis = try analyzer.analyze(
            image: picture("duplicate-codes", "png")
        )
        #expect(analysis.barcodes == ["0123456789012"])
    }
}
