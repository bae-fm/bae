import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The Sync page's line after an S3 key call, until the person dismisses
/// it: a saved key, with the old key to delete in the provider's console
/// when the library recorded one, or why using the key failed after its
/// sheet closed.
struct S3KeyLineNotice: View {
    @CountsBody(S3KeyLineNotice.self)
    private var countsBody

    let line: S3KeyReplacement.Line
    let onDismiss: () -> Void

    var body: some View {
        Group {
            switch line {
            case .saved(let oldKey):
                IosNotice(
                    Text("Saved the new S3 key."),
                    subtitle: oldKey.map {
                        Text("Delete the old key, \($0), in your S3 provider’s console.")
                    },
                    tone: .info,
                    onDismiss: onDismiss
                )
            case .failed(let error):
                IosNotice(
                    Text("Could not use this key"),
                    subtitle: Text(verbatim: error.line),
                    tone: .danger,
                    onDismiss: onDismiss
                )
            }
        }
        .countsLayout(countsBody)
    }
}
