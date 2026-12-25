import BaeKit
import SwiftUI
import UIKit.UIGestureRecognizerSubclass
import os.log

private let logger = Logger.bae("IosRowLongPress")

extension DynamicViewContent {
    /// A list's move also tells the track's long press when to yield to a drag.
    public func onTrackMove(perform move: ((IndexSet, Int) -> Void)?) -> some View {
        onMove(perform: move).environment(\.tracksMove, move != nil)
    }
}

extension EnvironmentValues {
    /// Whether the list moves its tracks.
    @Entry
    var tracksMove = false
}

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
        let view = RowView(opened: opened)
        view.press.minimumPressDuration = Self.duration
        view.press.addTarget(context.coordinator, action: #selector(Coordinator.pressed))
        view.press.delegate = context.coordinator
        context.coordinator.view = view
        return view
    }

    func updateUIView(_ view: RowView, context: Context) {
        view.opened = opened
        view.tracksMove = context.environment.tracksMove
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
        let press = RowPress()
        /// What opening the row's menu runs, with the row's frame on the
        /// screen.
        var opened: (CGRect) -> Void
        var tracksMove = false

        init(opened: @escaping (CGRect) -> Void) {
            self.opened = opened
            super.init(frame: .zero)
            press.row = self
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { nil }

        /// Opens the row's menu, as a press that has held does.
        func open() {
            let frame = convert(bounds, to: nil)
            logger.debug("A long press opens the menu of the row at \(frame)")
            opened(frame)
        }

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

    /// The row's press, which logs each touch that lands on its row and how
    /// a press that never began ends: the recognizer sits on the scroll view
    /// and hears every touch on it.
    final class RowPress: UILongPressGestureRecognizer {
        weak var row: UIView?
        /// Whether the touch of the press under way landed on the row.
        private var landed = false

        override var state: UIGestureRecognizer.State {
            didSet {
                if landed, state == .failed {
                    logger.debug("The press on the row fails before it holds")
                }
            }
        }

        override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent) {
            super.touchesBegan(touches, with: event)
            guard let row, let touch = touches.first,
                row.bounds.contains(touch.location(in: row))
            else { return }
            landed = true
            let frame = row.convert(row.bounds, to: nil)
            logger.debug("A touch lands on the row at \(frame), at \(touch.location(in: nil))")
        }

        override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent) {
            if landed {
                // The recognizers on the scroll view that have begun or
                // ended, such as its pan or the list's lift of the row,
                // say which of them took the touch.
                let others = (view?.gestureRecognizers ?? [])
                    .filter { $0 !== self && $0.state != .possible }
                    .map { "\(type(of: $0)) state \($0.state.rawValue)" }
                    .joined(separator: ", ")
                let offset =
                    (view as? UIScrollView).map { "scroll offset \($0.contentOffset.y)" }
                    ?? "no scroll view"
                logger.debug(
                    "The system cancels the touch on the row; \(offset); recognizers past possible: \(others)"
                )
            }
            super.touchesCancelled(touches, with: event)
        }

        override func reset() {
            super.reset()
            landed = false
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
                view.open()
            case .changed:
                let point = press.location(in: nil)
                if view.tracksMove,
                    hypot(point.x - start.x, point.y - start.y) > IosRowLongPress.moveDistance
                {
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
