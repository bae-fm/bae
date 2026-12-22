import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The sheet that asks for the S3 key a restore needs when its code holds
/// none. Cancel returns to the code; Add starts the restore.
struct MacWelcomeAddCodeS3Key: View {
    @CountsBody(MacWelcomeAddCodeS3Key.self)
    private var countsBody

    @Bindable
    var form: BootstrapCodeForm

    var body: some View {
        MacSheet(
            "S3 key",
            message: "Enter your credentials for your S3 storage.",
            width: 440
        ) {
            MacS3KeyFields(
                accessKey: $form.accessKey,
                secretKey: $form.secretKey
            ) {
                if let error = form.error {
                    MacNotice(error: error, look: .quiet)
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { form.clearReading() }
                    .keyboardShortcut(.cancelAction)
                MacButton("Add", kind: .primary) { form.start() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!form.ready)
            }
        }
        .countsLayout(countsBody)
    }
}
