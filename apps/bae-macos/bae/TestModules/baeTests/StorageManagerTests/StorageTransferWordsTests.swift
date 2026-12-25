import BaeKit
import Foundation
import Testing

@testable import StorageManager

/// The words of a transfer's bytes, speed and percent.
@Suite("Storage transfer words")
struct StorageTransferWordsTests {
    @Test("bytes done, speed and percent read in the locale's words")
    func desktopFileSizeProgressRateAndPercent() throws {
        let en = Locale(identifier: "en_US")
        let ja = Locale(identifier: "ja_JP")
        let done = ShownFileSize(bytes: 1_000_000).text(locale: ja)
        let total = ShownFileSize(bytes: 4_000_000).text(locale: ja)

        #expect(
            ShownBytesProgress(done: 1_000_000, total: 4_000_000)
                .text(locale: ja) == "\(total)中\(done)"
        )
        #expect(ShownFileSize.rate(bytesPerSecond: nil) == nil)
        #expect(ShownFileSize.rate(bytesPerSecond: 0) == nil)
        let rate = try #require(
            ShownFileSize.rate(bytesPerSecond: 1_000_000)
        )
        #expect(TransferThroughput.text(rate, locale: en) == "1 MB/s")
        #expect(StreamLabelKind.percentText(nil, locale: en) == "")
        #expect(StreamLabelKind.percentText(0, locale: en) == "0%")
        #expect(StreamLabelKind.percentText(100, locale: en) == "100%")
    }
}
