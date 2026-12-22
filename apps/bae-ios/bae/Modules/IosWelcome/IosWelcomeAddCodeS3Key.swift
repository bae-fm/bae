import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The sheet that asks for the S3 key a restore needs when its code holds
/// none, over the access key's two fields, the keyboard up for the first one
/// left to fill: Cancel goes back (`onCancel`), and Add, off until both
/// fields hold something, starts the restore.
struct IosWelcomeAddCodeS3Key: View {
    @CountsBody(IosWelcomeAddCodeS3Key.self)
    private var countsBody

    @Bindable
    var form: BootstrapCodeForm
    let onCancel: () -> Void

    @FocusState
    private var focus: IosS3KeyField?

    /// The sheet's height, as the board draws it.
    private static var height: CGFloat { 400 }

    /// The width of the fields' titles, which "Secret access key" needs.
    private static var titleWidth: CGFloat { 150 }

    var body: some View {
        IosSheet(
            Text("S3 key"),
            end: .action(Text("Add"), off: !form.ready) { form.start() },
            onCancel: onCancel,
            height: IosSheetHeight(points: Self.height, aboveKeyboard: true)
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
                        .focused($focus, equals: .id)
                        IosTextField(
                            text: $form.secretKey,
                            placeholder: Text(verbatim: ""),
                            title: Text("Secret access key"),
                            titleWidth: Self.titleWidth,
                            kind: .secret
                        )
                        .focused($focus, equals: .secret)
                    }
                }
                if let error = form.error {
                    IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                        .padding(.horizontal, ThemeSpace.page)
                }
            }
        }
        // The caret starts in the first field left to fill.
        .onAppear { focus = form.accessKey.isEmpty ? .id : .secret }
        .countsLayout(countsBody)
    }
}
