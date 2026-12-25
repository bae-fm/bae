import BaeKit
import Foundation
import Testing

@Suite("Desktop dates")
struct DesktopDatesTests {
    @Test("a sync under a second old reads as one second old")
    func desktopDatesSubsecondSyncReadsAsElapsed() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        #expect(
            (now - 0.25).agoLine(now: now, locale: Locale(identifier: "en_US"))
                == "1 second ago"
        )
    }

    @Test("a time follows the locale's clock, and a cooldown names its end")
    func desktopDatesFormatClockAndRetry() throws {
        let german = Locale(identifier: "de_DE")
        let newYork = try #require(TimeZone(identifier: "America/New_York"))
        // 2026-03-08T19:09:00Z, after New York's spring change.
        let millis: Int64 = 1_772_996_940_000

        #expect(
            HistoryWords.time(millis, locale: german, timeZone: newYork)
                == "15:09"
        )
        let english = HistoryWords.time(
            millis,
            locale: Locale(identifier: "en_US"),
            timeZone: newYork
        )
        #expect(english.hasPrefix("3:09") && english.hasSuffix("PM"))
        #expect(
            HistoryWords.time(millis, locale: german, timeZone: .gmt)
                == "19:09"
        )

        let until = Date(timeIntervalSince1970: Double(millis) / 1000)
        let line = try #require(
            BridgeSyncRetryOutcome.coolingDown(until: until).failure?.line
        )
        #expect(
            line.contains(until.formatted(date: .abbreviated, time: .omitted))
        )
        #expect(
            line.contains(until.formatted(date: .omitted, time: .shortened))
        )
    }
}
