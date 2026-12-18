#if DEBUG
    import BaeKit
    import QuartzCore

    /// The Core Animation animations with an end that run in a layer tree,
    /// which a test that waits for the app to settle reads.
    public enum LayerAnimations {
        /// An animation that runs, with the layer and key it runs under.
        public struct Running: CustomStringConvertible {
            let layer: CALayer
            let key: String
            let animation: CAAnimation

            /// The layer's delegate or class, the animation's key, and the
            /// timing that decides how long it runs.
            public var description: String {
                let owner =
                    layer.delegate.map { String(describing: type(of: $0)) }
                    ?? String(describing: type(of: layer))
                return "\(owner) '\(key)' (\(animation.duration) s from "
                    + "\(animation.beginTime), repeat \(animation.repeatCount), "
                    + "speed \(animation.speed), removed on completion: "
                    + "\(animation.isRemovedOnCompletion))"
            }
        }

        /// The first animation under `layer`, itself included, that runs a
        /// Core Animation animation with an end at `time`, in the time of
        /// `CACurrentMediaTime`. A layer that `repeats` says repeats until
        /// its view goes, and the layers under it, are left out.
        /// `repeatingAnimation` excludes an animation without skipping its layer.
        public static func running(
            in layer: CALayer,
            at time: CFTimeInterval,
            ignoring repeats: (CALayer) -> Bool = { _ in false },
            ignoringAnimation repeatingAnimation: (CALayer, CAAnimation) ->
                Bool = {
                    _,
                    _ in false
                }
        ) -> Running? {
            guard !repeats(layer) else { return nil }
            let now = layer.convertTime(time, from: nil)
            for key in layer.animationKeys() ?? [] {
                if let animation = layer.animation(forKey: key),
                    !repeatingAnimation(layer, animation),
                    runs(animation, at: now)
                {
                    return Running(layer: layer, key: key, animation: animation)
                }
            }
            for sublayer in layer.sublayers ?? [] {
                if let found = running(
                    in: sublayer,
                    at: time,
                    ignoring: repeats,
                    ignoringAnimation: repeatingAnimation
                ) {
                    return found
                }
            }
            return nil
        }

        /// Whether `animation` has an end and has not reached it at `now`,
        /// in its layer's time.
        private static func runs(
            _ animation: CAAnimation,
            at now: CFTimeInterval
        )
            -> Bool
        {
            // An animation of no end, such as UIKit's match-bounds, which a
            // layer keeps for as long as its view stands, repeats until its
            // view goes.
            guard !BarFill.runsWithPlayback(animation) else { return false }
            // A repeat count of the largest float is how AppKit's indeterminate
            // progress asks to repeat for as long as its view stands, and one
            // of the largest 32-bit integer how UIKit's spinner asks, under
            // the iPhone app on a Mac.
            guard animation.repeatCount < Float(Int32.max),
                animation.repeatDuration != .infinity,
                animation.duration.isFinite
            else { return false }
            // Core Animation sets an animation's begin time as it commits
            // it, and removes one removed on completion only when it next
            // renders the layer, which in a test window came up to 1.3 s
            // after a 0.15 s animation's end: an animation past its end has
            // ended whether or not its layer still holds it.
            guard animation.beginTime > 0 else { return true }
            let repeats = Double(max(animation.repeatCount, 1))
            let once = animation.duration * (animation.autoreverses ? 2 : 1)
            let length = max(once * repeats, animation.repeatDuration)
            let speed = Double(animation.speed == 0 ? 1 : animation.speed)
            return now < animation.beginTime + length / speed
        }
    }
#endif
