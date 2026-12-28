import BaeKit
import BaeKitServices
import BaeKitViews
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

    /// The Restore source file… sheet while it is open. It is presented here,
    /// on a view that stays, and not on the row that offers it: SwiftUI closes
    /// a sheet inside the window's layout pass when the view that presents it
    /// goes.
    @State
    private var restoring: RestoreFileSheetState?

    public var body: some View {
        VStack(spacing: 0) {
            StorageContentsInspector(
                initialSelectedFileId: initialSelectedFileId,
                restoring: $restoring
            )
        }
        .frame(
            minWidth: 360,
            idealWidth: 440,
            maxWidth: 440,
            maxHeight: .infinity,
            alignment: .top
        )
        .sheet(item: $restoring) { sheet in
            RestoreFileSheet(
                heading: MacFailedTransferRow.absence(of: sheet.missing),
                detail: nil,
                isPresented: { restoring == sheet },
                onDismiss: { restoring = nil }
            )
        }
        .countsLayout(countsBody)
    }
}

/// What the Restore source file… sheet is about while it is open: the file the
/// inspected release's upload waits for.
struct RestoreFileSheetState: Identifiable, Hashable {
    let missing: String

    var id: Self { self }
}
