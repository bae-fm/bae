import Foundation

@testable import ShotsHarness

extension ShotRenderer {
    /// `scene` captured in bae's look on `display`, for a test, which has no
    /// boards' sizes: it renders no component scene as one. A scene that
    /// needs the Mac's key focus takes a turn of the runner's foreground.
    static func renderInBaeLook(
        _ scene: ShotScene,
        on display: ShotDisplay
    ) async throws -> Capture {
        return try await render(
            scene,
            in: BaeShotLook(),
            boardSizes: ShotBoardSizes(""),
            on: display,
            foreground: ShotsHostRegistered.foreground
        )
    }
}
