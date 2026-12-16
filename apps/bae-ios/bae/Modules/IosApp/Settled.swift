#if DEBUG
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import UIKit

/// Whether the app has settled after an interaction, for a hosted test
/// that waits for it before it reads what the interaction did: no view of
/// the windows waits to lay out, no motion with an end runs, and no read
/// is unanswered. Animations that repeat until their view goes, such as
/// the gallery strip's pulse, never keep the app from settling.
@MainActor
enum Settled {
    /// What keeps the app from settling, in words a test's failure
    /// shows; nil once it has settled. `windows` are the windows the test
    /// acts in, and `core` the open library's service, nil where the
    /// windows read fixtures.
    static func unsettled(windows: [UIWindow], core: BaeKitServices.AppService?) -> String? {
        if let work = windowWork(windows) { return work }
        if UnansweredCount.unanswered > 0 {
            return "\(UnansweredCount.unanswered) reads wait for an answer"
        }
        if let changes = core?.undeliveredChanges, changes > 0 {
            return "core has \(changes) changes to hand its reads"
        }
        return nil
    }

    /// What the windows still have to lay out, animate or start reading.
    /// A test on the fake core reads this and the fake's own answers.
    static func windowWork(_ windows: [UIWindow]) -> String? {
        if SheetDismissal.pendingCount > 0 {
            return "a sheet dismissal has a completion to run"
        }
        if let view = windows.lazy.compactMap(awaitingLayout).first {
            return "\(type(of: view)) waits to lay out"
        }
        let scheduled = ScreenReads.scheduledCount
        if scheduled > 0 {
            return "\(scheduled) scheduled reads wait to start"
        }
        if RunningAnimations.count > 0 {
            return "\(RunningAnimations.count) SwiftUI animations run"
        }
        let time = CACurrentMediaTime()
        if let running = windows.lazy
            .compactMap({
                LayerAnimations.running(
                    in: $0.layer,
                    at: time,
                    ignoringAnimation: repeatsWhileSpinning
                )
            })
            .first
        {
            return "a Core Animation animation of \(running) runs"
        }
        return nil
    }

    /// UIKit's spinner repeats its image animations with a repeat count of Int32.max.
    private static func repeatsWhileSpinning(
        _ layer: CALayer,
        _ animation: CAAnimation
    ) -> Bool {
        guard animation.repeatCount == Float(Int32.max),
            layer.delegate is UIImageView
        else { return false }
        return sequence(first: layer, next: { $0.superlayer })
            .contains { $0.delegate is UIActivityIndicatorView }
    }

    /// The first view of `window` whose layer waits to lay out.
    private static func awaitingLayout(in window: UIWindow) -> UIView? {
        firstView(in: window) { $0.layer.needsLayout() }
    }

    private static func firstView(
        in view: UIView,
        where test: (UIView) -> Bool
    ) -> UIView? {
        if test(view) { return view }
        for subview in view.subviews {
            if let found = firstView(in: subview, where: test) {
                return found
            }
        }
        return nil
    }
}
#endif
