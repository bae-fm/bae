import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The side pause card as the person and a screen reader meet it.
@MainActor
@Suite("Side pause card", .serialized)
struct SidePauseAccessibilityTests {
    private static let size = NSSize(width: 874, height: 340)

    /// A way the person answers the card, and what it makes core do.
    enum Answer: CaseIterable {
        case returnKey, play, escapeKey, close

        var call: RecordedCall {
            switch self {
            case .returnKey, .play: RecordedCall("resume")
            case .escapeKey, .close:
                RecordedCall("cancelSidePauseCountdown")
            }
        }

        fileprivate var interaction: SidePauseInteraction {
            switch self {
            case .returnKey: .pressReturn
            case .play: .play
            case .escapeKey: .pressEscape
            case .close: .close
            }
        }
    }

    @Test(
        "Return and Play play, Escape and Close close, each once",
        arguments: Answer.allCases
    )
    func cardAnswersOnce(answer: Answer) async throws {
        try await Self.withPausedCard { card, _ in
            let give: @MainActor () throws -> Void
            switch answer {
            case .returnKey, .escapeKey:
                let key: HostedInput.Key =
                    answer == .returnKey ? .return : .escape
                give = {
                    try HostedInput.keyEquivalent(key, in: card.host)
                }
            case .play, .close:
                let button = try card.element(
                    answer == .play ? "Play" : "Close"
                )
                give = { try HostedInput.click(button, in: card.window) }
            }
            try await card.interact(
                .sidePause(answer.interaction),
                calls: [answer.call]
            ) {
                try give()
            }
            #expect(try card.elements().allSatisfy { $0.names != ["Play"] })
            // The card is gone, so the same again answers nothing.
            try await card.interact(.sidePause(answer.interaction)) {
                try give()
            }
        }
    }

    @Test(
        "a click on the card answers nothing, a click on the scrim closes it, and clearing the box says where to turn pausing back on"
    )
    func scrimAnswersCloseAndTheCardDoesNot() async throws {
        let hint = "You can turn this back on in Settings › Playback."
        try await Self.withPausedCard { card, prompt in
            let face = try #require(
                try card.elements()
                    .first {
                        $0.role == NSAccessibility.Role.group.rawValue
                            && $0.names.contains(prompt.title())
                    }
            )
            // The card's own padding, at its bottom left.
            let onCard = NSPoint(
                x: face.x + ThemeSpace.related,
                y: Self.size.height - face.y - face.height + ThemeSpace.related
            )
            try await card.interact(.sidePause(.clickCard)) {
                try HostedInput.click(at: onCard, in: card.window)
            }
            let words = try card.elements().compactMap(\.textWords)
            #expect(!words.contains(hint), "\(words)")

            try await card.interact(.sidePause(.clearKeepPausing)) {
                try card.click(prompt.keepPausingLabel())
            }
            _ = try card.element(hint)

            try await card.interact(
                .sidePause(.clickScrim),
                calls: [
                    RecordedCall("setPauseBetweenSides", "false"),
                    RecordedCall("cancelSidePauseCountdown"),
                ]
            ) {
                try HostedInput.click(
                    at: NSPoint(x: face.x / 2, y: Self.size.height / 2),
                    in: card.window
                )
            }
            #expect(try card.elements().allSatisfy { $0.names != ["Play"] })
        }
    }

    /// The prompt that the card of the countdown test shows.
    @MainActor
    @Observable
    final class Shown {
        var prompt: BridgeSidePausePrompt?
        /// The moment the card counts down from, or nil for the system
        /// clock.
        var now: Date?
        var answers: [Bool] = []

        /// Shows the card of a pause whose next side starts at `until`.
        func countDown(to until: Date) {
            prompt = BridgeSidePausePrompt(
                id: "side-pause",
                ended: .sided(sideLetter: "A"),
                countdown: BridgeCountdown(
                    key: "core.playback.pause.side_ended.countdown",
                    until: until
                )
            )
        }
    }

    @Test(
        "the countdown counts down each second to zero, and the card answers nothing itself"
    )
    func cardDrawsOnceASecondAndAnswersNothing() async throws {
        let zero = "The next side starts in 0 seconds."
        let shown = Shown()
        try await HostedComponent.hosting(
            ShownCard(shown: shown),
            size: Self.size
        ) { card in
            let until = Date(timeIntervalSinceReferenceDate: 0)
            shown.now = until.addingTimeInterval(-1.9)
            shown.countDown(to: until)
            try await card.settle()
            _ = try card.element("The next side starts in 2 seconds.")
            try await card.interact(.sidePause(.countDown)) {
                shown.now = until.addingTimeInterval(-0.9)
            }
            _ = try card.element("The next side starts in 1 second.")
            try await card.interact(.sidePause(.countDown)) {
                shown.now = until
            }
            _ = try card.element(zero)
            // Long past its moment, the line is still at zero.
            shown.now = until.addingTimeInterval(5)
            try await card.settle()
            _ = try card.element(zero)

            // On the system clock the line reaches zero by itself. This comes
            // after the counted steps: a layout question asked here would not
            // count again there.
            shown.now = nil
            shown.countDown(to: Date().addingTimeInterval(0.5))
            try await card.settle()
            try await SnapshotTestSupport.untilWindows {
                try card.elements().contains { $0.textWords == zero }
            }
            #expect(shown.answers.isEmpty)
        }
    }

    private struct ShownCard: View {
        let shown: Shown

        var body: some View {
            if let prompt = shown.prompt {
                MacSidePause(
                    prompt: prompt,
                    keepPausing: .constant(true),
                    onAnswer: { shown.answers.append($0) }
                )
                .modifier(ShownClock(shown: shown))
            }
        }
    }

    /// Hands the card the test's moment from a body of its own, so that a new
    /// moment runs no body but those of the views that read the clock.
    private struct ShownClock: ViewModifier {
        let shown: Shown

        func body(content: Content) -> some View {
            content.environment(\.clockNow, shown.now)
        }
    }

    /// Shows the card as a window does, over a fake core whose playback has
    /// paused at the end of side A.
    private static func withPausedCard(
        _ body: (HostedComponent, BridgeSidePausePrompt) async throws -> Void
    ) async throws {
        let prompt = BridgeSidePausePrompt(
            id: "side-pause",
            ended: .sided(sideLetter: "A"),
            countdown: nil
        )
        let answers = OwedAnswers()
        let handle = FakeAppHandle(line: answers)
        handle.fakeSettings.startWith(.fake(pauseBetweenSides: true))
        var failures: [DisplayError] = []
        let playback = Playback(
            handle: handle,
            unanswered: answers.unanswered,
            show: { failures.append($0) }
        )
        let store = PlaybackStore()
        store.apply(
            .paused(
                track: FakePlaybackState.track("Quiet Song"),
                reason: .sideEnded(prompt: prompt)
            )
        )
        try await HostedComponent.hosting(
            Color.clear
                .sidePausePromptAlert(showError: { error in
                    Issue.record(error)
                })
                .environment(playback)
                .environment(store)
                .environment(\.commandCount, answers.unanswered),
            size: size,
            answers: answers
        ) { card in
            try await body(card, prompt)
        }
        #expect(failures == [])
    }

    @Test("the card is named by its title, with its controls inside it")
    func cardIsNamedByItsTitle() async throws {
        let prompt = BridgeSidePausePrompt(
            id: "side-pause",
            ended: .sided(sideLetter: "A"),
            countdown: nil
        )
        let tree = try await SnapshotTestSupport.withHostedWindow(
            MacSidePause(
                prompt: prompt,
                keepPausing: .constant(true),
                onAnswer: { _ in }
            ),
            size: CGSize(width: 874, height: 340)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            return try AccessibilityTree.read(
                of: window,
                subject: "side pause card"
            )
        }

        let card = try #require(
            tree.nodes.firstIndex {
                $0.role == NSAccessibility.Role.group.rawValue
                    && $0.names.contains(prompt.title())
            },
            "\(tree.nodes.map { "\($0.role) \($0.names)" })"
        )
        // The group's box is the whole card.
        #expect(tree.nodes[card].width == 500, "\(tree.nodes[card])")
        let names = AccessibilityTree.nodes(under: card, in: tree.nodes)
            .flatMap(\.names)
        #expect(names.contains(prompt.keepPausingLabel()))
        #expect(names.contains("Close"))
        #expect(names.contains("Play"))
    }
}
