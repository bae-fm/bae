import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosQRScanner` with no camera, as on the simulator, which draws its
    /// black: with the preview's instructions, and without. The scanner
    /// covers the whole screen, so each scene draws it between the status
    /// bar and the home indicator as the app presents it.
    static let iosQRScannerScenes: [ShotScene] = [
        ShotScene(id: "ios.component.qr-scanner.instructions", frame: .component) {
            ShotStage(asScreen: scanner(Text("Point the camera at the code on your other device.")))
        },
        ShotScene(id: "ios.component.qr-scanner.no-instructions", frame: .component) {
            ShotStage(asScreen: scanner(nil))
        },
    ]

    private static func scanner(_ instructions: Text?) -> IosQRScanner {
        IosQRScanner(
            camera: ScannerCamera.none,
            instructions: instructions,
            onScan: { _ in },
            onCameraFailure: { _ in },
            onCancel: {}
        )
    }
}
