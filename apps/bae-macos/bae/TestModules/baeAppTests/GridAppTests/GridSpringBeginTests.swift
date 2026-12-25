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

    /// The scroll comes as soon as the motion runs, whether or not its begin
    /// time is known by then.
    @Test("A card built while a detail closes moves with the cards before it")
    func aCardBuiltDuringTheMotionJoinsIt() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let card = try #require(run.recording.cardRows().first?.first)
            _ = try await run.click(card: card.title, then: .open)
            try await run.click(card: card.title)
            try await Wait.until("the detail to start closing") {
                run.recording.passes().last?.motion == true
            }
            let first = try Self.springBegins(in: run)
            try await run.scrollWheel(by: 1_500)
            let spring = try #require(
                run.recording.passes().last?.spring,
                "the motion ended before the scroll"
            )
            try await Wait.until("the motion's begin time") {
                spring.begin.time != nil
            }
            let all = try Self.springBegins(in: run)

            #expect(
                all.contains { first[$0.key] == nil },
                "the scroll built no moving card"
            )
            let begins = all.values.sorted()
            let spread = try #require(begins.last) - begins[0]
            #expect(
                spread < 0.000_1,
                "the springs begin over \(spread * 1000) ms"
            )
        }
    }

    /// When each spring of the grid's running motion begins, on the media
    /// clock, by its layer.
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
