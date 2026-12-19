import BaeKitServices
import BaeKitStore
import BaeKitViews

#if DEBUG
    import AppKit
    import BaeKit

    /// Whether the app has settled after an interaction, for a hosted test
    /// that waits for it before it reads what the interaction did: no view of
    /// the window waits to lay out, no motion with an end runs, no read or
    /// call is unanswered, no task that a view counts through its last
    /// result runs, and the app opens, closes or resets no library.
    /// Animations that repeat until their view goes, such as the
    /// progress bar's march, the storage wait's arc, the logo and the text
    /// caret's blink, never keep the app from settling, and neither does an
    /// animation that `UnwaitedMotion` marks, such as a seek bar's fill that
    /// runs with what plays.
    @MainActor
    enum Settled {
        /// What keeps the app from settling, in words a test's failure
        /// shows; nil once it has settled. `window` is the window the test
        /// acts in, with its sheets and child windows, `core` the open
        /// library's service, nil where the window reads fixtures or no
        /// library is open, and `libraryChange` the open, close or reset of
        /// a library that the app runs, nil while it runs none.
        static func unsettled(
            window: NSWindow,
            core: BaeKitServices.AppService?,
            libraryChange: String? = nil
        )
            -> String?
        {
            if let libraryChange { return libraryChange }
            if let work = windowWork(window) { return work }
            if let actions = shown(from: window).lazy
                .compactMap({ $0.pendingViewWork?.unfinishedActions }).first
            {
                return actions
            }
            if let work = core?.coreWorks, work > 0 {
                return "core has \(work) operations in flight"
            }
            if UnansweredCount.unanswered > 0 {
                return
                    "\(UnansweredCount.unanswered) reads or calls wait for an answer"
            }
            if let changes = core?.undeliveredChanges, changes > 0 {
                return "core has \(changes) changes to hand its reads"
            }
            return nil
        }

        /// What the window, with its sheets and child windows, still has to
        /// lay out, animate or hand off, in words; nil when nothing.
        static func windowWork(_ window: NSWindow) -> String? {
            let windows = shown(from: window)
            if let pending = windows.lazy
                .compactMap({ $0.pendingViewWork?.waiting }).first
            {
                return pending
            }
            if let view = windows.lazy.compactMap(awaitingLayout).first {
                return "\(type(of: view)) waits to lay out"
            }
            if RunningAnimations.count > 0 {
                return "\(RunningAnimations.count) animations run"
            }
            let time = CACurrentMediaTime()
            if let running = windows.lazy
                .compactMap({ animating(in: $0, at: time) })
                .first
            {
                return "a Core Animation animation of \(running) runs"
            }
            return nil
        }

        /// Whether `layer` is the title bar separator that AppKit draws under a
        /// sheet's title bar. It fades as the sheet becomes the key window, and
        /// a hosted window that no display draws never removes the finished
        /// animation, which belongs to no view of the app.
        private static func isTitlebarDecoration(_ layer: CALayer) -> Bool {
            layer.delegate.map { String(describing: type(of: $0)) }
                == "_NSTitlebarDecorationView"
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
                    ignoring: {
                        $0.delegate is NSTextInsertionIndicator
                            || isTitlebarDecoration($0)
                    }
                )
                .map(String.init(describing:))
        }
    }
#endif
