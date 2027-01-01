import Foundation

extension BridgeAwaitedOriginal {
    /// The state of a pin that waits for a file, over its `localizedLine`.
    public static var waitingTitle: String {
        localizedCoreString("ui.storage.waiting_to_pin")
    }

    /// The line that says what is wrong with the file a pin waits for, and on
    /// which computer ("01 Glass Harbor.flac is missing on Ana's Mac.").
    public var localizedLine: String {
        bridgeAwaitedOriginalLine(original: self).localizedLine
    }
}
