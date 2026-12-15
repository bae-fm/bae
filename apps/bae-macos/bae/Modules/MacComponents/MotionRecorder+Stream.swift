// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
#if DEBUG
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
            // The window's frame as AppKit has it, in the display
            // coordinates ScreenCaptureKit uses (origin at the top left of the
            // primary display): the window system lists a window's own frame
            // as empty until it has drawn the window once.
            let primary = NSScreen.screens.first?.frame.height ?? 0
            let frame = CGRect(
                x: window.frame.minX,
                y: primary - window.frame.maxY,
                width: window.frame.width,
                height: window.frame.height
            )
            // The display that shows most of the window, and the part of the
            // window on it.
            func shown(on display: SCDisplay) -> CGRect {
                let part = frame.intersection(display.frame)
                return part.isNull ? .zero : part
            }
            guard
                let display = content.displays.max(by: {
                    shown(on: $0).width * shown(on: $0).height
                        < shown(on: $1).width * shown(on: $1).height
                }),
                case let shown = shown(on: display), !shown.isEmpty
            else {
                fail(
                    "the window \(frame) is on none of the displays \(content.displays.map(\.frame))"
                )
                return
            }
            let configuration = Self.configuration(showing: shown, on: display)
            let stream = SCStream(
                filter: SCContentFilter(display: display, including: [target]),
                configuration: configuration,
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
            await withCheckedContinuation { done in
                encoder.async(flags: .barrier) { done.resume() }
            }
        }

        /// The stream's settings for the part `shown` of a window on
        /// `display`.
        private static func configuration(
            showing shown: CGRect,
            on display: SCDisplay
        ) -> SCStreamConfiguration {
            let configuration = SCStreamConfiguration()
            configuration.sourceRect = CGRect(
                x: shown.minX - display.frame.minX,
                y: shown.minY - display.frame.minY,
                width: shown.width,
                height: shown.height
            )
            configuration.width = Int(shown.width)
            configuration.height = Int(shown.height)
            configuration.minimumFrameInterval = CMTime(
                value: 1,
                timescale: 120
            )
            configuration.pixelFormat = kCVPixelFormatType_32BGRA
            configuration.showsCursor = false
            configuration.queueDepth = 8
            return configuration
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

        public nonisolated func stream(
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
                        self?.addFrame(time: time, file: file)
                    }
                    else {
                        self?.fail("a picture of the window cannot be written")
                    }
                }
            }
        }
    }
#endif
