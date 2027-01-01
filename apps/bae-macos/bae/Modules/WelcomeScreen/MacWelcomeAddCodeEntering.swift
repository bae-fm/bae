import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The sheet over the first screen that asks for a restore code or an invite
/// to a library. Continue reads the code: an invite joins, and a restore
/// starts, or asks for the S3 key first. A code that doesn't read, or a
/// restore or join that failed, says so under the field. After an attempt that
/// did not reach the computer that keeps the library, Try again runs it again.
struct MacWelcomeAddCodeEntering: View {
    @CountsBody(MacWelcomeAddCodeEntering.self)
    private var countsBody

    @Bindable
    var form: BootstrapCodeForm
    /// Set by Cancel. A binding, not a closure: SwiftUI compares it, so the
    /// screen under the sheet runs this body no second time.
    @Binding
    var leaving: Bool

    /// The join this device had under way, while the field is empty: its code
    /// is kept, so Join resumes it, and a code typed in its place joins that.
    private var resumedJoin: BridgeInviteInfo? {
        guard isEmpty, case .resume(_, let invite) = form.attempt else {
            return nil
        }
        return invite
    }

    private var isEmpty: Bool {
        form.codeInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    var body: some View {
        MacSheet(
            "Enter code",
            message: "Enter your restore code, or an invite to a library.",
            width: 400
        ) {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                if let resumedJoin {
                    MacRow("Library", value: resumedJoin.libraryName)
                }
                CodeField(form: form)
                if let decodeError = form.decodeError {
                    MacNotice(error: decodeError)
                }
                if form.error != nil {
                    MacWelcomeAttemptFailure(form: form)
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { leaving = true }
                    .keyboardShortcut(.cancelAction)
                CodePrimaryAction(
                    form: form,
                    resumes: resumedJoin != nil,
                    isEmpty: isEmpty
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The sheet's primary button. It reads what an attempt ended in itself, so an
/// attempt's start and end run this view and not the sheet around it.
private struct CodePrimaryAction: View {
    @CountsBody(CodePrimaryAction.self)
    private var countsBody

    let form: BootstrapCodeForm
    /// The button goes on with the join that this device had under way.
    let resumes: Bool
    /// No code is typed.
    let isEmpty: Bool

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if form.unreached != nil {
            MacButton("Try again", kind: .primary) { form.tryAgain() }
                .keyboardShortcut(.defaultAction)
        }
        else if resumes {
            MacButton("Join", kind: .primary) { form.start() }
                .keyboardShortcut(.defaultAction)
        }
        else {
            MacButton("Continue", kind: .primary) {
                form.continueWithTypedCode()
            }
            .keyboardShortcut(.defaultAction)
            .disabled(isEmpty)
        }
    }
}
