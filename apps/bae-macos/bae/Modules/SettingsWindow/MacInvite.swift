import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The invite's sheet: while sync shares the library with the invited address,
/// a bar saying so, or what holds it; while this Mac is offline, that the code
/// shows once it is online and the library is shared; then the code to scan or
/// enter on their device. Cancel invite sits beside Done.
struct InviteCodeSheetContent: View {
    @CountsBody(InviteCodeSheetContent.self)
    private var countsBody

    let invite: BridgeInvite
    /// The name of the storage provider the library is shared through.
    let providerName: String
    /// Whether the sync state says this Mac can't reach its storage.
    let offline: Bool
    let error: DisplayError?
    let busy: Bool
    let onCancelInvite: () -> Void
    let onDone: () -> Void

    var body: some View {
        MacSheet(
            "Invite",
            message: waitingOffline
                ? "The code shows here once this Mac is online and \(providerName) has shared the library with \(invite.label)."
                : nil,
            width: 440
        ) {
            // The sheet's own line says what it waits on, so nothing sits
            // between that line and the buttons.
            if !waitingOffline || error != nil {
                VStack(alignment: .leading, spacing: ThemeSpace.group) {
                    switch invite.shown {
                    case .granting: granting
                    case .code(let code, _): shown(code)
                    }
                    if let error {
                        MacNotice(error: error, look: .quiet)
                    }
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel invite", action: onCancelInvite)
                    .disabled(busy)
                MacButton("Done", kind: .primary, action: onDone)
                    .keyboardShortcut(.defaultAction)
            }
        }
        .countsLayout(countsBody)
    }

    /// Sync hasn't shared the library with the invited address, and this Mac
    /// can't reach its storage, which the sheet says in place of a bar.
    private var waitingOffline: Bool {
        guard case .granting = invite.shown else { return false }
        return offline && invite.held == nil
    }

    /// A refused check or a failed grant says why; cancelling ends the invite.
    @ViewBuilder
    private var granting: some View {
        if let held = invite.held {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                MacErrorLine(localizedCoreString(held.reason.key))
                if let detail = held.reason.detail {
                    Text(detail)
                        .themeText(.mono)
                        .foregroundStyle(Theme.textSecondary)
                        .textSelection(.enabled)
                }
            }
        }
        else if !offline {
            MacProgress(
                title: String(
                    localized: "Sharing the library with \(invite.label)…"
                ),
                bar: ProgressTrackBar(progress: nil)
            )
        }
    }

    private func shown(_ code: String) -> some View {
        VStack(spacing: ThemeSpace.edge) {
            // The person beside the admin scans it; one elsewhere gets it
            // copied or shared.
            MacScanCode(
                instruction: "Scan or enter the code on their device.",
                qr: code,
                code: code
            )
            if let keyLine = invite.access.keyLine,
                let unusedLine = invite.access.unusedInviteLine
            {
                Text(verbatim: keyLine)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .textSelection(.enabled)
                Text(verbatim: unusedLine)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .multilineTextAlignment(.center)
            }
        }
    }
}
