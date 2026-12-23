import FakeCore
import QuartzCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// The person closes an album's detail, and the grid draws it while it closes.
///
/// Spec, §2.1, *How the album grid moves*: on a Mac, a closing detail's buttons
/// are turned off, so they take no click and no keyboard focus. Tab passes
/// over a turned-off button whether or not the Mac's Keyboard navigation is on,
/// which a test cannot turn on, so the tests read the buttons.
@MainActor
@Suite("Closing an album's detail")
struct ClosingDetailTests {
    @Test("A closing detail's buttons are turned off")
    func aClosingDetailsButtonsAreTurnedOff() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)
            let buttons = try Self.detailButtons(in: run)

            try await Self.holdingMotion(in: run) {
                try await run.click(card: title)

                try await Self.untilTurnedOff(buttons, in: run)
            }
        }
    }

    @Test("A detail opened again while it closes has its buttons turned on")
    func aDetailOpenedAgainHasItsButtonsTurnedOn() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)
            let buttons = try Self.detailButtons(in: run)

            try await Self.holdingMotion(in: run) {
                try await run.click(card: title)
                try await Self.untilTurnedOff(buttons, in: run)

                try await run.click(card: title)

                // The closing motion cannot end, so the detail that comes
                // back is the one that was closing. Its page's reads answer
                // as it comes back, and the fake hands each answer on only
                // when asked.
                let line = try #require(run.fake).line
                try await Self.untilIdle {
                    _ = try FakeSettling.unsettled(line: line, windowWork: nil)
                    let returned = Self.listedDetailButtons(in: run)
                    return run.target.uiStore.selectedAlbumId != nil
                        && returned.count == buttons.count
                        && returned.allSatisfy(\.enabled)
                }
            }
        }
    }

    /// The open detail's buttons that only the detail has.
    private static func detailButtons(in run: GridWindow) throws
        -> [ProcessElement]
    {
        let buttons = listedDetailButtons(in: run)
        try #require(
            buttons.count == 3,
            "the detail has \(buttons.flatMap(\.names))"
        )
        return buttons
    }

    /// Those of the detail's Close, Play and Details buttons that the window
    /// lists now.
    private static func listedDetailButtons(in run: GridWindow)
        -> [ProcessElement]
    {
        let names: Set = ["Close", "Play", "Details"]
        return run.processElements(of: .button)
            .filter { $0.names.contains(where: names.contains) }
    }

    /// Stops the clock of the window's layers while `body` runs, so that a
    /// motion that starts then does not end: a closing detail stays on
    /// screen for as long as the test reads it.
    private static func holdingMotion(
        in run: GridWindow,
        _ body: () async throws -> Void
    ) async throws {
        let layer = try #require(run.window.contentView?.layer)
        layer.timeOffset = layer.convertTime(CACurrentMediaTime(), from: nil)
        layer.speed = 0
        defer {
            layer.speed = 1
            layer.timeOffset = 0
        }
        try await body()
    }

    /// Returns once every button of `buttons` is turned off while its detail
    /// closes.
    private static func untilTurnedOff(
        _ buttons: [ProcessElement],
        in run: GridWindow
    ) async throws {
        try await untilIdle {
            // Reading an element makes SwiftUI update at once, so the test
            // reads none until the grid has drawn the detail as closing.
            run.target.uiStore.selectedAlbumId == nil
                && run.recording.passes().last?.motion == true
                && buttons.allSatisfy { !$0.enabled }
        }
    }

    private static func untilIdle(
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool
    ) async throws {
        try await Wait.untilIdle(
            before: ContinuousClock.now.advanced(by: .seconds(5)),
            file: file,
            line: line,
            condition
        )
    }
}
