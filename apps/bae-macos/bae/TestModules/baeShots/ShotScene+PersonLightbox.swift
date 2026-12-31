import BaeKit
import SwiftUI

@testable import Fixtures
@testable import ShotStaging
@testable import ShotsHarness

/// The lightbox over a person's page: the kept pictures with each source's,
/// while the sources are asked, for a person nobody has a picture of, and
/// offline.
extension ShotScene {
    static let personLightboxScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.person-lightbox",
            size: personLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personLightboxStage(
                .juno,
                junoGallery([
                    pictures(from: .commons, count: 2, discogsPage: nil),
                    pictures(
                        from: .discogs,
                        count: 4,
                        discogsPage: boardDiscogsPage
                    ),
                ])
            )
        },
        ShotScene(
            id: "mac.library.person-lightbox.fetching",
            size: personLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personLightboxStage(
                .juno,
                junoGallery([waiting(for: .commons), waiting(for: .discogs)])
            )
        },
        ShotScene(
            id: "mac.library.person-lightbox.no-pictures",
            size: personLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personLightboxStage(.tomas, .noPictures)
        },
        ShotScene(
            id: "mac.library.person-lightbox.offline",
            size: personLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personLightboxStage(.juno, junoGallery([]))
        },
    ]

    private static let personLightboxSize = CGSize(width: 1_200, height: 800)

    /// Juno Vale's two kept pictures, then `sources`, open on the main one.
    private static func junoGallery(_ sources: [BridgePersonGalleryGroup])
        -> BridgePersonGallery
    {
        let kept = BridgePersonGalleryGroup.library(
            pictures: (1...2)
                .map { index in
                    BridgePersonGalleryPicture(
                        id: String(index),
                        image: .kept(
                            image: BoardArtwork.keptPicture(
                                of: "Juno Vale",
                                index: index
                            )
                        ),
                        discogsPage: nil,
                        // The lightbox reads the shown picture's alone.
                        neighbours: BridgePersonGalleryNeighbours(
                            previous: String(index),
                            next: String(index)
                        )
                    )
                }
        )
        let groups = [kept] + sources
        return .pictures(
            groups: groups,
            opensOn: kept.pictures[0],
            showsStrip: true,
            keepsDiscogsLine: groups.flatMap(\.pictures)
                .contains { $0.discogsPage != nil }
        )
    }

    private static func pictures(
        from source: BridgeFetchedSource,
        count: Int,
        discogsPage: URL?
    ) -> BridgePersonGalleryGroup {
        .source(
            source: source,
            pictures: (1...count)
                .map { index in
                    let address = PicturesShot.address(source, index)
                    return BridgePersonGalleryPicture(
                        id: address,
                        image: .source(source: source, url: address),
                        discogsPage: discogsPage,
                        neighbours: nil
                    )
                }
        )
    }

    private static func waiting(for source: BridgeFetchedSource)
        -> BridgePersonGalleryGroup
    {
        .waiting(source: source)
    }
}
