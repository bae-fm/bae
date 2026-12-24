import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("MacSettingsInviteCode")

/// The invite code that the sheets of one view show, from its open to its
/// close. The view that presents the sheets has it and closes it once none of
/// them shows a code, and a close ends only a code it opened, not one that
/// another window shows.
@MainActor
public final class ShownInviteCode {
    /// The store that reads the code's invite, while a code is open.
    private var store: MembershipStore?

    public init() {}

    func open(_ inviteId: String, in store: MembershipStore) {
        self.store = store
        store.showInvite(inviteId)
    }

    /// End the invite's read and its sync. A closed one stays as it is.
    public func close() {
        store?.hideInvite()
        store = nil
    }
}

/// One of this device's open invites, shown again. While it shows, this
/// device syncs every few seconds, so the invite's request arrives soon after
/// it is sent. It closes when the invite ends.
public struct MacSettingsInviteCode: View {
    @CountsBody(MacSettingsInviteCode.self)
    private var countsBody

    let inviteId: String
    let shownCode: ShownInviteCode
    /// Whether the state that presents the sheet still presents this invite.
    let isPresented: @MainActor () -> Bool
    let onDismiss: () -> Void

    @Environment(MembershipStore.self)
    private var store
    @Environment(Sync.self)
    private var sync
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var isCancelling = false
    @State
    private var error: DisplayError?
    @State
    private var confirmingCancel = false
    @State
    private var presence = ScreenPresence()

    public init(
        inviteId: String,
        shownCode: ShownInviteCode,
        isPresented: @escaping @MainActor () -> Bool,
        onDismiss: @escaping () -> Void
    ) {
        self.inviteId = inviteId
        self.shownCode = shownCode
        self.isPresented = isPresented
        self.onDismiss = onDismiss
    }

    /// The invite as its read last answered, once it has answered for this
    /// sheet's invite.
    private var read: Shown<String, BridgeInvite?>? {
        store.invite.shown.flatMap { $0.key == inviteId ? $0 : nil }
    }

    private var invite: BridgeInvite? { read?.value }

    public var body: some View {
        // A stack, not a group: it is on screen before the read answers, so
        // its appearance starts the read.
        ZStack {
            if let invite, let storage = configStore.storage {
                MacInvite(
                    invite: invite,
                    providerName: storage.displayName,
                    error: error,
                    busy: isCancelling,
                    onCancelInvite: { confirmingCancel = true },
                    onDone: onDismiss
                )
            }
        }
        // An ended invite has nothing left to show: its read answers none.
        .onChange(of: read != nil && invite == nil) { _, ended in
            if ended { onDismiss() }
        }
        // A library with an invite always has a location. One without is a
        // bug: report it, and close the sheet instead of showing it empty.
        .onChange(of: invite != nil && configStore.storage == nil) {
            _,
            missing in
            guard missing else { return }
            let detail = "a library with an open invite has no storage location"
            logger.error("\(detail)")
            bugReports
                .report(operation: "show an invite", detail: detail)
            uiStore.showError(
                DisplayError(
                    line: localizedCoreString("core.error.category.internal")
                )
            )
            onDismiss()
        }
        .readOnAppear { shownCode.open(inviteId, in: store) }
        .macAlert(
            item: Binding(
                get: { confirmingCancel ? invite : nil },
                set: { if $0 == nil { confirmingCancel = false } }
            )
        ) { shown in
            InviteCancelAlert.alert(for: shown) { cancel(shown) }
        }
        .tracksPresence(presence, while: isPresented)
        .countsLayout(countsBody)
    }

    /// A cancelled invite's read answers none, which closes the sheet. The
    /// cancel runs on after the sheet closes.
    private func cancel(_ invite: BridgeInvite) {
        error = nil
        isCancelling = true
        let (sync, presence, uiStore) = (sync, presence, uiStore)
        UnansweredCommand.task(counting: commandCount) {
            defer { isCancelling = false }
            do { try await sync.cancelInvite(invite.id) }
            catch {
                logger.error(
                    "invite cancel failed: \(String(reflecting: error))"
                )
                guard let failure = DisplayError(error) else { return }
                presence.show(
                    failure,
                    orAlertIn: uiStore,
                    as: failure.rewording {
                        String(localized: "Could not cancel the invite: \($0)")
                    }
                ) { self.error = $0 }
            }
        }
    }
}

/// The alert that asks before an invite is cancelled.
enum InviteCancelAlert {
    /// The alert for `invite`; Cancel invite runs `onCancel`.
    static func alert(
        for invite: BridgeInvite,
        onCancel: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                localizedCoreString(
                    "core.invite.cancel_confirm.title"
                ),
                message: message(for: invite)
            ),
            [
                MacAlertButton(
                    String(localized: "Cancel invite"),
                    action: onCancel
                ),
                MacAlertButton(
                    localizedCoreString(
                        "core.invite.cancel_confirm.keep"
                    ),
                    role: .cancel
                ),
            ]
        )
    }

    private static func message(for invite: BridgeInvite) -> String {
        let line = String(
            localized: "\(invite.label) will not be able to use this invite."
        )
        guard let forgetLine = invite.access.forgetLine else { return line }
        return "\(line)\n\n\(forgetLine)"
    }
}
