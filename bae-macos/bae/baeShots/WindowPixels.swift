import AppKit
import CoreMedia
import CoreVideo
import ScreenCaptureKit

/// The pixels of a window on every display frame that changes it, read from
/// a ScreenCaptureKit stream as the Mac shots do: for each frame, the colours
/// down some columns of the window. It reads what is drawn, which the
/// accessibility tree does not show.
final class WindowPixels: NSObject, SCStreamOutput, SCStreamDelegate,
    @unchecked Sendable
{
    struct Frame: Sendable {
        /// When the frame was presented, in `CACurrentMediaTime`'s clock.
        let time: CFTimeInterval
        /// For each column asked for, the RGB of each row from the top.
        let columns: [[UInt8]]
        let height: Int

        /// The rows, in points from the window's top, of the longest run in
        /// `column` whose colour is within `tolerance` of `colour`.
        func run(
            column: Int,
            colour: [UInt8],
            tolerance: Int = 3
        ) -> ClosedRange<Int>? {
            let pixels = columns[column]
            var best: ClosedRange<Int>?
            var start: Int?
            for row in 0...height {
                let matches =
                    row < height
                    && (0..<3)
                        .allSatisfy {
                            abs(Int(pixels[row * 3 + $0]) - Int(colour[$0]))
                                <= tolerance
                        }
                if matches {
                    start = start ?? row
                }
                else if let from = start {
                    let run = from...(row - 1)
                    if run.count > (best?.count ?? 0) { best = run }
                    start = nil
                }
            }
            return best
        }

        func colour(column: Int, row: Int) -> [UInt8] {
            Array(columns[column][(row * 3)..<(row * 3 + 3)])
        }
    }

    private let queue = DispatchQueue(label: "WindowPixels")
    private let lock = NSLock()
    private var stream: SCStream?
    private var columns: [Int] = []
    private var kept: [Frame] = []

    /// The frames read since `start`.
    var frames: [Frame] { lock.withLock { kept } }

    /// Starts reading `columns` (window x, in points) of `window`.
    @MainActor
    func start(window: NSWindow, columns: [Int]) async throws {
        self.columns = columns
        // A process may capture its own windows without the screen recording
        // permission, as the Mac shots do.
        let content = try await SCShareableContent.currentProcess
        guard
            let target = content.windows.first(where: {
                $0.windowID == CGWindowID(window.windowNumber)
            }),
            let number = window.screen?
                .deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")]
                as? CGDirectDisplayID,
            let display = content.displays.first(where: {
                $0.displayID == number
            })
        else { throw WindowPixelsError.noWindow }
        let configuration = SCStreamConfiguration()
        configuration.sourceRect = CGRect(
            x: target.frame.minX - display.frame.minX,
            y: target.frame.minY - display.frame.minY,
            width: target.frame.width,
            height: target.frame.height
        )
        configuration.width = Int(target.frame.width)
        configuration.height = Int(target.frame.height)
        configuration.minimumFrameInterval = CMTime(value: 1, timescale: 120)
        configuration.pixelFormat = kCVPixelFormatType_32BGRA
        configuration.showsCursor = false
        configuration.queueDepth = 8
        let stream = SCStream(
            filter: SCContentFilter(display: display, including: [target]),
            configuration: configuration,
            delegate: self
        )
        try stream.addStreamOutput(
            self,
            type: .screen,
            sampleHandlerQueue: queue
        )
        try await stream.startCapture()
        self.stream = stream
    }

    func forget() {
        lock.withLock { kept = [] }
    }

    func stop() async {
        try? await stream?.stopCapture()
        stream = nil
    }

    func stream(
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
        guard let base = CVPixelBufferGetBaseAddress(pixels) else { return }
        let bytes = base.assumingMemoryBound(to: UInt8.self)
        let stride = CVPixelBufferGetBytesPerRow(pixels)
        let height = CVPixelBufferGetHeight(pixels)
        let width = CVPixelBufferGetWidth(pixels)
        let read = columns.map { x -> [UInt8] in
            var column = [UInt8](repeating: 0, count: height * 3)
            guard x >= 0, x < width else { return column }
            for row in 0..<height {
                let pixel = bytes + row * stride + x * 4
                column[row * 3] = pixel[2]
                column[row * 3 + 1] = pixel[1]
                column[row * 3 + 2] = pixel[0]
            }
            return column
        }
        let time = CMTimeGetSeconds(
            CMSampleBufferGetPresentationTimeStamp(buffer)
        )
        lock.withLock {
            kept.append(Frame(time: time, columns: read, height: height))
        }
    }
}

enum WindowPixelsError: Error {
    case noWindow
}
