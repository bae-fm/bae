import AppKit
import BaeKit
import Testing
import XCTest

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

/// An XCTest class, which a test filter names.
@MainActor
final class TickingLabelFontTests: XCTestCase {
    func testALabelThatLostItsFontKeepsItsSize() {
        let label = TickingLabel(
            font: .monospacedDigitSystemFont(ofSize: 11, weight: .regular),
            color: .secondaryLabelColor,
            alignment: .right,
            width: .widest("-8:59:59")
        )
        let size = label.intrinsicContentSize

        label.font = nil
        label.width = .widest("0:00")

        if label.font == nil {
            XCTAssertEqual(label.intrinsicContentSize, size)
        }
        else {
            XCTFail(
                "AppKit gave the label a font back: \(String(describing: label.font))"
            )
        }
    }
}
