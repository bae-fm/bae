import AppKit
import BaeKitStore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// A scroll of the person's in a hosted scroll view that goes on for as long
/// as the test asks for its steps.
@MainActor
struct HostedScroll {
    enum Kind: CaseIterable {
        /// A wheel, whose scroll AppKit ends some time after its last step.
        case wheel
        /// Fingers on a trackpad.
        case gesture
        /// The momentum after the fingers left the trackpad, which AppKit
        /// plays by itself.
        case momentum
    }

    /// How far each step of a wheel or a gesture scrolls. No multiple of a
    /// row's height, so that no step hides a row's.
    static let step: CGFloat = 7

    private let kind: Kind
    private let scroll: NSScrollView
    private let window: NSWindow
    private let distances: DistancesToEnd

    /// How far each frame since the start that moved the content moved it up.
    var frames: [CGFloat] { distances.moves }

    /// Starts a scroll of `kind` down with the pointer over the middle of
    /// `scroll`.
    init(_ kind: Kind, in scroll: NSScrollView) throws {
        self.kind = kind
        self.scroll = scroll
        window = try #require(scroll.window)
        distances = try DistancesToEnd(of: scroll)
        switch kind {
        case .wheel: break
        case .gesture: try send(0, phase: .began)
        case .momentum:
            let now = ProcessInfo.processInfo.systemUptime
            let frame = 1.0 / 60
            try send(0, phase: .began, time: now - 7 * frame)
            for left in (1...6).reversed() {
                try send(
                    2 * Self.step,
                    phase: .changed,
                    time: now - Double(left) * frame
                )
            }
            try send(0, phase: .ended, time: now)
        }
    }

    /// Scrolls on, and returns once a frame shows it.
    func goOn() async throws {
        let before = frames.count
        switch kind {
        case .wheel: try send(Self.step)
        case .gesture: try send(Self.step, phase: .changed)
        case .momentum: break
        }
        try await Wait.until("a frame to show the scroll") {
            frames.count > before
        }
    }

    /// Whether the scroll alone moves the content by `distance` from a frame
    /// to the next. A coast goes further in a late frame.
    func moves(by distance: CGFloat) -> Bool {
        distance > 0 && (kind == .momentum || distance <= 3 * Self.step)
    }

    /// Lifts the fingers of a gesture.
    func end() throws {
        if kind == .gesture { try send(0, phase: .ended) }
    }

    private func send(
        _ distance: CGFloat,
        phase: CGScrollPhase? = nil,
        time: TimeInterval = ProcessInfo.processInfo.systemUptime
    ) throws {
        let box = scroll.convert(scroll.bounds, to: nil)
        try HostedInput.sendScroll(
            CGSize(width: 0, height: distance),
            at: CGPoint(x: box.midX, y: box.midY),
            in: window,
            phase: phase,
            time: time
        )
    }
}

/// How far the end of a scroll view's content is below its top, at the end of
/// each turn of the main run loop, once Core Animation has committed its frame.
/// Rows that arrive above the screen leave the distance as it was only when
/// the scroll view moves with them in the same frame.
@MainActor
private final class DistancesToEnd {
    private let all: Recorded<[CGFloat]>
    /// How far each turn that moved the content moved it up.
    var moves: [CGFloat] {
        zip(all.value, all.value.dropFirst()).map { $0 - $1 }
    }
    private var observer: CFRunLoopObserver?

    init(of scroll: NSScrollView) throws {
        let document = try #require(scroll.documentView)
        let clip = scroll.contentView
        func distance() -> CGFloat {
            document.frame.height - clip.bounds.minY
        }
        let all = Recorded([distance()])
        self.all = all
        // After Core Animation's own observer, whose order is 2,000,000.
        observer = CFRunLoopObserverCreateWithHandler(
            nil,
            CFRunLoopActivity.beforeWaiting.rawValue,
            true,
            2_000_001
        ) { _, _ in
            MainActor.assumeIsolated {
                let now = distance()
                if now != all.value.last { all.change { $0.append(now) } }
            }
        }
        CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
    }

    isolated deinit {
        CFRunLoopObserverInvalidate(observer)
    }
}
