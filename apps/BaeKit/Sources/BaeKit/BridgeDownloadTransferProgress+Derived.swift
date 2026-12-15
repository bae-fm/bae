import Foundation

extension BridgeDownloadTransferProgress {
    /// The bytes as a label shows them, which change less often than the
    /// bytes themselves.
    public var shownBytes: ShownBytesProgress {
        ShownBytesProgress(done: bytesDone, total: bytesTotal)
    }
}
