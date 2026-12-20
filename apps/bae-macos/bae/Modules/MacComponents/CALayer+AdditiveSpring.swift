import QuartzCore
import SwiftUI

extension Spring {
    /// A Core Animation spring of `keyPath` that moves as this spring does:
    /// the same mass, stiffness and damping, from rest, running until the
    /// spring settles.
    func animation(of keyPath: String) -> CASpringAnimation {
        let animation = CASpringAnimation(keyPath: keyPath)
        animation.mass = mass
        animation.stiffness = stiffness
        animation.damping = damping
        animation.initialVelocity = 0
        animation.duration = settlingDuration
        return animation
    }
}

/// A value a layer's property moves by on top of its model value.
public enum AdditiveOffset: Equatable {
    case point(CGPoint)
    case size(CGSize)
    case number(CGFloat)

    /// Whether the offset moves the property by less than a hundredth of a
    /// point, which no frame shows.
    public var isNone: Bool {
        switch self {
        case .point(let point):
            abs(point.x) < 0.01 && abs(point.y) < 0.01
        case .size(let size):
            abs(size.width) < 0.01 && abs(size.height) < 0.01
        case .number(let number):
            abs(number) < 0.01
        }
    }

    fileprivate var from: Any {
        switch self {
        case .point(let point): NSValue(point: point)
        case .size(let size): NSValue(size: size)
        case .number(let number): number
        }
    }

    fileprivate var zero: Any {
        switch self {
        case .point: NSValue(point: .zero)
        case .size: NSValue(size: .zero)
        case .number: CGFloat(0)
        }
    }
}

extension CALayer {
    /// Moves `keyPath` from `offset` away from its model value back to the
    /// model value on `spring`, beginning at `begin` in the media time
    /// (`CACurrentMediaTime`), or, with no `begin`, when Core Animation
    /// commits the transaction that adds it. The animation adds to the model value and to
    /// every other animation of the property, so a later one starts from
    /// where the layer stands, at the speed it has. Until it begins the layer
    /// stands at the offset. `key` names the animation, apart from every
    /// other one of the layer.
    public func addSpring(
        _ spring: Spring,
        of keyPath: String,
        by offset: AdditiveOffset,
        begin: CFTimeInterval?,
        key: String
    ) {
        guard !offset.isNone else { return }
        let animation = spring.animation(of: keyPath)
        animation.isAdditive = true
        animation.fromValue = offset.from
        animation.toValue = offset.zero
        animation.beginTime = begin.map { convertTime($0, from: nil) } ?? 0
        animation.fillMode = .backwards
        add(animation, forKey: key)
    }
}
