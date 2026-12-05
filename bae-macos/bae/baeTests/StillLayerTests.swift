import QuartzCore
import Testing

@testable import BaeKit

/// A layer from `StillLayer` adds no animation for any change, with actions
/// enabled in the transaction around it.
@Suite("Still layers")
@MainActor
struct StillLayerTests {
    @Test("a change to a layer adds no animation")
    func changeAddsNoAnimation() {
        let layer: CAShapeLayer = StillLayer.make()
        let host = CALayer()
        host.addSublayer(layer)
        CATransaction.begin()
        CATransaction.setDisableActions(false)
        layer.bounds = CGRect(x: 0, y: 0, width: 40, height: 40)
        layer.position = CGPoint(x: 20, y: 20)
        layer.opacity = 0.5
        layer.strokeEnd = 0.5
        layer.path = CGPath(rect: layer.bounds, transform: nil)
        CATransaction.commit()
        #expect(layer.animationKeys() == nil)
    }

    @Test("an animation that code adds on purpose still runs")
    func explicitAnimationRuns() {
        let layer: CALayer = StillLayer.make()
        layer.add(CABasicAnimation(keyPath: "opacity"), forKey: "fade")
        #expect(layer.animationKeys() == ["fade"])
    }
}
