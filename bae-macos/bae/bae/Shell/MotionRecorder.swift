#if DEBUG
    import AppKit
    import CoreMedia
    import CoreVideo
    import Observation
    import ScreenCaptureKit
    import os.log

    /// What a grid test reads of the window it drives, to judge its motion
    /// from outside the views: a picture of the window for every display frame
    /// that changes it (`frames/<number>-<time>.png` in the folder it is made
    /// with, the time in seconds on `CACurrentMediaTime`'s clock), the facts
    /// of every layout pass of the album grid, the events the app announces
    /// when a change has finished showing, and the title of each album the
    /// grid has drawn. The app reads its own window, which needs no Screen
    /// Recording permission.
    ///
    /// The views report to the recorder that is `current`: the test makes
    /// one, sets it, opens its window and has the recorder record it.
    @MainActor
    @Observable
    final class MotionRecorder: NSObject, SCStreamOutput, SCStreamDelegate {
        /// The recorder the views report to; nil records nothing.
        static var current: MotionRecorder?

        @ObservationIgnored
        private let folder: URL
        @ObservationIgnored
        private var window: NSWindow?
        @ObservationIgnored
        private var stream: SCStream?
        @ObservationIgnored
        private let output = DispatchQueue(label: "MotionRecorder.frames")
        @ObservationIgnored
        private let encoder = DispatchQueue(
            label: "MotionRecorder.encode",
            attributes: .concurrent
        )
        @ObservationIgnored
        private let log = Logger.bae("MotionRecorder")
        @ObservationIgnored
        private nonisolated(unsafe) var number = 0

        /// The layout passes of the album grid so far, in order.
        private(set) var passes: [Pass] = []
        /// The ticks of the display link so far.
        private(set) var ticks: [Tick] = []
        /// The events the app has announced, in order.
        private(set) var events: [Announcement] = []
        /// The pictures of the window written so far, in the order their
        /// files were finished.
        private(set) var frames: [Frame] = []
        /// The title of each album the grid has drawn, by album id.
        private(set) var titles: [String: String] = [:]
        /// Whether the stream of the window's pictures runs.
        private(set) var isRecording = false
        /// Why the window is not recorded, when it is not.
        private(set) var failure: String?

        /// Records the facts of one layout pass, with the place of the
        /// heading.
        func pass(_ pass: Pass) {
            var pass = pass
            if let heading, let window = heading.window {
                let inWindow = heading.convert(heading.bounds, to: nil)
                pass.heading = CGRect(
                    x: inWindow.minX,
                    y: window.frame.height - inWindow.maxY,
                    width: inWindow.width,
                    height: inWindow.height
                )
            }
            passes.append(pass)
        }

        /// Records that a tick of the display link laid the grid out and its
        /// slots under it from `began` until now.
        func tick(began: CFTimeInterval) {
            ticks.append(
                Tick(began: began, seconds: CACurrentMediaTime() - began)
            )
        }

        /// Records which title an album's cards show.
        func title(_ title: String, ofAlbum albumId: String) {
            guard titles[albumId] != title else { return }
            titles[albumId] = title
        }

        /// Records that the app announced `event`.
        func announce(_ event: UiTestEvent) {
            events.append(Announcement(event: event, passes: passes.count))
        }

        /// Writes the window's `bytes` as a PNG at `file`; whether it did.
        private nonisolated static func write(
            _ bytes: Data,
            width: Int,
            height: Int,
            stride: Int,
            to file: URL
        ) -> Bool {
            guard let provider = CGDataProvider(data: bytes as CFData),
                let image = CGImage(
                    width: width,
                    height: height,
                    bitsPerComponent: 8,
                    bitsPerPixel: 32,
                    bytesPerRow: stride,
                    space: CGColorSpaceCreateDeviceRGB(),
                    bitmapInfo: CGBitmapInfo(
                        rawValue: CGImageAlphaInfo.noneSkipFirst.rawValue
                            | CGBitmapInfo.byteOrder32Little.rawValue
                    ),
                    provider: provider,
                    decode: nil,
                    shouldInterpolate: false,
                    intent: .defaultIntent
                ),
                let destination = CGImageDestinationCreateWithURL(
                    file as CFURL,
                    "public.png" as CFString,
                    1,
                    nil
                )
            else { return false }
            CGImageDestinationAddImage(destination, image, nil)
            return CGImageDestinationFinalize(destination)
        }

        nonisolated func stream(
            _ stream: SCStream,
            didOutputSampleBuffer buffer: CMSampleBuffer,
            of type: SCStreamOutputType
        ) {
            guard type == .screen, buffer.isValid,
                let attachments = CMSampleBufferGetSampleAttachmentsArray(
                    buffer,
                    createIfNecessary: false
                ) as? [[SCStreamFrameInfo: Any]],
                let status = attachments.first?[.status] as? Int,
                SCFrameStatus(rawValue: status) == .complete,
                let pixels = CMSampleBufferGetImageBuffer(buffer)
            else { return }
            CVPixelBufferLockBaseAddress(pixels, .readOnly)
            defer { CVPixelBufferUnlockBaseAddress(pixels, .readOnly) }
            guard let base = CVPixelBufferGetBaseAddress(pixels) else {
                return
            }
            let width = CVPixelBufferGetWidth(pixels)
            let height = CVPixelBufferGetHeight(pixels)
            let stride = CVPixelBufferGetBytesPerRow(pixels)
            let bytes = Data(bytes: base, count: stride * height)
            let time = CMTimeGetSeconds(
                CMSampleBufferGetPresentationTimeStamp(buffer)
            )
            number += 1
            let name = String(format: "%06d-%.4f.png", number, time)
            let file = folder.appendingPathComponent("frames")
                .appendingPathComponent(name)
            encoder.async { [weak self] in
                let written = Self.write(
                    bytes,
                    width: width,
                    height: height,
                    stride: stride,
                    to: file
                )
                Task { @MainActor in
                    if written {
                        self?.frames.append(Frame(time: time, file: file))
                    }
                    else {
                        self?.fail("a picture of the window cannot be written")
                    }
                }
            }
        }
    }
#endif
