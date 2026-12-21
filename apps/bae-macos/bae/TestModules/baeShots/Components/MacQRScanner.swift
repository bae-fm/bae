import AVFoundation
import BaeKit
import SwiftUI

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacQRScanner` while the camera starts, with camera access off and
    /// with no camera. The camera row shows the preview layer without a device.
    public static let macQRScannerScenes: [ShotScene] = [
        qrScanner("mac.component.qr-scanner.starting", .requesting),
        qrScanner("mac.component.qr-scanner.camera-access-off", .denied),
        qrScanner("mac.component.qr-scanner.no-camera", .unavailable),
        qrScanner(
            "mac.component.qr-scanner.camera",
            .ready(
                CameraCapture(
                    session: AVCaptureSession(),
                    output: AVCaptureVideoDataOutput()
                )
            )
        ),
    ]

    private static func qrScanner(
        _ id: String,
        _ state: MacQRScanner.CameraState
    ) -> ShotScene {
        component(id, width: 360, height: 316) {
            MacQRScanner(presentation: ScannerPresentation(state: state))
                .frame(width: 360, height: 300)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.card))
        }
    }
}
