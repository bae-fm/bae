import BaeKit
import Foundation
import QuartzCore

/// How a layer moves to a fast value's new value: a value the stream pushed
/// glides there in one linear animation the render server plays, from what
/// the layer shows now over the time until the next value is due, so the
/// app runs nothing between values. Any other value shows at once.
public enum FastValueGlide {
    /// How long a glide lasts: the time between two values of one key.
    public static let duration: CFTimeInterval = 0.25

    /// Set `layer`'s `keyPath` to `value`, gliding there from the value the
    /// layer presents now when `arrival` is `.pushed`. A value during a
    /// glide starts its glide from where the last one has got to.
    @MainActor
    public static func set(
        _ layer: CALayer,
        _ keyPath: String,
        to value: CGFloat,
        arrival: FastValueArrival
    ) {
        let key = "glide.\(keyPath)"
        let presented =
            ((layer.presentation() ?? layer)
            .value(forKeyPath: keyPath) as? NSNumber)
            .map { CGFloat($0.doubleValue) }
        layer.setValue(value, forKeyPath: keyPath)
        guard arrival == .pushed, let presented, presented != value else {
            layer.removeAnimation(forKey: key)
            return
        }
        let glide = CABasicAnimation(keyPath: keyPath)
        glide.fromValue = presented
        glide.toValue = value
        glide.duration = duration
        glide.timingFunction = CAMediaTimingFunction(name: .linear)
        layer.add(glide, forKey: key)
    }
}
