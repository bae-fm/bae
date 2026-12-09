#if DEBUG
import BaeKit
import UIKit

/// Whether the app has settled after an interaction, for a hosted test
/// that waits for it before it reads what the interaction did: no view of
/// the windows waits to lay out, no motion with an end runs, and no read
/// is unanswered. Animations that repeat until their view goes, such as
/// the gallery strip's pulse and the storage wait's arc, never keep the
/// app from settling.
@MainActor
enum Settled {
    /// What keeps the app from settling, in words a test's failure
    /// shows; nil once it has settled. `windows` are the windows the test
    /// acts in, and `core` the open library's service, nil where the
    /// windows read fixtures.
    static func unsettled(windows: [UIWindow], core: AppService?) -> String? {
        if let view = windows.lazy.compactMap(awaitingLayout).first {
            return "\(type(of: view)) waits to lay out"
        }
        if RunningAnimations.count > 0 {
            return "\(RunningAnimations.count) SwiftUI animations run"
        }
        if let layer = windows.lazy.compactMap({ animating($0.layer) }).first {
            return "a Core Animation animation of \(name(of: layer)) runs"
        }
        if UnansweredCount.unanswered > 0 {
            return "\(UnansweredCount.unanswered) reads wait for an answer"
        }
        if let changes = core?.undeliveredChanges, changes > 0 {
            return "core has \(changes) changes to hand its reads"
        }
        return nil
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

    /// The delegate or class of `layer`.
    private static func name(of layer: CALayer) -> String {
        layer.delegate.map { String(describing: type(of: $0)) }
            ?? String(describing: type(of: layer))
    }

    /// The first layer under `layer`, itself included, that runs a Core
    /// Animation animation with an end.
    private static func animating(_ layer: CALayer) -> CALayer? {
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
