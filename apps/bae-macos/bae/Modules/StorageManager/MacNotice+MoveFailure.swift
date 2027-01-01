import BaeKit
import BaeKitViews
import Foundation
import MacServices

extension MacNotice {
    /// A failed move to the library's `home`, the cloud or the computer that
    /// keeps the library, as the Storage Manager's inspector and a release's
    /// Storage sheet say it: the file whose original changed since
    /// import, Details when coven kept the error, and Cancel upload, which
    /// ends the move.
    public init(
        moveFailure: BridgeMoveFailure,
        home: LibraryHome,
        look: NoticeLook = .filled,
        onCancel: @escaping () -> Void
    ) {
        let title = home.moveFailedLabel
        self.init(
            title: title,
            advice: String(
                localized: "\(moveFailure.changed) changed since import."
            ),
            error: DisplayError(line: title, detail: moveFailure.detail),
            look: look,
            action: ErrorAction("Cancel upload", perform: onCancel),
            buttons: .below
        )
    }
}
