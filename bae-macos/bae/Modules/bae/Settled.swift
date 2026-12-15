import BaeKitServices
import BaeKitStore
import BaeKitViews

#if DEBUG
    import AppKit
    import BaeKit

    /// Whether the app has settled after an interaction, for a hosted test
    /// that waits for it before it reads what the interaction did: no view of
    /// the window waits to lay out, no motion with an end runs, and no read is
    /// unanswered. Animations that repeat until their view goes, such as the
    /// progress bar's march, the storage wait's arc, the logo and the text
    /// caret's blink, never keep the app from settling, and neither does a
    /// seek bar's fill that runs with what plays.
    @MainActor
    enum Settled {
        /// What keeps the app from settling, in words a test's failure
        /// shows; nil once it has settled. `window` is the window the test
        /// acts in, with its sheets and child windows, and `core` the open
        /// library's service, nil where the window reads fixtures.
        static func unsettled(
            window: NSWindow,
            core: BaeKitServices.AppService?
        )
            -> String?
        {
            let windows = shown(from: window)
            if let view = windows.lazy.compactMap(awaitingLayout).first {
                return "\(type(of: view)) waits to lay out"
            }
            if RunningAnimations.count > 0 {
                return "\(RunningAnimations.count) SwiftUI animations run"
            }
            let time = CACurrentMediaTime()
            if let running = windows.lazy
                .compactMap({ animating(in: $0, at: time) })
                .first
            {
                return "a Core Animation animation of \(running) runs"
            }
            if HeldAnswers.waiting > 0 {
                return "\(HeldAnswers.waiting) answers wait for their turn"
            }
            if UnansweredCount.unanswered > 0 {
                return "\(UnansweredCount.unanswered) reads wait for an answer"
            }
            if let changes = core?.undeliveredChanges, changes > 0 {
                return "core has \(changes) changes to hand its reads"
            }
            return nil
        }

        /// Hands on the held answer of the read the app opened first, once
        /// nothing else can arrive before it: the window has nothing to lay
        /// out or animate and core works on nothing that would change what
        /// the app sees (spec 11.5). Returns what keeps it from handing one
        /// on, or nil when it did.
        static func releaseHeldAnswer(
            window: NSWindow,
            core: BaeKitServices.AppService?
        ) -> String? {
            let windows = shown(from: window)
            if let view = windows.lazy.compactMap(awaitingLayout).first {
                return "\(type(of: view)) waits to lay out"
            }
            if RunningAnimations.count > 0 {
                return "\(RunningAnimations.count) SwiftUI animations run"
            }
            if windows.contains(where: {
                animating(in: $0, at: CACurrentMediaTime()) != nil
            }) {
                return "a Core Animation animation runs"
            }
            if let core {
                // Each read goes on pulling while its values wait, so
                // core has delivered all it has once it counts nothing.
                let works = core.coreWorks
                let changes = core.undeliveredChanges
                if works > 0 {
                    return "core works on \(works) things"
                }
                if changes > 0 {
                    return
                        "core has \(changes) changes to hand its reads"
                }
            }
            return HeldAnswers.release() ? nil : "no answer waits"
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

        /// The first animation of `window`'s layers, in words, that runs a Core
        /// Animation animation with an end.
        private static func animating(
            in window: NSWindow,
            at time: CFTimeInterval
        ) -> String? {
            let root = window.contentView?.superview ?? window.contentView
            guard let layer = root?.layer else { return nil }
            // AppKit's text caret blinks for as long as a field has focus,
            // each blink a Core Animation animation with an end, so it
            // repeats until its view goes.
            return
                LayerAnimations.running(
                    in: layer,
                    at: time,
                    ignoring: { $0.delegate is NSTextInsertionIndicator }
                )
                .map(String.init(describing:))
        }
    }
#endif
