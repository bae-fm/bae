import BaeKit
import BaeKitStore
import Foundation
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import baeTestSupport

/// The side-pause countdown in Settings and on the prompt card. Core owns the
/// deadline and starts the next side; the UI only counts down to it.
@MainActor
@Suite("Side-pause countdown")
struct SidePauseCountdownTests {
    private static let resumesAtMs: Int64 = 1_767_225_605_000

    private static let resumesAt = Date(
        timeIntervalSince1970: TimeInterval(resumesAtMs) / 1000
    )

    /// The countdown core sends for the next side or disc.
    private static func countdown(_ key: String) -> BridgeCountdown {
        BridgeCountdown(key: key, until: resumesAt)
    }

    private static func prompt(
        _ ended: BridgeSideHeading
    ) -> BridgeSidePausePrompt {
        BridgeSidePausePrompt(
            id: "pause-1",
            ended: ended,
            countdown: nil
        )
    }

    /// `ms` milliseconds before the deadline.
    private static func before(_ ms: Int64) -> Date {
        Date(timeIntervalSince1970: TimeInterval(resumesAtMs - ms) / 1000)
    }

    private static func config(pauseBetweenSides: Bool) -> Config {
        PreviewData.makeConfigStore(
            libraryFullWidth: false,
            pauseBetweenSides: pauseBetweenSides
        )
        .config
    }

    @Test(
        "the countdown choice takes input only while pausing between sides is on"
    )
    func pickerFollowsThePauseSetting() {
        #expect(
            SidePauseCountdownPicker.isEnabled(
                for: Self.config(pauseBetweenSides: true)
            )
        )
        #expect(
            !SidePauseCountdownPicker.isEnabled(
                for: Self.config(pauseBetweenSides: false)
            )
        )
    }

    @Test("the picker offers Never and each length in order")
    func pickerOffersEveryChoice() {
        #expect(
            BridgeSidePauseCountdown.offered.map(\.seconds)
                == [nil, 5, 15, 30, 45, 60]
        )
        #expect(
            BridgeSidePauseCountdown.label(
                seconds: 5,
                locale: Locale(identifier: "en_US")
            ) == "5 seconds"
        )
    }

    @Test("seconds left round up and stop at zero")
    func secondsLeftRoundUp() {
        let countdown = Self.countdown(
            "core.playback.pause.side_ended.countdown"
        )
        func left(before ms: Int64) -> Int {
            countdown.secondsLeft(at: Self.before(ms))
        }
        #expect(left(before: 5_000) == 5)
        #expect(left(before: 4_001) == 5)
        #expect(left(before: 4_000) == 4)
        #expect(left(before: 1) == 1)
        #expect(left(before: 0) == 0)
        #expect(left(before: -3_000) == 0)
    }

    @Test("a wait of a day is sized by a few hundred lines")
    func longWaitMeasuresFewLines() {
        let countdown = Self.countdown(
            "core.playback.pause.side_ended.countdown"
        )
        func measured(left seconds: Int64) -> [Int] {
            countdown.secondsToMeasure(at: Self.before(seconds * 1000))
        }
        #expect(measured(left: 42) == Array(0...42))
        #expect(
            measured(left: 86_400)
                == Array(0...199) + Array(1_000...1_099)
                + Array(10_000...10_099)
        )
    }

    @Test("the card line names the medium and the seconds left")
    func cardLineCountsDown() {
        let side = Self.countdown("core.playback.pause.side_ended.countdown")
        let disc = Self.countdown("core.playback.pause.disc_ended.countdown")
        #expect(
            side.line(at: Self.before(5_000))
                == "The next side starts in 5 seconds."
        )
        #expect(
            side.line(at: Self.before(900))
                == "The next side starts in 1 second."
        )
        #expect(
            disc.line(at: Self.before(15_000))
                == "The next disc starts in 15 seconds."
        )
    }

    @Test("the card's checkbox names the kind of boundary that ended")
    func checkboxNamesTheBoundary() {
        #expect(
            Self.prompt(.sided(sideLetter: "A")).keepPausingLabel()
                == "Pause between sides"
        )
        #expect(
            Self.prompt(.disc(disc: 1)).keepPausingLabel()
                == "Pause between discs"
        )
    }

    @Test("the card's title names the side or disc that ended by its heading")
    func titleNamesTheHeading() {
        #expect(Self.prompt(.sided(sideLetter: "C")).title() == "Side C ended")
        #expect(Self.prompt(.disc(disc: 2)).title() == "Disc 2 ended")
    }

    @Test("the countdown settings strings ship in every locale")
    func countdownStringsHaveEveryLocalization() throws {
        let strings = try StringCatalog.strings()

        func locales(_ key: String) throws -> Set<String> {
            let entry = try #require(strings[key] as? [String: Any])
            let localizations = try #require(
                entry["localizations"] as? [String: Any]
            )
            return Set(localizations.keys)
        }

        let reference = try locales("Pause between sides and discs")
        for key in ["Resume automatically", "Never", "After %@"] {
            #expect(try locales(key) == reference, "\(key) is missing locales")
        }
    }

    @Test("a moment before 1970 counts below zero")
    func aClockSetBefore1970CountsBelowZero() {
        #expect(
            Date(timeIntervalSince1970: -1.5).millisecondsSince1970 == -1500
        )
    }
}
