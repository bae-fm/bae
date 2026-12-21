import SettingsWindow

/// Records scanner openings and keeps the callback so a test can deliver a
/// code from that presentation after the sheet closes.
@MainActor
final class FakeScannerCamera {
    private let state: MacQRScanner.CameraState
    private(set) var requests = 0
    private(set) var receive: MacQRScanner.ScanResult?

    init(showing state: MacQRScanner.CameraState) {
        self.state = state
    }

    var source: ScannerCamera {
        { onScan in
            self.requests += 1
            self.receive = onScan
            return self.state
        }
    }
}
