import BaeKit
import Foundation

@testable import Fixtures
@testable import PictureGallery

/// The pictures sheet's states the boards draw, and what core hands the
/// sheet in each, which both the person page's scenes and
/// `MacPictureGallery`'s rows read.
enum PicturesShot {
    case sources, kept, fetching, offline, added, main, copyAlreadyKept

    /// The picture the person just added with Add picture…, when the
    /// board shows one.
    var added: String? { self == .added ? "3" : nil }

    /// How many pictures the person keeps in the state.
    var keptCount: Int { self == .added ? 3 : 2 }

    /// The source pictures the library keeps a copy of in the state: the
    /// third Discogs picture where the board names it as copied.
    var keptSources: Set<String> {
        switch self {
        case .sources, .kept, .copyAlreadyKept: [Self.address(.discogs, 3)]
        case .fetching, .offline, .added, .main: []
        }
    }

    /// The pictures kept for `person`, the first of them main.
    static func keptPictures(of person: String, count: Int)
        -> [BridgePersonPicture]
    {
        (1...count)
            .map { index in
                BridgePersonPicture(
                    pictureId: String(index),
                    image: BoardArtwork.keptPicture(of: person, index: index),
                    isMain: index == 1,
                    originUrl: nil
                )
            }
    }

    /// The picture the board has picked, among the person's `kept`
    /// pictures.
    func pick(among kept: [BridgePersonPicture]) -> MacPictureGallery.Pick {
        switch self {
        case .sources: Self.sourcePick(1)
        case .copyAlreadyKept: Self.sourcePick(3)
        case .kept: .kept(pictureId: kept[1].pictureId)
        case .fetching, .offline, .main: .kept(pictureId: kept[0].pictureId)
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
                    count: UInt32(count)
                )
            )
        }
        switch self {
        case .fetching:
            return BridgePersonSourcePictures(
                sections: [
                    BridgePictureSection(source: .commons, state: .asking),
                    BridgePictureSection(source: .discogs, state: .asking),
                ],
                asking: [.commons, .discogs],
                unreachable: nil
            )
        case .offline:
            return BridgePersonSourcePictures(
                sections: [],
                asking: nil,
                unreachable: [.commons, .discogs]
            )
        default:
            return BridgePersonSourcePictures(
                sections: [section(.commons, 3), section(.discogs, 4)],
                asking: nil,
                unreachable: nil
            )
        }
    }

    /// The bytes of the source picture at `address`: `person`'s picture in
    /// the variant the board draws at its tile.
    static func bytes(of person: String, at address: String) throws -> Data {
        let parts = address.split(separator: "/")
        guard let index = parts.last?.split(separator: ".").first,
            let place = Int(index),
            let source = parts.dropLast().last
        else { throw CocoaError(.fileNoSuchFile) }
        // The kept pictures take the first section, then each source.
        let section =
            source == Substring(BridgeFetchedSource.commons.name) ? 1 : 2
        let variant = BoardArtwork.tileVariant(section * 3 + place - 1)
        let picture = BoardArtwork.variantPicture(
            of: person,
            // Only a kept picture's first tile is the unfiltered one.
            variant: variant == 1 ? 2 : variant,
            place: place
        )
        return try BoardArtwork.data(named: picture.id)
    }

    /// The address of the `index`th picture a source shows.
    static func address(_ source: BridgeFetchedSource, _ index: Int) -> String {
        "file:///shots/\(source.name)/\(index).png"
    }

    private static func sourcePick(_ index: Int) -> MacPictureGallery.Pick {
        .source(
            MacPictureGallery.SourcePicture(
                source: .discogs,
                url: address(.discogs, index)
            )
        )
    }
}
