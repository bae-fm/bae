import Foundation

/// Locale-aware rendering of how fast a transfer goes, from the bytes per
/// second core measures.
public enum TransferThroughput {
    /// The byte rate in the Core catalog's `/s` format.
    public static func text(bytesPerSecond: UInt64) -> String {
        text(ShownFileSize(bytes: bytesPerSecond), locale: .current)
    }

    /// A rate whose bytes per second show as `rate`, in `locale`.
    public static func text(_ rate: ShownFileSize, locale: Locale) -> String {
        String(
            format: localizedCoreString("core.outbox.throughput"),
            rate.text(locale: locale)
        )
    }
}
