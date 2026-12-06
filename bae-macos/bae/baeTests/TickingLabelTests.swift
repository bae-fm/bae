import AppKit
import BaeKit
import Testing

@Suite("Ticking label")
@MainActor
struct TickingLabelTests {
    private func clockLabel() -> TickingLabel {
        TickingLabel(
            font: .monospacedDigitSystemFont(ofSize: 11, weight: .regular),
            color: .secondaryLabelColor,
            alignment: .right,
            width: .widest(DurationClock.widest(countsDown: true))
        )
    }

    /// A label in a window whose layout has settled, so any change that asks
    /// for layout shows.
    private func settled(_ label: TickingLabel) -> (NSWindow, NSView) {
        let container = NSView(
            frame: NSRect(x: 0, y: 0, width: 200, height: 40)
        )
        container.addSubview(label)
        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: container.leadingAnchor),
            label.centerYAnchor.constraint(equalTo: container.centerYAnchor),
        ])
        let window = NSWindow(
            contentRect: container.frame,
            styleMask: [.borderless],
            backing: .buffered,
            defer: true
        )
        window.contentView = container
        container.layoutSubtreeIfNeeded()
        return (window, container)
    }

    @Test(
        "new text leaves the intrinsic size and asks for no layout",
        arguments: ["", "0:01", "12:34", "-1:02:03"]
    )
    func newTextLaysNothingOut(text: String) {
        let label = clockLabel()
        let (window, container) = settled(label)
        let size = label.intrinsicContentSize
        label.show(text)
        #expect(label.intrinsicContentSize == size)
        #expect(!container.needsLayout)
        #expect(!container.needsUpdateConstraints)
        #expect(!label.needsLayout)
        #expect(!label.needsUpdateConstraints)
        withExtendedLifetime(window) {}
    }

    @Test("a new widest text changes the size")
    func newWidestTextResizes() {
        let label = clockLabel()
        label.width = .widest("0:00")
        let narrow = label.intrinsicContentSize.width
        label.width = .widest("-8:59:59")
        #expect(label.intrinsicContentSize.width > narrow)
    }
}

@Suite("Clock seconds")
struct ClockSecondsTests {
    @Test("positions in one second of a track read the same clocks")
    func sameSecondIsEqual() {
        #expect(
            ClockSeconds(positionMs: 61_000, durationMs: 300_000)
                == ClockSeconds(positionMs: 61_000, durationMs: 300_000)
        )
    }

    @Test(
        "a position past a second boundary reads other clocks",
        arguments: [
            (61_999, 62_000, UInt64(300_000)),
            (-1, 0, 300_000),
            (-1_001, -1_000, 300_000),
        ]
    )
    func nextSecondDiffers(before: Int64, after: Int64, duration: UInt64) {
        #expect(
            ClockSeconds(positionMs: before, durationMs: duration)
                != ClockSeconds(positionMs: after, durationMs: duration)
        )
    }

    @Test("what is left changes at its own second, not the position's")
    func remainingChangesOnItsOwnSecond() {
        // 10.5 s long: 0 ms leaves 10 s and 600 ms leaves 9 s.
        #expect(
            ClockSeconds(positionMs: 0, durationMs: 10_500)
                != ClockSeconds(positionMs: 600, durationMs: 10_500)
        )
    }
}

extension ClockSecondsTests {
    /// What the labels skip working out is what core would have worked out:
    /// positions of equal seconds read the same clocks from core.
    @Test(
        "equal seconds read the same clocks from core",
        arguments: [nil, 0, 999, 10_500, 61_000] as [UInt64?],
        [false, true]
    )
    func equalSecondsReadEqualClocks(duration: UInt64?, remaining: Bool) {
        var clocks: [ClockSeconds: BridgeSeekBarClocks] = [:]
        for position in stride(from: Int64(-3_500), through: 70_000, by: 37) {
            let key = ClockSeconds(positionMs: position, durationMs: duration)
            let read = bridgeSeekBar(
                positionMs: position,
                durationMs: duration,
                showRemaining: remaining
            )
            #expect(clocks[key, default: read] == read)
            clocks[key] = read
        }
    }
}
