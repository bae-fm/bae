import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// When the springs of the grid's own changes begin, in a window of the
/// running app.
///
/// Spec, §2.1, *How the album grid moves*: "the first frame of a change shows
/// each card and detail where the change starts it."
@MainActor
@Suite("When the grid's springs begin")
struct GridSpringBeginTests {
    /// A pass records itself once it has started its springs, and the window
    /// commits them after that, so springs that begin with the commit begin
    /// after the pass.
    @Test("The springs of a detail that opens or closes begin after their pass")
    func springsBeginAfterTheirPass() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let card = try #require(run.recording.cardRows().first?.first)
            for end in [GridWindow.DetailEnd.open, .closed] {
                let change = try await run.click(card: card.title, then: end)
                let pass = try #require(
                    change.passes.first { $0.spring != nil },
                    "no pass started a spring"
                )
                let begin = try change.oneSpring().begin
                #expect(
                    begin > pass.time,
                    "\(end): the springs begin \((pass.time - begin) * 1000) ms before their pass ends"
                )
            }
        }
    }

    /// Whether the grid knows when a motion's springs began.
    enum Begin: CaseIterable {
        case known
        case unknown
    }

    @Test(
        "A card built while a detail closes moves with the cards before it",
        arguments: Begin.allCases
    )
    func aCardBuiltDuringTheMotionJoinsIt(begin: Begin) async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let card = try #require(run.recording.cardRows().first?.first)
            _ = try await run.click(card: card.title, then: .open)
            try await run.holdingMotion { clock in
                try await run.click(card: card.title)
                try await Wait.until("the detail to start closing") {
                    run.recording.passes().last?.motion == true
                }
                let closing = try #require(run.recording.passes().last?.spring)
                CATransaction.flush()
                let first = try Self.springBegins(in: run)
                switch begin {
                case .known:
                    clock.startMotions()
                    await closing.begin.known()
                    try await run.scrollWheel(by: 1_500)
                case .unknown:
                    // A card that the scroll builds is committed later in the
                    // motion than the cards before it.
                    clock.advance(by: 0.02)
                    try await run.scrollWheel(by: 1_500)
                    try #require(closing.begin.time == nil)
                    clock.startMotions()
                    await closing.begin.known()
                }
                CATransaction.flush()

                let all = try Self.springBegins(in: run)
                #expect(
                    all.contains { first[$0.key] == nil },
                    "the scroll built no moving card"
                )
                let begins = all.values.sorted()
                let spread = try #require(begins.last) - begins[0]
                // Core Animation shows an animation with no begin time from
                // 0.08 ms before the begin time it gives the animation.
                #expect(
                    spread < 0.000_1,
                    "the springs begin over \(spread * 1000) ms"
                )
            }
        }
    }

    /// When each spring of the grid's running motion begins, in the time of
    /// its layer, by that layer.
    private static func springBegins(in run: GridWindow) throws
        -> [ObjectIdentifier: CFTimeInterval]
    {
        var begins: [ObjectIdentifier: CFTimeInterval] = [:]
        var layers = [try #require(run.window.contentView?.layer)]
        while let layer = layers.popLast() {
            layers += layer.sublayers ?? []
            let key = layer.animationKeys()?
                .first { $0.hasPrefix("grid motion") }
            guard let key, let spring = layer.animation(forKey: key)
            else { continue }
            begins[ObjectIdentifier(layer)] = spring.beginTime
        }
        return begins
    }
}

extension SpringBegin {
    /// Returns once the time is known.
    @MainActor
    fileprivate func known() async {
        await withCheckedContinuation { continuation in
            whenKnown { _ in continuation.resume() }
        }
    }
}
