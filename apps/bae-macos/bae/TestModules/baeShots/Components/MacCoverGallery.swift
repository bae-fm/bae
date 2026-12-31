import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static var macCoverGalleryScenes: [ShotScene] {
        [
            component(
                "mac.component.cover-gallery.resting",
                width: 842,
                height: 820,
                images: coverGalleryImages()
            ) {
                coverGallery(lightboxGallery())
            },
            component(
                "mac.component.cover-gallery.no-linked-release",
                width: 842,
                height: 820,
                images: coverGalleryImages()
            ) {
                coverGallery(lightboxGallery(catalogs: .unlinked))
            },
            component(
                "mac.component.cover-gallery.embedded-stuck",
                width: 842,
                height: 820,
                images: coverGalleryImages(),
                isDrawn: alignEmbeddedSection
            ) {
                coverGallery(lightboxGallery())
            },
            stuckGalleryScene(
                "mac.component.cover-gallery.discogs-stuck",
                scrolled: 1_572,
                height: 500
            ),
            galleryScene(
                "mac.component.cover-gallery.cover-from-a-catalog",
                lightboxGallery(cover: .remote(url: discogsFrontUrl))
            ),
            galleryScene(
                "mac.component.cover-gallery.cover-no-listed-picture-matches",
                lightboxGallery(cover: .saved)
            ),
            galleryScene(
                "mac.component.cover-gallery.no-embedded-pictures",
                lightboxGallery(embedded: false)
            ),
            component(
                "mac.component.cover-gallery.fetching",
                width: 842,
                height: 820,
                images: coverGalleryImages()
            ) {
                coverGallery(
                    lightboxGallery(catalogs: .awaited),
                    isLookingUp: true
                )
            },
            component(
                "mac.component.cover-gallery.waiting-catalog",
                width: 842,
                height: 820,
                images: coverGalleryImages()
            ) {
                coverGallery(waitingCatalogGallery(), isLookingUp: true)
            },
            component(
                "mac.component.cover-gallery.fetch-failed",
                width: 842,
                height: 900,
                images: coverGalleryImages()
            ) {
                coverGallery(
                    lightboxGallery(catalogs: .unlisted),
                    lookupFailure: CoverGalleryState.lookupFailure(
                        BridgeError.Diagnostic(
                            category: .catalogLookupFailed(
                                catalog: "Discogs",
                                failure: .network
                            ),
                            detail: "offline"
                        )
                    ),
                    height: 900
                )
            },
        ]
    }

    /// The gallery with its sections scrolled `offset` points, so that a
    /// section's heading is stuck at the top with the rule under it.
    private static func stuckGalleryScene(
        _ id: String,
        scrolled: CGFloat,
        height: CGFloat
    ) -> ShotScene {
        let isDrawn: @MainActor (NSView) -> Bool = { host in
            scrollPage(in: host, to: scrolled)
        }
        return component(
            id,
            width: 842,
            height: height,
            images: coverGalleryImages(),
            isDrawn: isDrawn
        ) {
            coverGallery(lightboxGallery(), height: height)
        }
    }

    /// SwiftUI estimates the height above the viewport while laying out the
    /// lazy sections. Align the first archive booklet to the position the
    /// preview shows when the Embedded heading is pinned.
    private static func alignEmbeddedSection(in host: NSView) -> Bool {
        guard let window = host.window,
            let scroll = componentScrollView(in: host),
            let list = try? ShotElementList.read(
                board: "mac.component.cover-gallery.embedded-stuck",
                window: window,
                overlays: [],
                size: host.bounds.size,
                scale: ShotRenderer.scale
            )
        else { return false }
        guard
            let booklet = list.elements.first(where: {
                $0.role == "button" && $0.label == "Booklet"
            })
        else {
            _ = scrollPage(in: host, to: 400)
            return false
        }
        let delta = booklet.bounds.y - 415
        guard abs(delta) >= 0.5 else {
            return list.elements.contains { $0.label == "Embedded" }
        }
        let clip = scroll.contentView
        clip.scroll(to: NSPoint(x: 0, y: clip.bounds.origin.y + delta))
        scroll.reflectScrolledClipView(clip)
        return false
    }

    private static func galleryScene(
        _ id: String,
        _ gallery: BridgeReleaseGallery
    ) -> ShotScene {
        component(
            id,
            width: 842,
            height: 820,
            images: coverGalleryImages()
        ) {
            coverGallery(gallery)
        }
    }

    /// The pictures the gallery draws: the release's cover, named `cover`, and
    /// its image files, and the covers its Discogs release serves.
    public static func coverGalleryImages(of cover: String = "Low Tide Hours")
        -> ImageStore
    {
        ImageStore(
            fetchLibraryImageBytes: { image, _ in
                try BoardArtwork.data(named: image.id)
            },
            fetchReleaseImageBytes: { _, source, _ in
                switch source {
                case .cover: try BoardArtwork.data(named: cover)
                case .releaseFile(let id), .embeddedPicture(let id):
                    try BoardArtwork.scanData(named: id, of: cover)
                }
            },
            fetchRemoteImage: { image, _ in
                try BoardArtwork.scanData(
                    named: BoardRemoteCover.artName(forUrl: image.url),
                    of: cover
                )
            },
            fetchCatalogCover: { try BoardArtwork.data(named: $0) },
            fetchSourcePicture: {
                try PicturesShot.bytes(of: "Juno Vale", at: $0)
            }
        )
    }

    /// The release's image files, and Discogs a section that still waits on
    /// its list, which this device has not stored.
    private static func waitingCatalogGallery() -> BridgeReleaseGallery {
        var gallery = lightboxGallery(catalogs: .awaited)
        gallery.groups.append(
            BridgeReleasePictureGroup(
                kind: .catalog(sourceName: "Discogs"),
                count: 0,
                waiting: true,
                discogsPage: nil,
                pictures: []
            )
        )
        gallery.pending = []
        return gallery
    }

    private static func coverGallery(
        _ gallery: BridgeReleaseGallery,
        isLookingUp: Bool = false,
        lookupFailure: DisplayError? = nil,
        height: CGFloat = 820
    ) -> some View {
        MacCoverGallery(
            content: GalleryContent(gallery.shown(focus: nil)),
            onFocus: { _ in },
            lightboxLoad: LightboxImageLoad(),
            isLookingUp: isLookingUp,
            lookupFailure: lookupFailure,
            onRetry: {},
            findRelease: MacFindRelease(action: {}),
            onSelect: { _ in },
            onDone: {}
        )
        .frame(width: 842, height: height, alignment: .top)
    }
}
