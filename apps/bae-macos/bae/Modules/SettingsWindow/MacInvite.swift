import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The invite's sheet: while sync shares the library with the invited address,
/// or makes an invite that names nobody, a bar saying so, or what holds it; while that waits for this Mac to reach
/// its storage, that the code shows once it is online and the library is
/// shared with the address; then the code to scan or enter on their device. Cancel invite sits beside Done.
struct MacInvite: View {
    @CountsBody(MacInvite.self)
    private var countsBody

    let invite: BridgeInvite
    /// The name of the storage provider the library is shared through.
    let providerName: String
    let error: DisplayError?
    /// The computer that keeps the library, while it does not answer.
    var computerAway: String?
    let busy: Bool
    let onCancelInvite: () -> Void
    let onDone: () -> Void

    var body: some View {
        MacSheet(
            "Invite",
            message: waitsForStorage
                ? invite.label.map {
                    "The code shows here once this Mac is online and \(providerName) has shared the library with \($0)."
                } : nil,
            width: 440
        ) {
            // The sheet's own line says what it waits on, so nothing sits
            // between that line and the buttons.
            if !waitsForStorage || error != nil {
                VStack(alignment: .leading, spacing: ThemeSpace.group) {
                    switch invite.shown {
                    case .granting: granting
                    // The sheet's line says what a grant to an address waits
                    // on.
                    case .waitingForStorage:
                        if invite.label == nil { granting }
                    case .code(let code, _):
                        shown(code)
                        if let computerAway {
                            ComputerAwayNotice(computer: computerAway)
                        }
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

    /// The sheet's line says what the invite waits on: this Mac reaching its
    /// storage, to share the library with the invited address.
    private var waitsForStorage: Bool {
        if case .waitingForStorage = invite.shown {
            invite.label != nil
        }
        else {
            false
        }
    }

    /// A refused check or a failed grant says why; cancelling ends the invite.
    @ViewBuilder
    private var granting: some View {
        if let held = invite.held {
            MacNotice(
                error: DisplayError(pending: held.reason),
                look: .quiet
            )
        }
        else {
            MacProgress(
                title: invite.label.map {
                    String(localized: "Sharing the library with \($0)…")
                } ?? localizedCoreString("core.invite.making"),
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

/// The invite's sheet while bae can't read the invite: why, and why a cancel
/// of it failed if one did. It offers no Cancel invite.
struct MacInviteUnread: View {
    @CountsBody(MacInviteUnread.self)
    private var countsBody

    let failure: DisplayError
    let cancelFailure: DisplayError?
    let onDone: () -> Void

    var body: some View {
        MacSheet("Invite", width: 440) {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                MacNotice(error: failure, look: .quiet)
                if let cancelFailure {
                    MacNotice(error: cancelFailure, look: .quiet)
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Done", kind: .primary, action: onDone)
                    .keyboardShortcut(.defaultAction)
            }
        }
        .countsLayout(countsBody)
    }
}
