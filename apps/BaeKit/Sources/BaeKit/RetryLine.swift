import Foundation

/// Core's retry line, which names a clock time.
enum RetryLine {
    /// `line` with the clock time `atMs` names, in milliseconds since 1970, as
    /// the person's locale writes it.
    static func text(_ line: String, atMs: Int64) -> String {
        String(
            format: line,
            locale: Locale.current,
            Date(timeIntervalSince1970: Double(atMs) / 1000)
                .formatted(date: .omitted, time: .shortened)
        )
    }
}
