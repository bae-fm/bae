import AVFoundation
import SwiftUI

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacQRScanner` in its sheet while the camera starts, with camera access
    /// off, with no camera and with the camera's picture. Without a camera
    /// picture the sheet offers Enter code. The camera row shows the preview
    /// layer without a device.
    public static let macQRScannerScenes: [ShotScene] = [
        qrScanner("mac.component.qr-scanner.starting") { _ in .requesting },
        qrScanner("mac.component.qr-scanner.camera-access-off") { _ in .denied
        },
        qrScanner("mac.component.qr-scanner.no-camera") { _ in .unavailable },
        qrScanner("mac.component.qr-scanner.camera") { _ in
            .ready(
                CameraCapture(
                    session: AVCaptureSession(),
                    output: AVCaptureVideoDataOutput()
                )
            )
        },
    ]

    private static func qrScanner(
        _ id: String,
        camera: @escaping ScannerCamera
    ) -> ShotScene {
        component(id, width: 440, height: 460) {
            MacWelcomeAddCodeScanning(
                camera: camera,
                onScan: { _ in },
                onEnterCode: {},
                onDismiss: {}
            )
            // The board's sheet hangs 36 points under the top of its row, as
            // one dropped from a window's title bar does.
            .padding(.top, 36)
        }
    }
}
