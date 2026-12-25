import BaeKit
import Foundation
import Testing

/// A label formats its text again only when what it shows changes.
@Suite("Shown text")
struct ShownTextTests {
    @Test("two byte counts that read alike format once")
    func desktopFileSizeReusesRoundedText() {
        var renderings = 0
        var label = ShownText<ShownFileSize> { size, locale in
            renderings += 1
            return size.text(locale: locale)
        }
        let kilobyte = ShownFileSize(bytes: 1_000).text(locale: .current)

        #expect(label.text(for: ShownFileSize(bytes: 1_001)) == kilobyte)
        #expect(label.text(for: ShownFileSize(bytes: 1_049)) == kilobyte)
        #expect(renderings == 1)
        #expect(
            label.text(for: ShownFileSize(bytes: 1_050))
                == ShownFileSize(bytes: 1_100).text(locale: .current)
        )
        #expect(renderings == 2)
    }

    @Test("a playing time formats once for each second")
    func desktopDurationRetainsTheClockWithinASecond() {
        var renderings = 0
        var label = ShownText<BridgeDurationClock> { clock, locale in
            renderings += 1
            return DurationClock.render(clock, locale: locale)
        }

        for ms: Int64 in [60_000, 60_250, 60_999, 61_000] {
            _ = label.text(for: bridgeClock(ms: ms))
        }

        #expect(renderings == 2)
    }
}
