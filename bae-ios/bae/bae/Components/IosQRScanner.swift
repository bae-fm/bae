import AVFoundation
import BaeKit
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosQRScanner")

/// The camera screen that scans a restore code or an invite, a whole screen
/// of its own: the camera's picture fills it, black where there is none, and
/// at its foot the `instructions` on a scrim, when given, over Cancel. The
/// first QR code the camera reads goes to `onScan`, once.
struct IosQRScanner: View {
    private let instructions: Text?
    private let onScan: (String) -> Void
    private let onCancel: () -> Void

    init(
        instructions: Text? = nil,
        onScan: @escaping (String) -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.instructions = instructions
        self.onScan = onScan
        self.onCancel = onCancel
    }

    var body: some View {
        ZStack(alignment: .bottom) {
            CameraPicture(onScan: onScan)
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
        .background(Theme.backdrop.ignoresSafeArea())
    }
}

/// The camera's picture, reading QR codes with AVFoundation's metadata
/// output. With no camera, as on the simulator, it draws nothing over the
/// screen's black.
private struct CameraPicture: UIViewRepresentable {
    let onScan: (String) -> Void

    func makeUIView(context _: Context) -> CameraPictureView {
        let view = CameraPictureView()
        view.onScan = onScan
        view.start()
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

    /// Show the camera's picture and read codes from it, once bae may use
    /// the camera.
    func start() {
        backgroundColor = .clear
        previewLayer.videoGravity = .resizeAspectFill
        previewLayer.session = session
        guard AVCaptureDevice.default(for: .video) != nil else {
            logger.info("this device has no camera to scan a code with")
            return
        }
        AVCaptureDevice.requestAccess(for: .video) { granted in
            Task { @MainActor [weak self] in
                guard granted else {
                    logger.info("camera access refused; the code can still be typed")
                    return
                }
                self?.configure()
            }
        }
    }

    func stop() {
        let session = session
        DispatchQueue.global(qos: .userInitiated)
            .async {
                session.stopRunning()
            }
    }

    private func configure() {
        guard let camera = AVCaptureDevice.default(for: .video) else { return }
        let input: AVCaptureDeviceInput
        do {
            input = try AVCaptureDeviceInput(device: camera)
        }
        catch {
            logger.error(
                "Couldn't use the camera: \(String(reflecting: error))"
            )
            return
        }
        let output = AVCaptureMetadataOutput()
        session.beginConfiguration()
        guard session.canAddInput(input), session.canAddOutput(output) else {
            session.commitConfiguration()
            logger.error("the capture session refused the camera or its output")
            return
        }
        session.addInput(input)
        session.addOutput(output)
        output.setMetadataObjectsDelegate(self, queue: .main)
        output.metadataObjectTypes = [.qr]
        session.commitConfiguration()
        let session = session
        DispatchQueue.global(qos: .userInitiated)
            .async {
                session.startRunning()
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
