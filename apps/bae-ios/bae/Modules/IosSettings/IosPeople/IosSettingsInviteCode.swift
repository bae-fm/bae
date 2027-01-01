import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosSettingsInviteCode")

/// One of this device's open invites, shown: while sync shares the library
/// with the address, a bar saying so, or what keeps it waiting; while that
/// waits for this device to reach its storage, that the code shows once it is
/// online and the library is shared; then the code to scan or enter on their
/// device, and under it that the computer that keeps the library does not
/// answer, while it doesn't. Cancel invite sits under it and asks first
/// (`onCancelInvite`). While the sheet shows, this device syncs every few
/// seconds, so the invite's request arrives soon after it is sent. While bae
/// can't read the invite, the sheet says why in the code's place. The sheet
/// closes when the invite ends.
struct IosSettingsInviteCode: View {
    @CountsBody(IosSettingsInviteCode.self)
    private var countsBody

    let inviteId: String
    let shownCode: ShownInviteCode
    let onCancelInvite: (BridgeInvite) -> Void

    @Environment(MembershipStore.self)
    private var membership
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss
    /// The error Details opened, while its alert shows.
    @State
    private var failure: DisplayError?

    /// The invite as its read last answered, once it has answered for this
    /// sheet's invite.
    private var read: Shown<String, BridgeInvite?>? {
        shownCode.answer(for: inviteId)
    }

    private var invite: BridgeInvite? { read?.value }

    var body: some View {
        IosSheet(Text("Invite"), end: .done) {
            ScrollView {
                if let unread = shownCode.failure {
                    IosNotice(failure: unread, details: $failure)
                        .padding(.horizontal, ThemeSpace.edge)
                        .padding(.top, ThemeSpace.section)
                }
                else if let invite, let storage = configStore.storage {
                    IosInvite(stage: stage(invite, storage), onCancel: { onCancelInvite(invite) }) {
                        keyNotes(invite)
                        if case .code = invite.shown { IosComputerAwayNotice() }
                    }
                }
            }
        }
        .presentationDetents([.large])
        .overlay { JoinRequestAlertContainer() }
        // The sheet covers the session's alerts, so it shows its own.
        .failureAlert($failure)
        // An ended invite has nothing left to show: its read answers none.
        .onChange(of: read != nil && invite == nil) { _, ended in
            if ended { dismiss() }
        }
        // A library with an invite always has a location. One without is a
        // bug: report it, and close the sheet instead of showing it empty.
        .onChange(of: invite != nil && configStore.storage == nil) { _, missing in
            guard missing else { return }
            let detail: AppBug = "a library with an open invite has no storage location"
            BugReports.reportAndTell(
                "show an invite",
                detail: detail,
                reporter: bugReports,
                messages: messages,
                logger: logger
            )
            dismiss()
        }
        .onAppear { shownCode.open(inviteId, in: membership) }
        .onDisappear { shownCode.close() }
        .countsLayout(countsBody)
    }

    /// An invite to a library that a computer keeps is shared with nobody by
    /// name.
    private static var making: IosInviteStage {
        .sharing(message: localizedCoreString("core.invite.making"))
    }

    private func stage(_ invite: BridgeInvite, _ storage: BridgeStorageLocation) -> IosInviteStage {
        switch invite.shown {
        case .code(let code, _):
            return .code(code)
        case .granting:
            if let held = invite.held {
                let reason = DisplayError(pending: held.reason)
                return .held(
                    why: Text(verbatim: reason.line),
                    details: reason.detail.map { _ in { failure = reason } }
                )
            }
            guard let address = invite.label else { return Self.making }
            return .sharing(message: String(localized: "Sharing the library with \(address)…"))
        case .waitingForStorage:
            guard let address = invite.label else { return Self.making }
            return .waiting(
                message: Text(
                    "The code shows here once this device is online and \(storage.displayName) has shared the library with \(address)."
                )
            )
        }
    }

    /// On S3, the invite's key id and the line saying to delete the key if
    /// nobody uses the invite.
    @ViewBuilder
    private func keyNotes(_ invite: BridgeInvite) -> some View {
        if let keyLine = invite.access.keyLine, let unusedLine = invite.access.unusedInviteLine {
            Text(verbatim: keyLine)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .textSelection(.enabled)
            Text(verbatim: unusedLine)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
        }
    }
}
