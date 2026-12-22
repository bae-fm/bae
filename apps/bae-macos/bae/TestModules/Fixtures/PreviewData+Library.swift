import BaeKit
import ScratchDefaults
import SwiftUI

@testable import LibraryKit
@testable import MacServices

// Fixtures for the library browse views: a `LibraryBrowseSession` builder.
extension PreviewData {
    // MARK: - Session

    /// A `LibraryBrowseSession` over `Library.stub()` — the detail-pane
    /// shots drive their content through `paneDetail`/`detail` props,
    /// so the session only supplies the selection state the panes read.
    @MainActor
    static func browseSession(uiStore: UiStore) -> LibraryBrowseSession {
        LibraryBrowseSession(
            library: .stub(),
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )
    }
}

extension PreviewData {
    /// A catalog cover's selection and image point to the same image set.
    public static func catalogCoverChoice(
        _ image: BridgeRemoteImageSet,
        source: BridgeCatalog
    ) -> BridgeCoverChoice {
        BridgeCoverChoice(
            selection: .remoteCover(
                selection: BridgeRemoteCoverSelection(
                    image: image,
                    source: source
                )
            ),
            image: .remote(image: image)
        )
    }
}
