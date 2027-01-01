import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The sheet over the welcome that asks for a restore code or an invite:
/// Continue, off until the field holds something, reads the code, and an
/// invite then asks the person's name while a restore starts, or asks for
/// the S3 key first. The field shows the code in groups of four. A code that
/// doesn't read, and a restore or join that failed, say so under the field.
/// One that did not reach the computer that keeps the library offers Try
/// again in Continue's place, until the person changes the code, and opens with
/// the keyboard down. A join this iPhone had under way, whose code bae kept,
/// offers Join while the field is empty, which resumes it.
struct IosWelcomeAddCodeEntering: View {
    @CountsBody(IosWelcomeAddCodeEntering.self)
    private var countsBody

    @Bindable
    var form: BootstrapCodeForm

    @FocusState
    private var focused: Bool

    /// The join this iPhone had under way, while the field is empty.
    private var resumedJoin: BridgeInviteInfo? {
        guard isEmpty, case .resume(_, let invite) = form.attempt else {
            return nil
        }
        return invite
    }

    private var isEmpty: Bool {
        form.codeInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    /// The sheet's height, as the boards draw it: above the keyboard, and
    /// with the keyboard down, taller, while it says that the computer does
    /// not answer.
    private var height: IosSheetHeight {
        form.stoppedUnreached == nil
            ? IosSheetHeight(points: 400, aboveKeyboard: true)
            : IosSheetHeight(points: 440)
    }

    var body: some View {
        IosSheet(
            Text("Enter code"),
            end: action,
            height: height
        ) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection(note: Text("Enter your restore code, or an invite to a library.")) {
                        IosList {
                            if let resumedJoin {
                                IosRow(
                                    Text("Library"),
                                    value: Text(verbatim: resumedJoin.libraryName)
                                )
                            }
                            IosTextField(
                                text: $form.typedCode,
                                placeholder: Text("Restore code or invite"),
                                label: Text("Restore code or invite"),
                                kind: .code
                            )
                            .focused($focused)
                            .onAppear { focused = form.stoppedUnreached == nil }
                        }
                    }
                    if let unreached = form.stoppedUnreached {
                        IosSection {
                            IosWelcomeUnreachedNotice(unreached: unreached)
                        }
                    }
                }
                if form.stoppedUnreached == nil {
                    ForEach(notices, id: \.line) { error in
                        IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                            .padding(.horizontal, ThemeSpace.page)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// Why the code didn't read, and why the restore or join failed.
    private var notices: [DisplayError] {
        [form.decodeError, form.error].compactMap { $0 }
    }

    private var action: IosSheetEnd {
        if form.stoppedUnreached != nil {
            return .action(Text("Try again"), off: false) { form.tryAgain() }
        }
        if resumedJoin != nil {
            return .action(Text("Join"), off: false) { form.start() }
        }
        return .action(Text("Continue"), off: isEmpty || form.isRunning) {
            form.continueWithTypedCode()
        }
    }
}

extension BootstrapCodeForm {
    /// The code fields keep the same binding while the form reads the code.
    var typedCode: String {
        get { codeInput }
        set { edit(code: newValue) }
    }
}
