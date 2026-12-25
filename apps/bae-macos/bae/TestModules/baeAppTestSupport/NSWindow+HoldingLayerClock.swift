import AppKit
import QuartzCore
import Testing

extension NSWindow {
    /// Stops the clock of the window's layers while `body` runs, so that an
    /// animation that starts then stays on its layer, and moves only as `body`
    /// advances the `timeOffset` of the content view's layer, which `body`
    /// gets.
    @MainActor
    func holdingLayerClock(
        _ body: @MainActor (CALayer) async throws -> Void
    ) async throws {
        let layer = try #require(
            contentView?.layer,
            "the window's content view has no layer"
        )
        layer.timeOffset = layer.convertTime(CACurrentMediaTime(), from: nil)
        layer.speed = 0
        defer { layer.takeItsClockBack() }
        try await body(layer)
    }
}

extension CALayer {
    /// Ends a hold on the layer's clock: the layer takes the time of the
    /// layers above it again.
    func takeItsClockBack() {
        speed = 1
        timeOffset = 0
    }
}
