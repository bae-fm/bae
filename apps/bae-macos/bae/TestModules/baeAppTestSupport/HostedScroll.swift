import AppKit
import BaeKitStore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// A scroll of the person's in a hosted scroll view. A gesture goes on for as
/// long as the test asks for its steps, and a coast for as long as AppKit
/// plays it.
@MainActor
struct HostedScroll {
    enum Kind {
        /// Fingers on a trackpad.
        case gesture
        /// The momentum after the fingers left the trackpad, which AppKit
        /// plays by itself over a time that it chooses, by the clock: a late
        /// frame goes further, and the coast ends no later for it.
        case momentum
    }

    /// How far each step of a gesture scrolls. No multiple of a row's height,
    /// so that no step hides a row's.
    static let step: CGFloat = 7

    private let kind: Kind
    private let scroll: NSScrollView
    private let distances: DistancesToEnd
    /// Whether AppKit has ended the scroll.
    private let ended: LiveScrollEnd

    /// How far each frame since the start that moved the content moved it up.
    var frames: [CGFloat] { distances.moves }

    /// Starts a scroll of `kind` down with the pointer over the middle of
    /// `scroll`.
    init(_ kind: Kind, in scroll: NSScrollView) throws {
        self.kind = kind
        self.scroll = scroll
        distances = try DistancesToEnd(of: scroll)
        ended = LiveScrollEnd(of: scroll)
        switch kind {
        case .gesture: try scroll.sendScroll(0, phase: .began)
        case .momentum:
            let now = ProcessInfo.processInfo.systemUptime
            let frame = 1.0 / 60
            try scroll.sendScroll(0, phase: .began, time: now - 7 * frame)
            for left in (1...6).reversed() {
                try scroll.sendScroll(
                    2 * Self.step,
                    phase: .changed,
                    time: now - Double(left) * frame
                )
            }
            try scroll.sendScroll(0, phase: .ended, time: now)
        }
    }

    /// Scrolls on, and returns once a frame shows it. A coast that has ended
    /// shows no more frames.
    func goOn() async throws {
        let before = frames.count
        switch kind {
        case .gesture: try scroll.sendScroll(Self.step, phase: .changed)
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

    /// Lifts the fingers of a gesture, or returns once AppKit has ended a
    /// coast, which then stands as far on as it goes.
    func end() async throws {
        switch kind {
        case .gesture: try scroll.sendScroll(0, phase: .ended)
        case .momentum:
            try await Wait.until("AppKit to end the coast") { ended.value }
        }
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

/// Whether AppKit has ended a scroll view's scroll since this was made.
@MainActor
private final class LiveScrollEnd {
    private let ended: Recorded<Bool>
    var value: Bool { ended.value }
    private let observer: any NSObjectProtocol

    init(of scroll: NSScrollView) {
        let ended = Recorded(false)
        self.ended = ended
        observer = NotificationCenter.default.addObserver(
            forName: NSScrollView.didEndLiveScrollNotification,
            object: scroll,
            queue: nil
        ) { _ in
            ended.change { $0 = true }
        }
    }

    isolated deinit {
        NotificationCenter.default.removeObserver(observer)
    }
}
