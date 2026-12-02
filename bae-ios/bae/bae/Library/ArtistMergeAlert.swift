import BaeKit
import SwiftUI

/// The alert that asks which name the merge of the page's person, `name`, and
/// `other` keeps: a button that keeps each name, the person's preferred, and Cancel. A Keep
/// button hands its choice to `onMerge`.
struct ArtistMergeAlert: View {
    let name: String
    let other: BridgeArtistSummary
    @Binding
    var isPresented: Bool
    let onMerge: (BridgeKeptName) -> Void

    var body: some View {
        IosAlert(
            Text("Merge \(name) and \(other.name)?"),
            message: Text(
                "Their albums, tracks and credits show under one artist. Choose the name it keeps."
            ),
            isPresented: $isPresented,
            buttons: [
                IosAlertButton(Text("Keep \(name)"), preferred: true) {
                    onMerge(.this)
                },
                IosAlertButton(Text("Keep \(other.name)")) { onMerge(.other) },
                IosAlertButton(Text("Cancel")),
            ]
        )
    }
}
