import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The Add device sheet as Your devices and the person's menu open it: it
/// starts a pairing as it opens and shows the QR code the new device scans
/// and the code to type there instead. While it shows the code, it follows
/// the pairing's status: a new device's request replaces the code with the
/// number to compare, and once the device is in the sheet says so. The view
/// that presents it closes its `pairing` as the sheet is dismissed, which
/// ends the pairing.
public struct MacSettingsAddDevice: View {
    @CountsBody(MacSettingsAddDevice.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var store
    @Environment(Sync.self)
    private var sync
    @Environment(SyncStatusStore.self)
    private var syncStatus
    @Environment(\.commandCount)
    private var commandCount
    let pairing: AddDevicePairing
    let onDismiss: () -> Void

    public init(
        pairing: AddDevicePairing,
        onDismiss: @escaping () -> Void
    ) {
        self.pairing = pairing
        self.onDismiss = onDismiss
    }

    public var body: some View {
        MacSettingsAddDeviceContent(
            phase: pairing.phase,
            face: pairing.face,
            busy: { pairing.isDeciding },
            error: pairing.decisionError,
            computerAway: syncStatus.shown?.computerAway,
            onApprove: {
                pairing.decide(
                    with: sync.addDevice.approve,
                    counting: commandCount
                )
            },
            onDecline: {
                pairing.decide(
                    with: sync.addDevice.decline,
                    counting: commandCount
                )
            },
            onDismiss: onDismiss
        )
        .readOnAppear {
            pairing.open(sync: sync, store: store, counting: commandCount)
        }
        .onChange(of: pairing.face) { _, face in
            if face == .declined { onDismiss() }
        }
        .countsLayout(countsBody)
    }
}

/// The sheet's face, by where the pairing is: a new device's request, to
/// add when its screen shows the number; the name of the device that was
/// added; or until then the code to scan or type, a spinner while it starts,
/// why it couldn't, or why its status can't be read.
struct MacSettingsAddDeviceContent: View {
    @CountsBody(MacSettingsAddDeviceContent.self)
    private var countsBody

    let phase: AddDevicePairing.Phase
    let face: AddDeviceFace
    /// Whether a decision on the request runs, which Decline and Add read.
    let busy: () -> Bool
    let error: DisplayError?
    /// The computer that keeps the library, while it does not answer.
    var computerAway: String?
    let onApprove: () -> Void
    let onDecline: () -> Void
    let onDismiss: () -> Void

    var body: some View {
        Group {
            if case .request(let deviceName, let confirmation) = face {
                MacSheet(
                    "\(deviceName) wants to join",
                    message: "Add it if its screen shows this code:",
                    width: 440
                ) {
                    VStack(alignment: .leading, spacing: ThemeSpace.group) {
                        MacMatchCode(code: confirmation, dialog: true)
                        if let error {
                            MacNotice(error: error, look: .quiet)
                        }
                    }
                } footer: {
                    MacSettingsAddDeviceAnswers(
                        busy: busy,
                        onApprove: onApprove,
                        onDecline: onDecline
                    )
                }
            }
            else {
                MacSheet("Add a device", width: 440) {
                    content
                } footer: {
                    MacSheetFooter {
                        MacButton("Done", kind: .primary, action: onDismiss)
                            .keyboardShortcut(.defaultAction)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        switch face {
        case .added(let name):
            Text("\(name) added")
                .themeText(.body)
        case .adding(let name):
            MacSpinner("Adding \(name)…")
        case .expired, .forgotten:
            Text("This code has ended")
                .themeText(.body)
            Text("Choose Add device again for a new one.")
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
        case .unreadable(let error):
            MacNotice(error: error, look: .quiet)
        case .refused:
            Text(
                "The new device’s request was refused, so it was not added. Try again with a new code."
            )
            .themeText(.body)
        case .code, .request, .declined:
            switch phase {
            case .starting:
                MacSpinner("Making a code for your new device…")
            case .started(let started):
                // Copy and Share hand out the code to type; the QR code holds
                // the key on S3, so a device that scans it asks for none.
                MacScanCode(
                    instruction: "Scan or enter the code on the new device.",
                    qr: started.adding.qrText,
                    code: started.adding.code
                )
                if let computerAway {
                    ComputerAwayNotice(computer: computerAway)
                }
            case .failed(let error):
                MacNotice(error: error, look: .quiet)
            }
        }
    }
}

/// Decline and Add under a new device's request, both off while a decision
/// runs.
private struct MacSettingsAddDeviceAnswers: View {
    @CountsBody(MacSettingsAddDeviceAnswers.self)
    private var countsBody

    let busy: () -> Bool
    let onApprove: () -> Void
    let onDecline: () -> Void

    var body: some View {
        let off = busy()
        MacSheetFooter {
            MacButton("Decline", action: onDecline)
                .disabled(off)
            MacButton("Add", kind: .primary, action: onApprove)
                .keyboardShortcut(.defaultAction)
                .disabled(off)
        }
        .countsLayout(countsBody)
    }
}
