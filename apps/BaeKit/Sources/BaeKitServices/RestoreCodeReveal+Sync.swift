import BaeKit
import BaeKitStore

extension RestoreCodeReveal {
    /// Make the library's restore code through `sync` and hold it masked,
    /// counting the call in `commandCount` from now.
    public func open(sync: Sync, counting commandCount: UnansweredCount?) {
        let generation = PressedCommand(counting: commandCount)
        open {
            try await generation.run { try await sync.generateRestoreCode() }
        }
    }
}
