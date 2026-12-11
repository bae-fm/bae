import XCTest

@testable import ShotsRunner

/// Takes bae's iOS shots: the builds harness launches the shots host app
/// once for each scene the run asks for, and writes `<board>@ios.png` with
/// the elements the scene lists beside it as `<board>@ios.json`
/// (`ShotRunner`). `builds shots take` runs this test through the
/// `//bae-ios/bae:baeShots` target.
@MainActor
final class CaptureSceneTests: XCTestCase {
    func testCaptureAllScenes() throws {
        try ShotRunner.capture(XCUIApplication())
    }
}
