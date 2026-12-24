import BaeKit
import BaeKitServices
import BaeKitViews
import SettingsWindow
import SwiftUI

/// The welcome window while a code is entered, scanned or resumed. Enter
/// code, and the S3 key a restore needs, are sheets over the first screen
/// (`background`); an invite's code goes on to the step that asks the
/// person's name, in the window; a running restore takes the whole window,
/// with Cancel while it can be cancelled, and a running join takes it with its
/// wait for approval, as a running pairing does with the number to check. A
/// join or pairing that ends without letting this device in takes it with one
/// step that says so. A restore or join that stops, or a code that doesn't
/// read, brings the sheet back with why.
/// Cancel on the sheet, or leaving the scanner, closes the screen.
struct MacWelcomeAddCode<Background: View>: View {
    @CountsBody(MacWelcomeAddCode.self)
    private var countsBody

    @State
    private var form: BootstrapCodeForm
    /// Whether the scanner shows in place of Enter code, as it does until a
    /// code is scanned.
    @State
    private var scanning: Bool
    /// Whether the person left the code sheet or the scanner: the sheet
    /// closes first, and then the screen.
    @State
    private var leaving = false
    private let scannerCamera: ScannerCamera
    private let onClose: () -> Void
    private let background: Background

    /// `scanning` opens the scanner as the screen appears. The screen keeps
    /// the first form it is handed for as long as it shows.
    init(
        form: BootstrapCodeForm,
        scanning: Bool,
        scannerCamera: @escaping ScannerCamera,
        onClose: @escaping () -> Void,
        @ViewBuilder background: () -> Background
    ) {
        _form = State(initialValue: form)
        _scanning = State(initialValue: scanning)
        self.scannerCamera = scannerCamera
        self.onClose = onClose
        self.background = background()
    }

    var body: some View {
        Group {
            switch form.stage {
            case .running:
                running
            case .pairingEnded:
                MacWelcomeAddThisDeviceEnded {
                    form.acknowledgeEnd()
                }
            case .joinEnded(let invite):
                MacWelcomeJoinEnded(inviter: invite.inviter) {
                    form.acknowledgeEnd()
                    // A join resumed at launch has no code screen to return to.
                    if case .resume = form.entry { onClose() }
                }
            case .askingName(let invite):
                MacWelcomeJoinName(
                    form: form,
                    libraryName: invite.libraryName,
                    onCancel: onClose
                )
            case .enteringCode:
                background
            }
        }
        // The sheet is on the view that stays through each step. SwiftUI closes
        // a sheet inside the window's layout pass when the view that presents
        // it goes, and the run loop that AppKit runs to close it can then crash
        // bae. While that view stays, SwiftUI closes the sheet after the pass.
        .sheet(
            isPresented: Binding(
                get: { form.stage == .enteringCode && !leaving },
                set: { if !$0 { leaving = true } }
            ),
            onDismiss: { if leaving { onClose() } }
        ) {
            // Escape presses each sheet's Cancel. When SwiftUI handles Escape
            // itself, it calls `onDismiss` with the sheet still up.
            sheet.interactiveDismissDisabled()
        }
        .onAppear { form.begin() }
        // Leaving stops a restore; a join's call is dropped and the join
        // resumes at bae's next start.
        .onDisappear { form.leave() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var running: some View {
        if let invite = form.attempt?.invite {
            // While the join's step shows, the join checks for approval every
            // few seconds.
            MacWelcomeJoinWaiting(
                invite: invite,
                status: form.status,
                steps: form.steps,
                error: form.error,
                cancellable: form.cancellable,
                onCancel: form.cancel
            )
            .onAppear { form.setWaitingScreenShown(true) }
            .onDisappear { form.setWaitingScreenShown(false) }
        }
        else if case .pair = form.attempt {
            // While the pairing's step shows, it checks for the other
            // device's approval every few seconds.
            MacWelcomeAddThisDeviceWaiting(
                status: form.status,
                steps: form.steps,
                cancellable: form.cancellable,
                onCancel: form.cancel
            )
            .onAppear { form.setWaitingScreenShown(true) }
            .onDisappear { form.setWaitingScreenShown(false) }
        }
        else {
            MacWelcomeAddCodeAdding(
                openSteps: form.openSteps,
                steps: form.steps,
                status: form.status,
                cancellable: form.cancellable,
                onCancel: form.cancel
            )
        }
    }

    @ViewBuilder
    private var sheet: some View {
        if scanning {
            MacWelcomeAddCodeScanning(
                camera: scannerCamera,
                onScan: { code in
                    scanning = false
                    form.acceptCode(code)
                },
                onDismiss: { leaving = true }
            )
        }
        else if form.attempt?.needsS3Key == true {
            MacWelcomeAddCodeS3Key(form: form)
        }
        else {
            MacWelcomeAddCodeEntering(form: form, leaving: $leaving)
        }
    }
}
