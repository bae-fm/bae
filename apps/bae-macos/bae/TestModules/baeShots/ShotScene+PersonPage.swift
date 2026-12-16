import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import LibraryBrowse
@testable import MacServices
@testable import PictureGallery
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

/// A person's page in the artists and composers views, as the boards draw
/// it: an artist with albums, works and a role, the same with sections long
/// enough for See all, and a composer with works, parts and roles.
extension ShotScene {
    static let personPageScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.artists",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140)
        },
        ShotScene(
            id: "mac.library.person.in-place",
            size: CGSize(width: 1200, height: 900),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.leo, height: 900, inPlace: true)
        },
        ShotScene(
            id: "mac.library.person.long",
            // The board's window is 1500 points tall; the shots' free area is
            // 1170.
            size: CGSize(width: 1200, height: 1170),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.mara, height: 1170)
        },
        ShotScene(
            id: "mac.library.person-edit",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.plain))
        },
        ShotScene(
            id: "mac.library.person-edit.loading",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.loading))
        },
        ShotScene(
            id: "mac.library.person-edit.sources",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.sources))
        },
        ShotScene(
            id: "mac.library.person-edit.offline",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.offline))
        },
        ShotScene(
            id: "mac.library.person-edit.svenska",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.svenska))
        },
        ShotScene(
            id: "mac.library.person-edit.other-names",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.otherNames))
        },
        ShotScene(
            id: "mac.library.person.link",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .link)
        },
        ShotScene(
            id: "mac.library.person-pictures",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.sources))
        },
        ShotScene(
            id: "mac.library.person-pictures.kept",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.kept))
        },
        ShotScene(
            id: "mac.library.person-pictures.fetching",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.fetching))
        },
        ShotScene(
            id: "mac.library.person-pictures.offline",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.offline))
        },
        ShotScene(
            id: "mac.library.person-pictures.added",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.added))
        },
        ShotScene(
            id: "mac.library.person.merge",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.maraBehindMerge, height: 1140, modal: .merge)
        },
        ShotScene(
            id: "mac.library.person.merge-confirm",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(
                .maraBehindMerge,
                height: 1140,
                modal: .mergeConfirm
            )
        },
        ShotScene(
            id: "mac.library.person.composer",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.ada, height: 1140)
        },
    ]
}

extension ShotScene {
    private static func mergePreview(_ person: BoardPerson)
        -> BridgeMergePreview
    {
        func head(_ name: String) -> BridgePersonHead {
            BridgePersonHead(
                personId: name,
                name: name,
                picture: name == person.name ? cover(name) : nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            )
        }
        func counted(_ kinds: [BridgePersonSectionKind], _ counts: [UInt64])
            -> [BridgeMergeSection]
        {
            zip(kinds, counts).map { BridgeMergeSection(kind: $0, count: $1) }
        }
        // The board's merge counts only what the people are credited on:
        // the person's memberships are no part of it.
        let credited = person.sections.filter { !$0.kind.isMembers }
        let own = credited.map(\.kind)
        let ownCounts = credited.map(\.count)
        let other = [role("Guitar"), role("Producer")]
        let otherCounts: [UInt64] = [1, 1]
        // The merged page adds the other person's credits to the same
        // sections and appends the sections only the other has.
        var merged = zip(own, ownCounts)
            .map { kind, count in
                BridgeMergeSection(
                    kind: kind,
                    count: count
                        + zip(other, otherCounts).filter { $0.0 == kind }
                        .map(\.1).reduce(0, +)
                )
            }
        merged += zip(other, otherCounts)
            .filter { !own.contains($0.0) }
            .map { BridgeMergeSection(kind: $0, count: $1) }
        return BridgeMergePreview(
            first: BridgeMergePerson(
                head: head(person.name),
                sections: counted(own, ownCounts)
            ),
            second: BridgeMergePerson(
                head: head("Mara Quil"),
                sections: counted(other, otherCounts)
            ),
            merged: BridgeMergedPage(
                picture: cover(person.name),
                sections: merged
            )
        )
    }

    /// The sources a modal reads: the pictures sheet's, the editor's menus, or
    /// the artists a catalog lists for the link sheet.
    private static func personSources(_ modal: PersonModal?) -> PersonSources {
        let bytes: @Sendable (String) throws -> Data = { _ in
            try BoardArtwork.data(named: "Low Tide Hours")
        }
        let none = BridgeTextMenu(rows: [], unreachable: nil)
        var menus = BridgePersonSourceMenus(
            name: none,
            bio: none,
            links: BridgeLinksMenu(rows: [], unreachable: nil)
        )
        var pictures = BridgePersonSourcePictures(
            sections: [],
            asking: nil,
            unreachable: nil
        )
        var search = BridgeCatalogSearchState.searching
        switch modal {
        case .pictures(let shot): pictures = pictureSections(shot)
        case .link:
            // Core selects the best match, which MusicBrainz lists first.
            search = .found(
                matches: catalogMatches,
                selectedRecordId: "7d1c0e52"
            )
        default: menus = sourceMenus(modal?.editorShot ?? .plain)
        }
        return PersonSources.fixed(
            menus: menus,
            pictures: pictures,
            search: search,
            bytes: bytes
        )
    }

    /// The artists MusicBrainz lists under the person's name.
    private static var catalogMatches: [BridgeCatalogArtistMatch] {
        func match(_ name: String, _ says: String, _ id: String)
            -> BridgeCatalogArtistMatch
        {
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
        return [
            match(
                "Juno Vale",
                "Norwegian singer and pianist, born 1974",
                "7d1c0e52"
            ),
            match("Juno Vale", "Drummer from Leeds", "3a9f21b0"),
            match(
                "Juno Vale & the Low Hours",
                "Band, 2012 to 2016",
                "c48e7d11"
            ),
        ]
    }

    /// What core hands the pictures sheet in a state: Wikimedia Commons has
    /// three pictures and Discogs four.
    private static func pictureSections(_ shot: PicturesShot)
        -> BridgePersonSourcePictures
    {
        let kept = PersonModal.pictures(shot).keptSources
        func section(_ source: BridgeFetchedSource, _ count: Int)
            -> BridgePictureSection
        {
            BridgePictureSection(
                source: source,
                state: .pictures(
                    pictures: (1...count)
                        .map {
                            let address = PicturesShot.address(source, $0)
                            return BridgeSourcePicture(
                                url: address,
                                kept: kept.contains(address)
                            )
                        },
                    count: UInt32(count)
                )
            )
        }
        switch shot {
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

    /// The menus while the sources ask, and when none can be reached.
    private static func unansweredMenus(_ shot: EditorShot)
        -> BridgePersonSourceMenus
    {
        let sources: [BridgePersonSource] = [
            .wikipedia, .discogs, .musicBrainz,
        ]
        let unreachable: [BridgePersonSource]? =
            shot == .offline ? [.wikipedia, .discogs] : nil
        let rows = shot == .offline ? [] : sources
        let text = BridgeTextMenu(
            rows: rows.map { BridgeTextMenuRow(source: $0, state: .asking) },
            unreachable: unreachable
        )
        let links = BridgeLinksMenu(
            rows: rows.map { BridgeLinksMenuRow(source: $0, state: .asking) },
            unreachable: unreachable
        )
        return BridgePersonSourceMenus(name: text, bio: text, links: links)
    }

    /// What core hands the editor's source menus in a state.
    private static func sourceMenus(_ shot: EditorShot)
        -> BridgePersonSourceMenus
    {
        if shot == .loading || shot == .offline {
            return unansweredMenus(shot)
        }
        func row(_ source: BridgePersonSource, _ state: BridgeTextRowState)
            -> BridgeTextMenuRow
        {
            BridgeTextMenuRow(source: source, state: state)
        }
        func menu(_ rows: [BridgeTextMenuRow]) -> BridgeTextMenu {
            BridgeTextMenu(rows: rows, unreachable: nil)
        }
        return BridgePersonSourceMenus(
            name: menu([
                row(.wikipedia, .nothing),
                row(.discogs, .gives(value: "Juno Vale")),
                row(.musicBrainz, .gives(value: "Juno Vale")),
            ]),
            bio: menu([
                row(
                    .wikipedia,
                    .gives(
                        value:
                            "Juno Vale is a singer and pianist from Bergen who writes slow, close songs for voice and piano. Her fourth record came out in 2009."
                    )
                ),
                row(
                    .discogs,
                    .gives(
                        value:
                            "Singer and pianist from Bergen. Records for Northlight Recordings."
                    )
                ),
                row(.musicBrainz, .nothing),
            ]),
            links: BridgeLinksMenu(
                rows: [
                    BridgeLinksMenuRow(
                        source: .wikipedia,
                        state: .gives(value: ["https://example.com/wiki"])
                    ),
                    BridgeLinksMenuRow(source: .discogs, state: .nothing),
                    BridgeLinksMenuRow(source: .musicBrainz, state: .nothing),
                ],
                unreachable: nil
            )
        )
    }

    /// A section as core delivers it for the board's page: it shows the rows
    /// the board draws and offers See all when it lists more.
    private static func pageSection(
        _ section: BoardPerson.Section
    ) -> BridgePersonSection {
        let shown = UInt64(
            section.kind.isWorks
                ? section.works.count
                : section.kind.isMembers
                    ? section.members.count : section.tiles.count
        )
        return BridgePersonSection(
            kind: section.kind,
            count: section.count,
            shown: shown,
            showsSeeAll: section.count > shown
        )
    }

    /// The bio and links the editor's fields show in a language.
    nonisolated private static func editText(
        _ person: BoardPerson,
        language: String?
    ) -> BridgePersonEditText {
        language == "sv"
            ? BridgePersonEditText(
                nameSource: .discogs,
                linksSource: .discogs,
                language: "sv",
                bio: BridgePersonBio(
                    text:
                        "Juno Vale är en sångerska och pianist som skriver långsamma, nära sånger för röst och piano.",
                    source: .wikipedia
                ),
                links: person.webLinks,
                languages: boardLanguages(selected: "sv")
            )
            : BridgePersonEditText(
                nameSource: .discogs,
                linksSource: .discogs,
                language: "en",
                bio: BridgePersonBio(text: person.bio, source: .wikipedia),
                links: person.webLinks,
                languages: boardLanguages(selected: "en")
            )
    }

    /// The library's two languages, as the editor's language control lists
    /// them, with `selected` showing.
    nonisolated private static func boardLanguages(selected: String)
        -> [BridgeEditLanguage]
    {
        [("en", "English"), ("sv", "Svenska")]
            .map { tag, name in
                BridgeEditLanguage(
                    tag: tag,
                    name: name,
                    selected: tag == selected
                )
            }
    }

    /// The reads of the page the board draws for `person`.
    private static func personPage(
        _ person: BoardPerson,
        edit: EditorShot? = nil,
        asked: AskedReads
    ) -> PersonReads {
        let tiles = person.sections.map { section in
            (
                kind: section.kind,
                albums: section.tiles.map { tile in
                    BridgeAlbumAppearance(
                        album: gridAlbum(tile.title, person.name, tile.year),
                        primaryReleaseUnplayable: false,
                        displayArtistLine: tile.artist.map { .named($0) }
                    )
                }
            )
        }
        return PersonReads.fixed(
            head: BridgePersonHead(
                personId: person.name,
                name: person.name,
                picture: person.hasPicture ? cover(person.name) : nil,
                alsoKnownAs: edit == .otherNames
                    ? [
                        BridgeOtherName(key: "j-vale", name: "J. Vale"),
                        BridgeOtherName(key: "juno-v", name: "Juno V."),
                    ]
                    : nil,
                linked: [
                    BridgeLinkedRecord(
                        catalog: .discogs,
                        recordId: "284731",
                        url: "https://example.com/discogs/284731"
                    )
                ],
                unlinked: [.musicBrainz]
            ),
            sections: person.sections.map(pageSection),
            shownText: BridgePersonShownText(
                bio: person.bio.isEmpty
                    ? nil
                    : BridgePersonBio(text: person.bio, source: .wikipedia),
                links: person.links.isEmpty ? nil : person.webLinks
            ),
            albums: { kind in
                asked.mark()
                return tiles.first { $0.kind == kind }?.albums ?? []
            },
            members: person.sections.flatMap { $0.members }
                .map { member in
                    BridgePersonMember(
                        personId: member.name,
                        name: member.name,
                        picture: cover(member.name),
                        instruments: [member.plays]
                    )
                },
            works: workRows(person)
        )
    }

    /// The reads of the editor, pictures sheet and merge the board draws for
    /// `person`.
    private static func personEditor(
        _ person: BoardPerson,
        keptPictures: Int = 2,
        keptSources: Set<String> = [],
        asked: AskedReads,
        picturesAsked: AskedReads,
        answers: UnansweredCount
    ) -> PersonEditorReads {
        PersonEditorReads.fixed(
            editText: {
                asked.mark()
                return editText(person, language: $0.language)
            },
            pictures: keptPicturesRows(person, keptPictures),
            keptSources: keptSources,
            merge: (candidates: mergeCandidates, preview: mergePreview(person)),
            answers: answers,
            onPictures: { picturesAsked.mark() }
        )
    }

    /// The pictures kept for `person`, the first of them main.
    private static func keptPicturesRows(
        _ person: BoardPerson,
        _ count: Int
    ) -> [BridgePersonPicture] {
        (1...count)
            .map { index in
                BridgePersonPicture(
                    pictureId: String(index),
                    image: BoardArtwork.keptPicture(
                        of: person.name,
                        index: index
                    ),
                    isMain: index == 1,
                    originUrl: nil
                )
            }
    }

    private static func workRows(_ person: BoardPerson)
        -> [BridgePersonWork]
    {
        person.sections.flatMap { $0.works }
            .enumerated()
            .map { index, work in
                BridgePersonWork(
                    id: Int64(index),
                    work: BridgeWorkSummary(
                        workId: "work-\(index)",
                        title: work.title,
                        composerNames: work.composers ?? person.name,
                        representativeCover: cover(work.art)
                    ),
                    part: work.part,
                    pageWorkId: "work-\(index)"
                )
            }
    }

    /// What opens over the person's page.
    fileprivate enum PersonModal {
        case editor(EditorShot)
        case merge
        case mergeConfirm
        case link
        case pictures(PicturesShot)

        /// How many pictures the person keeps in the state.
        var keptPictures: Int {
            if case .pictures(.added) = self {
                3
            }
            else {
                2
            }
        }

        /// The source pictures the library keeps a copy of in the state: the
        /// board's third Discogs picture.
        var keptSources: Set<String> {
            if case .pictures = self {
                [PicturesShot.address(.discogs, 3)]
            }
            else {
                []
            }
        }

        /// `stage`, drawn once the sheets the modal shows hang where the
        /// app hangs them: the editor and the merge sheets from the main
        /// window, the Link and pictures sheets from the editor's sheet.
        @MainActor
        func awaited(_ stage: ShotStage) -> ShotStage {
            switch self {
            case .editor, .merge, .mergeConfirm: stage.awaitingSheet()
            case .link, .pictures: stage.awaitingSheetOnSheet()
            }
        }

        /// The editor state the modal shows, when it shows the editor: the
        /// Link and pictures sheets hang from the editor at rest.
        var editorShot: EditorShot? {
            switch self {
            case .editor(let shot): shot
            case .link, .pictures: .plain
            case .merge, .mergeConfirm: nil
            }
        }
    }

    /// The pictures sheet's states the boards draw.
    fileprivate enum PicturesShot {
        case sources, kept, fetching, offline, added

        /// The picture the person just added with Add picture…, when the
        /// board shows one.
        var added: String? { self == .added ? "3" : nil }

        /// The picture the board has picked, among the person's `kept`
        /// pictures.
        func pick(among kept: [BridgePersonPicture])
            -> MacPictureGallery.Pick
        {
            switch self {
            case .sources:
                .source(
                    MacPictureGallery.SourcePicture(
                        source: .discogs,
                        url: Self.address(.discogs, 1)
                    )
                )
            case .kept: .kept(pictureId: kept[1].pictureId)
            case .fetching, .offline: .kept(pictureId: kept[0].pictureId)
            case .added: .kept(pictureId: kept[2].pictureId)
            }
        }

        /// The address of the `index`th picture a source shows.
        static func address(_ source: BridgeFetchedSource, _ index: Int)
            -> String
        {
            "file:///shots/\(source.name)/\(index).png"
        }
    }

    /// The editor's states the boards draw.
    fileprivate enum EditorShot {
        case plain, loading, sources, offline, svenska, otherNames

        /// Whether the state shows the bio's source menu open.
        var opensBioMenu: Bool {
            self == .loading || self == .sources || self == .offline
        }
    }

    fileprivate static func personPageStage(
        _ person: BoardPerson,
        height: CGFloat,
        modal: PersonModal? = nil,
        inPlace: Bool = false
    ) -> ShotStage {
        let uiStore = UiStore()
        let asked = AskedReads()
        let editorAsked = AskedReads()
        let picturesAsked = AskedReads()
        let editorAnswers = UnansweredCount()
        let reads = personPage(person, edit: modal?.editorShot, asked: asked)
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            artists: person.list.map {
                artistSummary($0, albums: 1)
            },
            composers: person.list.map(composerSummary),
            personReads: reads,
            personEditorReads: personEditor(
                person,
                keptPictures: modal?.keptPictures ?? 2,
                keptSources: modal?.keptSources ?? [],
                asked: editorAsked,
                picturesAsked: picturesAsked,
                answers: editorAnswers
            ),
            personSources: personSources(modal)
        )
        if inPlace {
            // Opened from the open album's Details, in place of the album.
            uiStore.selectAlbum(boardAlbumDetail().album.id)
            uiStore.openPerson(person.name)
        }
        else if person.composer {
            uiStore.setLibraryBrowserMode(.composers)
            backing.session.selectComposer(person.name)
        }
        else {
            uiStore.setLibraryBrowserMode(.artists)
            backing.session.selectArtist(person.name)
        }
        if let modal {
            present(modal, over: person, reads: reads, in: uiStore)
        }
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            // The in-place board plays the album the page opened from.
            playbackStore: inPlace ? boardPlayback() : playingGlassWeather(),
            images: images,
            size: CGSize(width: 1200, height: height)
        )
        let stage = ShotStage(window, images: images) {
            let artists = backing.session.artists.list?.positionCount ?? 0
            let composers = backing.session.composers.list?.positionCount ?? 0
            // An editor scene also waits for the editor's reads to answer.
            let editorShown =
                modal?.editorShot == nil
                || (editorAsked.hasRows && picturesAsked.hasRows
                    && editorAnswers.value == 0)
            return (inPlace || artists > 0 || composers > 0) && asked.hasRows
                && editorShown
        }
        return modal?.awaited(stage) ?? stage
    }

    /// The composer `name` as the Composers list shows it.
    private static func composerSummary(_ name: String)
        -> BridgeComposerSummary
    {
        BridgeComposerSummary(
            personId: name,
            name: name,
            countLine: BridgeCountLabel(
                key: "core.library.work_count",
                count: 1
            ),
            image: cover(name)
        )
    }

    /// The now-playing bar the person boards draw.
    @MainActor
    private static func playingGlassWeather() -> PlaybackStore {
        boardPlayback(
            held: [BridgeTrackSpan(start: 0, end: 0.4)],
            playing: BoardNowPlaying(
                title: "Glass Weather",
                artist: "Juno Vale",
                positionMs: 72_000,
                durationMs: 281_000
            )
        )
    }

    /// The bio field's source menu open, for the states that open it; the app
    /// shows it in a panel of its own, which a shot does not capture.
    @ViewBuilder
    private static func bioMenu(_ shot: EditorShot) -> some View {
        if shot.opensBioMenu {
            let model = SourceMenuModel(
                sourceMenus(shot).bio,
                pick: { _, _ in }
            )
            let menu = MacMenu(
                SourceMenuModel.popUpEntries(
                    model,
                    offline: PersonField.bio.offline,
                    none: PersonField.bio.none
                ),
                selection: .wikipedia,
                select: { _ in }
            )
            MacMenuInPlace(
                { menu.entries },
                highlighted: shot == .sources ? menu.chosen : nil,
                kind: .sources
            )
        }
    }

    /// Open the editor of `person` with its pictures sheet hung from it.
    private static func presentPictures(
        _ shot: PicturesShot,
        over person: BoardPerson,
        headReader: PersonHeadReader,
        in uiStore: UiStore
    ) {
        let name = person.name
        let kept = keptPicturesRows(
            person,
            PersonModal.pictures(shot).keptPictures
        )
        uiStore.presentSheet { _ in
            MacPersonEditor(personId: name, headReader: headReader, onClose: {})
                .background(Theme.surfaceElevated)
                .background { DisableSheetAnimation() }
        }
        uiStore.presentSheet(size: MacPictureGallery.sheetSize(in:)) { _ in
            MacPictureGallery(
                personId: name,
                personName: name,
                pick: shot.pick(among: kept),
                added: shot.added,
                onClose: {}
            )
            .background(Theme.surfaceElevated)
            .background { DisableSheetAnimation() }
        }
    }

    /// Open `modal` over the page of `person`, as the page's menu opens it.
    private static func present(
        _ modal: PersonModal,
        over person: BoardPerson,
        reads: PersonReads,
        in uiStore: UiStore
    ) {
        let name = person.name
        func openHead() -> PersonHeadReader {
            let reader = PersonHeadReader()
            reader.open(
                personId: name,
                reads: reads,
                onError: { uiStore.showError($0) }
            )
            return reader
        }
        switch modal {
        case .editor(let shot):
            presentEditor(shot, for: name, headReader: openHead(), in: uiStore)
        case .link:
            let headReader = openHead()
            // The editor's Link sheet, hung from the editor's sheet as the
            // editor hangs it.
            uiStore.presentSheet { _ in
                MacPersonEditor(
                    personId: name,
                    headReader: headReader,
                    onClose: {}
                )
                .background(Theme.surfaceElevated)
                .sheet(isPresented: .constant(true)) {
                    MacLinkCatalogSheet(
                        personId: name,
                        personName: name,
                        catalog: .musicBrainz,
                        onClose: {}
                    )
                    .background { DisableSheetAnimation() }
                }
                .background { DisableSheetAnimation() }
            }
        case .pictures(let shot):
            presentPictures(
                shot,
                over: person,
                headReader: openHead(),
                in: uiStore
            )
        case .merge:
            uiStore.presentSheet { _ in
                MacPersonMerge(
                    personId: name,
                    personName: name,
                    text: "Mara",
                    selectedId: "Mara Quil",
                    onClose: {}
                )
                .background { DisableSheetAnimation() }
            }
        case .mergeConfirm:
            uiStore.presentSheet { _ in
                MacPersonMerge(
                    personId: name,
                    personName: name,
                    pickedId: "Mara Quil",
                    onClose: {}
                )
                .background { DisableSheetAnimation() }
            }
        }
    }

    private static func presentEditor(
        _ shot: EditorShot,
        for name: String,
        headReader: PersonHeadReader,
        in uiStore: UiStore
    ) {
        uiStore.presentSheet { _ in
            // The bio menu's right edge aligns with the bio field's.
            OverWindow.menu(
                bioMenu(shot),
                topTrailing: CGPoint(x: 24, y: 390),
                over: MacPersonEditor(
                    personId: name,
                    headReader: headReader,
                    language: shot == .svenska ? "sv" : nil,
                    onClose: {}
                )
                .background(Theme.surfaceElevated)
            )
            .background { DisableSheetAnimation() }
        }
    }

    /// The people the merge board's finder finds.
    private static var mergeCandidates: [BridgeMergeCandidate] {
        [
            mergeCandidate(
                "Mara Quil",
                picture: nil,
                sections: [role("Guitar"), role("Producer")]
            ),
            mergeCandidate(
                "Mara Quill Quartet",
                picture: cover("Mara Quill Quartet"),
                sections: [.albums]
            ),
        ]
    }

    private static func role(_ name: String) -> BridgePersonSectionKind {
        .role(
            heading: .word(name),
            role: BridgePersonRoleKey(
                role: name.lowercased(),
                roleWords: nil
            )
        )
    }

    private static func mergeCandidate(
        _ name: String,
        picture: BridgeImageRef?,
        sections: [BridgePersonSectionKind]
    ) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: name,
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: picture,
                matchedOtherName: nil,
                says: nil
            ),
            sections: sections
        )
    }
}

/// Whether the page has asked for the tiles of a section, which it does once
/// its sections arrive. A scene's wait reads it under observation tracking, so
/// marking it wakes the wait.
final class AskedReads: @unchecked Sendable, Observable {
    private let registrar = ObservationRegistrar()
    private let lock = NSLock()
    private var rows = false

    var hasRows: Bool {
        registrar.access(self, keyPath: \.hasRows)
        return lock.withLock { rows }
    }

    func mark() {
        registrar.withMutation(of: self, keyPath: \.hasRows) {
            lock.withLock { rows = true }
        }
    }
}
