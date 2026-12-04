import AppKit
import ImageIO
import QuartzCore

@testable import bae

/// What a grid test reads of its window's `MotionRecorder`: a picture of the
/// window for every display frame that changed it, and the album grid's facts
/// for every layout pass. Times are on `CACurrentMediaTime`'s clock, which the
/// app and the test share.
@MainActor
struct MotionRecording {
    let recorder: MotionRecorder

    typealias Pass = MotionRecorder.Pass
    typealias Frame = MotionRecorder.Frame

    struct Pixels {
        let width: Int
        let height: Int
        let rgba: [UInt8]

        func colour(x: Int, y: Int) -> [UInt8] {
            let at = (y * width + x) * 4
            return [rgba[at], rgba[at + 1], rgba[at + 2]]
        }

        /// The rows of the run down column `x` that holds `row`, whose
        /// colour is within `tolerance` of `colour`; nil when `row` has
        /// another colour.
        func run(
            x: Int,
            containing row: Int,
            colour: [UInt8],
            tolerance: Int = 3
        ) -> ClosedRange<Int>? {
            func matches(_ y: Int) -> Bool {
                y >= 0 && y < height
                    && zip(self.colour(x: x, y: y), colour)
                        .allSatisfy { abs(Int($0) - Int($1)) <= tolerance }
            }
            guard matches(row) else { return nil }
            var top = row
            while matches(top - 1) { top -= 1 }
            var bottom = row
            while matches(bottom + 1) { bottom += 1 }
            return top...bottom
        }

        /// The rows of the longest run down column `x` whose colour is
        /// within `tolerance` of `colour`.
        func run(x: Int, colour: [UInt8], tolerance: Int = 3)
            -> ClosedRange<Int>?
        {
            var best: ClosedRange<Int>?
            var start: Int?
            for row in 0...height {
                let matches =
                    row < height
                    && zip(self.colour(x: x, y: row), colour)
                        .allSatisfy { abs(Int($0) - Int($1)) <= tolerance }
                if matches {
                    start = start ?? row
                }
                else if let from = start {
                    if row - from > (best?.count ?? 0) {
                        best = from...(row - 1)
                    }
                    start = nil
                }
            }
            return best
        }
    }

    /// The passes recorded so far, in order.
    func passes() -> [Pass] { recorder.passes }

    /// The ticks of the display link recorded so far: when each began and
    /// how long the grid and its slots took to lay out.
    func ticks() -> [MotionRecorder.Tick] { recorder.ticks }

    /// The pictures recorded so far, oldest first.
    func frames() -> [Frame] {
        recorder.frames.sorted { $0.time < $1.time }
    }
}

extension MotionRecorder.Pass {
    /// Whether a picture of the window shows this pass differently from
    /// `other`: a slot's part in view that moved or resized by half a
    /// point, a slot that came into view or left it, or another scroll
    /// offset. A smaller change, or one of a slot's parts out of view,
    /// draws the same pixels.
    func looksDifferent(from other: Self) -> Bool {
        if abs(offset - other.offset) >= 0.5 { return true }
        func inView(_ pass: Self) -> [String: CGRect] {
            pass.slots.compactMapValues {
                let part = $0.intersection(pass.visible)
                return part.isNull || part.isEmpty ? nil : part
            }
        }
        let mine = inView(self)
        let theirs = inView(other)
        if Set(mine.keys) != Set(theirs.keys) { return true }
        return mine.contains { key, frame in
            guard let was = theirs[key] else { return true }
            return abs(frame.minX - was.minX) >= 0.5
                || abs(frame.minY - was.minY) >= 0.5
                || abs(frame.width - was.width) >= 0.5
                || abs(frame.height - was.height) >= 0.5
        }
    }

    /// The tallest detail slot: the open one while a closing one shrinks.
    var detail: CGRect? {
        slots.filter { $0.key.hasPrefix("detail") }.values
            .max { $0.height < $1.height }
    }
}

extension MotionRecorder.Frame {
    /// The part `rect` of the picture, as PNG data.
    func png(of rect: CGRect) -> Data? {
        guard let source = CGImageSourceCreateWithURL(file as CFURL, nil),
            let image = CGImageSourceCreateImageAtIndex(source, 0, nil),
            let part = image.cropping(to: rect),
            let data = CFDataCreateMutable(nil, 0),
            let destination = CGImageDestinationCreateWithData(
                data,
                "public.png" as CFString,
                1,
                nil
            )
        else { return nil }
        CGImageDestinationAddImage(destination, part, nil)
        CGImageDestinationFinalize(destination)
        return data as Data
    }

    /// The window's pixels, `width` by `height` points, as RGB bytes
    /// from the top left.
    func pixels() -> MotionRecording.Pixels? {
        guard let source = CGImageSourceCreateWithURL(file as CFURL, nil),
            let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
        else { return nil }
        let width = image.width
        let height = image.height
        var rgb = [UInt8](repeating: 0, count: width * height * 4)
        guard
            let context = CGContext(
                data: &rgb,
                width: width,
                height: height,
                bitsPerComponent: 8,
                bytesPerRow: width * 4,
                space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue
            )
        else { return nil }
        context.draw(
            image,
            in: CGRect(x: 0, y: 0, width: width, height: height)
        )
        return MotionRecording.Pixels(width: width, height: height, rgba: rgb)
    }
}
