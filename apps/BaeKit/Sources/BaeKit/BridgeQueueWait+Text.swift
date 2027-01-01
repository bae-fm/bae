import Foundation

extension BridgeQueueWait {
    /// What holds the queue back, in words ("Paused", "Waiting for network",
    /// "Waiting for Ana’s Mac"), from core's catalog.
    public var text: String {
        let key = bridgeQueueWaitKey(wait: self)
        guard case .computer(let computer) = self else {
            return localizedCoreString(key)
        }
        return BridgeMessage(
            key: key,
            args: [BridgeMessageArg(name: "computer", value: computer)]
        )
        .localizedLine
    }
}

extension BridgeUploadQueueWait {
    /// What holds the upload queue back, in words ("Paused", "Waiting for
    /// Wi-Fi", "Retrying at 6:40 PM"), from core's catalog. The retry's clock
    /// time is in the person's locale.
    public var text: String {
        let line = localizedCoreString(bridgeUploadQueueWaitKey(wait: self))
        guard case .retrying(let atMs) = self else {
            return line
        }
        return RetryLine.text(line, atMs: atMs)
    }
}
