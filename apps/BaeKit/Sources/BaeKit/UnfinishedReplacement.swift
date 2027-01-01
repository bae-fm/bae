/// A reset or restore of a library's copy on this device that stopped
/// partway, which the app finishes.
public enum UnfinishedReplacement: Equatable, Sendable {
    /// A reset, which loads the library again from where it is stored.
    case reset(from: BridgeStoredAt)
    /// A restore with the person's restore code.
    case restore

    /// What keeps a library in `state` from opening; nil for one that no
    /// reset or restore keeps from it.
    public init?(_ state: BridgeLibraryState) {
        switch state {
        case .resetUnfinished(let from, _): self = .reset(from: from)
        case .restoreUnfinished: self = .restore
        case .openable, .unreadable, .nameUnreadable, .deletionUnfinished:
            return nil
        }
    }

    /// What a failed open stopped on; nil when it failed another way.
    public init?(openFailure error: any Error) {
        switch error {
        case BridgeOpenError.ResetUnfinished(let from, _):
            self = .reset(from: from)
        case BridgeOpenError.RestoreUnfinished: self = .restore
        default: return nil
        }
    }
}
