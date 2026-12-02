import AppKit
import ImageIO
import XCTest

/// What the running app recorded of its own main window in the folder a test
/// named through `launchApp(recordingMotionIn:)`: a picture of the window for
/// every display frame that changed it, and the album grid's facts for every
/// layout pass. Times are on `CACurrentMediaTime`'s clock, which the app and
/// the test share.
struct MotionRecording {
    let folder: URL

    /// One layout pass of the album grid, in points from the window's top left.
    struct Pass {
        let time: Double
        /// How long the pass took.
        let seconds: Double
        let offset: Double
        let shift: Double
        let motion: Bool
        let visible: CGRect
        /// What the grid keeps where it is on screen: "album <id>" or
        /// "detail", empty for none.
        let anchor: String
        /// The height of the grid's content.
        let content: Double
        /// Where the library's heading draws its words, when it shows.
        let heading: CGRect?
        let slots: [String: CGRect]

        /// Whether a picture of the window shows this pass differently from
        /// `other`: a slot's part in view that moved or resized by half a
        /// point, a slot that came into view or left it, or another scroll
        /// offset. A smaller change, or one of a slot's parts out of view,
        /// draws the same pixels.
        func looksDifferent(from other: Pass) -> Bool {
            if abs(offset - other.offset) >= 0.5 { return true }
            func inView(_ pass: Pass) -> [String: CGRect] {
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

    /// One picture of the window.
    struct Frame {
        let time: Double
        let file: URL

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
        func pixels() -> Pixels? {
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
            return Pixels(width: width, height: height, rgba: rgb)
        }
    }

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
    func passes() -> [Pass] {
        guard
            let text = try? String(
                contentsOf: folder.appendingPathComponent("facts.jsonl"),
                encoding: .utf8
            )
        else { return [] }
        return text.split(separator: "\n")
            .compactMap { line in
                guard
                    let json = try? JSONSerialization.jsonObject(
                        with: Data(line.utf8)
                    ) as? [String: Any],
                    let time = json["time"] as? Double,
                    let offset = json["offset"] as? Double,
                    let shift = json["shift"] as? Double,
                    let motion = json["motion"] as? Bool,
                    let visible = (json["visible"] as? [Double]).map(Self.rect),
                    let slots = json["slots"] as? [String: [Double]]
                else { return nil }
                return Pass(
                    time: time,
                    seconds: json["seconds"] as? Double ?? 0,
                    offset: offset,
                    shift: shift,
                    motion: motion,
                    visible: visible,
                    anchor: json["anchor"] as? String ?? "",
                    content: json["content"] as? Double ?? 0,
                    heading: (json["heading"] as? [Double]).map(Self.rect),
                    slots: slots.mapValues(Self.rect)
                )
            }
    }

    private static func rect(_ values: [Double]) -> CGRect {
        CGRect(x: values[0], y: values[1], width: values[2], height: values[3])
    }

    /// The ticks of the display link recorded so far: when each began and
    /// how long the grid and its slots took to lay out.
    func ticks() -> [(began: Double, seconds: Double)] {
        guard
            let text = try? String(
                contentsOf: folder.appendingPathComponent("facts.jsonl"),
                encoding: .utf8
            )
        else { return [] }
        return text.split(separator: "\n")
            .compactMap { line in
                guard
                    let json = try? JSONSerialization.jsonObject(
                        with: Data(line.utf8)
                    ) as? [String: Any],
                    let began = json["tick"] as? Double,
                    let seconds = json["seconds"] as? Double
                else { return nil }
                return (began, seconds)
            }
    }

    /// The pictures recorded so far, in order.
    func frames() -> [Frame] {
        let names =
            (try? FileManager.default.contentsOfDirectory(
                atPath: folder.appendingPathComponent("frames").path
            )) ?? []
        return names.sorted()
            .compactMap { name in
                let stem = name.dropLast(4)
                guard let time = Double(stem.split(separator: "-").last ?? "")
                else { return nil }
                return Frame(
                    time: time,
                    file: folder.appendingPathComponent("frames")
                        .appendingPathComponent(name)
                )
            }
    }

    /// Why the app could not record its window, when it could not.
    var failure: String? {
        try? String(
            contentsOf: folder.appendingPathComponent("recording-failed"),
            encoding: .utf8
        )
    }

    /// Whether the app has started recording.
    var started: Bool {
        FileManager.default.fileExists(
            atPath: folder.appendingPathComponent("recording").path
        )
    }
}
