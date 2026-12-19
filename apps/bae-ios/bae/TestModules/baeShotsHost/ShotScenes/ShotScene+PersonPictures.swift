@testable import BaeKitServices
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The person's pictures sheet, a picture opened from it, and the sheet
    /// that links a catalog record, over Juno Vale's page, as the boards draw
    /// them (`ios.library.person-pictures`, `ios.library.person.link`).
    static let personPicturesScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person-pictures") { pictures(.sources) },
        ShotScene(id: "ios.library.person-pictures.kept-open") {
            pictures(.sources, viewed: .kept(pictureId: "2"))
        },
        ShotScene(id: "ios.library.person-pictures.source-open") {
            pictures(.sources, viewed: .source(.discogs, url: address(.discogs, 1)))
        },
        ShotScene(id: "ios.library.person-pictures.offline") { pictures(.offline) },
        ShotScene(id: "ios.library.person.link") { linking() },
    ]

    /// What core hands the pictures sheet.
    enum PicturesShot {
        case sources, fetching, offline
    }

    /// The address of the `index`th picture a source shows.
    static func address(_ source: BridgeFetchedSource, _ index: Int) -> String {
        "file:///shots/\(source.name)/\(index).png"
    }

    /// Juno Vale's pictures sheet over her page, with a picture opened when
    /// `viewed` is set.
    /// The library keeps `keptCount` of her pictures, and a copy of the
    /// Discogs picture at `copied` when there is one.
    static func pictures(
        _ shot: PicturesShot,
        viewed: PersonPicturesSheet.Viewed? = nil,
        keptCount: Int = 2,
        copied: String? = address(.discogs, 3)
    ) -> ShotStage {
        let page = BoardPerson.juno
        let keptPictures = [
            BridgePersonPicture(
                pictureId: "1",
                image: BoardArtwork.ref(page.head.name, type: .artist),
                isMain: true,
                originUrl: nil
            ),
            BridgePersonPicture(
                pictureId: "2",
                image: BoardArtwork.ref("Glass Weather"),
                isMain: false,
                originUrl: nil
            ),
            BridgePersonPicture(
                pictureId: "3",
                image: BoardArtwork.ref("Midnight Circuit"),
                isMain: false,
                originUrl: nil
            ),
        ]
        let kept = Array(keptPictures.prefix(keptCount))
        return personPage(
            page,
            sheet: AnyView(PersonPicturesSheet(personId: page.head.personId, viewed: viewed)),
            prepare: { library in
                library.personEditorReads = .fixed(
                    editText: { _ in nil },
                    pictures: kept,
                    keptSources: copied.map { [$0] } ?? [],
                    merge: (candidates: [], preview: nil),
                    answers: library.answers
                )
                let answers = library.answers
                let sections = sourceSections(shot, kept: copied ?? "")
                library.personSources = PersonSources(
                    pictures: { _ in .fixed(sections, answers: answers) },
                    pictureBytes: { try BoardArtwork.data(named: $0) }
                )
            },
            isSheetDrawn: { $0.windowPresentsSheets(viewed == nil ? 1 : 2) }
        )
    }

    /// Wikimedia Commons's three pictures and Discogs's four, or no source
    /// reached.
    private static func sourceSections(_ shot: PicturesShot, kept: String)
        -> BridgePersonSourcePictures
    {
        func section(_ source: BridgeFetchedSource, _ count: Int) -> BridgePictureSection {
            BridgePictureSection(
                source: source,
                state: .pictures(
                    pictures: (1...count)
                        .map {
                            let url = address(source, $0)
                            return BridgeSourcePicture(url: url, kept: url == kept)
                        },
                    count: UInt32(count)
                )
            )
        }
        switch shot {
        case .sources:
            return BridgePersonSourcePictures(
                sections: [section(.commons, 3), section(.discogs, 4)],
                asking: nil,
                unreachable: nil
            )
        case .fetching:
            return BridgePersonSourcePictures(
                sections: [],
                asking: [.commons, .discogs],
                unreachable: nil
            )
        case .offline:
            return BridgePersonSourcePictures(
                sections: [],
                asking: nil,
                unreachable: [.commons, .discogs]
            )
        }
    }

    /// Juno Vale's page with the sheet that links a MusicBrainz record over
    /// it, listing the artists MusicBrainz finds under her name.
    private static func linking() -> ShotStage {
        let page = BoardPerson.juno
        func match(_ name: String, _ says: String, _ id: String) -> BridgeCatalogArtistMatch {
            BridgeCatalogArtistMatch(
                recordId: id,
                name: name,
                says: .musicBrainz(
                    disambiguation: says,
                    kind: nil,
                    country: nil,
                    begin: nil,
                    end: nil
                )
            )
        }
        let matches = [
            match("Juno Vale", "Norwegian singer and pianist, born 1974", "7d1c0e52"),
            match("Juno Vale", "Drummer from Leeds", "3a9f21b0"),
            match("Juno Vale & the Low Hours", "Band, 2012 to 2016", "c48e7d11"),
        ]
        return personPage(
            page,
            sheet: AnyView(
                PersonLinkSheet(
                    personId: page.head.personId,
                    personName: page.head.name,
                    catalog: .musicBrainz
                )
            ),
            prepare: { library in
                let answers = library.answers
                library.personSources = PersonSources(
                    searchCatalog: { _, _ in
                        .fixed(
                            .found(
                                matches: matches,
                                selectedRecordId: "7d1c0e52"
                            ),
                            answers: answers
                        )
                    }
                )
            },
            isSheetDrawn: { $0.windowPresentsSheets(1) }
        )
    }
}
