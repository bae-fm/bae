#if DEBUG
    import AppKit
    import BaeKit

    /// Whether the app has settled after an interaction, for a hosted test
    /// that waits for it before it reads what the interaction did: no view of
    /// the window waits to lay out, no motion with an end runs, and no read is
    /// unanswered. Animations that repeat until their view goes, such as the
    /// progress bar's march, the storage wait's arc, the logo and the text
    /// caret's blink, never keep the app from settling.
    @MainActor
    enum Settled {
        /// What keeps the app from settling, in words a test's failure
        /// shows; nil once it has settled. `window` is the window the test
        /// acts in, with its sheets and child windows, and `core` the open
        /// library's service, nil where the window reads fixtures.
        static func unsettled(window: NSWindow, core: BaeKit.AppService?)
            -> String?
        {
            let windows = shown(from: window)
            if let view = windows.lazy.compactMap(awaitingLayout).first {
                return "\(type(of: view)) waits to lay out"
            }
            if RunningAnimations.count > 0 {
                return "\(RunningAnimations.count) SwiftUI animations run"
            }
            if let layer = windows.lazy.compactMap(animating).first {
                return "a Core Animation animation of \(layer) runs"
            }
            if UnansweredCount.unanswered > 0 {
                return "\(UnansweredCount.unanswered) reads wait for an answer"
            }
            if let changes = core?.undeliveredChanges, changes > 0 {
                return "core has \(changes) changes to hand its reads"
            }
            return nil
        }

        /// `window` with its sheets and child windows, and theirs.
        private static func shown(from window: NSWindow) -> [NSWindow] {
            [window]
                + (window.sheets + (window.childWindows ?? []))
                .flatMap(shown(from:))
        }

        /// The first view of `window` that waits to lay out.
        private static func awaitingLayout(in window: NSWindow) -> NSView? {
            guard let root = window.contentView?.superview ?? window.contentView
            else { return nil }
            return firstView(in: root) {
                $0.needsLayout || $0.needsUpdateConstraints
            }
        }

        private static func firstView(
            in view: NSView,
            where test: (NSView) -> Bool
        ) -> NSView? {
            if test(view) { return view }
            for subview in view.subviews {
                if let found = firstView(in: subview, where: test) {
                    return found
                }
            }
            return nil
        }

        /// The delegate or class of the first layer of `window` that runs a
        /// Core Animation animation with an end.
        private static func animating(in window: NSWindow) -> String? {
            let root = window.contentView?.superview ?? window.contentView
            guard let layer = root?.layer else { return nil }
            return animating(layer)
                .map { layer in
                    layer.delegate.map { String(describing: type(of: $0)) }
                        ?? String(describing: type(of: layer))
                }
        }

        private static func animating(_ layer: CALayer) -> CALayer? {
            // AppKit's text caret blinks for as long as a field has focus,
            // each blink a Core Animation animation with an end, so it
            // repeats until its view goes.
            guard !(layer.delegate is NSTextInsertionIndicator) else {
                return nil
            }
            let now = layer.convertTime(CACurrentMediaTime(), from: nil)
            let runs = (layer.animationKeys() ?? [])
                .contains { key in
                    layer.animation(forKey: key).map { runs($0, at: now) }
                        ?? false
                }
            if runs { return layer }
            for sublayer in layer.sublayers ?? [] {
                if let found = animating(sublayer) { return found }
            }
            return nil
        }

        /// Whether `animation` has an end and has not reached it at `now`,
        /// in its layer's time. Core Animation removes an animation at its
        /// end unless the animation says to keep it, as one that holds its
        /// last value does.
        private static func runs(
            _ animation: CAAnimation,
            at now: CFTimeInterval
        )
            -> Bool
        {
            guard animation.repeatCount != .infinity,
                animation.repeatDuration != .infinity
            else { return false }
            guard !animation.isRemovedOnCompletion else { return true }
            let repeats = Double(max(animation.repeatCount, 1))
            let once = animation.duration * (animation.autoreverses ? 2 : 1)
            let length = max(once * repeats, animation.repeatDuration)
            let speed = Double(animation.speed == 0 ? 1 : animation.speed)
            return now < animation.beginTime + length / speed
        }
    }
#endif
