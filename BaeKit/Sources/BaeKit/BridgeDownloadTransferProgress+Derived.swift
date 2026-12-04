import Foundation

extension BridgeDownloadTransferProgress {
    /// The bytes as a label shows them, which change less often than the
    /// bytes themselves.
    public var shownBytes: ShownBytesProgress {
        ShownBytesProgress(done: bytesDone, total: bytesTotal)
    }
}

/// A transfer's bytes as a label shows them, "3 MB of 221.2 MB": two
/// transfers with the same shown bytes print the same words (`ShownText`).
public struct ShownBytesProgress: Equatable, Sendable {
    private let done: ShownFileSize
    private let total: ShownFileSize

    public init(done: UInt64, total: UInt64) {
        self.done = ShownFileSize(bytes: done)
        self.total = ShownFileSize(bytes: total)
    }

    /// The Core catalog's "done of total" text, with each size in `locale`.
    public func text(locale: Locale) -> String {
        String(
            format: localizedCoreString("core.download.bytes_progress"),
            done.text(locale: locale),
            total.text(locale: locale)
        )
    }
}
