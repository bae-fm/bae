import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeTestSupport

extension ShotScene {
    /// `MacLightbox` over the cover, with the thumbnail strip and the arrows:
    /// at rest, and when the image could not load.
    public static let macLightboxScenes: [ShotScene] = [
        lightbox("mac.component.lightbox.resting"),
        lightbox("mac.component.lightbox.loading", state: .loading),
        lightbox(
            "mac.component.lightbox.loading-share-known",
            state: .loading,
            readShare: 0.4
        ),
        lightbox("mac.component.lightbox.failed", state: .failed),
        lightbox(
            "mac.component.lightbox.failed-details",
            state: .failedWithCauses
        ),
        lightbox("mac.component.lightbox.one-image", single: true),
        sourcesLightbox(
            "mac.component.lightbox.spread-shown",
            groups: [LightboxGroup(title: "Your files", items: yourFiles)],
            current: yourFiles[3]
        ),
        sourcesLightbox(
            "mac.component.lightbox.catalog-cover-catalogs-loading",
            groups: [
                LightboxGroup(title: "Your files", items: yourFiles),
                LightboxGroup(
                    title: "Cover Art Archive",
                    items: [archiveFront]
                ),
                LightboxGroup(
                    title: "Discogs",
                    items: [
                        catalogPicture("Discogs", "Front", art: nil),
                        catalogPicture("Discogs", "Back", art: nil),
                    ]
                ),
            ],
            current: archiveFront,
            loading: true,
            // The Discogs group has pictures, so the caption keeps the
            // notice's line under the shown picture's name.
            discogsLine: LightboxDiscogsLine(page: nil)
        ),
        sourcesLightbox(
            "mac.component.lightbox.embedded-cover-no-stored-list",
            groups: [
                LightboxGroup(title: "Your files", items: yourFiles),
                LightboxGroup(title: "Embedded", items: [embeddedFront]),
                LightboxGroup(
                    title: "Cover Art Archive",
                    items: [],
                    waiting: true
                ),
                LightboxGroup(title: "Discogs", items: [], waiting: true),
            ],
            current: embeddedFront
        ),
        sourcesLightbox(
            "mac.component.lightbox.catalog-cover-no-stored-list",
            groups: [
                LightboxGroup(title: "Your files", items: yourFiles),
                LightboxGroup(
                    title: "Cover Art Archive",
                    items: [archiveFront],
                    waiting: true
                ),
                LightboxGroup(title: "Discogs", items: [], waiting: true),
            ],
            current: archiveFront
        ),
        sourcesLightbox(
            "mac.component.lightbox.folder",
            groups: [LightboxGroup(title: "Images", items: yourFiles)],
            current: yourFiles[0]
        ),
    ]

    private static var yourFiles: [GalleryPicture] { lightboxItems() }

    private static var archiveFront: GalleryPicture {
        catalogPicture("Cover Art Archive", "Front", art: lightboxImages[0])
    }

    private static var embeddedFront: GalleryPicture {
        catalogPicture("Embedded", "Front", art: lightboxImages[0])
    }

    /// The picture `name` of the source `source`, drawing `art`, or a picture
    /// that never arrives when `art` is `nil`.
    private static func catalogPicture(
        _ source: String,
        _ name: String,
        art: String?
    ) -> GalleryPicture {
        let id = "\(source)/\(name)"
        return GalleryPicture(
            id: .file(fileId: id),
            image: .libraryImage(cover(art ?? pendingPrefix + id)),
            label: name,
            countLine: nil,
            choice: .offered(selection: .releaseImage(fileId: id)),
            sourceLabel: source
        )
    }

    /// What a picture's id starts with when its fetch never answers.
    private nonisolated static let pendingPrefix = "pending "

    /// The lightbox on `current` among the pictures of `groups`; `loading`
    /// when some of them never arrive.
    private static func sourcesLightbox(
        _ id: String,
        groups: [LightboxGroup<GalleryPicture>],
        current: GalleryPicture,
        loading: Bool = false,
        discogsLine: LightboxDiscogsLine? = nil
    ) -> ShotScene {
        ShotScene(
            id: id,
            size: CGSize(width: 800, height: 640)
        ) {
            let images = ImageStore(
                fetchLibraryImageBytes: { ref, _ in
                    if ref.id.hasPrefix(pendingPrefix) {
                        try await Task.sleep(for: .seconds(3_600))
                    }
                    return try BoardArtwork.data(named: ref.id)
                }
            )
            let load = LightboxImageLoad.withoutLiveText()
            let all = groups.flatMap(\.items)
            let index = all.firstIndex { $0.id == current.id } ?? 0
            let view = MacLightbox(
                place: LightboxPlace(
                    groups: groups,
                    current: current,
                    neighbors: LightboxNeighbors(
                        previous: all[(index + all.count - 1) % all.count].id,
                        next: all[(index + 1) % all.count].id
                    ),
                    showsStrip: true,
                    discogsLine: discogsLine
                ),
                load: load,
                onSelect: { _ in },
                onDismiss: {}
            )
            .environment(images)
            guard loading else {
                return ShotStage(view, images: images) {
                    load.phase.image != nil
                }
            }
            // A store with pictures that never arrive is never idle: the
            // lightbox is ready once its image shows and it has asked for
            // them.
            return ShotStage(
                view,
                isReady: {
                    load.phase.image != nil && images.unansweredImages > 0
                }
            )
        }
    }

    /// The widest a thumbnail's copy is, in pixels; the large image asks for
    /// more.
    nonisolated private static let thumbnailPixels: UInt32 = 256

    /// What a lightbox shows of its image.
    private enum LightboxImageState {
        case shown, loading, failed, failedWithCauses
    }

    /// A store that gives the first image's large copy no bytes when it
    /// `failed` and never answers it while `loading`; its thumbnail and every
    /// other image have their art at once. The library's read of a picture
    /// has got `readShare`, or reports none for nil.
    private static func lightboxStore(
        _ state: LightboxImageState,
        readShare: Double?
    ) -> ImageStore {
        let first = lightboxImages[0]
        return ImageStore(
            fetchLibraryImageBytes: { ref, slot in
                let isLarge = slot.pixels > thumbnailPixels
                if ref.id == first, isLarge {
                    switch state {
                    case .shown:
                        return try BoardArtwork.data(named: ref.id)
                    case .loading:
                        try? await Task.sleep(for: .seconds(3_600))
                        return nil
                    case .failed:
                        return nil
                    case .failedWithCauses:
                        throw BridgeError.Diagnostic(
                            category: .network,
                            detail: "dns error"
                        )
                    }
                }
                return try BoardArtwork.data(named: ref.id)
            },
            feedPictureRead: readShare.map {
                FakeShareStream.pictureReads(at: $0)
            }
        )
    }

    private static func lightbox(
        _ id: String,
        state: LightboxImageState = .shown,
        single: Bool = false,
        readShare: Double? = nil
    ) -> ShotScene {
        ShotScene(
            id: id,
            size: CGSize(width: 800, height: 640)
        ) {
            let images = lightboxStore(state, readShare: readShare)
            let load = LightboxImageLoad.withoutLiveText()
            let items = lightboxItems()
            let view = MacLightbox(
                place: LightboxPlace(
                    groups: single
                        ? [
                            LightboxGroup(
                                title: "Your files",
                                items: [items[0]]
                            )
                        ]
                        : lightboxGroups(),
                    current: items[0],
                    neighbors: single
                        ? nil
                        : LightboxNeighbors(
                            previous: items[3].id,
                            next: items[1].id
                        ),
                    showsStrip: !single,
                    discogsLine: nil
                ),
                load: load,
                onSelect: { _ in },
                onDismiss: {}
            )
            .environment(images)
            switch state {
            case .shown:
                return ShotStage(view, images: images) {
                    load.phase.image != nil
                }
            case .loading:
                // The first image's large copy never answers, so the stage
                // cannot wait for the store to hand every image back.
                return ShotStage(
                    view,
                    isReady: {
                        guard case .loading = load.phase else { return false }
                        // Every image but the one that never answers.
                        return images.unansweredImages <= 1
                    },
                    // Nothing observes a stream's value, so the share is
                    // waited for where the run loop's idles read it.
                    isDrawn: { _ in
                        load.readShare.only.holdsValue == (readShare != nil)
                    }
                )
            case .failed, .failedWithCauses:
                return ShotStage(view, images: images) {
                    if case .failed = load.phase { return true }
                    return false
                }
            }
        }
    }
}
