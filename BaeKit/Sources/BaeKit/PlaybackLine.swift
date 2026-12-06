import Foundation
import QuartzCore

/// Where the playing track or the preview clip is, as core's timeline says
/// it: a position, the moment it was true, and whether it moves on from there
/// at the play rate. A view works out the rest itself, and core sends another
/// line only when playback leaves this one.
public struct PlaybackLine: Equatable, Sendable {
    /// What the line is a position in.
    public enum Subject: Hashable, Sendable {
        case track(String)
        case preview(BridgePreviewTarget)
    }

    public let subject: Subject
    /// Negative while the pregap plays.
    public let positionMs: Int64
    /// `nil` when the track's length is unknown.
    public let durationMs: UInt64?
    public let moving: Bool
    /// When the position was `positionMs`.
    public let at: Date
    /// How many seeks by the seek bar playback has taken of the subject.
    public let seeks: UInt64

    public init(
        subject: Subject,
        positionMs: Int64,
        durationMs: UInt64?,
        moving: Bool,
        at: Date,
        seeks: UInt64
    ) {
        self.subject = subject
        self.positionMs = positionMs
        self.durationMs = durationMs
        self.moving = moving
        self.at = at
        self.seeks = seeks
    }

    public init(_ point: BridgeTimelinePoint) {
        self.init(
            subject: .track(point.trackId),
            positionMs: point.positionMs,
            durationMs: point.durationMs,
            moving: point.moving,
            at: Self.date(unixMs: point.atMs),
            seeks: point.seeks
        )
    }

    public init(_ point: BridgePreviewTimelinePoint) {
        self.init(
            subject: .preview(point.target),
            positionMs: Int64(clamping: point.positionMs),
            durationMs: point.durationMs,
            moving: point.moving,
            at: Self.date(unixMs: point.atMs),
            seeks: point.seeks
        )
    }

    private static func date(unixMs: Int64) -> Date {
        Date(timeIntervalSince1970: Double(unixMs) / 1000)
    }

    /// Where the line puts the subject at `now`, held at its length.
    public func positionMs(at now: Date) -> Int64 {
        guard moving else { return positionMs }
        let elapsed = max(0, now.timeIntervalSince(at))
        let reached = positionMs + Int64((elapsed * 1000).rounded())
        return durationMs.map { min(reached, Int64(clamping: $0)) } ?? reached
    }

    /// The share of a bar a position fills: none through the pregap or while
    /// the length is unknown, all of it at the end.
    public static func share(positionMs: Int64, durationMs: UInt64?) -> Double {
        guard let durationMs, durationMs > 0 else { return 0 }
        return min(1, max(0, Double(positionMs) / Double(durationMs)))
    }

    /// How a bar fills along the line from `now`, when the compositor's clock
    /// reads `mediaTime`. A bar stands empty through the pregap: core sends
    /// another line as the track starts.
    public func fill(now: Date, mediaTime: CFTimeInterval) -> BarFill {
        let reached = positionMs(at: now)
        let share = Self.share(positionMs: reached, durationMs: durationMs)
        guard moving, reached >= 0, let durationMs, share < 1 else {
            return .stands(share)
        }
        return .runs(
            from: share,
            begins: mediaTime,
            duration: Double(Int64(clamping: durationMs) - reached) / 1000
        )
    }

    /// The position at which a clock of `faces` next reads another second,
    /// from `positionMs`; `nil` once none of them changes again.
    public func nextClockChange(
        after positionMs: Int64,
        faces: ClockFaces
    ) -> Int64? {
        let length = durationMs.map { Int64(clamping: $0) }
        let nextSecond = (Self.floorSeconds(positionMs) + 1) * 1000
        // Through the pregap every clock counts up to the start.
        if positionMs < 0 { return nextSecond }
        var changes: [Int64] = []
        if faces.contains(.elapsed), length.map({ nextSecond <= $0 }) ?? true {
            changes.append(nextSecond)
        }
        // The time left floors, so it changes just past each whole second of
        // what is left.
        if faces.contains(.remaining), let length {
            let left = (length - positionMs) / 1000
            if left > 0 {
                changes.append(length - left * 1000 + 1)
            }
        }
        return changes.min()
    }

    private static func floorSeconds(_ ms: Int64) -> Int64 {
        let seconds = ms / 1000
        return ms % 1000 < 0 ? seconds - 1 : seconds
    }
}

/// Which clocks a view shows of a position.
public struct ClockFaces: OptionSet, Sendable {
    public let rawValue: Int

    public init(rawValue: Int) {
        self.rawValue = rawValue
    }

    /// The time played.
    public static let elapsed = ClockFaces(rawValue: 1)
    /// The time left.
    public static let remaining = ClockFaces(rawValue: 2)
}

/// How a bar's fill moves: it stands at a share of the bar, or runs from one
/// share to the whole bar at a steady speed on the compositor's clock.
public enum BarFill: Equatable, Sendable {
    case stands(Double)
    case runs(from: Double, begins: CFTimeInterval, duration: CFTimeInterval)

    /// The share filled when the compositor's clock reads `time`.
    public func share(at time: CFTimeInterval) -> Double {
        switch self {
        case .stands(let share):
            share
        case .runs(let from, let begins, let duration):
            min(1, from + (1 - from) * max(0, time - begins) / duration)
        }
    }

    /// The one linear animation that runs a layer's `keyPath` along the
    /// fill, for the render server to play with the app running nothing;
    /// `nil` for a fill that stands. `value` gives the layer's value at a
    /// share, and shares under `atLeast` all show as it, so the animation
    /// starts once the fill passes it.
    public func animation(
        keyPath: String,
        atLeast: Double = 0,
        value: (Double) -> CGFloat
    ) -> CABasicAnimation? {
        guard case .runs(var from, var begins, var duration) = self else {
            return nil
        }
        if from < atLeast {
            guard atLeast < 1 else { return nil }
            let wait = duration * (atLeast - from) / (1 - from)
            from = atLeast
            begins += wait
            duration -= wait
        }
        let animation = CABasicAnimation(keyPath: keyPath)
        animation.fromValue = value(from)
        animation.toValue = value(1)
        animation.beginTime = begins
        animation.duration = duration
        animation.timingFunction = CAMediaTimingFunction(name: .linear)
        // While it waits to begin the layer shows its start, and after it
        // ends its end, until the next line replaces it.
        animation.fillMode = .both
        animation.isRemovedOnCompletion = false
        return animation
    }
}

/// A seek a person made on a bar, which the bar shows until playback takes
/// it. View state: the bar that was dropped on keeps it.
public struct SeekDrop: Equatable, Sendable {
    public let subject: PlaybackLine.Subject
    public let share: Double
    public let positionMs: Int64
    /// The seek count of the first line that has taken this seek.
    private let takenAt: UInt64

    /// A drop at `share` of `line`, after `earlier`, a drop still waiting,
    /// whose seek playback takes first.
    public init?(share: Double, on line: PlaybackLine, after earlier: SeekDrop?)
    {
        guard let durationMs = line.durationMs else { return nil }
        subject = line.subject
        self.share = share
        positionMs = Int64(share * Double(durationMs))
        takenAt = max(earlier?.takenAt ?? 0, line.seeks) + 1
    }

    /// Whether the bar still shows the drop over `line`: it is of the same
    /// subject and playback has not taken the seek.
    public func holds(over line: PlaybackLine) -> Bool {
        line.subject == subject && line.seeks < takenAt
    }
}
