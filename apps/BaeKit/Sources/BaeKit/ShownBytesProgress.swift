import Foundation

/// A transfer's bytes as a label shows them, "3 MB of 221.2 MB": two
/// transfers with the same shown bytes print the same words (`ShownText`).
public struct ShownBytesProgress: Equatable, Sendable {
    private let done: ShownFileSize
    private let total: ShownFileSize

    public init(done: UInt64, total: UInt64) {
        self.done = ShownFileSize(bytes: done)
        self.total = ShownFileSize(bytes: total)
    }

    /// The Core catalog's "done of total" text, and each size, in `locale`.
    public func text(locale: Locale) -> String {
        String(
            format: localizedCoreString(
                "core.download.bytes_progress",
                locale: locale
            ),
            done.text(locale: locale),
            total.text(locale: locale)
        )
    }
}
