import BaeKit
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosRowLongPress")

/// A long press on the row this view is the background of. The press
/// recognizer sits on the row's scroll view, not on the row, and recognizes
/// beside the scroll view's other gestures, so a list that lifts a row to move
/// it on a long press, as a list with `onMove` does, still lifts it. `opened`
/// runs when the press has held for `duration` with the row's frame on the
/// screen; `moved` runs each time the finger then moves more than
/// `moveDistance` points from where it pressed.
struct IosRowLongPress: UIViewRepresentable {
    /// How long a finger holds a row before it opens its menu, in seconds.
    private static let duration: TimeInterval = 0.35
    /// How far the finger moves from where it pressed before it moves the
    /// row, in points.
    private static let moveDistance: CGFloat = 10

    let opened: (CGRect) -> Void
    let moved: () -> Void

    func makeUIView(context: Context) -> RowView {
        let view = RowView()
        view.press.minimumPressDuration = Self.duration
        view.press.addTarget(context.coordinator, action: #selector(Coordinator.pressed))
        view.press.delegate = context.coordinator
        context.coordinator.view = view
        return view
    }

    func updateUIView(_ view: RowView, context: Context) {
        context.coordinator.update(self)
    }

    static func dismantleUIView(_ view: RowView, coordinator: Coordinator) {
        view.press.view?.removeGestureRecognizer(view.press)
    }

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    /// The view the press recognizer is made for: it puts the recognizer on
    /// the row's scroll view, or on its window outside a scroll view.
    final class RowView: UIView {
        let press = UILongPressGestureRecognizer()

        override func didMoveToWindow() {
            super.didMoveToWindow()
            press.view?.removeGestureRecognizer(press)
            var host: UIView? = superview
            while let candidate = host, !(candidate is UIScrollView) {
                host = candidate.superview
            }
            (host ?? window)?.addGestureRecognizer(press)
        }
    }

    @MainActor
    final class Coordinator: NSObject, UIGestureRecognizerDelegate {
        var view: RowView?
        private var parent: IosRowLongPress
        private var start = CGPoint.zero
        /// Whether the finger has moved the row since the press began.
        private var moving = false

        init(_ parent: IosRowLongPress) {
            self.parent = parent
        }

        func update(_ parent: IosRowLongPress) {
            self.parent = parent
        }

        @objc
        func pressed(_ press: UILongPressGestureRecognizer) {
            guard let view else { return }
            switch press.state {
            case .began:
                start = press.location(in: nil)
                moving = false
                let frame = view.convert(view.bounds, to: nil)
                logger.debug("A long press opens the menu of the row at \(frame)")
                parent.opened(frame)
            case .changed:
                let point = press.location(in: nil)
                if hypot(point.x - start.x, point.y - start.y) > IosRowLongPress.moveDistance {
                    if !moving {
                        moving = true
                        logger.debug("The long press moves the row, at \(point)")
                    }
                    parent.moved()
                }
            case .ended, .cancelled, .failed:
                logger.debug(
                    "The long press ends: state \(press.state.rawValue), at \(press.location(in: nil))"
                )
            default:
                break
            }
        }

        /// Only the press on this row's own frame.
        func gestureRecognizerShouldBegin(_ press: UIGestureRecognizer) -> Bool {
            guard let view else { return false }
            return view.bounds.contains(press.location(in: view))
        }

        func gestureRecognizer(
            _ press: UIGestureRecognizer,
            shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer
        ) -> Bool {
            true
        }
    }
}
