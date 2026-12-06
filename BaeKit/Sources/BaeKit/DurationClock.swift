import Foundation

/// Renders a duration as a clock label — "3:07", "1:12:34", "-0:42" — in the
/// current locale's format (`Duration.TimeFormatStyle`).
///
/// Core decides the label's fields: whether it has an hours field, whether it
/// exists at all, and how a countdown behaves at the end of a track
/// (`bridgeClock` / `bridgeSeekBar`, whose clocks a seek bar's labels render
/// through ``ShownText``). This renders those fields and
/// nothing else, so a given duration reads the same on every platform. The
/// digits are the locale's — "٣:٠٧" where an "en" locale reads "3:07" — which is
/// why the rendering is here and not in core.
public enum DurationClock {
    /// The clock label for a duration in ms; "" when there is nothing to label
    /// (no duration, or a negative one). For a value known only as milliseconds
    /// at render time (a release's length in the metadata editor); a static
    /// row instead carries its clock as a `BridgeDurationClock` field and
    /// renders it through ``label(_:)``.
    public static func text(_ ms: Int64?) -> String {
        bridgeClock(ms: ms).map { render($0) } ?? ""
    }

    /// The clock label for a pre-computed clock — the fields core rendered onto
    /// a row at conversion (a track's length, which every track has).
    public static func label(_ clock: BridgeDurationClock) -> String {
        render(clock)
    }

    /// The platform's clock format for the locale: its separator and digits,
    /// every field after the first padded to two digits, and its own sign for
    /// a countdown (a minus that a right-to-left run keeps on the left).
    public static func render(
        _ clock: BridgeDurationClock,
        locale: Locale = .autoupdatingCurrent
    ) -> String {
        let seconds =
            Int64(clock.minutes) * 60 + Int64(clock.seconds)
            + Int64(clamping: clock.hours ?? 0) * 3600
        let duration = Duration.seconds(clock.negative ? -seconds : seconds)
        let pattern: Duration.TimeFormatStyle.Pattern =
            clock.hours == nil
            ? .minuteSecond(padMinuteToLength: 1)
            : .hourMinuteSecond(padHourToLength: 1)
        return duration.formatted(.time(pattern: pattern).locale(locale))
    }

    /// The widest clock a label can show, for a label whose width must not
    /// follow its clock: three hour digits, `-999:59:59` (about 41 days, which
    /// covers a track as long as a week), with the sign when `countsDown`.
    /// Core sets no bound on a clock's hours, so a longer clock is cut short.
    /// Digits are as wide as each other in a font with monospaced digits, so
    /// these stand for any.
    public static func widest(countsDown: Bool) -> String {
        render(
            BridgeDurationClock(
                negative: countsDown,
                hours: 999,
                minutes: 59,
                seconds: 59
            )
        )
    }
}
