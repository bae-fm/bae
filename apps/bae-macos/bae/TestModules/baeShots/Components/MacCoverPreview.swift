import BaeKit
import SwiftUI

@testable import ImportConfirmation
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macCoverPreviewScenes: [ShotScene] = [
        coverPreviewScene("mac.component.cover-preview.first", position: 1),
        coverPreviewScene(
            "mac.component.cover-preview.booklet-spread",
            position: 1,
            spread: true
        ),
        coverPreviewScene(
            "mac.component.cover-preview.saved-cover",
            position: 1,
            isCover: true
        ),
    ]

    /// The preview of `front.jpg`, the `position`th of six images, between
    /// the arrows that step to its neighbors; with Use as cover off while it
    /// is the saved cover.
    private static func coverPreviewScene(
        _ id: String,
        position: Int,
        isCover: Bool = false,
        spread: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: 440,
            height: 560,
            images: coverImages()
        ) {
            CoverPreviewStage(
                picture: coverPicture(
                    "front.jpg",
                    isCover: isCover,
                    spread: spread
                ),
                position: position - 1
            )
            .frame(width: 400 - 2 * ThemeSpace.section)
            .padding(ThemeSpace.section)
            .background(Theme.well)
        }
    }
}

/// `MacCoverPreview` with the keyboard focus binding the gallery owns, among
/// six images.
private struct CoverPreviewStage: View {
    let picture: GalleryPicture
    let position: Int

    @FocusState
    private var focused: Bool

    var body: some View {
        MacCoverPreview(
            picture: picture,
            position: position,
            count: 6,
            neighbors: LightboxNeighbors(
                previous: .file(fileId: "disc.jpg"),
                next: .file(fileId: "back.jpg")
            ),
            canUse: !picture.isCover,
            isSaving: false,
            previewFocused: $focused,
            onOpenLightbox: {},
            onFocus: { _ in },
            onUse: {}
        )
    }
}
