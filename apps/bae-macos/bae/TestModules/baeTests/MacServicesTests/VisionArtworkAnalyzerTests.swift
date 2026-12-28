import BaeKit
import Foundation
import Testing
import os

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

    /// Core reads pictures on threads that end only once no work is left, and
    /// nothing else frees what a read leaves in their autorelease pool.
    @Test
    func freesAPictureOnceItIsRead() async throws {
        let file = try picture("duplicate-codes", "png")
        let analyzer = analyzer
        let freed: Bool = try await withCheckedThrowingContinuation { done in
            Thread.detachNewThread {
                done.resume(
                    with: Result { try Self.frees(file, after: analyzer) }
                )
            }
        }
        #expect(freed)
    }

    /// Whether a copy of `file` is freed by the time `analyzer` has read it.
    private static func frees(
        _ file: Data,
        after analyzer: VisionArtworkAnalyzer
    ) throws -> Bool {
        let freed = OSAllocatedUnfairLock(initialState: false)
        let bytes = UnsafeMutableRawBufferPointer.allocate(
            byteCount: file.count,
            alignment: 1
        )
        file.copyBytes(to: bytes)
        let address = try #require(bytes.baseAddress)
        var image: Data? = Data(
            bytesNoCopy: address,
            count: bytes.count,
            deallocator: .custom { address, _ in
                address.deallocate()
                freed.withLock { $0 = true }
            }
        )
        _ = try analyzer.analyze(image: #require(image))
        image = nil
        return freed.withLock { $0 }
    }
}
