import Foundation

extension BridgeUploadStep {
    /// The step's words alone ("Uploading"), for a line that is one release's own.
    public var phaseText: String {
        localizedCoreString(bridgeUploadStepKey(step: self))
    }
}

extension BridgeUploadBar {
    /// "3 MB of 221.2 MB" as a label shows it, read off the bar itself so the
    /// text and the fill measure the same thing.
    public var shownBytes: ShownBytesProgress {
        ShownBytesProgress(done: bytesDone, total: bytesTotal)
    }
}
