import QuartzCore

/// Makes the Core Animation layers that bae's code creates and adds as
/// sublayers, each refusing implicit animations from the moment it exists. A change to such a
/// layer's `bounds`, `position`, `opacity`, `strokeEnd`, `path` or any other
/// property takes effect at once and needs no `CATransaction` around it, so it
/// rides the commit of the frame it happens in. Animations that code adds with
/// `add(_:forKey:)` are explicit and run as usual.
public enum StillLayer {
    /// A new layer of the type the caller declares, which animates nothing by
    /// itself.
    @MainActor
    public static func make<L: CALayer>() -> L {
        let layer = L()
        layer.delegate = Refusal.shared
        return layer
    }

    /// `CALayer.delegate` is weak, so one instance, kept here, serves every
    /// layer.
    private final class Refusal: NSObject, CALayerDelegate, @unchecked Sendable
    {
        static let shared = Refusal()

        /// `NSNull` is Core Animation's answer for "no action for this key".
        func action(for _: CALayer, forKey _: String) -> CAAction? {
            NSNull()
        }
    }
}
