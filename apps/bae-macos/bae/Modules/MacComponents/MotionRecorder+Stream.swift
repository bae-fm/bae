// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.

import BaeKit

#if DEBUG
    private let streamLogger = Logger.bae("MotionRecorder")

    import AppKit
    import CoreMedia
    import CoreVideo
    import ScreenCaptureKit
    import os.log

    /// The stream of pictures of the recorded window.
    extension MotionRecorder {
        /// Returns once `window` is on a screen, checking at each of its
        /// display updates, so that the recording starts at its first
        /// drawing.
        static func drawn(_ window: NSWindow) async {
            guard window.screen == nil || !window.isVisible else { return }
            let observer = Observer()
            await withCheckedContinuation {
                (done: CheckedContinuation<Void, Never>) in
                observer.token = NotificationCenter.default.addObserver(
                    forName: NSWindow.didUpdateNotification,
                    object: window,
                    queue: .main
                ) { _ in
                    MainActor.assumeIsolated {
                        guard window.screen != nil, window.isVisible,
                            let token = observer.token
                        else { return }
                        NotificationCenter.default.removeObserver(token)
                        observer.token = nil
                        done.resume()
                    }
                }
            }
        }

        private final class Observer: @unchecked Sendable {
            var token: NSObjectProtocol?
        }

        /// Says why the window is not recorded, to the log and to the test
        /// that reads `failure`.
        public func fail(_ reason: String) {
            log.error("the window is not recorded: \(reason)")
            failure = reason
        }

        func start(_ window: NSWindow) async throws {
            let content = try await SCShareableContent.currentProcess
            guard
                let target = content.windows.first(where: {
                    $0.windowID == CGWindowID(window.windowNumber)
                })
            else {
                fail("the window is not in the capturable windows")
                return
            }
            // The stream follows the window itself, wherever it stands: a
            // stream of a part of a display shows what stands there, so once
            // the window leaves that part, it delivers no new picture however
            // the window draws.
            let stream = SCStream(
                filter: SCContentFilter(desktopIndependentWindow: target),
                configuration: Self.configuration(size: window.frame.size),
                delegate: self
            )
            try stream.addStreamOutput(
                self,
                type: .screen,
                sampleHandlerQueue: output
            )
            try await stream.startCapture()
            self.stream = stream
        }

        /// Ends the recording of the window.
        func stop() async {
            guard let stream else { return }
            self.stream = nil
            do {
                try await stream.stopCapture()
            }
            catch {
                log.error("the stream of the window did not stop: \(error)")
            }
            // The pictures the stream delivered are written before the
            // recorder's folder goes.
            await withCheckedContinuation { done in
                output.async { done.resume() }
            }
        }

        /// The stream's settings for a window of `size` in points: a picture
        /// has one pixel for each point of the window, with no shadow.
        private static func configuration(size: CGSize) -> SCStreamConfiguration
        {
            let configuration = SCStreamConfiguration()
            configuration.width = Int(size.width)
            configuration.height = Int(size.height)
            configuration.scalesToFit = true
            configuration.ignoreShadowsSingleWindow = true
            configuration.minimumFrameInterval = CMTime(
                value: 1,
                timescale: 120
            )
            configuration.pixelFormat = kCVPixelFormatType_32BGRA
            configuration.showsCursor = false
            configuration.queueDepth = 8
            return configuration
        }

        /// Writes the window's pixels, `height` rows of `stride` bytes from
        /// `base`, compressed with LZ4, at `file`. LZ4 keeps every pixel and
        /// takes a few milliseconds of one core for a picture, so the
        /// stream's one queue writes each picture as it comes, in order.
        private nonisolated static func write(
            _ base: UnsafeRawPointer,
            height: Int,
            stride: Int,
            to file: URL
        ) throws {
            let bytes = NSData(
                bytesNoCopy: UnsafeMutableRawPointer(mutating: base),
                length: stride * height,
                freeWhenDone: false
            )
            try bytes.compressed(using: .lz4).write(to: file)
        }

        public nonisolated func stream(
            _ stream: SCStream,
            didOutputSampleBuffer buffer: CMSampleBuffer,
            of type: SCStreamOutputType
        ) {
            guard type == .screen else { return }
            guard buffer.isValid,
                let attachments = CMSampleBufferGetSampleAttachmentsArray(
                    buffer,
                    createIfNecessary: false
                ) as? [[SCStreamFrameInfo: Any]],
                let status = attachments.first?[.status] as? Int
            else {
                streamLogger.error(
                    "Dropped a screen sample with no frame status"
                )
                return
            }
            guard SCFrameStatus(rawValue: status) == .complete else {
                streamLogger.debug(
                    "Dropped a screen sample of status \(status)"
                )
                return
            }
            guard let pixels = CMSampleBufferGetImageBuffer(buffer) else {
                streamLogger.error("A complete screen sample has no picture")
                return
            }
            CVPixelBufferLockBaseAddress(pixels, .readOnly)
            defer { CVPixelBufferUnlockBaseAddress(pixels, .readOnly) }
            guard let base = CVPixelBufferGetBaseAddress(pixels) else {
                streamLogger.error("A screen sample's picture has no bytes")
                return
            }
            let time = CMTimeGetSeconds(
                CMSampleBufferGetPresentationTimeStamp(buffer)
            )
            number += 1
            let name = String(format: "%06d-%.4f.bgra.lz4", number, time)
            let frame = Frame(
                time: time,
                file: folder.appendingPathComponent("frames")
                    .appendingPathComponent(name),
                width: CVPixelBufferGetWidth(pixels),
                height: CVPixelBufferGetHeight(pixels),
                stride: CVPixelBufferGetBytesPerRow(pixels)
            )
            do {
                try Self.write(
                    base,
                    height: frame.height,
                    stride: frame.stride,
                    to: frame.file
                )
                Task { @MainActor [weak self] in self?.addFrame(frame) }
            }
            catch {
                Task { @MainActor [weak self] in
                    self?
                        .fail(
                            "a picture of the window cannot be written: \(error)"
                        )
                }
            }
        }
    }

    extension MotionRecorder.Frame {
        /// A picture whose file does not hold the pixels of its size.
        struct Unreadable: Error, CustomStringConvertible {
            let description: String
        }

        /// The picture's pixels, as the recorder wrote them to `file`.
        func image() throws -> CGImage {
            let bytes =
                try NSData(contentsOf: file).decompressed(using: .lz4) as Data
            guard bytes.count == stride * height else {
                throw Unreadable(
                    description:
                        "\(file.lastPathComponent) holds \(bytes.count) bytes, not \(height) rows of \(stride)"
                )
            }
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
                )
            else {
                throw Unreadable(
                    description:
                        "\(file.lastPathComponent) makes no picture of \(width) by \(height)"
                )
            }
            return image
        }
    }
#endif
