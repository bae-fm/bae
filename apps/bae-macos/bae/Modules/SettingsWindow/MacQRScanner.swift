import AVFoundation
import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("QRScanner")

/// Opens the camera for one scan and reports decoded codes on the main actor.
public typealias ScannerCamera =
    @MainActor @Sendable (@escaping MacQRScanner.ScanResult) async ->
    MacQRScanner.CameraState

/// Shows the camera preview or explains why the camera isn't available.
public struct MacQRScanner: View {
    @CountsBody(MacQRScanner.self)
    private var countsBody

    public typealias ScanResult = @MainActor @Sendable (String) -> Void

    /// What the scanner shows: the camera's picture, or why there is none.
    public enum CameraState {
        case requesting
        case ready(CameraCapture)
        case denied
        case unavailable
    }

    private let presentation: ScannerPresentation

    init(presentation: ScannerPresentation) {
        self.presentation = presentation
    }

    public var body: some View {
        Group {
            switch presentation.state {
            case .requesting:
                placeholder(String(localized: "Starting camera…"))
            case .ready(let capture):
                CameraPreview(capture: capture)
                    // Dark behind the picture, as the board's camera view is,
                    // where the video does not reach.
                    .background(Theme.backdrop)
                    // A picture of what the camera sees: the code in it is
                    // read for the person, not by them.
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel("Camera")
                    .accessibilityAddTraits(.isImage)
            case .denied:
                placeholder(
                    String(
                        localized:
                            "Camera access is off. Turn it on in System Settings."
                    )
                )
            case .unavailable:
                placeholder(String(localized: "No camera available."))
            }
        }
        .countsLayout(countsBody)
    }

    private func placeholder(_ message: String) -> some View {
        Text(message)
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            .multilineTextAlignment(.center)
            .padding(ThemeSpace.edge)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Theme.well)
    }

    public static func openCamera(onScan: @escaping ScanResult) async
        -> CameraState
    {
        let status = AVCaptureDevice.authorizationStatus(for: .video)
        switch status {
        case .authorized:
            break
        case .notDetermined:
            let granted = await AVCaptureDevice.requestAccess(for: .video)
            guard granted else { return .denied }
        case .denied, .restricted:
            return .denied
        @unknown default:
            logger.warning(
                "Unknown camera authorization status: \(status.rawValue)"
            )
            return .denied
        }
        guard !Task.isCancelled else { return .requesting }
        guard let device = AVCaptureDevice.default(for: .video) else {
            logger.info("No camera found; QR scanner unavailable")
            return .unavailable
        }
        let session = AVCaptureSession()
        do {
            let input = try AVCaptureDeviceInput(device: device)
            guard session.canAddInput(input) else {
                logger.error("Capture session refused the camera input")
                return .unavailable
            }
            session.addInput(input)
        }
        catch {
            logger.error(
                "Failed to open camera input: \(String(reflecting: error))"
            )
            return .unavailable
        }
        // A phone shows a join or invite code up to QR version 20, which
        // Vision reads from 20 to 25 cm in 1920x1080 frames but only from
        // 15 cm in 1280x720 ones.
        if session.canSetSessionPreset(.hd1920x1080) {
            session.sessionPreset = .hd1920x1080
        }
        logger.info(
            "QR camera \(device.localizedName): preset \(session.sessionPreset.rawValue)"
        )
        let output = AVCaptureVideoDataOutput()
        output.alwaysDiscardsLateVideoFrames = true
        guard session.canAddOutput(output) else {
            logger.error("Capture session refused the video output")
            return .unavailable
        }
        session.addOutput(output)
        return .ready(
            CameraCapture(session: session, output: output, onScan: onScan)
        )
    }
}

/// The camera request and result callback for a presented scanner.
@MainActor
@Observable
final class ScannerPresentation {
    private(set) var state: MacQRScanner.CameraState
    @ObservationIgnored
    private var request: (id: UUID, task: Task<Void, Never>)?

    init(state: MacQRScanner.CameraState) {
        self.state = state
    }

    func start(
        _ camera: @escaping ScannerCamera,
        onScan: @escaping MacQRScanner.ScanResult
    ) {
        guard request == nil else { return }
        let id = UUID()
        request = (
            id,
            Task { [weak self] in
                guard !Task.isCancelled else { return }
                let state = await camera { [weak self] code in
                    guard let self, request?.id == id else { return }
                    stop()
                    onScan(code)
                }
                guard let self, !Task.isCancelled else {
                    if case .ready(let capture) = state { capture.stop() }
                    return
                }
                self.state = state
            }
        )
    }

    func stop() {
        guard let request else { return }
        self.request = nil
        request.task.cancel()
        if case .ready(let capture) = state { capture.stop() }
    }
}

/// Owns the capture session and runs its blocking start/stop calls in order,
/// so closing the scanner can't leave the camera running.
public final class CameraCapture: @unchecked Sendable {
    let session: AVCaptureSession
    let output: AVCaptureVideoDataOutput
    let onScan: MacQRScanner.ScanResult?

    private let queue = DispatchQueue(
        label: "fm.bae.qr-capture",
        qos: .userInitiated
    )

    // A presentation cannot start this capture again after it stops.
    private var stopped = false

    init(
        session: AVCaptureSession,
        output: AVCaptureVideoDataOutput,
        onScan: MacQRScanner.ScanResult? = nil
    ) {
        self.session = session
        self.output = output
        self.onScan = onScan
    }

    func start() {
        queue.async { [self] in
            if !stopped && !session.isRunning {
                session.startRunning()
            }
        }
    }

    func stop() {
        queue.async { [self] in
            stopped = true
            if session.isRunning {
                session.stopRunning()
            }
        }
    }
}

/// A sheet hosting `MacQRScanner`. Without a camera picture it offers Enter
/// code, and `onEnterCode` goes to where its presenter takes a typed code.
public struct MacWelcomeAddCodeScanning: View {
    @CountsBody(MacWelcomeAddCodeScanning.self)
    private var countsBody

    @State
    private var presentation = ScannerPresentation(state: .requesting)
    private let camera: ScannerCamera
    private let onScan: MacQRScanner.ScanResult
    private let onEnterCode: () -> Void
    private let onDismiss: () -> Void

    public init(
        camera: @escaping ScannerCamera,
        onScan: @escaping MacQRScanner.ScanResult,
        onEnterCode: @escaping () -> Void,
        onDismiss: @escaping () -> Void
    ) {
        self.camera = camera
        self.onScan = onScan
        self.onEnterCode = onEnterCode
        self.onDismiss = onDismiss
    }

    public var body: some View {
        MacSheet("Scan a code", width: 400) {
            MacQRScanner(presentation: presentation)
                .frame(height: 300)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.card))
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") {
                    presentation.stop()
                    onDismiss()
                }
                .keyboardShortcut(.cancelAction)
                ScannerEnterCodeButton(
                    presentation: presentation,
                    action: onEnterCode
                )
            }
        }
        .onAppear { presentation.start(camera, onScan: onScan) }
        .onDisappear { presentation.stop() }
        .countsLayout(countsBody)
    }
}

/// The sheet's Enter code, which shows while the scanner has no camera
/// picture to show.
private struct ScannerEnterCodeButton: View {
    @CountsBody(ScannerEnterCodeButton.self)
    private var countsBody

    let presentation: ScannerPresentation
    let action: () -> Void

    var body: some View {
        Group {
            switch presentation.state {
            case .denied, .unavailable:
                MacButton("Enter code", kind: .primary, action: action)
                    .keyboardShortcut(.defaultAction)
            case .requesting, .ready:
                EmptyView()
            }
        }
        .countsLayout(countsBody)
    }
}

/// Shows the camera and forwards the first decoded QR code.
private struct CameraPreview: NSViewRepresentable {
    typealias Coordinator = FrameDecoder?

    let capture: CameraCapture

    func makeNSView(context: Context) -> PreviewNSView {
        let view = PreviewNSView()
        view.previewLayer.session = capture.session
        view.previewLayer.videoGravity = .resizeAspectFill

        if let coordinator = context.coordinator {
            capture.output.setSampleBufferDelegate(
                coordinator,
                queue: coordinator.scanQueue
            )
            capture.start()
        }
        return view
    }

    func updateNSView(_: PreviewNSView, context _: Context) {}

    func makeCoordinator() -> Coordinator {
        capture.onScan.map { FrameDecoder(onScan: $0) }
    }

    final class FrameDecoder: NSObject,
        AVCaptureVideoDataOutputSampleBufferDelegate,
        @unchecked Sendable
    {
        let scanQueue = DispatchQueue(
            label: "fm.bae.qr-scan",
            qos: .userInitiated
        )
        let onScan: MacQRScanner.ScanResult
        /// Set after the first decode so a held-up code fires only once.
        private var didScan = false
        private var didLogDecodeFailure = false
        private var tally = FrameTally()

        init(onScan: @escaping MacQRScanner.ScanResult) {
            self.onScan = onScan
        }

        func captureOutput(
            _: AVCaptureOutput,
            didOutput sampleBuffer: CMSampleBuffer,
            from _: AVCaptureConnection
        ) {
            guard !didScan,
                let pixelBuffer = CMSampleBufferGetImageBuffer(sampleBuffer)
            else { return }

            tally.start(pixelBuffer)
            let code: String?
            do {
                code = try VisionQRCodeDecoder.payload(in: pixelBuffer)
            }
            catch {
                tally.record(read: false)
                if !didLogDecodeFailure {
                    didLogDecodeFailure = true
                    logger.error(
                        "QR frame decoding failed: \(String(reflecting: error))"
                    )
                }
                return
            }
            tally.record(read: code != nil)
            guard let code else { return }
            didScan = true
            Task { @MainActor in
                self.onScan(code)
            }
        }
    }

    /// Logs the camera's frames: their size and format once, when the first
    /// arrives, and how many were read once a second after that, so a scan
    /// that never reads a code shows what Vision was given. Runs on the scan
    /// queue only.
    struct FrameTally {
        private var started = false
        private var windowStart = ContinuousClock.now
        private var analysed = 0
        private var read = 0

        mutating func start(_ pixelBuffer: CVPixelBuffer) {
            guard !started else { return }
            started = true
            windowStart = .now
            let format = CVPixelBufferGetPixelFormatType(pixelBuffer)
            logger.info(
                "QR frames: \(CVPixelBufferGetWidth(pixelBuffer))x\(CVPixelBufferGetHeight(pixelBuffer)), pixel format \(format)"
            )
        }

        mutating func record(read didRead: Bool) {
            analysed += 1
            if didRead { read += 1 }
            let elapsed = windowStart.duration(to: .now)
            guard didRead || elapsed >= .seconds(1) else { return }
            logger.info(
                "QR frames in \(elapsed.formatted(.units(allowed: [.milliseconds]))): \(analysed) analysed, \(read) read"
            )
            windowStart = .now
            analysed = 0
            read = 0
        }
    }

    /// A view backed by the capture preview layer.
    final class PreviewNSView: NSView {
        let previewLayer = AVCaptureVideoPreviewLayer()

        override init(frame frameRect: NSRect) {
            super.init(frame: frameRect)
            wantsLayer = true
            layer = previewLayer
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            fatalError("init(coder:) is not supported")
        }
    }
}
