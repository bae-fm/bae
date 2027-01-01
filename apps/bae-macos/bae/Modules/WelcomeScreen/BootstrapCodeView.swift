import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import MacComponents
import SettingsWindow
import SwiftUI

/// Restores a library over this device's copy, or from a code saved in iCloud
/// Keychain. The code is typed, pasted or scanned, or is the saved one; it
/// is read when the person chooses Restore. coven runs any provider sign-in in the browser.
public struct BootstrapCodeView: View {
    @CountsBody(BootstrapCodeView.self)
    private var countsBody

    private let scannerCamera: ScannerCamera
    let onBack: () -> Void

    @State
    private var form: BootstrapCodeForm
    @State
    private var showScanner = false
    /// Asks for the keyboard in the code field, which the scanner's Enter code
    /// goes back to.
    @State
    private var codeFocus = FieldFocus()
    private let screen: Screen

    /// What the screen says for each entry it is made for.
    private enum Screen {
        case restoreSaved
        case restoreOver(warning: BridgeMessage)
        case finishRestore

        init(_ entry: BootstrapCodeForm.Entry) {
            switch entry {
            case .restoreSaved: self = .restoreSaved
            case .restoreOver(_, let warning):
                self = .restoreOver(warning: warning)
            case .finishRestore: self = .finishRestore
            case .code, .resume, .resumeRestore:
                preconditionFailure(
                    "the code sheets show this entry, not this screen"
                )
            }
        }
    }

    public init(
        form: BootstrapCodeForm,
        scannerCamera: @escaping ScannerCamera,
        onBack: @escaping () -> Void
    ) {
        _form = State(initialValue: form)
        screen = Screen(form.entry)
        self.scannerCamera = scannerCamera
        self.onBack = onBack
    }

    public var body: some View {
        codeForm
            .onAppear { form.begin() }
            // Leaving stops a restore.
            .onDisappear { form.leave() }
            .countsLayout(countsBody)
    }

    private var codeForm: some View {
        // The buttons' actions hold the form alone, not this view, so a button
        // runs its body again only when what it shows changes.
        let form = form
        return VStack(spacing: 0) {
            Text(title)
                .themeText(.title)
                .padding(.top, ThemeSpace.section)
                .padding(.bottom, ThemeSpace.line)
            subtitle
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
                .multilineTextAlignment(.center)
                .padding(.bottom, ThemeSpace.edge)
            Form {
                codeSection
                if let attempt = form.attempt {
                    AttemptDetailsSection(attempt: attempt, form: form)
                }
            }
            .formStyle(.grouped)
            .disabled(form.isRunning)
            if form.error != nil {
                MacWelcomeAttemptFailure(form: form)
                    .padding(.horizontal)
                    .padding(.bottom, ThemeSpace.related)
            }
            if let status = form.status {
                MacProgressContainer(steps: form.openSteps) {
                    MacProgressContainer(steps: form.steps) {
                        BootstrapStatusView(status: status)
                    }
                }
                .padding(.horizontal)
                .padding(.bottom, ThemeSpace.group)
            }
            HStack(spacing: ThemeSpace.group) {
                MacButton(form.isRunning ? "Cancel" : "Back") {
                    if form.isRunning {
                        form.cancel()
                    }
                    else {
                        onBack()
                    }
                }
                if form.unreached != nil, !form.isRunning {
                    MacButton("Try again", kind: .primary) { form.tryAgain() }
                        .keyboardShortcut(.defaultAction)
                }
                else {
                    MacButton(primaryTitle, kind: .primary) { form.submit() }
                        .disabled(!form.canContinue)
                        .keyboardShortcut(.defaultAction)
                }
            }
            .padding(.bottom, ThemeSpace.section)
        }
        .padding(.horizontal)
        .sheet(isPresented: $showScanner) {
            MacWelcomeAddCodeScanning(
                camera: scannerCamera,
                onScan: { code in
                    form.acceptCode(code)
                    showScanner = false
                },
                onEnterCode: {
                    showScanner = false
                    codeFocus.request()
                },
                onDismiss: { showScanner = false }
            )
        }
    }

    private var title: LocalizedStringKey {
        switch screen {
        case .restoreSaved: "Restore from iCloud Keychain"
        case .restoreOver: "Restore this library"
        case .finishRestore: "Finish restoring this library"
        }
    }

    private var subtitle: Text {
        switch screen {
        case .restoreSaved:
            Text("Restore with the code saved in iCloud Keychain.")
        case .restoreOver(let warning):
            Text(warning.localizedLine)
        case .finishRestore:
            Text(
                BridgeErrorCategory.replacementUnfinished(by: .restore)
                    .localizedLine
            )
        }
    }

    private var primaryTitle: LocalizedStringKey {
        switch screen {
        case .restoreSaved, .restoreOver: "Restore"
        case .finishRestore: "Finish restoring"
        }
    }

    @ViewBuilder
    private var codeSection: some View {
        if let saved = form.saved {
            MacSection("Saved restore code") {
                MacRow("Library", value: saved.info.name)
            }
        }
        else {
            MacSection("Code") {
                CodeField(form: form, focus: codeFocus)
                MacButton("Scan") { showScanner = true }
                if let decodeError = form.decodeError {
                    MacNotice(error: decodeError)
                }
            }
        }
    }
}

/// What the code says, and the S3 key a restore needs when none came with
/// the code.
private struct AttemptDetailsSection: View {
    @CountsBody(AttemptDetailsSection.self)
    private var countsBody

    let attempt: BootstrapAttempt
    /// Where the S3 key goes. The section takes the form and makes its own
    /// bindings, so a screen that draws again leaves the section as it is.
    @Bindable
    var form: BootstrapCodeForm

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacSection {
            switch attempt {
            case .restoreSaved:
                EmptyView()
            case .restore(_, let metadata), .pair(_, let metadata):
                signInNote(metadata)
                if metadata.s3Key == .held {
                    Text("Your S3 access key came with the scanned code.")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            case .join(_, let invite), .resume(_, let invite):
                MacRow("Library", value: invite.libraryName)
                signInNote(invite.metadata)
            }
            if attempt.needsS3Key {
                MacS3KeyFields(
                    accessKey: $form.accessKey,
                    secretKey: $form.secretKey
                )
            }
        }
    }

    @ViewBuilder
    private func signInNote(_ metadata: BridgeCodeMetadata) -> some View {
        if metadata.oauthAccess != nil {
            Text(
                "You will sign in to \(metadata.provider.displayName) in your browser."
            )
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
        }
    }
}
