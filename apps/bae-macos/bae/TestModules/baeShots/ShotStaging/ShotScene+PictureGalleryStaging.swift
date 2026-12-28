import BaeKit
import BoardPictureVariant
import Foundation

@testable import Fixtures
@testable import PictureGallery
@testable import ShotsHarness

/// The pictures sheet's states the boards draw, and what core hands the
/// sheet in each, which both the person page's scenes and
/// `MacPictureSections`'s rows read.
enum PicturesShot {
    case sources, commons, kept, fetching, busy, offline, added, main,
        copyAlreadyKept

    /// The picture the person just added with Add picture…, when the
    /// board shows one.
    var added: String? { self == .added ? "3" : nil }

    /// How many pictures the person keeps in the state.
    var keptCount: Int { self == .added ? 3 : 2 }

    /// The kept picture the board draws as copied from Discogs.
    var discogsCopy: String? { self == .kept ? "2" : nil }

    /// The source pictures the library keeps a copy of in the state: the
    /// third Discogs picture where the board names it as copied.
    var keptSources: Set<String> {
        switch self {
        case .sources, .kept, .copyAlreadyKept: [Self.address(.discogs, 3)]
        case .commons, .fetching, .busy, .offline, .added, .main: []
        }
    }

    /// The pictures kept for `person`, the first of them main, and the one
    /// named `discogsCopy` copied from Discogs.
    static func keptPictures(
        of person: String,
        count: Int,
        discogsCopy: String?
    ) -> [BridgePersonPicture] {
        (1...count)
            .map { index in
                BridgePersonPicture(
                    pictureId: String(index),
                    image: BoardArtwork.keptPicture(of: person, index: index),
                    isMain: index == 1,
                    originUrl: nil,
                    discogsPage: discogsCopy == String(index)
                        ? ShotScene.boardDiscogsPage : nil
                )
            }
    }

    /// The picture the board has picked, among the person's `kept`
    /// pictures.
    func pick(among kept: [BridgePersonPicture]) -> MacPictureSections.Pick {
        switch self {
        case .sources: Self.sourcePick(1)
        case .commons:
            .source(
                MacPictureSections.SourcePicture(
                    source: .commons,
                    url: Self.address(.commons, 1),
                    discogsPage: nil
                )
            )
        case .copyAlreadyKept: Self.sourcePick(3)
        case .kept: .kept(pictureId: kept[1].pictureId)
        case .fetching, .busy, .offline, .main:
            .kept(pictureId: kept[0].pictureId)
        case .added: .kept(pictureId: kept[2].pictureId)
        }
    }

    /// What core hands the pictures sheet in the state: Wikimedia Commons has
    /// three pictures and Discogs four.
    var sections: BridgePersonSourcePictures {
        func section(_ source: BridgeFetchedSource, _ count: Int)
            -> BridgePictureSection
        {
            BridgePictureSection(
                source: source,
                state: .pictures(
                    pictures: (1...count)
                        .map {
                            let address = Self.address(source, $0)
                            return BridgeSourcePicture(
                                url: address,
                                kept: keptSources.contains(address)
                            )
                        },
                    count: UInt32(count),
                    discogsPage: source == .discogs
                        ? ShotScene.boardDiscogsPage : nil
                )
            )
        }
        switch self {
        case .fetching, .busy:
            return BridgePersonSourcePictures(
                sections: [],
                asking: [.commons, .discogs],
                unreachable: nil,
                musicbrainzBusy: self == .busy
            )
        case .offline:
            return BridgePersonSourcePictures(
                sections: [],
                asking: nil,
                unreachable: [.commons, .discogs],
                musicbrainzBusy: false
            )
        default:
            return BridgePersonSourcePictures(
                sections: [section(.commons, 3), section(.discogs, 4)],
                asking: nil,
                unreachable: nil,
                musicbrainzBusy: false
            )
        }
    }

    /// The bytes of the source picture at `address`: `person`'s picture in
    /// the variant the board draws at its tile.
    static func bytes(of person: String, at address: String) throws -> Data {
        guard
            let picture = BoardPictureVariant(
                person: person,
                address: address,
                commons: BridgeFetchedSource.commons.name
            )
        else { throw CocoaError(.fileNoSuchFile) }
        return try BoardArtwork.data(named: picture.id)
    }

    /// The address of the `index`th picture a source shows.
    static func address(_ source: BridgeFetchedSource, _ index: Int) -> String {
        "file:///shots/\(source.name)/\(index).png"
    }

    private static func sourcePick(_ index: Int) -> MacPictureSections.Pick {
        .source(
            MacPictureSections.SourcePicture(
                source: .discogs,
                url: address(.discogs, index),
                discogsPage: ShotScene.boardDiscogsPage
            )
        )
    }
}
