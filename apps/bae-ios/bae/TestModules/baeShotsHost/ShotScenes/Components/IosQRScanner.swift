import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosQRScanner` with no camera, as on the simulator, which draws its
    /// black: with the preview's instructions, and without.
    static let iosQRScannerScenes: [ShotScene] = [
        component("ios.component.qr-scanner.instructions") {
            scanner(Text("Point the camera at the code on your other device."))
        },
        component("ios.component.qr-scanner.no-instructions") {
            scanner(nil)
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
