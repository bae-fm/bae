@testable import ShotScenes
@testable import ShotsHarness

/// The shots host app: each launch shows the one scene CaptureSceneTests
/// asks for, in bae's look (builds' `ShotHost`).
@main
enum BaeShotsHost {
    @MainActor
    static func main() {
        ShotHost.main(ShotScene.all, in: BaeShotLook())
    }
}
