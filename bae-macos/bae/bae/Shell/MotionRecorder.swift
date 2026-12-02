#if DEBUG
    import AppKit
    import CoreMedia
    import CoreVideo
    import ScreenCaptureKit
    import os.log

    /// What a UI test asks of the running app to judge its motion from
    /// outside: while `BAE_UI_TESTING_MOTION_FOLDER` names a folder, the app
    /// writes there a picture of its main window for every display frame that
    /// changes it (`frames/<number>-<time>.png`, the time in seconds on
    /// `CACurrentMediaTime`'s clock), and one line of facts for every layout
    /// pass of the album grid (`facts.jsonl`). The app reads its own window,
    /// which needs no Screen Recording permission.
    @MainActor
    final class MotionRecorder: NSObject, SCStreamOutput, SCStreamDelegate {
        static let shared: MotionRecorder? =
            AppRuntime
            .motionRecordingFolder(environment: baeAppProcessEnvironment)
            .map { MotionRecorder(folder: $0) }

        private let folder: URL
        private var window: NSWindow?
        private var stream: SCStream?
        private let output = DispatchQueue(label: "MotionRecorder.frames")
        private let encoder = DispatchQueue(
            label: "MotionRecorder.encode",
            attributes: .concurrent
        )
        private let log = Logger.bae("MotionRecorder")
        private nonisolated(unsafe) var number = 0

        private init(folder: URL) {
            self.folder = folder
            super.init()
            try? FileManager.default.createDirectory(
                at: folder.appendingPathComponent("frames"),
                withIntermediateDirectories: true
            )
        }

        /// Starts recording `window` once it is on screen.
        func record(_ window: NSWindow) {
            self.window = window
            Task { [weak self] in
                do {
                    await Self.drawn(window)
                    try await self?.start(window)
                }
                catch {
                    self?.fail("\(error)")
                }
            }
        }

        /// Returns once `window` is on a screen, checking at each of its
        /// display updates, so that the recording starts at its first
        /// drawing.
        private static func drawn(_ window: NSWindow) async {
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

        /// Says why the window is not recorded, to the log and to the folder
        /// the test reads, so that a test finds out at once.
        private func fail(_ reason: String) {
            log.error("the main window is not recorded: \(reason)")
            try? Data(reason.utf8)
                .write(to: folder.appendingPathComponent("recording-failed"))
        }

        private func start(_ window: NSWindow) async throws {
            let content = try await SCShareableContent.currentProcess
            guard
                let target = content.windows.first(where: {
                    $0.windowID == CGWindowID(window.windowNumber)
                })
            else {
                fail("the main window is not in the capturable windows")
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
                    "the main window \(frame) is on none of the displays \(content.displays.map(\.frame))"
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
            // The test waits for this file before it clicks.
            try Data().write(to: folder.appendingPathComponent("recording"))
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

        /// The view that stands where the library's heading draws its words
        /// and controls, which each pass reads the place of.
        weak var heading: NSView?

        /// Appends the facts of one layout pass.
        func pass(_ facts: [String: Any]) {
            var facts = facts
            if let heading, heading.window != nil {
                let inWindow = heading.convert(heading.bounds, to: nil)
                let height = heading.window?.frame.height ?? 0
                facts["heading"] = [
                    inWindow.minX, height - inWindow.maxY,
                    inWindow.width, inWindow.height,
                ]
            }
            append(facts)
        }

        /// Appends that a tick of the display link laid the grid out and its
        /// slots under it from `began` until now.
        func tick(began: CFTimeInterval) {
            append([
                "tick": began,
                "seconds": CACurrentMediaTime() - began,
            ])
        }

        /// Tells which title an album's cards show.
        func title(_ title: String, ofAlbum albumId: String) {
            guard titles[albumId] != title else { return }
            titles[albumId] = title
            append(["albumId": albumId, "title": title])
        }

        private var titles: [String: String] = [:]

        private func append(_ facts: [String: Any]) {
            guard
                var line = try? JSONSerialization.data(
                    withJSONObject: facts,
                    options: [.sortedKeys]
                )
            else { return }
            line.append(10)
            let file = folder.appendingPathComponent("facts.jsonl")
            if let handle = try? FileHandle(forWritingTo: file) {
                defer { try? handle.close() }
                _ = try? handle.seekToEnd()
                try? handle.write(contentsOf: line)
            }
            else {
                try? line.write(to: file)
            }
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
            encoder.async {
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
                else { return }
                CGImageDestinationAddImage(destination, image, nil)
                CGImageDestinationFinalize(destination)
            }
        }
    }
#endif
