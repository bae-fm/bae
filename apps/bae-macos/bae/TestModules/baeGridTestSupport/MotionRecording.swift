import AppKit
import ImageIO
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

/// What a grid test reads of its window's `MotionRecorder`: the window's
/// pictures, one for every display frame that changed it in a stretch and the
/// newest outside one, the album grid's facts for every layout pass, and a sample of what the screen shows of the grid at
/// every display frame. Times are on `CACurrentMediaTime`'s clock, which the
/// app and the test share.
@MainActor
struct MotionRecording {
    let recorder: MotionRecorder

    typealias Facts = MotionRecorder.Facts
    typealias Pass = MotionRecorder.Pass
    typealias Sample = MotionRecorder.Sample
    typealias Frame = MotionRecorder.Frame

    struct Pixels {
        let width: Int
        let height: Int
        let rgba: [UInt8]

        /// Whether two colours are within `tolerance` of each other in each
        /// channel.
        static func similar(
            _ a: [UInt8],
            _ b: [UInt8],
            tolerance: Int = 6
        ) -> Bool {
            zip(a, b).allSatisfy { abs(Int($0) - Int($1)) <= tolerance }
        }

        /// Whether `colour` stands nearer `a` than `b`, by the largest
        /// difference in a channel: of two colours closer than twice a
        /// tolerance, `similar` can match a colour to both.
        static func nearer(
            _ colour: [UInt8],
            to a: [UInt8],
            than b: [UInt8]
        ) -> Bool {
            precondition(
                colour.count == 3 && a.count == 3 && b.count == 3,
                "a colour has three channels"
            )
            func difference(_ other: [UInt8]) -> Int {
                zip(colour, other)
                    .reduce(0) { largest, channels in
                        max(largest, abs(Int(channels.0) - Int(channels.1)))
                    }
            }
            return difference(a) < difference(b)
        }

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
            run(from: row) { y in
                y >= 0 && y < height
                    && Self.similar(
                        self.colour(x: x, y: y),
                        colour,
                        tolerance: tolerance
                    )
            }
        }

        /// The positions of the run that holds `start`, along any axis,
        /// where `matches` holds; nil when `start` does not match.
        func run(from start: Int, matches: (Int) -> Bool) -> ClosedRange<Int>? {
            guard matches(start) else { return nil }
            var low = start
            while matches(low - 1) { low -= 1 }
            var high = start
            while matches(high + 1) { high += 1 }
            return low...high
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
                    && Self.similar(
                        self.colour(x: x, y: row),
                        colour,
                        tolerance: tolerance
                    )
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

    /// The samples recorded so far, in order.
    func samples() -> [Sample] { recorder.samples }

    /// Waits until the samples show the grid's last pass: two samples taken
    /// after it. The window commits a pass at the end of the main loop's
    /// turn that ran it, and the display link calls once in a turn, so the
    /// second sample after a pass comes in a later turn and reads what the
    /// pass set. A window that shows no grid, such as one on another
    /// section, takes no samples, and nothing waits for them. Throws the
    /// recorder's failure, such as a sample it could not read.
    func samplesCatchUp() async throws {
        let last = passes().last?.time ?? 0
        try await Wait.until("two samples of the grid after its last pass") {
            recorder.failure != nil || recorder.samplingGrids == 0
                || samples().reversed().prefix { $0.time > last }.count >= 2
        }
        if let failure = recorder.failure {
            throw GridWindow.RecordingFailed(reason: failure)
        }
    }

    /// The ticks of the window's clock recorded so far: when each began,
    /// how long its followers took, and its display frame.
    func ticks() -> [MotionRecorder.Tick] { recorder.ticks }

    /// The pictures the recorder keeps now, oldest first: each one of the
    /// stretch that runs (`stretch(_:)`), or the newest alone outside one.
    func frames() -> [Frame] { recorder.frames }

    /// Runs `body` while the recorder keeps each picture of the window, for
    /// the steps whose pictures a test reads. `body` returns what the test
    /// keeps of them. Throws when the pictures pass the recorder's cap.
    func stretch<Result>(_ body: @MainActor () async throws -> Result)
        async throws -> Result
    {
        try recorder.beginStretch()
        defer { recorder.endStretch() }
        let result = try await body()
        if let bytes = recorder.bytesPastCap {
            throw StretchPastCap(
                test: Test.current?.name ?? "no running test",
                bytes: bytes
            )
        }
        return result
    }
}

extension GridFacts {
    /// Whether a picture of the window shows these facts, a pass's or a
    /// sample's, differently from `other`: a slot's part in view that moved or resized by half a
    /// point, a slot that came into view or left it, or another scroll
    /// offset. A smaller change, or one of a slot's parts out of view,
    /// draws the same pixels.
    func looksDifferent(from other: Self) -> Bool {
        if abs(self.offset - other.offset) >= 0.5 { return true }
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

}

extension GridFacts {
    /// The name and frame of the tallest detail slot: the open one while a
    /// closing one shrinks.
    var detailSlot: (name: String, frame: CGRect)? {
        self.slots.filter { $0.key.hasPrefix("detail") }
            .max { $0.value.height < $1.value.height }
            .map { (name: $0.key, frame: $0.value) }
    }

    /// The frame of the tallest detail slot (`detailSlot`).
    var detail: CGRect? { detailSlot?.frame }
}

extension MotionRecorder.Frame {
    /// Attaches the picture to the running test's result as a PNG, named
    /// for the problem a check found in it, so that a failure's pictures can
    /// be read where the test ran.
    func attach(named problem: String) {
        do {
            let png = NSMutableData()
            guard
                let destination = CGImageDestinationCreateWithData(
                    png,
                    "public.png" as CFString,
                    1,
                    nil
                )
            else {
                Issue.record("the picture of \(problem) has no PNG writer")
                return
            }
            CGImageDestinationAddImage(destination, try image(), nil)
            guard CGImageDestinationFinalize(destination) else {
                Issue.record(
                    "the picture of \(problem) was not written as a PNG"
                )
                return
            }
            Attachment.record(
                png as Data,
                named: "\(problem) t=\(String(format: "%.3f", time)).png"
            )
        }
        catch {
            Issue.record(error, "the picture of \(problem) could not be read")
        }
    }

    /// The window's pixels, `width` by `height` points, as RGB bytes
    /// from the top left.
    func pixels() throws -> MotionRecording.Pixels {
        let image = try image()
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
        else { throw NoContext(width: width, height: height) }
        context.draw(
            image,
            in: CGRect(x: 0, y: 0, width: width, height: height)
        )
        return MotionRecording.Pixels(width: width, height: height, rgba: rgb)
    }

    /// No bitmap context of the picture's size could be made to read it in.
    struct NoContext: Error, CustomStringConvertible {
        let width: Int
        let height: Int

        var description: String {
            "no bitmap context of \(width) by \(height) to read the picture in"
        }
    }
}
