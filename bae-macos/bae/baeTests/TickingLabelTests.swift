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

    @Test("new text leaves the intrinsic size and asks for no layout")
    func newTextLaysNothingOut() {
        let label = clockLabel()
        let (window, container) = settled(label)
        let size = label.intrinsicContentSize
        for text in ["", "0:01", "12:34", "-1:02:03"] {
            label.show(text)
            #expect(label.intrinsicContentSize == size)
            #expect(!container.needsLayout)
            #expect(!container.needsUpdateConstraints)
            #expect(!label.needsLayout)
            #expect(!label.needsUpdateConstraints)
        }
        withExtendedLifetime(window) {}
    }

    @Test("the widest text fits the label, whatever the clock")
    func widestTextFits() {
        let label = clockLabel()
        let font = label.font ?? .systemFont(ofSize: 11)
        for text in ["0:00", "-8:59:59", "8:88:88"] {
            let width = (text as NSString).size(withAttributes: [.font: font])
                .width
            #expect(ceil(width) <= label.intrinsicContentSize.width)
        }
    }

    @Test("a new font or width changes the size once")
    func newWidestTextResizes() {
        let label = clockLabel()
        let before = label.intrinsicContentSize
        label.width = .widest("0:00")
        #expect(label.intrinsicContentSize.width < before.width)
    }
}
