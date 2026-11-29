import BaeKit
import SwiftUI

/// The sheet over the welcome that asks for a restore code or an invite:
/// Continue, off until the field holds something, reads the code, and an
/// invite then asks the person's name while a restore starts, or asks for
/// the S3 key first. The field shows the code in groups of four. A code that
/// doesn't read, and a restore or join that failed, say so under the field.
/// A join this iPhone had under way, whose code bae kept, offers Join while
/// the field is empty, which resumes it.
struct EnterCodeSheet: View {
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

    var body: some View {
        IosSheet(Text("Enter code"), end: action) {
            ScrollView {
                IosSection(note: Text("Enter your restore code, or an invite to a library.")) {
                    IosList {
                        if let resumedJoin {
                            IosRow(Text("Library"), value: Text(verbatim: resumedJoin.libraryName))
                        }
                        IosTextField(
                            text: Binding(
                                get: { form.codeInput },
                                set: { form.edit(code: $0) }
                            ),
                            placeholder: Text("Restore code or invite"),
                            kind: .code
                        )
                        .focused($focused)
                    }
                }
                ForEach(notices, id: \.line) { error in
                    IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                        .padding(.horizontal, ThemeSpace.page)
                }
            }
        }
        .onAppear { focused = true }
    }

    /// Why the code didn't read, and why the restore or join failed.
    private var notices: [DisplayError] {
        [form.decodeError, form.error].compactMap { $0 }
    }

    private var action: IosSheetEnd {
        if resumedJoin != nil {
            return .action(Text("Join"), off: false) { form.start() }
        }
        return .action(Text("Continue"), off: isEmpty || form.isRunning) {
            form.acceptCode(form.codeInput)
        }
    }
}

/// The sheet that asks for the S3 key a restore needs when its code holds
/// none, over the access key's two fields: Cancel goes back (`onCancel`),
/// and Add, off until both fields hold something, starts the restore.
struct S3KeySheet: View {
    @Bindable
    var form: BootstrapCodeForm
    let onCancel: () -> Void

    /// The width of the fields' titles, which "Secret access key" needs.
    private static var titleWidth: CGFloat { 150 }

    var body: some View {
        IosSheet(
            Text("S3 key"),
            end: .action(Text("Add"), off: !form.ready) { form.start() },
            onCancel: onCancel
        ) {
            ScrollView {
                IosSection(note: Text("Enter your credentials for your S3 storage.")) {
                    IosList {
                        IosTextField(
                            text: $form.accessKey,
                            placeholder: Text(verbatim: ""),
                            title: Text("Access key ID"),
                            titleWidth: Self.titleWidth
                        )
                        IosTextField(
                            text: $form.secretKey,
                            placeholder: Text(verbatim: ""),
                            title: Text("Secret access key"),
                            titleWidth: Self.titleWidth,
                            kind: .secret
                        )
                    }
                }
                if let error = form.error {
                    IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                        .padding(.horizontal, ThemeSpace.page)
                }
            }
        }
    }
}
