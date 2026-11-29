import BaeKit
import SwiftUI

/// The step after an invite's code reads: it asks the joining person's name,
/// which their join request carries, then joins; Join is off while the name
/// is blank. Back returns to the welcome. A name core refuses shows as the
/// step's error.
struct JoinNameStep: View {
    let libraryName: String
    @Binding
    var name: String
    let error: DisplayError?
    let canJoin: Bool
    let onJoin: () -> Void
    let onBack: () -> Void

    @FocusState
    private var focused: Bool

    var body: some View {
        IosScreen(Text("Join library"), back: Text("Back")) {
            IosStep(Text("You are invited to \(libraryName)"), top: true) {
                IosSection(Text("Your name"), flush: true) {
                    IosList {
                        IosTextField(
                            text: $name,
                            placeholder: Text("Appears on your profile, ratings and playlists")
                        )
                        .focused($focused)
                        .onSubmit { if canJoin { onJoin() } }
                    }
                }
                if let error {
                    IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                }
                IosButton(Text("Join"), large: true, off: !canJoin, action: onJoin)
            }
        }
        .environment(\.iosBack, onBack)
        .onAppear { focused = true }
    }
}

/// A join running. While it waits for approval, a step that says whom to
/// tell the code to, over the code and the line it waits on: no date, no
/// countdown and no Cancel, since its request may be sent. In every other
/// state, the library's name over what the join is doing, with Cancel while
/// it can be cancelled. Back leaves the screen, and the join goes on at
/// bae's next start.
struct JoinWaitingStep: View {
    let invite: BridgeInviteInfo
    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    let error: DisplayError?
    let cancellable: Bool
    let onCancel: () -> Void
    let onBack: () -> Void

    var body: some View {
        IosScreen(Text("Join library"), back: Text("Back")) {
            if case .waitingForApproval(let confirmation) = status {
                IosStep(Text("Tell \(invite.inviter) this code")) {
                    IosMatchCode(
                        confirmation,
                        waiting: Text("Waiting for \(invite.inviter) to let you in…")
                    )
                }
            }
            else {
                IosStep(Text(verbatim: invite.libraryName)) {
                    RunningLines(status: status, openSteps: nil, steps: steps)
                    if let error {
                        IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                    }
                    if cancellable {
                        IosButton(Text("Cancel"), kind: .tinted, action: onCancel)
                    }
                }
            }
        }
        .environment(\.iosBack, onBack)
    }
}

/// A join that ended without letting this iPhone in, whether the invite was
/// declined, cancelled or expired, or the device that made it is gone: one
/// step that says so and whom to ask for a new one. OK returns to the
/// welcome, as Back does.
struct JoinEndedStep: View {
    let inviter: String
    let onOK: () -> Void

    var body: some View {
        IosScreen(Text("Join library"), back: Text("Back")) {
            IosStep(
                Text("This invite has ended"),
                text: Text("Ask \(inviter) for a new one."),
                top: true
            ) {
                IosButton(Text("OK"), large: true, action: onOK)
            }
        }
        .environment(\.iosBack, onOK)
    }
}

/// This iPhone waiting to be added from another of the person's devices:
/// the code to check against the one that device shows, and the line it
/// waits on, with no Cancel, since the request may be sent. Until then, the
/// pairing's progress, as a restore's. Back leaves the screen, which ends
/// the pairing.
struct PairingWaitingStep: View {
    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    let cancellable: Bool
    let onCancel: () -> Void
    let onBack: () -> Void

    var body: some View {
        if case .waitingForApproval(let confirmation) = status {
            IosScreen(Text("Add device"), back: Text("Back")) {
                IosStep(
                    Text("Check that your other device shows this code"),
                    text: Text("Then add this device there.")
                ) {
                    IosMatchCode(
                        confirmation,
                        waiting: Text("Waiting for your other device…")
                    )
                }
            }
            .environment(\.iosBack, onBack)
        }
        else {
            CodeRunningStep(
                status: status,
                openSteps: nil,
                steps: steps,
                cancellable: cancellable,
                onCancel: onCancel
            )
        }
    }
}

/// A pairing that ended without letting this iPhone in, whether it was
/// declined, expired or closed on the other device: one step that says so
/// and what to do. OK returns to the welcome, as Back does.
struct PairingEndedStep: View {
    let onOK: () -> Void

    var body: some View {
        IosScreen(Text("Add device"), back: Text("Back")) {
            IosStep(
                Text("This code has ended"),
                text: Text("Open Add device on your other device for a new one."),
                top: true
            ) {
                IosButton(Text("OK"), large: true, action: onOK)
            }
        }
        .environment(\.iosBack, onOK)
    }
}

/// A restore running: the step it is on over a bar of how much of it is
/// done, or what it waits on, with Cancel while Cancel can stop it. It
/// takes the whole screen.
struct CodeRunningStep: View {
    let status: BridgeBootstrapStatus?
    let openSteps: LatestSource<BridgeOpenProgress>?
    let steps: LatestSource<BridgeBootstrapStep>?
    let cancellable: Bool
    let onCancel: () -> Void

    var body: some View {
        InProgressScreen {
            RunningLines(status: status, openSteps: openSteps, steps: steps)
            if cancellable {
                IosButton(Text("Cancel"), kind: .tinted, action: onCancel)
            }
        }
    }
}

/// The line a restore or join shows while it runs: the open's step, when it
/// opens this iPhone's own copy, else the counted step it runs, else what it
/// waits on beside a spinner.
struct RunningLines: View {
    let status: BridgeBootstrapStatus?
    let openSteps: LatestSource<BridgeOpenProgress>?
    let steps: LatestSource<BridgeBootstrapStep>?

    var body: some View {
        IosProgressContainer(steps: openSteps) {
            IosProgressContainer(steps: steps) {
                BootstrapStatusLine(status: status, waiting: nil)
                    .frame(maxWidth: .infinity)
            }
        }
    }
}
