import AVFoundation
import BaeKit
import SwiftUI

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacQRScanner` while the camera starts, and in its sheet with camera
    /// access off and with no camera, where the sheet offers Enter code. The
    /// camera row shows the preview layer without a device.
    public static let macQRScannerScenes: [ShotScene] = [
        qrScanner("mac.component.qr-scanner.starting", .requesting),
        qrScannerSheet("mac.component.qr-scanner.camera-access-off") { _ in
            .denied
        },
        qrScannerSheet("mac.component.qr-scanner.no-camera") { _ in
            .unavailable
        },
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

    private static func qrScannerSheet(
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
