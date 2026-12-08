import QuartzCore
import SwiftUI
import Testing

@testable import bae

/// Core Animation runs a SwiftUI spring as SwiftUI computes it.
@MainActor
@Suite("Additive springs")
struct AdditiveSpringTests {
    @Test(
        "a layer's spring stands where the SwiftUI spring is at each time",
        arguments: [
            AlbumGridMotion.Kind.detailSpring,
            QueuePanelMotion.spring,
        ]
    )
    func followsSpring(_ spring: Spring) throws {
        // A layer whose time stands still at its `timeOffset`, so that its
        // presentation shows the animation at that time.
        let layer = CALayer()
        layer.actions = ["position": NSNull()]
        layer.speed = 0
        layer.position = .zero
        layer.addSpring(
            spring,
            of: "position.x",
            by: .number(100),
            begin: CACurrentMediaTime(),
            key: "test"
        )
        let animation = try #require(
            layer.animation(forKey: "test") as? CASpringAnimation
        )
        #expect(abs(animation.duration - spring.settlingDuration) < 1e-9)
        for time in stride(
            from: 0.0,
            through: spring.settlingDuration,
            by: 0.02
        ) {
            layer.timeOffset = animation.beginTime + time
            CATransaction.flush()
            let shown = try #require(layer.presentation()).position.x
            let left = 100 * (1 - spring.value(target: 1.0, time: time))
            #expect(
                abs(shown - left) < 0.5,
                "at \(time) s the layer stands at \(shown), the spring at \(left)"
            )
        }
    }
}
