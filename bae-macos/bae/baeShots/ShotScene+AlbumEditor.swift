import BaeKit
import SwiftUI

@testable import bae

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

    /// The image the edited release's sheet carves, and the rip of it the
    /// release carries beside it.
    private static let cueImage = (
        id: "Northbound.flac", name: "Northbound.flac"
    )
    private static let cueRip = (
        id: "Northbound (2019 rip).flac",
        name: "Northbound (2019 rip).flac"
    )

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

    /// The release the editor opens on: Northbound as its import made it,
    /// with a change made, so the editor offers Cancel and Save, and the rip
    /// log its folder carried.
    private static var editedRelease: PreviewReleaseEdit {
        var release = PreviewData.northboundRelease(
            cover: cover("Northbound")
        )
        release.draft.files = PreviewData.carriedBoardFiles.map {
            .file(file: $0)
        }
        // The scene's images serve a release file by the art its id names, so
        // the file `cover.jpg` is the art `Northbound`.
        release.draft.images = [
            BridgeReleaseImage(
                fileId: "Northbound",
                name: "cover.jpg",
                source: .releaseFile(fileId: "Northbound"),
                key: .file(fileId: "Northbound")
            )
        ]
        release.draft.facts.changed = true
        return release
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
                place: BridgeListPlace(labelled: false, addsRow: true)
            )
        )
        pressing.barcodes = [.alone("0 41234 56789 2")]
        pressing.facts.discogsDetails = [.reissue, .remastered]
        pressing.discogsDetailsAreEmpty = false
        release.values.pressing = pressing
        let artist = "Odile Fen"
        release.values.tracks[1].personAssignments = .explicit(
            assignments: [PreviewData.boardArtist(artist)]
        )
        if case .track(var row)? = release.draft.sides?[0].runs[1] {
            row.track = release.values.tracks[1]
            row.artist = .own(field: PreviewData.boardLibraryArtists(artist))
            release.draft.sides?[0].runs[1] = .track(row: row)
        }
        return release
    }

    /// The same release as one image a CUE sheet carves the four tracks
    /// from: one run under the sheet and the image's name, each row giving
    /// where its track starts in the image, and the third its listed length.
    static func cueRelease(_ example: CueExample) -> PreviewReleaseEdit {
        let bound = example == .original ? cueImage : cueRip
        let other = example == .original ? cueRip : cueImage
        let container = BridgeMappingContainer(
            fileId: bound.id,
            name: bound.name
        )
        var release = editedRelease
        let sheet = cueSheet(bound: container)
        var startMs: UInt64 = 0
        let rows = PreviewData.northboundTracks.enumerated()
            .map { index, track in
                let start = startMs
                startMs += track.durationMs
                return PreviewData.tableRow(
                    release.values.tracks[index],
                    source: .sheetSlice(
                        start: BridgeDurationClock.length(ms: start)
                    ),
                    audition: example == .importing
                        ? .preview(
                            audition: BridgeFileAudition(
                                target: BridgePreviewTarget(
                                    path: PreviewData.fakePath(bound.name),
                                    name: bound.name,
                                    startSample: start * 44_100 / 1_000,
                                    endSample: startMs * 44_100 / 1_000
                                ),
                                previewing: false
                            )
                        )
                        : .libraryTrack,
                    position: "\(index + 1)",
                    lengthMs: track.durationMs,
                    listedMs: example != .original && index == 2 ? 327_000 : nil
                )
            }
        release.draft.sides = [
            BridgeTrackTableSide(
                side: .flat,
                runs: [.sheet(sheet: sheet, rows: rows)]
            )
        ]
        release.draft.files = [
            .file(file: carriedAudio(other.name)),
            .file(
                file: PreviewData.mappingFile(
                    PreviewData.previewFile(
                        name: "Northbound.log",
                        size: 4_000
                    ),
                    role: .document
                )
            ),
        ]
        if example == .rebound {
            release.draft.filesToRead = [bound.name]
        }
        return release
    }

    private static func cueSheet(bound container: BridgeMappingContainer)
        -> BridgeSheetGroup
    {
        let line = BridgeSheetReferenceOptions(
            fileReference: cueImage.name,
            bound: container,
            options: [cueImage, cueRip]
                .map { file in
                    BridgeSheetBindingOption(
                        fileId: file.id,
                        name: file.name,
                        offer: .offered
                    )
                }
        )
        return BridgeSheetGroup(
            sheetId: "Northbound.cue",
            name: "Northbound.cue",
            bound: .describes(container: container),
            boundAudio: .one(reference: line),
            unboundReferences: nil,
            assigned: .disc(1),
            sideChoices: BridgeSheetSideChoice.discs(1)
        )
    }

    enum CueExample { case original, rebound, importing }

    private static var ignoredCueRelease: PreviewReleaseEdit {
        var release = cueRelease(.rebound)
        release.draft.files?.removeFirst()
        release.draft.filesToRead = nil
        PreviewReleaseLibrary.ignoreSheet("Northbound.cue", in: &release)
        return release
    }

    /// The audio file `name` of the release, which no track plays from.
    private static func carriedAudio(_ name: String) -> BridgeMappingFile {
        PreviewData.mappingFile(
            PreviewData.previewFile(
                name: name,
                size: 121_000_000
            ),
            role: .audio
        )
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
        return ShotStage(window, images: images) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
                && detailAnswered.answered
                && (stage != .saving || session.readingLine != nil)
        }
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
        uiStore.presentSizedModal(
            size: ReleaseEditorSheet.modalSize(in:)
        ) {
            let editor = ReleaseEditorSheet(
                session: session,
                displayName: "Northbound",
                onSaved: { _ in },
                onClose: {}
            )
            .environment(images)
            switch stage {
            case .dropTracksAlert:
                OverWindow.alert(DropTracksConfirmation.alert {}, over: editor)
            case .albumMenu:
                OverWindow.menu(
                    albumMenu,
                    at: CGPoint(x: 258, y: 278),
                    over: editor
                )
            case .artistPicker(let example):
                OverWindow.menu(
                    artistPicker(example),
                    at: artistPickerOrigin(example),
                    over: editor
                )
            default:
                editor
            }
        }
    }

    @MainActor
    private static func presentCoverSheet(
        on uiStore: UiStore,
        images: ImageStore
    ) {
        let gallery = boardReleaseGallery(
            remotes: [BoardRemoteCover(position: 1, type: .front)],
            files: ["cover.jpg", "back.jpg"],
            releaseId: editedReleaseId
        )
        uiStore.presentSizedModal(
            size: CoverGalleryFrame.modalSize(in:)
        ) {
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
        }
    }

    private static func person(
        _ name: String,
        id: String
    ) -> BridgeExistingPerson {
        BridgeExistingPerson(
            personId: id,
            name: name,
            sortName: nil,
            musicbrainzArtistId: nil,
            discogsArtistId: nil
        )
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
                matchedCreditName: "Mara Quil",
                says: nil
            ),
            BridgeArtistSearchResult(
                artist: person("Mara Quill Quartet", id: "mara-quill-quartet"),
                image: artistImage("Mara Quill Quartet"),
                matchedCreditName: nil,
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
            .environment(\.debounceClock, NoWaitClock())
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
                        catalog: .musicBrainz,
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
                        catalog: .discogs,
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
            CGPoint(x: 22.5, y: 173)
        case .typedNew: CGPoint(x: 83.25, y: 173)
        case .suggested: CGPoint(x: 41.25, y: 173)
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
            isPopUp: true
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
