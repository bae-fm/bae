import BaeKit
import BaeKitStore

extension RestoreCodeReveal {
    /// Make the library's restore code through `sync` and hold it masked,
    /// counting the call in `commandCount` from now.
    public func open(sync: Sync, counting commandCount: UnansweredCount?) {
        open(
            startingWith: {
                UnansweredCommand.task(counting: commandCount, $0)
            },
            { try await sync.generateRestoreCode() }
        )
    }
}
