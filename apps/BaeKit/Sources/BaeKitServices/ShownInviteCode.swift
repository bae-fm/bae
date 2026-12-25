import BaeKit
import BaeKitStore

/// The invite code that one view's sheets show, from its open to its close:
/// the read of its invite, and the request that this device sync every few
/// seconds meanwhile. Each view that presents such a sheet has its own, so
/// closing one view's code leaves another's read and sync running.
@MainActor
public final class ShownInviteCode {
    /// The read of the code's invite, by its id: no invite once it has ended.
    let read = KeyedRead<String, BridgeInvite?>()
    /// The store that reads the invite, while the code is open.
    private var store: MembershipStore?

    public init() {}

    /// The invite `inviteId` as the read last answered, once it has answered
    /// for that invite.
    public func answer(for inviteId: String) -> Shown<String, BridgeInvite?>? {
        read.shown.flatMap { $0.key == inviteId ? $0 : nil }
    }

    /// Why the read of the open code's invite failed, while it has.
    public var failure: DisplayError? { read.failure }

    public func open(_ inviteId: String, in store: MembershipStore) {
        self.store = store
        store.open(self, reading: inviteId)
    }

    /// End the invite's read and its sync. A closed one stays as it is.
    public func close() {
        store?.close(self)
        store = nil
    }
}
