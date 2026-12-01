import BaeKit
import SwiftUI

extension ShotScene {
    /// The iOS components (`ios.component.<thing>.<state>`), each state a row
    /// of the component's `preview.html`, drawn at the row's size. Each
    /// component keeps its scenes in its capture file,
    /// `Components/<Component>.swift`.
    static let componentScenes: [ShotScene] =
        [
            iosAccentPickerScenes,
            iosActivityButtonScenes,
            iosActivityScenes,
            iosAlbumGridScenes,
            iosAlbumHeaderScenes,
            iosAlbumTileScenes,
            iosAlertScenes,
            iosArtistGroupHeadingScenes,
            iosArtistOtherNamesScenes,
            iosButtonScenes,
            iosCastRowScenes,
            iosCloudHomeScenes,
            iosContentUnavailableScenes,
            iosDetailScreenScenes,
            iosDisclosureScenes,
            iosErrorDetailsScenes,
            iosGalleryStripScenes,
            iosInviteFieldsScenes,
            iosInviteScenes,
            iosLibraryRowScenes,
            iosLibraryScreenScenes,
            iosLightboxScenes,
            iosListHeadingScenes,
            iosListScenes,
            iosMatchCodeScenes,
            iosMoreMenuScenes,
            iosNavBarScenes,
            iosNoteScenes,
            iosNoticeScenes,
            iosNowPlayingBarScenes,
            iosPinControlScenes,
            iosPinningRowScenes,
            iosPinningScreenScenes,
            iosPinsAtOnceScenes,
            iosProgressScenes,
            iosPullDownButtonScenes,
            iosQRScannerScenes,
            iosReleaseDetailsScenes,
            iosReleasePickerScenes,
            iosRestoreCodeScenes,
            iosRowScenes,
            iosS3KeyFieldsScenes,
            iosScanCodeScenes,
            iosScreenScenes,
            iosSectionScenes,
            iosSegmentedControlScenes,
            iosSheetScenes,
            iosSpinnerScenes,
            iosStepScenes,
            iosStorageUsageScenes,
            iosSwitchScenes,
            iosSyncStatusScenes,
            iosTextFieldScenes,
            iosTrackCreditsScenes,
            iosTrackRowScenes,
            iosTransferLineScenes,
            iosUploadLineScenes,
            iosUsageKeyScenes,
            iosWelcomeActionsScenes,
            iosWelcomeHomeScenes,
            statusChipScenes,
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
            ShotStage(view(), images: BoardArtwork.store())
        }
    }

    /// The board's picture of `name`, as a view draws it.
    nonisolated static func picture(_ name: String) -> ImageContent {
        .libraryImage(BoardArtwork.ref(name))
    }
}
