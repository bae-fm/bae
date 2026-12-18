import Testing

@testable import ShotsHarness

/// Takes bae's Mac shots: the builds harness draws each scene the run asks for
/// in bae's look, and writes `<board>@macos.png` with the elements its view
/// lists beside it as `<board>@macos.json` (`ShotRunner`). Each scene that
/// needs the Mac's key focus, such as one with an alert, takes a turn in the
/// Mac's foreground from the test runner.
/// `builds shots take` runs this test.
@MainActor
struct CaptureSceneTests {
    @Test
    func captureAllScenes() async throws {
        try await ShotRunner.capture(
            ShotScene.all,
            in: BaeShotLook(),
            foreground: ShotsHostRegistered.foreground
        )
    }
}
