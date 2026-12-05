import AppKit
import SwiftUI
import Testing

@testable import BaeKit
@testable import bae

/// A track position as its stream holds it.
private func position(
    _ positionMs: Int64,
    of durationMs: UInt64?,
    progress: Double,
    seeks: UInt64 = 0
) -> BridgeTrackPosition {
    BridgeTrackPosition(
        positionMs: positionMs,
        durationMs: durationMs,
        progress: progress,
        seeks: seeks
    )
}

@Suite("Playback timeline", .serialized)
@MainActor
struct PlaybackProgressViewTests {
    @Test("a position that starts after none displays both clocks")
    func positionAfterNone() async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: false,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            #expect(labels.map(\.stringValue) == ["0:00", "0:00"])

            positions.set(
                position(45_000, of: 180_000, progress: 0.25),
                for: "track"
            )
            try await Wait.untilText(of: labels, is: ["0:45", "3:00"])
            #expect(slider.value == 0.25)
        }
    }

    @Test(
        "a newly mounted bar shows the position its stream holds",
        arguments: [false, true]
    )
    func mountedBarAndClockModes(showRemaining: Bool) async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(25_000, of: 100_000, progress: 0.25),
            for: "track"
        )
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: showRemaining,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            #expect(
                labels.map(\.stringValue) == [
                    showRemaining ? "-1:15" : "0:25", "1:40",
                ]
            )

            positions.set(
                position(-1_250, of: 100_000, progress: 0),
                for: "track"
            )
            bar.tracks.frame()
            #expect(labels.map(\.stringValue) == ["-0:02", "1:40"])

            positions.set(position(25_000, of: nil, progress: 0), for: "track")
            bar.tracks.frame()
            #expect(labels.map(\.stringValue) == ["0:25", ""])
        }
    }

    @Test("preference refreshes keep the timeline and cannot undo an end")
    func preferenceRefresh() async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        func content(showRemaining: Bool) -> some View {
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: showRemaining,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            )
        }
        try await SnapshotTestSupport.withHostedWindow(
            content(showRemaining: false),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            #expect(labels.map(\.stringValue) == ["0:45", "3:00"])

            host.rootView = content(showRemaining: true)
            try await SnapshotTestSupport.settle(host)
            #expect(labels.map(\.stringValue) == ["-2:15", "3:00"])
            #expect(
                SnapshotTestSupport.descendants(of: host)
                    .contains { $0 === bar }
            )

            positions.remove("track")
            try await Wait.untilText(of: labels, is: ["0:00", "0:00"])
            host.rootView = content(showRemaining: false)
            try await SnapshotTestSupport.settle(host)
            #expect(labels.map(\.stringValue) == ["0:00", "0:00"])

            positions.set(
                position(120_000, of: 240_000, progress: 0.5),
                for: "track"
            )
            try await Wait.untilText(of: labels, is: ["2:00", "4:00"])
        }
    }

    /// A seek the person drops on the bar keeps the dropped position on the
    /// bar until playback takes it: core names the seek's target as the
    /// track's position and counts the seek, and the bar draws each position
    /// the stream holds from then on.
    @Test("a seek takes the bar to the stream's position once it is taken")
    func seekLeavesTheBarOnTheStream() async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        var seeks: [Double] = []
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: false,
                onSeek: { seeks.append($0) },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            let click = try clickMiddle(of: slider, in: window)
            #expect(seeks.count == 1, "\(click)")
            #expect(abs(try #require(seeks.first) - 0.5) < 0.01, "\(click)")
            #expect(labels.map(\.stringValue) == ["1:30", "3:00"])

            positions.set(
                position(92_000, of: 180_000, progress: 0.51, seeks: 1),
                for: "track"
            )
            bar.tracks.frame()
            #expect(labels.map(\.stringValue) == ["1:32", "3:00"])
        }
    }

    @Test("import audition displays both clocks, and none once it ends")
    func previewClocks() async throws {
        let target = BridgePreviewTarget(
            path: Data("/Music/Track.flac".utf8),
            name: "Track.flac",
            startSample: 0,
            endSample: nil
        )
        let preview = LatestStream<BridgePreviewPosition>.written()
        try await SnapshotTestSupport.withHostedWindow(
            PreviewProgressView(onSeek: { _ in })
                .environment(\.previewPosition, preview.stream.only),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }

            preview.set(
                BridgePreviewPosition(
                    target: target,
                    durationMs: 180_000,
                    positionMs: 45_000,
                    progress: 0.25,
                    seeks: 0
                )
            )
            try await Wait.untilText(of: labels, is: ["0:45", "3:00"])
            #expect(slider.value == 0.25)

            preview.set(
                BridgePreviewPosition(
                    target: target,
                    durationMs: 240_000,
                    positionMs: 120_000,
                    progress: 0.5,
                    seeks: 0
                )
            )
            bar.previews.frame()
            #expect(labels.map(\.stringValue) == ["2:00", "4:00"])
            #expect(slider.value == 0.5)

            preview.remove()
            try await Wait.untilText(of: labels, is: ["", ""])
            #expect(slider.value == 0)
        }
    }
}

@Suite("Preview seek bar drop", .serialized)
@MainActor
struct PreviewSeekBarDropTests {
    private static let target = BridgePreviewTarget(
        path: Data("/Music/Track.flac".utf8),
        name: "Track.flac",
        startSample: 0,
        endSample: nil
    )

    private static func clip(
        _ positionMs: UInt64,
        progress: Double,
        seeks: UInt64
    ) -> BridgePreviewPosition {
        BridgePreviewPosition(
            target: target,
            durationMs: 180_000,
            positionMs: positionMs,
            progress: progress,
            seeks: seeks
        )
    }

    /// The preview's bar keeps the dropped position and fill, whatever the
    /// playing ticks say, until the stream counts the seek the player took.
    @Test("a preview's drop stays until the player takes the seek")
    func dropStaysUntilTheSeekIsTaken() async throws {
        let preview = LatestStream<BridgePreviewPosition>.written()
        preview.set(Self.clip(45_000, progress: 0.25, seeks: 0))
        try await SnapshotTestSupport.withHostedWindow(
            PreviewProgressView(onSeek: { _ in })
                .environment(\.previewPosition, preview.stream.only),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            let click = try clickMiddle(of: slider, in: window)
            #expect(labels.map(\.stringValue) == ["1:30", "3:00"], "\(click)")

            preview.set(Self.clip(47_000, progress: 0.26, seeks: 0))
            bar.previews.frame()
            #expect(labels.map(\.stringValue) == ["1:30", "3:00"])
            #expect(abs(slider.value - 0.5) < 0.05)

            preview.set(Self.clip(90_000, progress: 0.5, seeks: 1))
            bar.previews.frame()
            preview.set(Self.clip(91_000, progress: 0.51, seeks: 1))
            bar.previews.frame()
            #expect(labels.map(\.stringValue) == ["1:31", "3:00"])
            #expect(abs(slider.value - 0.51) < 0.001)
        }
    }
}

@Suite("Seek bar drag", .serialized)
@MainActor
struct SeekBarDragTests {
    /// While the person drags, the time follows the dragged position and the
    /// positions core keeps sending do not move it, whether the bar counts up
    /// or down; at the drop it stays until core applies the seek.
    @Test(
        "the time follows the drag, not the playing position",
        arguments: [false, true]
    )
    func timeFollowsDrag(showRemaining: Bool) async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: showRemaining,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            let probe = DragProbe(slider: slider) {
                positions.set(
                    position(46_000, of: 180_000, progress: 0.26),
                    for: "track"
                )
                bar.tracks.frame()
            }
            let click = try clickMiddle(of: slider, in: window)
            #expect(
                probe.shownDuringDrag == [showRemaining ? "-1:30" : "1:30"],
                "\(click)"
            )
            #expect(
                labels.map(\.stringValue)
                    == [showRemaining ? "-1:30" : "1:30", "3:00"]
            )
        }
    }

    /// From the drop the bar keeps the dropped position and fill, whatever
    /// the playing ticks say, until the stream counts the seek playback took;
    /// then it shows the stream's position.
    @Test("a drop stays until playback takes the seek")
    func dropStaysUntilTheSeekIsTaken() async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: false,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            let labels = descendants.compactMap { $0 as? NSTextField }
            let click = try clickMiddle(of: slider, in: window)
            #expect(labels.map(\.stringValue) == ["1:30", "3:00"], "\(click)")

            positions.set(
                position(47_000, of: 180_000, progress: 0.26),
                for: "track"
            )
            bar.tracks.frame()
            #expect(labels.map(\.stringValue) == ["1:30", "3:00"])
            #expect(abs(slider.value - 0.5) < 0.05)

            positions.set(
                position(90_000, of: 180_000, progress: 0.5, seeks: 1),
                for: "track"
            )
            bar.tracks.frame()
            positions.set(
                position(91_000, of: 180_000, progress: 0.51, seeks: 1),
                for: "track"
            )
            bar.tracks.frame()
            #expect(labels.map(\.stringValue) == ["1:31", "3:00"])
            #expect(abs(slider.value - 0.51) < 0.001)
        }
    }

    /// A seek that ends playback leaves no position, and the dropped one goes
    /// with it.
    @Test("a drop goes when the position does")
    func dropGoesWithThePosition() async throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: LatestStream.trackBuffered().source(for: "track"),
                showRemainingTime: false,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            try clickMiddle(of: slider, in: window)
            positions.remove("track")
            bar.tracks.frame()
            positions.set(
                position(20_000, of: 180_000, progress: 0.11),
                for: "track"
            )
            bar.tracks.frame()
            let labels = descendants.compactMap { $0 as? NSTextField }
            #expect(labels.map(\.stringValue) == ["0:20", "3:00"])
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
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        let buffered = LatestStream<BridgeTrackBuffered>.written()
        let start = [BridgeTrackSpan(start: 0, end: 0.4)]
        buffered.set(BridgeTrackBuffered(ranges: start), for: "track")
        try await SnapshotTestSupport.withHostedWindow(
            PlaybackProgressView(
                position: positions.stream.source(for: "track"),
                buffered: buffered.stream.source(for: "track"),
                showRemainingTime: false,
                onSeek: { _ in },
                onToggleRemainingTime: {}
            ),
            size: NSSize(width: 460, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            let bar = try #require(
                descendants.compactMap { $0 as? SeekBarNSView }.first
            )
            #expect(slider.held == start)

            let gapped = [
                BridgeTrackSpan(start: 0, end: 0.4),
                BridgeTrackSpan(start: 0.6, end: 0.8),
            ]
            buffered.set(BridgeTrackBuffered(ranges: gapped), for: "track")
            bar.buffered.frame()
            #expect(slider.held == gapped)

            buffered.remove("track")
            bar.buffered.frame()
            #expect(slider.held.isEmpty)
        }
    }
}

@Suite("Queue strip")
@MainActor
struct ProgressStripTests {
    /// The strip draws each position its track's stream holds, the target of
    /// a seek among them.
    @Test("the queue strip draws its track's stream")
    func stripDrawsTheStream() throws {
        let positions = LatestStream<BridgeTrackPosition>.written()
        positions.set(
            position(45_000, of: 180_000, progress: 0.25),
            for: "track"
        )
        let strip = ProgressStripNSView(
            accent: AccentChoice.standard.appKitColor
        )
        strip.follow(positions.stream.source(for: "track"))
        let label = try #require(
            SnapshotTestSupport.descendants(of: strip)
                .compactMap { $0 as? NSTextField }.first
        )
        #expect(label.stringValue == "0:45")

        positions.set(
            position(92_000, of: 180_000, progress: 0.51),
            for: "track"
        )
        strip.following.frame()
        #expect(label.stringValue == "1:32")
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
    let record = ClickRecord(slider: slider)
    defer { record.end() }
    try HostedInput.track(slider, at: point)
    return """
        clicked \(point) in window \(window.windowNumber) at \(window.frame), \
        key \(window.isKeyWindow); slider at \(slider.convert(slider.bounds, to: nil)) \
        in window \(slider.window?.windowNumber ?? -1)
        \(record.lines.joined(separator: "\n"))
        """
}

/// Stands in for the slider's target during a click: notes the event the
/// application is handling and the value the slider took from it, then
/// forwards the action to the target it stands in for.
@MainActor
private final class ClickRecord: NSObject {
    private let slider: SeekSlider
    private let target: AnyObject?
    private let action: Selector?
    private(set) var lines: [String] = []

    init(slider: SeekSlider) {
        self.slider = slider
        self.target = slider.target
        self.action = slider.action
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
        let event = NSApp.currentEvent.map {
            "\($0.type.rawValue) in window \($0.windowNumber) (\($0.window == slider.window ? "the slider's" : "another")) at \($0.locationInWindow), time \($0.timestamp)"
        }
        lines.append("value \(sender.value) from event \(event ?? "none")")
        if let action {
            NSApp.sendAction(action, to: target, from: sender)
        }
    }
}

/// Stands in for the slider's target during a press: forwards each action
/// to the bar, then makes `during` happen mid-drag and records the leading
/// label after it.
@MainActor
private final class DragProbe: NSObject {
    private let slider: SeekSlider
    private let target: AnyObject?
    private let action: Selector?
    private let during: () -> Void
    private(set) var shownDuringDrag: [String] = []

    init(slider: SeekSlider, during: @escaping () -> Void) {
        self.slider = slider
        self.target = slider.target
        self.action = slider.action
        self.during = during
        super.init()
        slider.target = self
        slider.action = #selector(fired(_:))
    }

    @objc
    private func fired(_ sender: SeekSlider) {
        if let action {
            NSApp.sendAction(action, to: target, from: sender)
        }
        during()
        let host = slider.superview?.subviews.compactMap { $0 as? NSTextField }
        shownDuringDrag.append(host?.first?.stringValue ?? "")
    }
}
