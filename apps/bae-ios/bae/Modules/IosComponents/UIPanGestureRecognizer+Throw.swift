import UIKit

extension UIPanGestureRecognizer {
    /// How many seconds of its speed the finger's throw carries on, as a
    /// scroll view's normal deceleration does.
    private static var glide: CGFloat { 0.5 }

    /// How far from where it started the finger's throw would end in `view`.
    func thrownTranslation(in view: UIView) -> CGPoint {
        let moved = translation(in: view)
        let speed = velocity(in: view)
        return CGPoint(
            x: moved.x + speed.x * Self.glide,
            y: moved.y + speed.y * Self.glide
        )
    }
}
