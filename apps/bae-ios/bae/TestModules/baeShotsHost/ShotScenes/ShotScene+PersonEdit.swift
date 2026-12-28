@testable import BaeKitServices
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// A person's editor and merge over the person's page
    /// (`ios.library.person-edit.`, `ios.library.person.merge`), and the page
    /// after a merge, as the boards draw them.
    static let personEditScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person-edit") { editor() },
        ShotScene(id: "ios.library.person-edit.loading") { editor(opening: .bio, menu: .loading) },
        ShotScene(id: "ios.library.person-edit.musicbrainz-busy") {
            editor(opening: .bio, menu: .busy)
        },
        ShotScene(id: "ios.library.person-edit.sources") { editor(opening: .bio, menu: .loaded) },
        ShotScene(id: "ios.library.person-edit.offline") { editor(opening: .bio, menu: .offline) },
        ShotScene(id: "ios.library.person-edit.svenska") { editor(language: "sv") },
        ShotScene(id: "ios.library.person-edit.other-names") { editor(otherNames: true) },
        ShotScene(id: "ios.library.person.merge") { merger(text: "Mara") },
        ShotScene(id: "ios.library.person.merge-confirm") { merger(picked: "Mara Quil") },
        ShotScene(id: "ios.library.person.merged") {
            personPage(BoardPerson.maraMerged)
        },
    ]

    /// What a field's source menu shows in the editor's scene.
    private enum SourceMenuShot {
        case loading, busy, loaded, offline
    }

    /// Juno Vale's editor over her page, with the bio's menu open when
    /// `opening` is set, in the library language `language`, listing two other
    /// names when `otherNames`.
    private static func editor(
        opening: PersonField? = nil,
        menu: SourceMenuShot = .loaded,
        language: String? = nil,
        otherNames: Bool = false
    ) -> ShotStage {
        let page = BoardPerson.juno
        let head = editedHead(page, otherNames: otherNames)
        let links = page.shownText.links ?? []
        return personPage(
            Self.page(page, head: head),
            sheet: AnyView(
                IosLibraryPersonEdit(head: head, language: language, openField: opening)
            ),
            prepare: { shot in
                shot.personEditorReads = .fixed(
                    editText: {
                        editText(
                            bio: page.shownText.bio?.text ?? "",
                            links: links,
                            language: $0.language
                        )
                    },
                    pictures: [
                        BridgePersonPicture(
                            pictureId: "1",
                            image: BoardArtwork.keptPicture(of: head.name, index: 1),
                            isMain: true,
                            originUrl: nil,
                            discogsPage: nil
                        ),
                        BridgePersonPicture(
                            pictureId: "2",
                            image: BoardArtwork.keptPicture(of: head.name, index: 2),
                            isMain: false,
                            originUrl: nil,
                            discogsPage: nil
                        ),
                    ],
                    keptSources: [],
                    merge: (candidates: [], preview: nil),
                    answers: shot.answers
                )
                let answers = shot.answers
                let menus = sourceMenus(menu)
                shot.personSources = PersonSources(
                    menus: { _, _ in .fixed(menus, answers: answers) }
                )
            },
            isSheetDrawn: { _ in true }
        )
    }

    /// The header of `page`'s person with a record at Discogs, and two other
    /// names when `otherNames`.
    private static func editedHead(_ page: BoardPerson.Page, otherNames: Bool) -> BridgePersonHead {
        BridgePersonHead(
            personId: page.head.personId,
            name: page.head.name,
            picture: page.head.picture,
            alsoKnownAs: otherNames
                ? [
                    BridgeOtherName(key: "j-vale", name: "J. Vale"),
                    BridgeOtherName(key: "juno-v", name: "Juno V."),
                ] : nil,
            linked: [
                BridgeLinkedRecord(
                    catalog: .discogs,
                    recordId: "284731",
                    url: "https://www.discogs.com/artist/284731"
                )
            ],
            unlinked: [.musicBrainz]
        )
    }

    /// `page` with `head` as its header.
    private static func page(_ page: BoardPerson.Page, head: BridgePersonHead) -> BoardPerson.Page {
        BoardPerson.Page(
            head: head,
            sections: page.sections,
            shownText: page.shownText,
            albums: page.albums,
            people: page.people,
            membersDiscogs: page.membersDiscogs,
            works: page.works
        )
    }

    /// The bio and links the editor's fields show in a language.
    nonisolated private static func editText(
        bio: String,
        links: [BridgeWebLink],
        language: String?
    ) -> BridgePersonEditText {
        let swedish = language == "sv"
        return BridgePersonEditText(
            nameSource: .discogs,
            linksSource: .discogs,
            language: swedish ? "sv" : "en",
            bio: BridgePersonBio(
                text: swedish
                    ? "Juno Vale är en sångerska och pianist som skriver långsamma, nära sånger för röst och piano."
                    : bio,
                source: .wikipedia
            ),
            links: links,
            languages: [("en", "English"), ("sv", "Svenska")]
                .map { tag, name in
                    BridgeEditLanguage(
                        tag: tag,
                        name: name,
                        selected: tag == (swedish ? "sv" : "en")
                    )
                },
            discogsPage: BoardDetails.discogsPage
        )
    }

    /// What core hands the editor's source menus: the three sources'
    /// answers, the sources still being asked, or none reached.
    private static func sourceMenus(_ shot: SourceMenuShot) -> BridgePersonSourceMenus {
        switch shot {
        case .loading: askingMenus(musicBrainzBusy: false)
        case .busy: askingMenus(musicBrainzBusy: true)
        case .offline: unreachableMenus
        case .loaded: answeredMenus
        }
    }

    /// The menus while each source is asked, saying that MusicBrainz is busy
    /// when `musicBrainzBusy`.
    private static func askingMenus(musicBrainzBusy: Bool) -> BridgePersonSourceMenus {
        let sources: [BridgePersonSource] = [.wikipedia, .discogs, .musicBrainz]
        let text = textMenu(
            sources.map { BridgeTextMenuRow(source: $0, state: .asking) },
            musicBrainzBusy: musicBrainzBusy
        )
        return .linked(
            menus: BridgeLinkedSourceMenus(
                name: text,
                bio: text,
                links: linksMenu(
                    sources.map { BridgeLinksMenuRow(source: $0, state: .asking) },
                    musicBrainzBusy: musicBrainzBusy
                )
            )
        )
    }

    /// The menus when Wikipedia and Discogs cannot be reached.
    private static var unreachableMenus: BridgePersonSourceMenus {
        let unreachable: [BridgePersonSource] = [.wikipedia, .discogs]
        let text = textMenu([], unreachable: unreachable)
        return .linked(
            menus: BridgeLinkedSourceMenus(
                name: text,
                bio: text,
                links: linksMenu([], unreachable: unreachable)
            )
        )
    }

    /// The menus once each source has answered, of which the board draws the
    /// bio's.
    private static var answeredMenus: BridgePersonSourceMenus {
        let none = textMenu([])
        return .linked(
            menus: BridgeLinkedSourceMenus(
                name: none,
                bio: textMenu(
                    [
                        BridgeTextMenuRow(
                            source: .wikipedia,
                            state: .gives(
                                value:
                                    "Juno Vale is a singer and pianist from Bergen who writes slow, close songs for voice and piano. Her fourth record came out in 2009."
                            )
                        ),
                        BridgeTextMenuRow(
                            source: .discogs,
                            state: .gives(
                                value:
                                    "Singer and pianist from Bergen. Records for Northlight Recordings."
                            )
                        ),
                        BridgeTextMenuRow(source: .musicBrainz, state: .nothing),
                    ],
                    discogsPage: BoardDetails.discogsPage
                ),
                links: linksMenu([])
            )
        )
    }

    private static func textMenu(
        _ rows: [BridgeTextMenuRow],
        unreachable: [BridgePersonSource]? = nil,
        musicBrainzBusy: Bool = false,
        discogsPage: URL? = nil
    ) -> BridgeTextMenu {
        BridgeTextMenu(
            rows: rows,
            unreachable: unreachable,
            musicbrainzBusy: musicBrainzBusy,
            discogsPage: discogsPage
        )
    }

    private static func linksMenu(
        _ rows: [BridgeLinksMenuRow],
        unreachable: [BridgePersonSource]? = nil,
        musicBrainzBusy: Bool = false
    ) -> BridgeLinksMenu {
        BridgeLinksMenu(
            rows: rows,
            unreachable: unreachable,
            musicbrainzBusy: musicBrainzBusy,
            discogsPage: nil
        )
    }

    // MARK: - Merge

    /// Mara Quill's page with the merge sheet over it: the finder with `text`
    /// typed, or, once `picked` is set, the confirmation of the merge with
    /// that person.
    private static func merger(text: String = "", picked: String? = nil) -> ShotStage {
        let page = BoardPerson.maraGuitarist
        let name = page.head.name
        return personPage(
            page,
            sheet: AnyView(
                PersonMergeSheet(
                    personId: page.head.personId,
                    name: name,
                    text: text,
                    picked: picked
                )
            ),
            prepare: { shot in
                let answers = shot.answers
                let preview = mergePreview()
                let candidates = mergeCandidates
                shot.personEditorReads = PersonEditorReads(
                    mergeFinder: { _, _ in .fixed(candidates, answers: answers) },
                    mergePreview: { _, _ in .fixed(preview, answers: answers) }
                )
            },
            isSheetDrawn: { picked != nil || $0.windowHoldsFocus }
        )
    }

    /// The people the merge's finder finds for Mara.
    private static var mergeCandidates: [BridgeMergeCandidate] {
        [
            mergeCandidate(
                "Mara Quil",
                picture: false,
                sections: [role("Guitar"), role("Producer")]
            ),
            mergeCandidate("Mara Quill Quartet", picture: true, sections: [.albums]),
        ]
    }

    static func role(_ name: String) -> BridgePersonSectionKind {
        .role(
            heading: BridgeCreditRole.word(name),
            role: BridgePersonRoleKey(role: name.lowercased(), roleWords: nil)
        )
    }

    private static func mergeCandidate(
        _ name: String,
        picture: Bool,
        sections: [BridgePersonSectionKind]
    ) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: BoardLibrary.id(name),
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: picture ? BoardArtwork.ref(name, type: .artist) : nil,
                matchedOtherName: nil,
                says: nil
            ),
            sections: sections
        )
    }

    /// What merging Mara Quill and Mara Quil shows: the two people's sections
    /// and the page they become.
    static func mergePreview() -> BridgeMergePreview {
        func head(_ name: String, picture: Bool) -> BridgePersonHead {
            BridgePersonHead(
                personId: BoardLibrary.id(name),
                name: name,
                picture: picture ? BoardArtwork.ref(name, type: .artist) : nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            )
        }
        func counted(_ sections: [(BridgePersonSectionKind, UInt64)]) -> [BridgeMergeSection] {
            sections.map { BridgeMergeSection(kind: $0, count: $1) }
        }
        return BridgeMergePreview(
            first: BridgeMergePerson(
                head: head("Mara Quill", picture: true),
                sections: counted([(.albums, 24), (.works, 31), (role("Guitar"), 14)])
            ),
            second: BridgeMergePerson(
                head: head("Mara Quil", picture: false),
                sections: counted([(role("Guitar"), 1), (role("Producer"), 1)])
            ),
            merged: BridgeMergedPage(
                picture: BoardArtwork.ref("Mara Quill", type: .artist),
                sections: counted([
                    (.albums, 24), (.works, 31), (role("Guitar"), 15), (role("Producer"), 1),
                ])
            )
        )
    }
}
