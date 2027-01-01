@testable import IosComponentShots
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// The iOS components (`ios.component.<thing>.<state>`), each state a row
    /// of the component's `preview.html`, drawn at the row's size. Each
    /// component keeps its scenes in its capture file,
    /// `ShotScenes/Components/<Component>.swift`.
    static let componentScenes: [ShotScene] =
        [
            artworkScenes,
            avatarScenes,
            iosAccentPickerScenes,
            iosActivityButtonScenes,
            iosActivityScenes,
            iosAlbumGridScenes,
            iosAlbumHeaderScenes,
            iosAlbumTileScenes,
            iosAlertScenes,
            iosArtistGroupHeadingScenes,
            iosButtonScenes,
            iosCastRowScenes,
            iosCloudHomeScenes,
            iosContentUnavailableScenes,
            iosDetailScreenScenes,
            iosDisclosureScenes,
            iosDiscogsDataNoticeScenes,
            iosEditFormScenes,
            iosEditSectionScenes,
            iosErrorDetailsScenes,
            iosFullPlayerScenes,
            iosThumbnailStripScenes,
            iosInviteFieldsScenes,
            iosInviteScenes,
            iosKeptOnScenes,
            iosKeptPicturesScenes,
            iosLibraryRowScenes,
            iosLibraryScreenScenes,
            iosLightboxScenes,
            iosLinkedRecordsScenes,
            iosListHeadingScenes,
            iosListScenes,
            iosMatchCodeScenes,
            iosMoreMenuScenes,
            iosNavBarScenes,
            iosNoteScenes,
            iosNoticeScenes,
            iosNowPlayingBarScenes,
            iosOtherNamesScenes,
            iosPersonPageScenes,
            iosPictureSectionsScenes,
            iosPictureViewerScenes,
            iosPinControlScenes,
            iosPinFieldScenes,
            iosPinningRowScenes,
            iosPinningScreenScenes,
            iosPinsAtOnceScenes,
            iosPlaylistHeaderScenes,
            iosProgressScenes,
            iosProgressRingScenes,
            iosPullDownButtonScenes,
            iosQRScannerScenes,
            iosQueueSectionScenes,
            iosReleaseDetailsScenes,
            iosRestoreCodeScenes,
            iosRowScenes,
            iosS3KeyFieldsScenes,
            iosScanCodeScenes,
            iosScreenScenes,
            iosSectionScenes,
            iosSegmentedControlScenes,
            iosSheetScenes,
            iosSidePauseScenes,
            iosSourceFieldScenes,
            iosSpinnerScenes,
            iosStarsScenes,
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
            logoScenes,
            mergePreviewScenes,
            pictureTileScenes,
            playlistPictureScenes,
            siteMarkScenes,
            statusChipScenes,
        ]
        .flatMap { $0 }

    /// Every iOS scene, one for each board it is shot for.
    static let all: [ShotScene] =
        componentScenes + libraryScenes + libraryPageScenes + lackedPageScenes + settingsScenes
        + welcomeScenes
        + albumScenes + galleryScenes + playlistsScenes + searchScenes + syncScenes + playbackScenes
        + historyScenes + peopleScenes + personEditScenes + personPicturesScenes
        + personLightboxScenes
}
