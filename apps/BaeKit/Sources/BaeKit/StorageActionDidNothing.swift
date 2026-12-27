/// A confirmed action on releases' files that ran on none of them: each
/// stopped offering it between the person's confirmation and core's write.
public struct StorageActionDidNothing: Error, LocalizedFailure {
    public init() {}

    public var localizedLine: String? {
        localizedCoreString("ui.storage.nothing_changed")
    }

    public var shownDetail: String? { nil }
    public var retryRuledOut: Bool { true }
    public var isBug: Bool { false }
}
