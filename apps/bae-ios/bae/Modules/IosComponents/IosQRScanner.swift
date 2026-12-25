import AVFoundation
import BaeKit
import BaeKitViews
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosQRScanner")

/// The camera a scanner reads from: this iPhone's, which the caller found
/// and bae may use, or none, as on the simulator.
public enum ScannerCamera {
    case device(AVCaptureDevice)
    case none
}

/// Why the scanner's camera did not start.
public enum ScannerCameraFailure {
    /// The camera would not open, such as while another app uses it, with
    /// AVFoundation's reason.
    case unavailable(detail: String)
    /// The capture session refused the camera or its output, which a
    /// camera that opened never meets: a bug of bae's.
    case refused
}

/// The camera screen that scans a restore code or an invite, a whole screen
/// of its own: the camera's picture fills it, black where there is none, and
/// at its foot the `instructions` on a scrim, when given, over Cancel. The
/// first QR code the camera reads goes to `onScan`, once. A camera that
/// doesn't start goes to `onCameraFailure`.
public struct IosQRScanner: View {
    @CountsBody(IosQRScanner.self)
    private var countsBody

    private let camera: ScannerCamera
    private let instructions: Text?
    private let onScan: (String) -> Void
    private let onCameraFailure: (ScannerCameraFailure) -> Void
    private let onCancel: () -> Void

    public init(
        camera: ScannerCamera,
        instructions: Text? = nil,
        onScan: @escaping (String) -> Void,
        onCameraFailure: @escaping (ScannerCameraFailure) -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.camera = camera
        self.instructions = instructions
        self.onScan = onScan
        self.onCameraFailure = onCameraFailure
        self.onCancel = onCancel
    }

    public var body: some View {
        ZStack(alignment: .bottom) {
            CameraPicture(camera: camera, onScan: onScan, onFailure: onCameraFailure)
                .ignoresSafeArea()
                .accessibilityHidden(true)
            VStack(spacing: ThemeSpace.edge) {
                if let instructions {
                    instructions
                        .themeText(.detail)
                        .foregroundStyle(Theme.onFill)
                        .multilineTextAlignment(.center)
                        .padding(.vertical, ThemeSpace.related)
                        .padding(.horizontal, ThemeSpace.group)
                        .background(
                            Theme.scrim,
                            in: .rect(cornerRadius: ThemeRadius.control)
                        )
                }
                IosButton(Text("Cancel"), kind: .tinted, action: onCancel)
            }
            .padding(.horizontal, ThemeSpace.page)
            .padding(.bottom, ThemeSpace.page + ThemeSpace.section)
        }
        .background(Theme.imageViewer.ignoresSafeArea())
        .countsLayout(countsBody)
    }
}

/// The camera's picture, reading QR codes with AVFoundation's metadata
/// output. With no camera, as on the simulator, it draws nothing over the
/// screen's black.
private struct CameraPicture: UIViewRepresentable {
    let camera: ScannerCamera
    let onScan: (String) -> Void
    let onFailure: (ScannerCameraFailure) -> Void

    func makeUIView(context _: Context) -> CameraPictureView {
        let view = CameraPictureView()
        view.onScan = onScan
        if case .device(let device) = camera, let failure = view.start(device) {
            // Not while SwiftUI makes the view: the failure changes state.
            Task { @MainActor in onFailure(failure) }
        }
        return view
    }

    func updateUIView(_ view: CameraPictureView, context _: Context) {
        view.onScan = onScan
    }

    static func dismantleUIView(_ view: CameraPictureView, coordinator _: ()) {
        view.stop()
    }
}

/// The capture session's preview layer, and the delegate of its metadata
/// output. The session starts and stops off the main thread, as
/// AVFoundation asks.
private final class CameraPictureView: UIView,
    AVCaptureMetadataOutputObjectsDelegate
{
    var onScan: (String) -> Void = { _ in }
    private let session = AVCaptureSession()
    /// Whether a code was read: the first one alone goes to `onScan`.
    private var scanned = false

    override static var layerClass: AnyClass { AVCaptureVideoPreviewLayer.self }

    private var previewLayer: AVCaptureVideoPreviewLayer {
        guard let layer = layer as? AVCaptureVideoPreviewLayer else {
            preconditionFailure("the view's layer class is the preview layer")
        }
        return layer
    }

    /// Show `camera`'s picture and read codes from it; nil once the session
    /// runs, else why the camera did not start.
    func start(_ camera: AVCaptureDevice) -> ScannerCameraFailure? {
        backgroundColor = .clear
        previewLayer.videoGravity = .resizeAspectFill
        previewLayer.session = session
        let input: AVCaptureDeviceInput
        do {
            input = try AVCaptureDeviceInput(device: camera)
        }
        catch {
            logger.error("Couldn't use the camera: \(String(reflecting: error))")
            return .unavailable(detail: String(describing: error))
        }
        let output = AVCaptureMetadataOutput()
        session.beginConfiguration()
        guard session.canAddInput(input), session.canAddOutput(output) else {
            session.commitConfiguration()
            logger.error("the capture session refused the camera or its output")
            return .refused
        }
        session.addInput(input)
        session.addOutput(output)
        output.setMetadataObjectsDelegate(self, queue: .main)
        output.metadataObjectTypes = [.qr]
        session.commitConfiguration()
        // Starting and stopping block their caller, so both run off the main
        // thread, which the session allows though it is not Sendable.
        nonisolated(unsafe) let session = session
        DispatchQueue.global(qos: .userInitiated)
            .async {
                session.startRunning()
            }
        return nil
    }

    func stop() {
        nonisolated(unsafe) let session = session
        DispatchQueue.global(qos: .userInitiated)
            .async {
                session.stopRunning()
            }
    }

    nonisolated func metadataOutput(
        _: AVCaptureMetadataOutput,
        didOutput objects: [AVMetadataObject],
        from _: AVCaptureConnection
    ) {
        let codes = objects.compactMap {
            ($0 as? AVMetadataMachineReadableCodeObject)?.stringValue
        }
        MainActor.assumeIsolated {
            guard !scanned, let code = codes.first else { return }
            scanned = true
            onScan(code)
        }
    }
}
