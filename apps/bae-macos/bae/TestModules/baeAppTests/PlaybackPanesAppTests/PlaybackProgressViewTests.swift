import AppKit
import SwiftUI
import Testing
import XCTest

@testable import BaeKit
@testable import BaeKitServices
@testable import BaeKitStore
@testable import ImportPreview
@testable import MacComponents
@testable import NowPlaying
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A line of the track "track", which was at `positionMs` when `clock` read
/// as it does now.
@MainActor
private func line(
    _ positionMs: Int64,
    of durationMs: UInt64? = 180_000,
    on clock: ManualLineClock,
    moving: Bool = false,
    seeks: UInt64 = 0
) -> PlaybackLine {
    PlaybackLine(
        subject: .track("track"),
        positionMs: positionMs,
        durationMs: durationMs,
        moving: moving,
        at: clock.now,
        seeks: seeks
    )
}

/// The lines core's timeline names, which a hosted bar reads from its store.
@MainActor
private func timeline(
    _ positionMs: Int64,
    of durationMs: UInt64? = 180_000,
    on clock: ManualLineClock,
    moving: Bool = false,
    seeks: UInt64 = 0
) -> BridgePlaybackTimeline {
    BridgePlaybackTimeline(
        library: BridgeTimelinePoint(
            trackId: "track",
            positionMs: positionMs,
            durationMs: durationMs,
            moving: moving,
            atMs: Int64((clock.now.timeIntervalSince1970 * 1000).rounded()),
            seeks: seeks
        ),
        preview: nil
    )
}

private let noLines = BridgePlaybackTimeline(library: nil, preview: nil)

/// The now-playing bar's progress view over the store's line, as its
/// container draws it.
private struct StoreProgressView: View {
    let store: PlaybackStore
    var buffered: LatestSource<BridgeTrackBuffered>? =
        LatestStream.trackBuffered().source(for: "track")
    var showRemaining = false
    var onSeek: (Double) -> Void = { _ in }

    var body: some View {
        PlaybackProgressView(
            playbackStore: store,
            buffered: buffered,
            showRemainingTime: showRemaining,
            onSeek: onSeek,
            onToggleRemainingTime: {}
        )
    }
}

/// The parts of a hosted seek bar a test reads.
@MainActor
private struct HostedBar {
    let bar: SeekBarNSView
    let slider: SeekSlider
    let labels: [NSTextField]

    init(in host: NSView) throws {
        let descendants = SnapshotTestSupport.descendants(of: host)
        bar = try #require(
            descendants.compactMap { $0 as? SeekBarNSView }.first
        )
        slider = try #require(
            descendants.compactMap { $0 as? SeekSlider }.first
        )
        labels = descendants.compactMap { $0 as? NSTextField }
    }

    var clocks: [String] { labels.map(\.stringValue) }
}

/// The animations the layers of `view`'s tree run.
@MainActor
private func animations(of view: NSView) -> [CABasicAnimation] {
    func find(_ layer: CALayer) -> [CABasicAnimation] {
        (layer.animationKeys() ?? [])
            .compactMap { layer.animation(forKey: $0) as? CABasicAnimation }
            + (layer.sublayers ?? []).flatMap(find)
    }
    return view.layer.map(find) ?? []
}

@Suite("Playback timeline", .serialized)
@MainActor
struct PlaybackProgressViewTests {
    @Test("a line that starts after none displays both clocks")
    func lineAfterNone() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store).environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            #expect(hosted.clocks == ["0:00", "0:00"])

            store.applyTimeline(timeline(45_000, on: clock))
            try await Wait.untilText(of: hosted.labels, is: ["0:45", "3:00"])
            #expect(hosted.slider.value == 0.25)
        }
    }

    @Test(
        "a newly mounted bar shows the line its store holds",
        arguments: [false, true]
    )
    func mountedBarAndClockModes(showRemaining: Bool) async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(25_000, of: 100_000, on: clock))
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store, showRemaining: showRemaining)
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            #expect(
                hosted.clocks == [showRemaining ? "-1:15" : "0:25", "1:40"]
            )

            store.applyTimeline(timeline(-1_250, of: 100_000, on: clock))
            try await Wait.untilText(of: hosted.labels, is: ["-0:02", "1:40"])

            store.applyTimeline(timeline(25_000, of: nil, on: clock))
            try await Wait.untilText(of: hosted.labels, is: ["0:25", ""])
        }
    }

    /// A moving line is one animation of the fill, which the render server
    /// plays; the app's own work is one wake for each second the clock shows.
    @Test("a moving line animates the fill and ticks once a second")
    func movingLine() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock, moving: true))
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store).environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            let run = try #require(animations(of: hosted.slider).first)
            #expect(run.keyPath == "bounds.size.width")
            #expect(run.duration == 135)
            #expect(clock.wakes == [clock.now.addingTimeInterval(1)])

            clock.advance(by: 0.5)
            #expect(hosted.clocks == ["0:45", "3:00"])
            clock.advance(by: 0.5)
            #expect(hosted.clocks == ["0:46", "3:00"])
            #expect(clock.wakes == [clock.now.addingTimeInterval(1)])
            #expect(abs(hosted.slider.value - 46.0 / 180) < 0.000_1)

            store.applyTimeline(timeline(46_200, on: clock))
            try await Wait.untilLaidOut(host) {
                animations(of: hosted.slider).isEmpty
            }
            #expect(clock.wakes.isEmpty)
            #expect(hosted.slider.value == 46_200.0 / 180_000)
        }
    }

    @Test("a countdown changes as each second of the time left runs out")
    func countdownTicks() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(
            timeline(25_000, of: 100_000, on: clock, moving: true)
        )
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store, showRemaining: true)
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            #expect(hosted.clocks == ["-1:15", "1:40"])

            clock.advance(by: 0.001)
            #expect(hosted.clocks == ["-1:14", "1:40"])
            clock.advance(by: 0.999)
            #expect(hosted.clocks == ["-1:14", "1:40"])
            clock.advance(by: 0.002)
            #expect(hosted.clocks == ["-1:13", "1:40"])
        }
    }

    @Test("a countdown with no length counts the time played")
    func countdownWithoutALength() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(
            timeline(25_000, of: nil, on: clock, moving: true)
        )
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store, showRemaining: true)
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            #expect(hosted.clocks.first == "0:25")

            clock.advance(by: 1)
            #expect(hosted.clocks.first == "0:26")
        }
    }

    @Test("preference refreshes keep the timeline and cannot undo an end")
    func preferenceRefresh() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock))
        func content(showRemaining: Bool) -> some View {
            StoreProgressView(store: store, showRemaining: showRemaining)
                .environment(\.lineClock, clock)
        }
        try await SnapshotTestSupport.withHostedWindow(
            content(showRemaining: false),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            #expect(hosted.clocks == ["0:45", "3:00"])

            host.rootView.content = content(showRemaining: true)
            try await SnapshotTestSupport.settle(host)
            #expect(hosted.clocks == ["-2:15", "3:00"])
            #expect(
                SnapshotTestSupport.descendants(of: host)
                    .contains { $0 === hosted.bar }
            )

            store.applyTimeline(noLines)
            try await Wait.untilText(of: hosted.labels, is: ["0:00", "0:00"])
            host.rootView.content = content(showRemaining: false)
            try await SnapshotTestSupport.settle(host)
            #expect(hosted.clocks == ["0:00", "0:00"])

            store.applyTimeline(timeline(120_000, of: 240_000, on: clock))
            try await Wait.untilText(of: hosted.labels, is: ["2:00", "4:00"])
        }
    }

    @Test("import audition displays both clocks, and none once it ends")
    func previewClocks() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        try await SnapshotTestSupport.withHostedWindow(
            PreviewProgressView(onSeek: { _ in })
                .environment(store)
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)

            store.applyTimeline(clip(45_000, on: clock, moving: true))
            try await Wait.untilText(of: hosted.labels, is: ["0:45", "3:00"])
            try await Wait.untilLaidOut(host) {
                !animations(of: hosted.slider).isEmpty
            }
            clock.advance(by: 1)
            #expect(hosted.clocks == ["0:46", "3:00"])

            store.applyTimeline(clip(120_000, on: clock))
            try await Wait.untilText(of: hosted.labels, is: ["2:00", "3:00"])
            #expect(animations(of: hosted.slider).isEmpty)

            store.applyTimeline(noLines)
            try await Wait.untilText(of: hosted.labels, is: ["", ""])
            #expect(hosted.slider.value == 0)
        }
    }

    /// The preview's bar keeps the dropped position and fill, whatever lines
    /// the playing preview says, until one counts the seek the player took.
    @Test("a preview's drop stays until the player takes the seek")
    func previewDropStays() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(clip(45_000, on: clock))
        try await SnapshotTestSupport.withHostedWindow(
            PreviewProgressView(onSeek: { _ in })
                .environment(store)
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            let click = try clickMiddle(of: hosted.slider, in: window)
            #expect(hosted.clocks == ["1:30", "3:00"], "\(click)")

            // Handed to the bar itself, which draws it before the checks.
            hosted.bar.follow(
                PlaybackLine(
                    try #require(
                        clip(47_000, on: clock, moving: true).preview
                    )
                ),
                held: nil
            )
            #expect(hosted.clocks == ["1:30", "3:00"])
            #expect(abs(hosted.slider.value - 0.5) < 0.01)
            #expect(animations(of: hosted.slider).isEmpty)
            #expect(clock.wakes.isEmpty)

            store.applyTimeline(clip(91_000, on: clock, seeks: 1))
            try await Wait.untilText(of: hosted.labels, is: ["1:31", "3:00"])
            #expect(hosted.slider.value == 91.0 / 180)
        }
    }

    private func clip(
        _ positionMs: UInt64,
        on clock: ManualLineClock,
        moving: Bool = false,
        seeks: UInt64 = 0
    ) -> BridgePlaybackTimeline {
        BridgePlaybackTimeline(
            library: nil,
            preview: BridgePreviewTimelinePoint(
                target: BridgePreviewTarget(
                    path: Data("/Music/Track.flac".utf8),
                    name: "Track.flac",
                    startSample: 0,
                    endSample: nil
                ),
                positionMs: positionMs,
                durationMs: 180_000,
                moving: moving,
                atMs: Int64(
                    (clock.now.timeIntervalSince1970 * 1000).rounded()
                ),
                seeks: seeks
            )
        )
    }
}

@Suite("Seek bar drag", .serialized)
@MainActor
struct SeekBarDragTests {
    /// While the person drags, the time follows the dragged position and the
    /// lines core sends do not move it, whether the bar counts up or down; at
    /// the drop it stays until core applies the seek.
    @Test(
        "the time follows the drag, not the playing position",
        arguments: [false, true]
    )
    func timeFollowsDrag(showRemaining: Bool) async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock))
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store, showRemaining: showRemaining)
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            let probe = DragProbe(slider: hosted.slider) {
                hosted.bar.follow(
                    line(46_000, on: clock, moving: true),
                    held: nil
                )
            }
            let click = try clickMiddle(of: hosted.slider, in: window)
            #expect(
                probe.shownDuringDrag == [showRemaining ? "-1:30" : "1:30"],
                "\(click)"
            )
            #expect(
                hosted.clocks == [showRemaining ? "-1:30" : "1:30", "3:00"]
            )
        }
    }

    /// From the drop the bar keeps the dropped position and fill, whatever
    /// lines the playing track says, until one counts the seek playback took.
    @Test("a drop stays until playback takes the seek")
    func dropStaysUntilTheSeekIsTaken() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock, moving: true))
        var seeks: [Double] = []
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store, onSeek: { seeks.append($0) })
                .environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            let click = try clickMiddle(of: hosted.slider, in: window)
            #expect(seeks.count == 1, "\(click)")
            #expect(hosted.clocks == ["1:30", "3:00"], "\(click)")
            #expect(animations(of: hosted.slider).isEmpty)
            #expect(clock.wakes.isEmpty)

            // Handed to the bar itself, which draws it before the checks.
            hosted.bar.follow(
                line(47_000, on: clock, moving: true),
                held: nil
            )
            #expect(hosted.clocks == ["1:30", "3:00"])
            #expect(abs(hosted.slider.value - 0.5) < 0.01)

            store.applyTimeline(
                timeline(91_000, on: clock, moving: true, seeks: 1)
            )
            try await Wait.untilText(of: hosted.labels, is: ["1:31", "3:00"])
            #expect(!animations(of: hosted.slider).isEmpty)
            #expect(!clock.wakes.isEmpty)
        }
    }

    /// A second drop made before playback takes the first waits past the
    /// first seek's line.
    @Test("a second drop outlasts the first seek's line")
    func secondDropOutlastsTheFirstSeek() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock))
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store).environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            try clickMiddle(of: hosted.slider, in: window)
            try clickMiddle(of: hosted.slider, in: window)

            // Handed to the bar itself, which draws it before the check.
            hosted.bar.follow(line(20_000, on: clock, seeks: 1), held: nil)
            #expect(hosted.clocks == ["1:30", "3:00"])

            store.applyTimeline(timeline(92_000, on: clock, seeks: 2))
            try await Wait.untilText(of: hosted.labels, is: ["1:32", "3:00"])
        }
    }

    /// A seek that ends playback leaves no line, and the drop goes with it.
    @Test("a drop goes when the line does")
    func dropGoesWithTheLine() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock))
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store).environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            try clickMiddle(of: hosted.slider, in: window)
            store.applyTimeline(noLines)
            try await Wait.untilText(of: hosted.labels, is: ["0:00", "0:00"])
            store.applyTimeline(timeline(20_000, on: clock))
            try await Wait.untilText(of: hosted.labels, is: ["0:20", "3:00"])
        }
    }
}

@Suite("Seek bar held parts")
@MainActor
struct SeekBarHeldPartsTests {
    /// The bar draws the parts of its track whose bytes are here as its
    /// stream holds them, and each change after.
    @Test("the bar draws the held parts of its track")
    func heldParts() async throws {
        let store = PlaybackStore()
        let buffered = LatestStream<BridgeTrackBuffered>.written()
        let start = [BridgeTrackSpan(start: 0, end: 0.4)]
        buffered.set(BridgeTrackBuffered(ranges: start), for: "track")
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(
                store: store,
                buffered: buffered.stream.source(for: "track")
            ),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)
            #expect(hosted.slider.bar.spans == start)

            let gapped = [
                BridgeTrackSpan(start: 0, end: 0.4),
                BridgeTrackSpan(start: 0.6, end: 0.8),
            ]
            buffered.set(BridgeTrackBuffered(ranges: gapped), for: "track")
            #expect(hosted.slider.bar.spans == gapped)

            buffered.remove("track")
            #expect(hosted.slider.bar.spans.isEmpty)
        }
    }
}

@Suite("Queue strip")
@MainActor
struct ProgressStripTests {
    /// The strip runs along its track's line as the seek bar does, and stands
    /// when the line does, at a seek's target among other places.
    @Test("the queue strip moves along its track's line")
    func stripFollowsTheLine() throws {
        let clock = ManualLineClock()
        let strip = ProgressStripNSView(
            accent: AccentChoice.standard.appKitColor,
            clock: clock
        )
        strip.frame = NSRect(x: 0, y: 0, width: 200, height: 20)
        strip.follow(line(45_000, on: clock, moving: true))
        strip.layoutSubtreeIfNeeded()
        let label = try #require(
            SnapshotTestSupport.descendants(of: strip)
                .compactMap { $0 as? NSTextField }.first
        )
        #expect(label.stringValue == "0:45")
        let bar = try #require(
            SnapshotTestSupport.descendants(of: strip)
                .compactMap { $0 as? PlaybackTrackNSView }.first
        )
        #expect(animations(of: bar).map(\.duration) == [135])

        clock.advance(by: 1)
        #expect(label.stringValue == "0:46")

        strip.follow(line(92_000, on: clock, seeks: 1))
        #expect(label.stringValue == "1:32")
        #expect(animations(of: bar).isEmpty)
        #expect(clock.wakes.isEmpty)
        strip.stopFollowing()
    }
}

/// Clicks the middle of the slider's track, and returns what the click did,
/// for a failure to print: where it clicked, and each event the slider acted
/// on with the value it took from it.
@MainActor
@discardableResult
private func clickMiddle(of slider: SeekSlider, in window: NSWindow) throws
    -> String
{
    let rect = slider.trackRect
    let point = slider.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil)
    var acted: [String] = []
    let standIn = SliderStandIn(
        slider: slider,
        before: { sender in
            let event = NSApp.currentEvent.map {
                "\($0.type.rawValue) in window \($0.windowNumber) (\($0.window == sender.window ? "the slider's" : "another")) at \($0.locationInWindow), time \($0.timestamp)"
            }
            acted.append("value \(sender.value) from event \(event ?? "none")")
        }
    )
    defer { standIn.end() }
    try HostedInput.track(slider, at: point)
    return """
        clicked \(point) in window \(window.windowNumber) at \(window.frame), \
        key \(window.isKeyWindow); slider at \(slider.convert(slider.bounds, to: nil)) \
        in window \(slider.window?.windowNumber ?? -1)
        \(acted.joined(separator: "\n"))
        """
}

/// Stands in for the slider's target during a press: runs `before`, forwards
/// each action to the target it stands in for, then runs `after`.
@MainActor
private final class SliderStandIn: NSObject {
    private let slider: SeekSlider
    private let target: AnyObject?
    private let action: Selector?
    private let before: (SeekSlider) -> Void
    private let after: (SeekSlider) -> Void

    init(
        slider: SeekSlider,
        before: @escaping (SeekSlider) -> Void = { _ in },
        after: @escaping (SeekSlider) -> Void = { _ in }
    ) {
        self.slider = slider
        self.target = slider.target
        self.action = slider.action
        self.before = before
        self.after = after
        super.init()
        slider.target = self
        slider.action = #selector(fired(_:))
    }

    /// Gives the slider back its own target.
    func end() {
        slider.target = target
        slider.action = action
    }

    @objc
    private func fired(_ sender: SeekSlider) {
        before(sender)
        if let action {
            NSApp.sendAction(action, to: target, from: sender)
        }
        after(sender)
    }
}

/// Stands in for the slider's target during a press: forwards each action
/// to the bar, then makes `during` happen mid-drag and records the leading
/// label after it.
@MainActor
private final class DragProbe {
    private(set) var shownDuringDrag: [String] = []
    private var standIn: SliderStandIn?

    init(slider: SeekSlider, during: @escaping () -> Void) {
        standIn = SliderStandIn(
            slider: slider,
            after: { [unowned self] sender in
                during()
                let host = sender.superview?.subviews
                    .compactMap { $0 as? NSTextField }
                shownDuringDrag.append(host?.first?.stringValue ?? "")
            }
        )
    }
}

/// Counts the `NSAnimationContext` groups opened while `work` runs, by
/// standing in for the two class methods that open one.
@MainActor
private func animationGroups(openedBy work: () -> Void) throws -> Int {
    var opened = 0
    let begin = try XCTUnwrap(
        class_getClassMethod(
            NSAnimationContext.self,
            #selector(NSAnimationContext.beginGrouping)
        )
    )
    let run = try XCTUnwrap(
        class_getClassMethod(
            NSAnimationContext.self,
            NSSelectorFromString("runAnimationGroup:")
        )
    )
    let originalBegin = method_getImplementation(begin)
    let originalRun = method_getImplementation(run)
    typealias Begin = @convention(c) (AnyClass, Selector) -> Void
    typealias Changes = @convention(block) (NSAnimationContext) -> Void
    typealias Run = @convention(c) (AnyClass, Selector, Changes) -> Void
    let countingBegin: @convention(block) (AnyClass) -> Void = { type in
        opened += 1
        unsafeBitCast(originalBegin, to: Begin.self)(
            type,
            method_getName(begin)
        )
    }
    let countingRun: @convention(block) (AnyClass, @escaping Changes) -> Void =
        {
            type,
            changes in
            opened += 1
            unsafeBitCast(originalRun, to: Run.self)(
                type,
                method_getName(run),
                changes
            )
        }
    method_setImplementation(begin, imp_implementationWithBlock(countingBegin))
    method_setImplementation(run, imp_implementationWithBlock(countingRun))
    defer {
        method_setImplementation(begin, originalBegin)
        method_setImplementation(run, originalRun)
    }
    work()
    return opened
}

/// An XCTest class, which a test filter names.
@MainActor
final class SeekSliderAnimationGroupTests: XCTestCase {
    /// An `NSAnimationContext` group inside a SwiftUI window makes SwiftUI
    /// apply its pending updates. A playing bar's ticks, and the slider
    /// placing its fill for a new line, open none.
    func testPlaybackOpensNoAnimationGroup() async throws {
        let clock = ManualLineClock()
        let store = PlaybackStore()
        store.applyTimeline(timeline(45_000, on: clock, moving: true))
        try await SnapshotTestSupport.withHostedWindow(
            StoreProgressView(store: store).environment(\.lineClock, clock),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let hosted = try HostedBar(in: host)

            let groups = try animationGroups {
                clock.advance(by: 1)
                hosted.bar.follow(
                    line(92_000, on: clock, moving: true, seeks: 1),
                    held: nil
                )
                window.layoutIfNeeded()
                window.displayIfNeeded()
            }

            XCTAssertEqual(hosted.clocks, ["1:32", "3:00"])
            XCTAssertEqual(groups, 0)

        }
    }
}
