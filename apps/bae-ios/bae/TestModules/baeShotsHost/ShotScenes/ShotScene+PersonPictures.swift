@testable import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import BaeKit
import IosComponents
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The person's pictures sheet, a picture opened from it, and the sheet
    /// that links a catalog record, over Juno Vale's page, as the boards draw
    /// them (`ios.library.person-pictures`, `ios.library.person.link`).
    static let personPicturesScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person-pictures") { pictures(.sources) },
        ShotScene(id: "ios.library.person-pictures.kept-open") {
            pictures(.sources, viewed: .kept(pictureId: "2"), discogsCopy: "2")
        },
        ShotScene(id: "ios.library.person-pictures.source-open") {
            pictures(.sources, viewed: discogsViewed(1))
        },
        ShotScene(id: "ios.library.person-pictures.offline") { pictures(.offline) },
        ShotScene(id: "ios.library.person.link") { linking() },
        ShotScene(id: "ios.library.person.link-musicbrainz-busy") {
            linking(busy: true)
        },
    ]

    /// What core hands the pictures sheet.
    enum PicturesShot {
        case sources, fetching, busy, offline

        /// How many sources' pictures the sheet shows.
        @MainActor
        var sourcePictureCount: Int {
            ShotScene.sourceSections(self, kept: "").sections
                .map {
                    if case .pictures(let pictures, _, _) = $0.state {
                        pictures.count
                    }
                    else {
                        0
                    }
                }
                .reduce(0, +)
        }
    }

    /// The address of the `index`th picture a source shows.
    static func address(_ source: BridgeFetchedSource, _ index: Int) -> String {
        "file:///shots/\(source.name)/\(index).png"
    }

    /// The `index`th Discogs picture, opened.
    static func discogsViewed(_ index: Int) -> IosLibraryPersonPictures.Viewed {
        .source(.discogs, url: address(.discogs, index), discogsPage: BoardDetails.discogsPage)
    }

    /// Juno Vale's pictures sheet over her page, with a picture opened when
    /// `viewed` is set.
    /// The library keeps `keptCount` of her pictures, and a copy of the
    /// Discogs picture at `copied` when there is one; the one named
    /// `discogsCopy` came from Discogs.
    static func pictures(
        _ shot: PicturesShot,
        viewed: IosLibraryPersonPictures.Viewed? = nil,
        keptCount: Int = 2,
        copied: String? = address(.discogs, 3),
        discogsCopy: String? = nil
    ) -> ShotStage {
        let page = BoardPerson.juno
        let fetched = Recorded(Set<String>())
        return personPage(
            page,
            sheet: AnyView(IosLibraryPersonPictures(personId: page.head.personId, viewed: viewed)),
            prepare: { library in
                answerPictures(
                    shot,
                    in: library,
                    kept: keptPictures(keptCount, discogsCopy: discogsCopy),
                    copied: copied,
                    fetched: fetched
                )
            },
            isSheetDrawn: {
                $0.windowPresentsSheets(viewed == nil ? 1 : 2)
                    && fetched.value.count >= shot.sourcePictureCount
            }
        )
    }

    /// `IosPictureSections` alone, as the pictures sheet draws them: what
    /// core hands the sheet, as `pictures` sets it up.
    static func pictureSections(
        _ shot: PicturesShot,
        keptCount: Int = 2,
        copied: String? = address(.discogs, 3)
    ) -> ShotStage {
        let library = ShotLibrary()
        let fetched = Recorded(Set<String>())
        answerPictures(
            shot,
            in: library,
            kept: keptPictures(keptCount),
            copied: copied,
            fetched: fetched
        )
        let sources = library.personSources
        let answers = AsyncSubscriptionReader<BridgePersonSourcePictures>()
        let personId = BoardPerson.juno.head.personId
        answers.open(
            counting: library.answers,
            { try await sources.pictures(personId) },
            onError: { _ in }
        )
        let kept = keptPictures(keptCount)
        let images = library.images
        let unanswered = library.answers
        return ShotStage(
            IosPictureSections(
                kept: BridgePersonPictures(pictures: kept, count: UInt32(kept.count)),
                sources: answers,
                openKept: { _ in },
                openSource: { _, _, _ in }
            )
            .environment(sources)
            .environment(library.messages)
            .environment(library.iPhone.bugReports)
            .environment(images),
            isReady: {
                answers.value != nil && unanswered.value == 0 && images.unansweredImages == 0
                    && fetched.value.count >= shot.sourcePictureCount
            }
        )
    }

    /// The first `count` of Juno Vale's three kept pictures, the first the
    /// main one, and the one named `discogsCopy` copied from Discogs.
    private static func keptPictures(
        _ count: Int,
        discogsCopy: String? = nil
    ) -> [BridgePersonPicture] {
        let name = BoardPerson.juno.head.name
        return (1...3)
            .map { index in
                BridgePersonPicture(
                    pictureId: "\(index)",
                    image: BoardArtwork.keptPicture(of: name, index: index),
                    isMain: index == 1,
                    originUrl: nil,
                    discogsPage: discogsCopy == "\(index)" ? BoardDetails.discogsPage : nil
                )
            }
            .prefix(count)
            .map { $0 }
    }

    /// Sets `library`'s reads to answer the pictures sheet: Juno Vale's `kept`
    /// pictures, a copy of the Discogs picture at `copied` when there is one, and the sources' pictures as `shot` says. Records
    /// each address in `fetched` when the fixture returns its bytes.
    private static func answerPictures(
        _ shot: PicturesShot,
        in library: ShotLibrary,
        kept: [BridgePersonPicture],
        copied: String?,
        fetched: Recorded<Set<String>>
    ) {
        let name = BoardPerson.juno.head.name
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
            pictureBytes: { address in
                let bytes = try BoardArtwork.sourceData(of: name, at: address)
                fetched.change { $0.insert(address) }
                return bytes
            }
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
                    count: UInt32(count),
                    discogsPage: source == .discogs ? BoardDetails.discogsPage : nil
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
        case .fetching, .busy:
            return BridgePersonSourcePictures(
                sections: [],
                asking: shot == .busy
                    ? .musicBrainzBusy : .named(sources: [.commons, .discogs]),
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
    /// it, listing the artists MusicBrainz finds under her name, or, while
    /// `busy`, saying that MusicBrainz is too busy to search.
    private static func linking(busy: Bool = false) -> ShotStage {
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
                            busy
                                ? .searching(musicbrainzBusy: true)
                                : .found(
                                    matches: matches,
                                    selectedRecordId: "7d1c0e52",
                                    discogsPage: nil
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
