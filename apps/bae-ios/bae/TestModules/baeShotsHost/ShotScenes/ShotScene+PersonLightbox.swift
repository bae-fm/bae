@testable import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The lightbox a person's photo opens (`ios.library.person-lightbox`):
    /// the kept pictures with Wikimedia Commons', while Wikimedia Commons is
    /// asked, for a person nobody has a picture of, and offline.
    static let personLightboxScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person-lightbox") {
            lightboxStage(of: BoardPerson.juno, junoGallery([commons(count: 2)]))
        },
        ShotScene(id: "ios.library.person-lightbox.fetching") {
            lightboxStage(of: BoardPerson.juno, junoGallery([commons(count: 0)]))
        },
        ShotScene(id: "ios.library.person-lightbox.no-pictures") {
            lightboxStage(of: BoardPerson.tomas, .noPictures)
        },
        ShotScene(id: "ios.library.person-lightbox.offline") {
            lightboxStage(of: BoardPerson.juno, junoGallery([]))
        },
    ]

    /// The lightbox over `page`, which shows `gallery`, drawn as the page's
    /// photo opens it.
    private static func lightboxStage(
        of page: BoardPerson.Page,
        _ gallery: BridgePersonGallery
    ) -> ShotStage {
        let shot = ShotLibrary()
        let read = shot.awaited(PulledValues.fixed(gallery))
        return shot.stage(
            IosPersonLightbox(
                lightbox: PersonLightbox(
                    personId: page.head.personId,
                    name: page.head.name,
                    sources: PersonSources(gallery: { _ in read }),
                    counting: shot.answers
                )
            )
        )
    }

    /// Juno Vale's two kept pictures, then `sources`, open on the main one.
    private static func junoGallery(_ sources: [BridgePersonGalleryGroup])
        -> BridgePersonGallery
    {
        let kept = BridgePersonGalleryGroup.library(
            pictures: (1...2)
                .map { index in
                    picture(
                        String(index),
                        .kept(
                            image: BoardArtwork.keptPicture(
                                of: BoardPerson.juno.head.name,
                                index: index
                            )
                        )
                    )
                }
        )
        return .pictures(
            groups: [kept] + sources,
            opensOn: kept.pictures[0],
            showsStrip: true,
            keepsDiscogsLine: false
        )
    }

    /// Wikimedia Commons' first `count` pictures; with none, it is still
    /// asked.
    private static func commons(count: Int) -> BridgePersonGalleryGroup {
        guard count > 0 else { return .waiting(source: .commons) }
        return .source(
            source: .commons,
            pictures: (0..<count)
                .map { index in
                    let address = address(.commons, index + 1)
                    return picture(address, .source(source: .commons, url: address))
                }
        )
    }

    private static func picture(_ id: String, _ image: BridgePersonGalleryImage)
        -> BridgePersonGalleryPicture
    {
        BridgePersonGalleryPicture(id: id, image: image, discogsPage: nil, neighbours: nil)
    }
}
