import Foundation

extension BridgeQueueWait {
    /// What holds the queue back, in words ("Paused", "Waiting for Ana’s Mac"),
    /// from core's catalog.
    public var text: String {
        switch self {
        case .transfer(let wait):
            wait.text
        case .computer(let computer):
            BridgeMessage(
                key: bridgeQueueWaitKey(wait: self),
                args: [BridgeMessageArg(name: "computer", value: computer)]
            )
            .localizedLine
        }
    }
}

extension BridgeTransferWait {
    /// What holds transfers back, in words ("Paused", "Waiting for network",
    /// "Waiting for Wi-Fi", "Retrying at 6:40 PM"), from core's catalog. The
    /// retry's clock time is in the person's locale.
    public var text: String {
        let line = localizedCoreString(bridgeTransferWaitKey(wait: self))
        guard case .retrying(let atMs) = self else {
            return line
        }
        return RetryLine.text(line, atMs: atMs)
    }
}
