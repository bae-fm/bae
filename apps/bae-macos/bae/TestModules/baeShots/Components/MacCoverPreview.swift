import BaeKit
import SwiftUI

@testable import Fixtures
@testable import ImportConfirmation
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static var macCoverPreviewScenes: [ShotScene] {
        [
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
            coverPreviewScene(
                "mac.component.cover-preview.lone-picture",
                position: 1,
                count: 1
            ),
            component(
                "mac.component.cover-preview.no-picture",
                width: 440,
                height: 560
            ) {
                // The pane the gallery gives the message: 240 points high, the
                // least the message takes.
                stagedPreview(picture: nil, position: 0, count: 0, height: 240)
            },
            component(
                "mac.component.cover-preview.from-discogs",
                width: 440,
                height: 560,
                images: coverImages()
            ) {
                stagedPreview(
                    picture: coverPicture("Front"),
                    position: 1,
                    count: 6,
                    discogsPage: PreviewData.record(.discogs, "1").url
                )
            },
        ]
    }

    /// The preview of `front.jpg`, the `position`th of `count` images, between
    /// the arrows that step to its neighbors, which a lone image lacks; with
    /// Use as cover off while it is the saved cover.
    private static func coverPreviewScene(
        _ id: String,
        position: Int,
        count: Int = 6,
        isCover: Bool = false,
        spread: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: 440,
            height: 560,
            images: coverImages()
        ) {
            stagedPreview(
                picture: coverPicture(
                    "front.jpg",
                    isCover: isCover,
                    spread: spread
                ),
                position: position - 1,
                count: count
            )
        }
    }

    /// The preview as wide as the gallery gives it, on the well.
    private static func stagedPreview(
        picture: GalleryPicture?,
        position: Int,
        count: Int,
        height: CGFloat? = nil,
        discogsPage: URL? = nil
    ) -> some View {
        CoverPreviewStage(
            picture: picture,
            position: position,
            count: count,
            discogsPage: discogsPage
        )
        .frame(width: 400 - 2 * ThemeSpace.section, height: height)
        .padding(ThemeSpace.section)
        .background(Theme.well)
    }
}

/// `MacCoverPreview` with the keyboard focus binding the gallery owns, among
/// `count` images, with arrows to step between them when there are several.
private struct CoverPreviewStage: View {
    let picture: GalleryPicture?
    let position: Int
    let count: Int
    let discogsPage: URL?

    @FocusState
    private var focused: Bool

    var body: some View {
        MacCoverPreview(
            picture: picture,
            position: position,
            count: count,
            neighbors: count > 1
                ? LightboxNeighbors(
                    previous: .file(fileId: "disc.jpg"),
                    next: .file(fileId: "back.jpg")
                ) : nil,
            discogsPage: discogsPage,
            canUse: picture?.selection != nil,
            isSaving: false,
            previewFocused: $focused,
            onOpenLightbox: {},
            onFocus: { _ in },
            onUse: {}
        )
    }
}
