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

            try await run.click(card: title)

            try await Self.untilTurnedOff(buttons, in: run)
        }
    }

    @Test("A detail opened again while it closes has its buttons turned on")
    func aDetailOpenedAgainHasItsButtonsTurnedOn() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)
            let buttons = try Self.detailButtons(in: run)
            try await run.click(card: title)
            try await Self.untilTurnedOff(buttons, in: run)

            _ = try await run.click(card: title, then: .open)

            let off = try Self.detailButtons(in: run).filter { !$0.enabled }
            #expect(off.isEmpty, "\(off.flatMap(\.names))")
        }
    }

    /// The open detail's buttons that only the detail has.
    private static func detailButtons(in run: GridWindow) throws
        -> [ProcessElement]
    {
        let names: Set = ["Close", "Play", "Details"]
        let buttons = run.processElements(of: .button)
            .filter { $0.names.contains(where: names.contains) }
        try #require(
            buttons.count == names.count,
            "the detail has \(buttons.flatMap(\.names))"
        )
        return buttons
    }

    /// Returns once every button of `buttons` is turned off. The window drops
    /// a closed detail's buttons as they were, so this returns only if they
    /// turn off while the detail closes.
    private static func untilTurnedOff(
        _ buttons: [ProcessElement],
        in run: GridWindow
    ) async throws {
        try await Wait.untilIdle(
            before: ContinuousClock.now.advanced(by: .seconds(5)),
            file: #filePath,
            line: #line
        ) {
            // Reading an element makes SwiftUI update at once, so the test
            // reads none until the grid has drawn the detail as closing.
            run.recording.passes().last?.detail == nil
                && buttons.allSatisfy { !$0.enabled }
        }
    }
}
