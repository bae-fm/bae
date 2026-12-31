import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacComponents
@testable import MacServices
@testable import PictureGallery
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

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
            id: "mac.library.person.not-in-library",
            // The page runs past the window, which fills the shots' free
            // area, as its board draws it.
            size: CGSize(width: 1200, height: 1170),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.odile, height: 1170)
        },
        ShotScene(
            id: "mac.library.person.lists-fetching",
            size: CGSize(width: 1200, height: 860),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.odileFetching, height: 860)
        },
        ShotScene(
            id: "mac.library.person.lists-unreachable",
            size: CGSize(width: 1200, height: 860),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.odileUnreachable, height: 860)
        },
        ShotScene(
            id: "mac.library.person.no-record",
            size: CGSize(width: 1200, height: 800),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.tomasUnrecorded, height: 800)
        },
        ShotScene(
            id: "mac.library.person.discogs-notice",
            // The page runs past the window, which fills the shots' free
            // area, as its board draws it.
            size: CGSize(width: 1200, height: 1170),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.odileFromDiscogs, height: 1170)
        },
        ShotScene(
            id: "mac.library.person.long",
            // The page runs past the window, which fills the shots' free
            // area, as its board draws it.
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
            id: "mac.library.person-edit.musicbrainz-busy",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .editor(.busy))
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
            personPageStage(.juno, height: 1140, modal: .link(.found))
        },
        ShotScene(
            id: "mac.library.person.link-musicbrainz-busy",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .link(.searchBusy))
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
            id: "mac.library.person-pictures.musicbrainz-busy",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            personPageStage(.juno, height: 1140, modal: .pictures(.busy))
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
        let credited = person.sections.filter {
            $0.kind != .members && $0.kind != .memberOf
        }
        let own = credited.map(\.kind)
        // The preview counts what the library holds.
        let ownCounts = credited.map { $0.held ?? $0.count }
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
        let bytes: @Sendable (String) throws -> Data = {
            try PicturesShot.bytes(of: "Juno Vale", at: $0)
        }
        var pictures = BridgePersonSourcePictures(
            sections: [],
            asking: nil,
            unreachable: nil
        )
        var search = BridgeCatalogSearchState.searching(
            musicbrainzBusy: false
        )
        switch modal {
        case .pictures(let shot): pictures = shot.sections
        case .link(.searchBusy):
            search = .searching(musicbrainzBusy: true)
        case .link:
            // Core selects the best match, which MusicBrainz lists first.
            search = .found(
                matches: catalogMatches,
                selectedRecordId: "7d1c0e52",
                discogsPage: nil
            )
        default: break
        }
        return PersonSources.fixed(
            menus: sourceMenus(modal?.editorShot ?? .plain),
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

    /// The menus while the sources ask, and when none can be reached.
    private static func unansweredMenus(_ shot: EditorShot)
        -> BridgePersonSourceMenus
    {
        let bioSources: [BridgePersonSource] = [.wikipedia, .discogs]
        let sources = bioSources + [.musicBrainz]
        func text(_ sources: [BridgePersonSource]) -> BridgeTextMenu {
            BridgeTextMenu(
                rows: shot == .offline
                    ? []
                    : sources.map {
                        BridgeTextMenuRow(source: $0, state: .asking)
                    },
                unreachable: shot == .offline ? sources : nil,
                musicbrainzBusy: shot == .busy,
                discogsPage: nil
            )
        }
        let links = BridgeLinksMenu(
            rows: shot == .offline
                ? []
                : sources.map {
                    BridgeLinksMenuRow(source: $0, state: .asking)
                },
            unreachable: shot == .offline ? sources : nil,
            musicbrainzBusy: shot == .busy,
            discogsPage: nil
        )
        return .linked(
            menus: BridgeLinkedSourceMenus(
                name: text(sources),
                bio: text(bioSources),
                links: links
            )
        )
    }

    /// What core hands the editor's source menus in a state.
    private static func sourceMenus(_ shot: EditorShot)
        -> BridgePersonSourceMenus
    {
        if shot == .loading || shot == .busy || shot == .offline {
            return unansweredMenus(shot)
        }
        func row(_ source: BridgePersonSource, _ state: BridgeTextRowState)
            -> BridgeTextMenuRow
        {
            BridgeTextMenuRow(source: source, state: state)
        }
        // Both menus show a value from Discogs.
        func menu(_ rows: [BridgeTextMenuRow]) -> BridgeTextMenu {
            BridgeTextMenu(
                rows: rows,
                unreachable: nil,
                musicbrainzBusy: false,
                discogsPage: ShotScene.boardDiscogsPage
            )
        }
        return .linked(
            menus: BridgeLinkedSourceMenus(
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
                ]),
                links: BridgeLinksMenu(
                    rows: [
                        BridgeLinksMenuRow(
                            source: .wikipedia,
                            state: .gives(value: ["https://example.com/wiki"])
                        ),
                        BridgeLinksMenuRow(source: .discogs, state: .nothing),
                        BridgeLinksMenuRow(
                            source: .musicBrainz,
                            state: .nothing
                        ),
                    ],
                    unreachable: nil,
                    musicbrainzBusy: false,
                    discogsPage: nil
                )
            )
        )
    }

    /// A section as core delivers it for the board's page: it shows the rows
    /// the board draws and offers See all when it lists more.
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
                languages: boardLanguages(selected: "sv"),
                discogsPage: ShotScene.boardDiscogsPage
            )
            : BridgePersonEditText(
                nameSource: .discogs,
                linksSource: .discogs,
                language: "en",
                bio: BridgePersonBio(text: person.bio, source: .wikipedia),
                links: person.webLinks,
                languages: boardLanguages(selected: "en"),
                discogsPage: ShotScene.boardDiscogsPage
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

    /// The reads of the editor, pictures sheet and merge the board draws for
    /// `person`.
    private static func personEditor(
        _ person: BoardPerson,
        keptPictures: Int = 2,
        discogsCopy: String? = nil,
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
            pictures: PicturesShot.keptPictures(
                of: person.name,
                count: keptPictures,
                discogsCopy: discogsCopy
            ),
            keptSources: keptSources,
            merge: (candidates: mergeCandidates, preview: mergePreview(person)),
            answers: answers,
            onPictures: { picturesAsked.mark() }
        )
    }

    /// What the Link sheet shows: the artists found, or a search that a busy
    /// MusicBrainz keeps waiting.
    enum LinkShot {
        case found, searchBusy
    }

    /// What opens over the person's page.
    fileprivate enum PersonModal {
        case editor(EditorShot)
        case merge
        case mergeConfirm
        case link(LinkShot)
        case pictures(PicturesShot)

        /// How many pictures the person keeps in the state.
        var keptPictures: Int {
            if case .pictures(let shot) = self {
                shot.keptCount
            }
            else {
                2
            }
        }

        /// The kept picture the board draws as copied from Discogs.
        var discogsCopy: String? {
            if case .pictures(let shot) = self {
                shot.discogsCopy
            }
            else {
                nil
            }
        }

        /// The source pictures the library keeps a copy of in the state.
        var keptSources: Set<String> {
            if case .pictures(let shot) = self {
                shot.keptSources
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
            case .editor, .mergeConfirm: stage.awaitingSheet()
            case .merge: stage.awaitingTypedText()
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

    /// The editor's states the boards draw.
    fileprivate enum EditorShot {
        case plain, loading, busy, sources, offline, svenska, otherNames

        /// Whether the state shows the bio's source menu open.
        var opensBioMenu: Bool {
            self == .loading || self == .busy || self == .sources
                || self == .offline
        }

        /// The person's other names, which one state shows.
        var otherNames: [BridgeOtherName]? {
            self == .otherNames
                ? [
                    BridgeOtherName(key: "j-vale", name: "J. Vale"),
                    BridgeOtherName(key: "juno-v", name: "Juno V."),
                ]
                : nil
        }
    }

    /// The lightbox a stage shows, if it shows one, and the load of its
    /// picture.
    @MainActor
    private struct LightboxShot {
        let lightbox: PersonLightbox?
        let load: LightboxImageLoad

        /// Whether the lightbox shows what core answered: its words, or its
        /// picture once `images` has loaded it. True without a lightbox.
        func isShown(images: ImageStore) -> Bool {
            switch lightbox?.content {
            case .waiting: false
            case .pictures:
                load.phase.image != nil && images.unansweredImages == 0
            case .message, nil: true
            }
        }
    }

    /// The reads of a person's editor that a stage's page takes, and what
    /// they have answered.
    @MainActor
    private struct EditorReadsShot {
        private let modal: PersonModal?
        private let editorAsked = AskedReads()
        private let picturesAsked = AskedReads()
        private let editorAnswers = UnansweredCount()
        let reads: PersonEditorReads

        init(_ person: BoardPerson, modal: PersonModal?) {
            self.modal = modal
            reads = personEditor(
                person,
                keptPictures: modal?.keptPictures ?? 2,
                discogsCopy: modal?.discogsCopy,
                keptSources: modal?.keptSources ?? [],
                asked: editorAsked,
                picturesAsked: picturesAsked,
                answers: editorAnswers
            )
        }

        /// Whether the editor's reads have answered, for a modal that shows
        /// the editor. True for any other.
        var isShown: Bool {
            modal?.editorShot == nil
                || (editorAsked.hasRows && picturesAsked.hasRows
                    && editorAnswers.value == 0)
        }
    }

    /// `person`'s page in the library window, with `gallery` in the lightbox
    /// over it.
    static func personLightboxStage(
        _ person: BoardPerson,
        _ gallery: BridgePersonGallery
    ) -> ShotStage {
        personPageStage(person, height: 800, lightbox: gallery)
    }

    /// The lightbox of `person` in `uiStore`, which shows `gallery`.
    private static func presentLightbox(
        of person: BoardPerson,
        _ gallery: BridgePersonGallery,
        in uiStore: UiStore
    ) -> PersonLightbox {
        let lightbox = PersonLightbox(
            personId: person.name,
            name: person.name,
            sources: PersonSources(gallery: { _ in .fixed(gallery) }),
            counting: nil
        )
        uiStore.presentLightbox(.person(lightbox))
        lightbox.open()
        return lightbox
    }

    private static func personPageStage(
        _ person: BoardPerson,
        height: CGFloat,
        modal: PersonModal? = nil,
        inPlace: Bool = false,
        lightbox gallery: BridgePersonGallery? = nil
    ) -> ShotStage {
        let uiStore = UiStore()
        let asked = AskedReads()
        let reads = personPage(
            person,
            otherNames: modal?.editorShot?.otherNames,
            onAlbums: { asked.mark() }
        )
        let editor = EditorReadsShot(person, modal: modal)
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            artists: person.list.map {
                artistSummary($0, albums: 1)
            },
            composers: person.list.map(composerSummary),
            personReads: reads,
            personEditorReads: editor.reads,
            personSources: personSources(modal)
        )
        open(person, inPlace: inPlace, in: uiStore, session: backing.session)
        if let modal {
            present(
                modal,
                over: person,
                reads: reads,
                editorReads: editor.reads,
                in: uiStore
            )
        }
        let shot = LightboxShot(
            lightbox: gallery.map {
                presentLightbox(of: person, $0, in: uiStore)
            },
            load: .withoutLiveText()
        )
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            // The in-place board plays the album the page opened from.
            playbackStore: inPlace ? boardPlayback() : playingGlassWeather(),
            images: images,
            size: CGSize(width: 1200, height: height),
            window: AnyView(MacMainWindowContainer(lightboxLoad: shot.load))
        )
        let stage = ShotStage(window, images: images) {
            let artists = backing.session.artists.list?.positionCount ?? 0
            let composers = backing.session.composers.list?.positionCount ?? 0
            // An editor scene also waits for the editor's reads to answer.
            return shot.isShown(images: images)
                && (inPlace || artists > 0 || composers > 0)
                && asked.hasRows
                && editor.isShown
        }
        return modal?.awaited(stage) ?? stage
    }

    /// Show `person`'s page: in the Artists or Composers list, or with
    /// `inPlace` over the album it was opened from.
    static func open(
        _ person: BoardPerson,
        inPlace: Bool,
        in uiStore: UiStore,
        session: LibraryBrowseSession
    ) {
        if inPlace {
            // Opened from the open album's Details, in place of the album.
            uiStore.selectAlbum(boardAlbumDetail().album.id)
            uiStore.openPerson(person.name)
        }
        else if person.composer {
            uiStore.setLibraryBrowserMode(.composers)
            session.selectComposer(person.name)
        }
        else {
            uiStore.setLibraryBrowserMode(.artists)
            session.selectArtist(person.name)
        }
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
    static func playingGlassWeather() -> PlaybackStore {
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
            let answer = SourceMenuAnswer(sourceMenus(shot)) { menus in
                SourceMenuModel(menus.bio, pick: { _, _ in })
            }
            let menu = MacMenu(
                SourceMenuAnswer.popUpEntries(
                    answer,
                    offline: PersonField.bio.offline,
                    none: PersonField.bio.none,
                    open: { _ in }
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
        let kept = PicturesShot.keptPictures(
            of: name,
            count: shot.keptCount,
            discogsCopy: shot.discogsCopy
        )
        uiStore.presentSheet { _ in
            MacLibraryPersonEdit(
                personId: name,
                headReader: headReader,
                onClose: {}
            )
            .background(Theme.surfaceElevated)
        }
        uiStore.presentSheet(size: MacPictureSections.sheetSize(in:)) { _ in
            MacPictureSections(
                personId: name,
                personName: name,
                pick: shot.pick(among: kept),
                added: shot.added,
                onClose: {}
            )
            .background(Theme.surfaceElevated)
        }
    }

    /// Open `modal` over the page of `person`, as the page's menu opens it.
    private static func present(
        _ modal: PersonModal,
        over person: BoardPerson,
        reads: PersonReads,
        editorReads: PersonEditorReads,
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
        case .link(let shot):
            presentLink(shot, for: name, headReader: openHead(), in: uiStore)
        case .pictures(let shot):
            presentPictures(
                shot,
                over: person,
                headReader: openHead(),
                in: uiStore
            )
        case .merge, .mergeConfirm:
            let confirming =
                if case .mergeConfirm = modal { true }
                else { false }
            let headReader = openHead()
            // The app's menu opens the sheet over a head already read, so
            // the sheet's field is there to take the keyboard as it opens.
            withObservationTracking {
                _ = headReader.value
            } onChange: {
                Task { @MainActor in
                    uiStore.presentSheet { _ in
                        MacLibraryPersonMerge(
                            personId: name,
                            headReader: headReader,
                            reads: editorReads,
                            text: confirming ? "" : "Mara",
                            selectedId: confirming ? nil : "Mara Quil",
                            pickedId: confirming ? "Mara Quil" : nil,
                            onClose: {}
                        )
                    }
                }
            }
        }
    }

    private static func presentLink(
        _ shot: LinkShot,
        for name: String,
        headReader: PersonHeadReader,
        in uiStore: UiStore
    ) {
        uiStore.presentSheet { _ in
            MacLibraryPersonEdit(
                personId: name,
                headReader: headReader,
                onClose: {}
            )
            .background(Theme.surfaceElevated)
            .sheet(isPresented: .constant(true)) {
                MacLibraryPersonLink(
                    personId: name,
                    personName: name,
                    catalog: .musicBrainz,
                    presentation: PersonLinkPresentation()
                )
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
                over: MacLibraryPersonEdit(
                    personId: name,
                    headReader: headReader,
                    language: shot == .svenska ? "sv" : nil,
                    onClose: {}
                )
                .background(Theme.surfaceElevated)
            )
        }
    }
}
