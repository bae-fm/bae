import AppKit
import BaeKit
import MacComponents
import SwiftUI

/// Moves the window's traffic-light buttons (close, minimize, zoom) by an
/// offset: `xOffset` away from the window's edge at the side where macOS puts
/// them, and `yOffset` down. With `.hiddenTitleBar` the buttons sit at the
/// system's place, which doesn't line up with our custom title bar content.
struct TrafficLightOffset: ViewModifier {
    let xOffset: CGFloat
    let yOffset: CGFloat

    func body(content: Content) -> some View {
        content
            .background(
                TrafficLightPositioner(xOffset: xOffset, yOffset: yOffset)
            )
    }
}

/// A button's usual place, and the place the positioner moved it to from
/// there.
private struct ButtonPlaces {
    let usual: CGPoint
    let moved: CGPoint
}

private struct TrafficLightPositioner: NSViewRepresentable {
    let xOffset: CGFloat
    let yOffset: CGFloat

    func makeNSView(context _: Context) -> PositionerView {
        PositionerView(xOffset: xOffset, yOffset: yOffset)
    }

    func updateNSView(_: PositionerView, context _: Context) {}

    /// Moves the buttons of the window it is in when it joins that window,
    /// and again whenever AppKit has put them back at their usual place:
    /// AppKit lays the title bar out again as the window resizes, becomes key
    /// or updates, and each layout puts every button back.
    final class PositionerView: NSView {
        private let xOffset: CGFloat
        private let yOffset: CGFloat
        /// Where this view last put each button, and where AppKit had it
        /// then. A button at another place than this view put it is at its
        /// usual place, which AppKit put it back to.
        private var placed: [NSWindow.ButtonType: ButtonPlaces] = [:]
        private var noticeWatch: WindowNoticeWatch?

        init(xOffset: CGFloat, yOffset: CGFloat) {
            self.xOffset = xOffset
            self.yOffset = yOffset
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            fatalError("init(coder:) is not supported")
        }

        /// Puts the buttons back where AppKit has them when the view leaves
        /// the window, so the next view that offsets them starts from
        /// AppKit's place, as the welcome window gives way to the library's.
        override func viewWillMove(toWindow newWindow: NSWindow?) {
            super.viewWillMove(toWindow: newWindow)
            guard newWindow == nil, let window else {
                return
            }
            for (buttonType, places) in placed {
                guard let button = window.standardWindowButton(buttonType),
                    button.frame.origin == places.moved
                else {
                    continue
                }
                button.setFrameOrigin(places.usual)
            }
            placed = [:]
        }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            noticeWatch = nil
            placed = [:]
            guard let window else {
                return
            }
            moveButtons(in: window)
            noticeWatch = WindowNoticeWatch(
                of: window,
                notices: [
                    NSWindow.didResizeNotification,
                    NSWindow.didBecomeKeyNotification,
                    NSWindow.didUpdateNotification,
                ]
            ) { [weak self] window in
                self?.moveButtons(in: window)
            }
        }

        private func moveButtons(in window: NSWindow) {
            let inward =
                window.windowTitlebarLayoutDirection == .rightToLeft
                ? -xOffset : xOffset
            for buttonType: NSWindow.ButtonType in [
                .closeButton, .miniaturizeButton, .zoomButton,
            ] {
                guard let button = window.standardWindowButton(buttonType)
                else {
                    continue
                }
                guard button.frame.origin != placed[buttonType]?.moved else {
                    continue
                }
                let usual = button.frame.origin
                let moved = CGPoint(x: usual.x + inward, y: usual.y - yOffset)
                button.setFrameOrigin(moved)
                placed[buttonType] = ButtonPlaces(usual: usual, moved: moved)
            }
        }
    }
}
