import Foundation

extension BridgeMetadataWait {
    /// What the downloads of people's data wait for, in words ("MusicBrainz
    /// is busy", "Retrying at 6:40 PM"), from core's catalog. The retry's
    /// clock time is in the person's locale.
    public var text: String {
        let line = localizedCoreString(bridgeMetadataWaitKey(wait: self))
        guard case .retrying(let atMs) = self else {
            return line
        }
        return RetryLine.text(line, atMs: atMs)
    }
}
