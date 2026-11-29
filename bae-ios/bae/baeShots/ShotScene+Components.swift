import BaeKit
import SwiftUI

extension ShotScene {
    /// The iOS components (`ios.component.<thing>.<state>`), each state a row
    /// of the component's `preview.html`, drawn at the row's size. Each
    /// component keeps its scenes in its capture file,
    /// `Components/<Component>.swift`.
    static let componentScenes: [ShotScene] =
        [
            iosActivityScenes,
            iosActivityButtonScenes,
            iosAlbumGridScenes,
            iosAlbumHeaderScenes,
            iosAlbumTileScenes,
            iosAlertScenes,
            iosArtistGroupHeadingScenes,
            iosArtistOtherNamesScenes,
            iosButtonScenes,
            iosContentUnavailableScenes,
            iosDetailScreenScenes,
            iosErrorDetailsScenes,
            iosLibraryRowScenes,
            iosLibraryScreenScenes,
            iosListScenes,
            iosListHeadingScenes,
            iosMoreMenuScenes,
            iosNavBarScenes,
            iosNoticeScenes,
            iosNowPlayingBarScenes,
            iosProgressScenes,
            iosPullDownButtonScenes,
            iosRowScenes,
            iosScreenScenes,
            iosSectionScenes,
            iosSegmentedControlScenes,
            iosSheetScenes,
            iosSpinnerScenes,
            iosSwitchScenes,
            iosTextFieldScenes,
            iosTrackRowScenes,
            iosTransferLineScenes,
        ]
        .flatMap { $0 }

    /// The component scene `id`, which draws `view` at its preview row's
    /// size.
    static func component<Content: View>(
        _ id: String,
        @ViewBuilder _ view: @escaping @MainActor () -> Content
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) { ShotStage(view()) }
    }

    /// The component scene `id`, which draws `view` at its preview row's
    /// size with the board's pictures, once they have loaded.
    static func pictured<Content: View>(
        _ id: String,
        @ViewBuilder _ view: @escaping @MainActor () -> Content
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let images = BoardArtwork.store()
            return ShotStage(
                view().environment(images),
                isReady: { images.unansweredImages == 0 }
            )
        }
    }

    /// The board's picture of `name`, as a view draws it.
    nonisolated static func picture(_ name: String) -> ImageContent {
        .libraryImage(BoardArtwork.ref(name))
    }
}
