import Foundation

extension BridgeMoveToThisDeviceProgress {
    /// The whole release's bytes as a label shows them, "3 MB of 221.2 MB".
    public var shownBytes: ShownBytesProgress {
        ShownBytesProgress(done: bytesDone, total: bytesTotal)
    }

    /// The bytes of the file being downloaded as a label shows them, "3 MB
    /// of 10 MB"; none between files.
    public var shownFileBytes: ShownBytesProgress? {
        file.map {
            ShownBytesProgress(done: $0.bytesDone, total: $0.bytesTotal)
        }
    }
}
