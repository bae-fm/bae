import Foundation

/// Core's retry line, `line`, with the clock time `atMs` names, in
/// milliseconds since 1970, as the person's locale writes it.
func retryLine(_ line: String, atMs: Int64) -> String {
    String(
        format: line,
        locale: Locale.current,
        Date(timeIntervalSince1970: Double(atMs) / 1000)
            .formatted(date: .omitted, time: .shortened)
    )
}
