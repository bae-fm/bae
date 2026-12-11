import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The selected release's files and their live transfer activity.
public struct StorageInspector: View {
    @CountsBody(StorageInspector.self)
    private var countsBody

    /// The file whose details open with the first release shown.
    let initialSelectedFileId: String?

    public init(initialSelectedFileId: String?) {
        self.initialSelectedFileId = initialSelectedFileId
    }

    @Environment(StorageManagerStore.self)
    private var storageManagerStore

    public var body: some View {
        VStack(spacing: 0) {
            // The inspector shows a release only when the list holds exactly
            // one of the selected releases, so it never shows a release the
            // list does not show.
            if let releaseId = storageManagerStore.soleRelease {
                StorageContentsInspector(
                    releaseId: releaseId,
                    initialSelectedFileId: initialSelectedFileId
                )
            }
            else {
                MacContentUnavailable(title: "Select a release")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(
            minWidth: 360,
            idealWidth: 440,
            maxWidth: 440,
            maxHeight: .infinity,
            alignment: .top
        )
        .countsLayout(countsBody)
    }
}
