#if DEBUG
    import QuartzCore

    /// The Core Animation animations with an end that run in a layer tree,
    /// which a test that waits for the app to settle reads.
    public enum LayerAnimations {
        /// The first layer under `layer`, itself included, that runs a Core
        /// Animation animation with an end at `time`, in the time of
        /// `CACurrentMediaTime`. A layer that `repeats` says repeats until
        /// its view goes, and the layers under it, are left out.
        public static func running(
            in layer: CALayer,
            at time: CFTimeInterval,
            ignoring repeats: (CALayer) -> Bool = { _ in false }
        ) -> CALayer? {
            guard !repeats(layer) else { return nil }
            let now = layer.convertTime(time, from: nil)
            let runs = (layer.animationKeys() ?? [])
                .contains { key in
                    layer.animation(forKey: key).map { runs($0, at: now) }
                        ?? false
                }
            if runs { return layer }
            for sublayer in layer.sublayers ?? [] {
                if let found = running(
                    in: sublayer,
                    at: time,
                    ignoring: repeats
                ) {
                    return found
                }
            }
            return nil
        }

        /// The delegate or class of `layer`, in words a test's failure shows.
        public static func name(of layer: CALayer) -> String {
            layer.delegate.map { String(describing: type(of: $0)) }
                ?? String(describing: type(of: layer))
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
