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
                    try await clock.startMotions()
                    await closing.begin.known()
                    try await run.scrollWheel(by: 1_500)
                case .unknown:
                    // A card that the scroll builds is committed later in the
                    // motion than the cards before it.
                    clock.advance(by: 0.02)
                    try await run.scrollWheel(by: 1_500)
                    try #require(closing.begin.time == nil)
                    try await clock.startMotions()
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

    /// A fence of the window server can hold back the commit that adds the
    /// closing springs while the test holds the window's clock.
    @Test(
        "A close on the held clock shows its motion after a commit held back"
    )
    func aCloseAfterAHeldBackCommitShowsItsMotion() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let card = try #require(run.recording.cardRows().first?.first)
            _ = try await run.click(card: card.title, then: .open)
            let frame = try #require(run.recording.card(card.title)).frame
            let fence = try WindowServerFence(
                on: try #require(run.window.contentView?.layer)
            )
            defer { fence.resolve() }
            let change = try await run.closingDetailOnHeldClock(
                // The main queue runs this once the test waits, which is
                // after it has asked the clock to start.
                beforeClockStarts: {
                    DispatchQueue.main.async { fence.resolve() }
                }
            ) {
                try fence.holdCommits()
                try run.click(at: CGPoint(x: frame.midX, y: frame.midY))
            }
            #expect(change.samples.contains { $0.motion })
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

/// A fence of the window server for one layer's context. From `holdCommits`
/// to `resolve`, Core Animation holds back the context's commits.
///
/// The fence is made of private calls of QuartzCore, because no documented
/// call holds a commit back at a moment the test chooses. Each call is
/// required, so a macOS update that drops one fails the test by its name.
@MainActor
private final class WindowServerFence {
    private static let invalidate = NSSelectorFromString("invalidate")
    private let context: NSObject
    private var handle: NSObject?

    /// Takes a fence from the window server for the context of `layer`.
    init(on layer: CALayer) throws {
        let ofLayer = NSSelectorFromString("context")
        try #require(layer.responds(to: ofLayer), "CALayer has no context")
        context = try #require(
            layer.perform(ofLayer)?.takeUnretainedValue() as? NSObject,
            "the layer is in no CAContext"
        )
        let type = try #require(
            NSClassFromString("CAFenceHandle") as? NSObject.Type,
            "QuartzCore has no CAFenceHandle"
        )
        let make = NSSelectorFromString("newFenceFromDefaultServer")
        try #require(
            type.responds(to: make),
            "CAFenceHandle has no newFenceFromDefaultServer"
        )
        let fence = try #require(
            type.perform(make)?.takeRetainedValue() as? NSObject,
            "the window server gave no fence"
        )
        // Checked here, before the fence holds a commit back, because
        // `resolve` cannot throw.
        try #require(
            fence.responds(to: Self.invalidate),
            "CAFenceHandle has no invalidate"
        )
        handle = fence
    }

    /// Adds the fence to the context.
    func holdCommits() throws {
        let add = NSSelectorFromString("addFence:")
        try #require(context.responds(to: add), "CAContext has no addFence:")
        let fence = try #require(handle, "the fence has resolved")
        _ = context.perform(add, with: fence)
    }

    /// Resolves the fence, so that Core Animation makes the commits it held
    /// back. Does nothing once the fence has resolved.
    func resolve() {
        _ = handle?.perform(Self.invalidate)
        handle = nil
    }
}
