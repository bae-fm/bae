import SwiftUI

/// What the springs of one change share: a view that moves its layers on
/// springs keeps one for each change whose springs run.
@MainActor
public struct SpringMotion {
    /// Tells this motion's animations apart from every other motion's.
    public let id: Int
    /// The spring every animation of the motion runs on.
    public let spring: Spring
    /// The time the springs begin, in the media time, which the motion
    /// learns once Core Animation has started them.
    public let begin: SpringBegin

    /// The springs that `id` names, which begin with those added to layers in
    /// `layer`'s window in this turn of the main run loop.
    public init(id: Int, spring: Spring, in layer: CALayer) {
        self.id = id
        self.spring = spring
        begin = SpringBegin(in: layer)
    }

    /// The key of this motion's animation of `keyPath`.
    public func key(_ keyPath: String) -> String {
        "spring motion \(id) \(keyPath)"
    }
}
