import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import AlbumPage
@testable import ComponentShots
@testable import Fixtures
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// The library's release editor over the album page, as the boards draw
    /// it: on its own, with Change cover over it, with its album pop-up open
    /// over its row, over a release a CUE sheet carves from one image, and
    /// saving that release after its sheet's Audio file pop-up picked the
    /// rip, while the save reads the rip.
    static let albumEditorScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.edit",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .editor, release: filledRelease)
        },
        ShotScene(
            id: "mac.album.edit.cover",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .coverSheet)
        },
        ShotScene(
            id: "mac.album.edit.album-picker",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .albumMenu)
        },
        ShotScene(
            id: "mac.album.edit.artist",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.open),
                release: artistPickerRelease(.open)
            )
        },
        ShotScene(
            id: "mac.album.edit.artist-search",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.searching),
                release: artistPickerRelease(.searching)
            )
        },
        ShotScene(
            id: "mac.album.edit.artist-searching",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.catalogsAnswering),
                release: artistPickerRelease(.catalogsAnswering)
            )
        },
        ShotScene(
            id: "mac.album.edit.artist-unreachable",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.catalogsUnreachable),
                release: artistPickerRelease(.catalogsUnreachable)
            )
        },
        ShotScene(
            id: "mac.album.edit.artist-new",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.typedNew),
                release: artistPickerRelease(.typedNew)
            )
        },
        ShotScene(
            id: "mac.album.edit.artist-suggested",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.suggested),
                release: artistPickerRelease(.suggested)
            )
        },
        ShotScene(
            id: "mac.album.edit.cue-image",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .editor, release: cueRelease(.original))
        },
        ShotScene(
            id: "mac.album.edit.reading-file",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .saving, release: cueRelease(.rebound))
        },
        // Its board draws the window at the album page boards' height.
        ShotScene(
            id: "mac.album.edit.drop-tracks",
            size: CGSize(width: 1_200, height: 1_020),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .dropTracksAlert,
                release: ignoredCueRelease,
                size: CGSize(width: 1_200, height: 1_020)
            )
            .awaitingSheetOnSheet()
        },
    ]

    /// The window the editor's other boards draw, which fits in the shot
    /// display's free area.
    private static let albumEditorSize = CGSize(width: 1_200, height: 1_100)

    private enum AlbumEditorStage: Equatable {
        case editor
        case coverSheet
        case albumMenu
        /// The album artist field open on its people picker.
        case artistPicker(ArtistPickerExample)
        /// The editor's Save runs and never finishes.
        case saving
        case dropTracksAlert
    }

    /// What the album artist field's people picker shows: the credits of the
    /// field alone, a search that found library and catalog people, the same
    /// search while the catalogs answer and with the catalogs out of reach, a
    /// typed new person, and the people suggested for a new credit.
    enum ArtistPickerExample {
        case open, searching, catalogsAnswering, catalogsUnreachable, typedNew,
            suggested

        /// Whether the person has typed into the picker's search.
        var searches: Bool {
            switch self {
            case .searching, .catalogsAnswering, .catalogsUnreachable: true
            case .open, .typedNew, .suggested: false
            }
        }
    }

    private static let editedReleaseId = "rel-board-0"

    /// The album page behind the editor: Northbound, the first card of the
    /// board's grid, with its four tracks and its cover.
    static var northboundAlbumDetail: PreviewAlbum {
        var detail = PreviewData.boardAlbumDetail(
            title: "Northbound",
            year: 1974,
            catalogNumber: "HR-0412",
            tracks: PreviewData.northboundTracks.map { ($0.title, $0.seconds) }
        )
        let image = cover("Northbound")
        detail.album.cover = image
        detail.shownRelease.cover = image
        // The bar plays a track of Low Tide Hours, so none of these tracks
        // is the current one, as the boards draw them.
        var index = 0
        detail.trackGroups = detail.trackGroups.map { group in
            var group = group
            group.tracks = group.tracks.map { track in
                var track = track
                track.id = "northbound-track-\(index)"
                index += 1
                return track
            }
            return group
        }
        return detail
    }

    /// The edited release with every field the editor offers filled, as the
    /// first board draws it: a second label, a barcode, two details, and
    /// the second track by an artist of its own.
    private static var filledRelease: PreviewReleaseEdit {
        var release = editedRelease
        var pressing = release.values.pressing
        // The heading is on the first label row and Add under the last.
        pressing.labels[0].place = BridgeListPlace(
            labelled: true,
            addsRow: false
        )
        pressing.labels.append(
            BridgeLabelRow(
                label: BridgeRawLabelEdit(
                    name: "Tidewater Music",
                    catalogNumber: "TW-88"
                ),
                place: BridgeListPlace(labelled: false, addsRow: true),
                removalName: "Tidewater Music"
            )
        )
        pressing.barcodes = [.alone("0 41234 56789 2")]
        pressing.facts.discogsDetails = [.reissue, .remastered]
        pressing.discogsDetailsAreEmpty = false
        release.values.pressing = pressing
        let artist = "Odile Fen"
        release.tracks[1].personAssignments = .explicit(
            assignments: [PreviewData.boardArtist(artist)]
        )
        if case .track(var row)? = release.draft.sides?[0].runs[1] {
            row.track = release.tracks[1]
            row.artist = .own(field: PreviewData.boardLibraryArtists(artist))
            release.draft.sides?[0].runs[1] = .track(row: row)
        }
        return release
    }

    private static var ignoredCueRelease: PreviewReleaseEdit {
        var release = cueRelease(.rebound)
        release.draft.files?.removeFirst()
        release.draft.filesToRead = nil
        PreviewReleaseLibrary.ignoreSheet("Northbound.cue", in: &release)
        return release
    }

    @MainActor
    private static func albumEditorStage(
        stage: AlbumEditorStage,
        release: PreviewReleaseEdit = editedRelease,
        size: CGSize = albumEditorSize
    ) -> ShotStage {
        let uiStore = UiStore()
        let detailAnswered = AlbumDetailAnswered()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            albums: boardAlbums(first: ("Northbound", 1974)),
            openAlbum: true,
            detailAnswered: detailAnswered,
            detail: northboundAlbumDetail
        )
        let images = coverGalleryImages(of: "Northbound")
        let session = editorSession(
            release: release,
            saving: stage == .saving
        )
        presentEditor(
            on: uiStore,
            images: images,
            session: session,
            stage: stage
        )
        if stage == .coverSheet {
            presentCoverSheet(on: uiStore, images: images)
        }
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            size: size
        )
        let shown = ShotStage(window, images: images) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
                && detailAnswered.answered
                && (stage != .saving || session.readingLine != nil)
        }
        return stage == .coverSheet
            ? shown.awaitingSheetOnSheet() : shown.awaitingSheet()
    }

    /// An editor's session on a library holding `release`; when `saving`,
    /// the session's Save runs and never finishes.
    @MainActor
    private static func editorSession(
        release: PreviewReleaseEdit,
        saving: Bool
    ) -> ReleaseMetadataEditSession {
        let session = PreviewData.releaseEditSession(
            releaseId: editedReleaseId,
            release: release,
            library: PreviewReleaseLibrary(
                release: release,
                holdsSaves: saving
            )
        )
        if saving {
            session.save { _ in }
        }
        return session
    }

    /// The editor in its sheet, with what `stage` opens over it from the
    /// editor: the alert that asks before Save drops tracks, or the album
    /// pop-up.
    @MainActor
    private static func presentEditor(
        on uiStore: UiStore,
        images: ImageStore,
        session: ReleaseMetadataEditSession,
        stage: AlbumEditorStage
    ) {
        uiStore.presentSheet(size: ReleaseEditorSheet.sheetSize(in:)) { _ in
            opened(
                over: ReleaseEditorSheet(
                    session: session,
                    displayName: "Northbound",
                    onSaved: { _ in },
                    onClose: {}
                )
                .environment(images),
                stage: stage
            )
            .background { DisableSheetAnimation() }
        }
    }

    /// `editor` with what `stage` opens over it, each placed from the
    /// sheet's top-left.
    @MainActor
    @ViewBuilder
    private static func opened(
        over editor: some View,
        stage: AlbumEditorStage
    ) -> some View {
        switch stage {
        case .dropTracksAlert:
            OverWindow.alert(DropTracksConfirmation.alert {}, over: editor)
        case .albumMenu:
            OverWindow.menu(
                albumMenu,
                at: CGPoint(x: 208, y: 228),
                over: editor
            )
        case .artistPicker(let example):
            // The dropdown reaches past the sheet's leading edge.
            OverWindow.menu(
                artistPicker(example),
                at: artistPickerOrigin(example),
                size: CGSize(width: 440, height: 640),
                overSheet: editor
            )
        default:
            editor
        }
    }

    @MainActor
    private static func presentCoverSheet(
        on uiStore: UiStore,
        images: ImageStore
    ) {
        let gallery = boardReleaseGallery(
            remotes: [BoardRemoteCover(position: 1, type: .front)],
            files: ["cover.jpg"],
            releaseId: editedReleaseId
        )
        uiStore.presentSheet(size: CoverGalleryFrame.sheetSize(in:)) { _ in
            MacCoverGallery(
                content: GalleryContent(gallery.shown(focus: nil)),
                onFocus: { _ in },
                selectedCover: nil,
                lightboxLoad: LightboxImageLoad(),
                onRetry: {},
                onFindRelease: {},
                onSelect: { _ in },
                onDone: {}
            )
            .environment(images)
            .background { DisableSheetAnimation() }
        }
    }

    /// The album artists the field of `example` holds.
    private static func artistPickerField(_ example: ArtistPickerExample)
        -> BridgeArtistField
    {
        func mara(join: String?) -> BridgeStandingCredit {
            BridgeStandingCredit(
                credited: BridgeCredited(
                    artist: PreviewData.boardArtist("Mara Quill").artist,
                    join: join
                ),
                standing: .library(image: artistImage("Mara Quill"))
            )
        }
        func added(_ name: String, suggested: [BridgeSuggestedPerson]?)
            -> BridgeStandingCredit
        {
            BridgeStandingCredit(
                credited: PreviewData.artistCredit(name),
                standing: .new(suggested: suggested)
            )
        }
        switch example {
        case .open, .searching, .catalogsAnswering, .catalogsUnreachable:
            return BridgeArtistField(
                standing: .library,
                credits: [mara(join: nil)]
            )
        case .typedNew:
            return BridgeArtistField(
                standing: .someNew(count: 1),
                credits: [
                    mara(join: " & "), added("Juno Vale", suggested: nil),
                ]
            )
        case .suggested:
            return BridgeArtistField(
                standing: .new,
                credits: [
                    added(
                        "Juno Vale",
                        suggested: [
                            BridgeSuggestedPerson(
                                artist: person("Juno Vale", id: "juno-vale-1"),
                                image: artistImage("Juno Vale")
                            ),
                            BridgeSuggestedPerson(
                                artist: person("Juno Vale", id: "juno-vale-2"),
                                image: nil
                            ),
                        ]
                    )
                ]
            )
        }
    }

    /// The filled release, as the picker boards draw it, with its album artist
    /// field as `example` holds it.
    private static func artistPickerRelease(_ example: ArtistPickerExample)
        -> PreviewReleaseEdit
    {
        var release = filledRelease
        release.draft.albumPeople = artistPickerField(example)
        return release
    }

    /// The people picker, hanging from the album artist field.
    private static func artistPicker(_ example: ArtistPickerExample)
        -> some View
    {
        let found = [
            BridgeArtistSearchResult(
                artist: person("Mara Quill", id: "board-artist-Mara Quill"),
                image: artistImage("Mara Quill"),
                matchedOtherName: "Mara Quil",
                says: nil
            ),
            BridgeArtistSearchResult(
                artist: person("Mara Quill Quartet", id: "mara-quill-quartet"),
                image: artistImage("Mara Quill Quartet"),
                matchedOtherName: nil,
                says: .musicBrainz(
                    disambiguation: "jazz quartet",
                    kind: .group,
                    country: "NO",
                    begin: "2004",
                    end: "2015"
                )
            ),
        ]
        let catalogState = catalogPeople(example)
        // The board's dropdown is centred under the field, its arrow in the
        // middle of its 360-point top edge.
        return MacPopoverInPlace(arrowSide: .top, arrowOffset: 180) {
            MacPeoplePicker(
                field: artistPickerField(example),
                artistSearch: { _ in .fixed(found, answers: UnansweredCount())
                },
                query: example.searches ? "Mara" : "",
                onChange: { _ in },
                onClose: {}
            )
            .environment(\.debounceClock, DebounceClock(NoWaitClock()))
            .environment(
                PersonSources(
                    catalogPeople: { _ in .fixed(catalogState) },
                    // A Discogs thumbnail's address is the board's name for
                    // its picture.
                    pictureBytes: { try BoardArtwork.data(named: $0) }
                )
            )
        }
    }

    /// Where the catalogs' search for the typed name stands in `example`: the
    /// people MusicBrainz and Discogs found, still searching, or neither
    /// reachable.
    private static func catalogPeople(_ example: ArtistPickerExample)
        -> BridgeCatalogPeopleState
    {
        switch example {
        case .catalogsAnswering:
            return .searching
        case .catalogsUnreachable:
            return .answered(people: [], unreachable: [.musicBrainz, .discogs])
        default:
            return .answered(
                people: [
                    BridgeCatalogPerson(
                        found: BridgeCatalogArtistMatch(
                            recordId: "mara-quell-mb",
                            name: "Mara Quell",
                            says: .musicBrainz(
                                disambiguation: "singer-songwriter",
                                kind: .person,
                                country: "CA",
                                begin: "1990",
                                end: nil
                            )
                        ),
                        credit: catalogCredit(
                            "Mara Quell",
                            musicbrainz: "mara-quell-mb"
                        )
                    ),
                    BridgeCatalogPerson(
                        found: BridgeCatalogArtistMatch(
                            recordId: "4242",
                            name: "Mara Quinn",
                            says: .discogs(thumbnail: "Mara Quinn")
                        ),
                        credit: catalogCredit("Mara Quinn", discogs: "4242")
                    ),
                ],
                unreachable: []
            )
        }
    }

    /// The credit picking a catalog's person `name` makes, linked to their
    /// record.
    private static func catalogCredit(
        _ name: String,
        musicbrainz: String? = nil,
        discogs: String? = nil
    ) -> BridgeArtistCredit {
        BridgeArtistCredit(
            name: name,
            sortName: nil,
            musicbrainzArtistId: musicbrainz,
            discogsArtistId: discogs,
            creditedAs: nil
        )
    }

    /// The picture of the artist `name`, which the scene's images serve by
    /// the art its id names.
    private static func artistImage(_ name: String) -> BridgeImageRef {
        BridgeImageRef(id: name, version: "1", imageType: .artist)
    }

    /// Where the dropdown's face starts so that it hangs centred under the
    /// field, as its board draws it: the field's width differs by example.
    private static func artistPickerOrigin(_ example: ArtistPickerExample)
        -> CGPoint
    {
        switch example {
        case .open, .searching, .catalogsAnswering, .catalogsUnreachable:
            CGPoint(x: -17.5, y: 123)
        case .typedNew: CGPoint(x: 43.25, y: 123)
        case .suggested: CGPoint(x: 1.25, y: 123)
        }
    }

    /// The album pop-up, which opens over its row.
    private static var albumMenu: some View {
        MacMenuInPlace(
            {
                MacMenu(
                    MacAlbumPicker.albumOptions(editedRelease.draft.album),
                    selection: .standing,
                    select: { _ in }
                )
                .entries
            },
            highlighted: 0,
            kind: .popUp
        )
    }
}

/// A clock whose sleeps end at once, so that a search a shot starts has its
/// results before the shot is taken.
private struct NoWaitClock: Clock {
    var now: ContinuousClock.Instant { ContinuousClock().now }
    var minimumResolution: Duration { .zero }

    func sleep(
        until deadline: ContinuousClock.Instant,
        tolerance: Duration?
    ) async throws {}
}
