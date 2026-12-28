import AppKit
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
    /// over its row, over a release a CUE sheet carves from one image,
    /// saving that release after its sheet's Audio file pop-up picked the
    /// rip, while the save reads the rip, and reading a picked release while
    /// MusicBrainz is busy.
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
        // The Change cover boards draw the window at the album page boards'
        // height.
        ShotScene(
            id: "mac.album.change-cover",
            size: albumPageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .coverSheet, size: albumPageSize)
        },
        ShotScene(
            id: "mac.album.change-cover.no-linked-release",
            size: albumPageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .coverSheet,
                release: unlinkedRelease,
                size: albumPageSize
            )
        },
        ShotScene(
            id: "mac.album.edit.album-picker",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .albumMenu)
        },
        ShotScene(
            id: "mac.album.edit.country",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .countryMenu, release: filledRelease)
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
            id: "mac.album.edit.artist-musicbrainz-busy",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .artistPicker(.catalogsBusy),
                release: artistPickerRelease(.catalogsBusy)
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
        ShotScene(
            id: "mac.album.edit.musicbrainz-busy",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .applying, release: filledRelease)
        },
        ShotScene(
            id: "mac.album.edit.save-waiting-on-musicbrainz",
            size: albumEditorSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(stage: .savingWhileBusy, release: filledRelease)
        },
        // Its board draws the window at the album page boards' height.
        ShotScene(
            id: "mac.album.edit.drop-tracks",
            size: albumPageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumEditorStage(
                stage: .dropTracksAlert,
                release: ignoredCueRelease,
                size: albumPageSize
            )
            .awaitingSheetOnSheet()
        },
    ]

    /// The window the editor's other boards draw, which fits in the shot
    /// display's free area.
    private static let albumEditorSize = CGSize(width: 1_200, height: 1_100)

    /// The window at the album page boards' height.
    private static let albumPageSize = CGSize(width: 1_200, height: 1_020)

    private enum AlbumEditorStage: Equatable {
        case editor
        case coverSheet
        case albumMenu
        /// The Country menu open.
        case countryMenu
        /// The album artist field open on its people picker.
        case artistPicker(ArtistPickerExample)
        /// The editor's Save runs and never finishes.
        case saving
        /// The editor's Save waits on a busy MusicBrainz and never
        /// finishes.
        case savingWhileBusy
        /// An apply of a picked release waits on a busy MusicBrainz and
        /// never finishes.
        case applying
        case dropTracksAlert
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
        if case .track(var row)? = release.draft.sides?[0].runs[1] {
            row.artist = .own(field: PreviewData.boardLibraryArtists(artist))
            release.draft.sides?[0].runs[1] = .track(row: row)
        }
        return release
    }

    /// The edited release with no catalog release linked, so with no record
    /// to show.
    private static var unlinkedRelease: PreviewReleaseEdit {
        var release = editedRelease
        release.draft.head.records = nil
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
        let artistPicker: AlbumArtistPickerShot? =
            if case .artistPicker(let example) = stage {
                AlbumArtistPickerShot(example)
            }
            else {
                nil
            }
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            albums: boardAlbums(first: ("Northbound", 1974)),
            openAlbum: true,
            detailAnswered: detailAnswered,
            detail: northboundAlbumDetail,
            artistSearch: artistPickerSearch,
            personSources: artistPicker.map { artistPickerSources($0.example) }
                ?? PersonSources()
        )
        let images = coverGalleryImages(of: "Northbound")
        let session = editorSession(release: release, stage: stage)
        presentEditor(
            on: uiStore,
            images: images,
            session: session,
            stage: stage
        )
        if stage == .coverSheet {
            presentCoverSheet(
                on: uiStore,
                images: images,
                linked: release.draft.head.records != nil
            )
        }
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            size: size
        )
        let shown = ShotStage(
            window.layerEnvironment {
                $0.environment(\.debounceClock, artistPickerClock)
            },
            images: images,
            isReady: {
                (backing.session.albums.list?.positionCount ?? 0) > 0
                    && detailAnswered.answered
                    && (stage != .saving || session.readingLine != nil)
                    && (stage != .applying || session.catalogApplying != nil)
                    && (stage != .savingWhileBusy || session.saveWaits)
            },
            isDrawn: { host in artistPicker?.isDrawn(in: host) ?? true }
        )
        return stage == .coverSheet
            ? shown.awaitingSheetOnSheet() : shown.awaitingSheet()
    }

    /// An editor's session on a library holding `release`, running the Save
    /// or the apply that `stage` shows, which never finishes.
    @MainActor
    private static func editorSession(
        release: PreviewReleaseEdit,
        stage: AlbumEditorStage
    ) -> ReleaseMetadataEditSession {
        let session = PreviewData.releaseEditSession(
            releaseId: editedReleaseId,
            release: release,
            library: PreviewReleaseLibrary(
                release: release,
                holdsSaves: stage == .saving || stage == .savingWhileBusy,
                savesWaitOnMusicBrainz: stage == .savingWhileBusy,
                holdsApplies: stage == .applying ? .musicBrainzBusy : nil
            )
        )
        if stage == .saving || stage == .savingWhileBusy {
            session.save(presence: ScreenPresence(), uiStore: UiStore()) {
                _ in
            }
        }
        if stage == .applying {
            session.apply(
                BridgePressingLink(
                    record: BridgeLookupRef(
                        catalog: .musicBrainz,
                        key: "northbound-release"
                    ),
                    partners: []
                )
            )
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
        uiStore.presentSheet(size: MacAlbumEdit.sheetSize(in:)) { _ in
            opened(
                over: MacAlbumEdit(
                    session: session,
                    albumTitle: "Northbound",
                    onSaved: { _ in },
                    onClose: {}
                )
                .environment(images),
                stage: stage
            )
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
        case .countryMenu:
            OverWindow.menu(
                countryMenu,
                at: CGPoint(x: 116, y: 489),
                over: editor
            )
        default:
            editor
        }
    }

    /// The Change cover sheet as the editor presents it, over the release's
    /// image file and, when the release is `linked` to a catalog release, the
    /// catalog's front picture.
    @MainActor
    private static func presentCoverSheet(
        on uiStore: UiStore,
        images: ImageStore,
        linked: Bool
    ) {
        let gallery = boardReleaseGallery(
            remotes: linked
                ? [BoardRemoteCover(position: 1, type: .front)] : [],
            files: ["cover.jpg"],
            releaseId: editedReleaseId,
            linked: linked
        )
        uiStore.presentSheet(size: CoverGalleryFrame.sheetSize(in:)) { _ in
            MacAlbumChangeCover(
                owner: .release(
                    id: editedReleaseId,
                    open: { .fixedGallery(gallery) }
                ),
                lightboxLoad: LightboxImageLoad(),
                counting: nil,
                changeTasks: .uncounted,
                findRelease: MacFindRelease(action: {}),
                refreshCovers: {},
                onSelect: { _ in },
                onDone: {}
            )
            .environment(images)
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

    /// The top of the Country menu, as far as the board draws it: no answer,
    /// the Countries heading and fourteen countries.
    private static var countryMenu: some View {
        MacMenuInPlace({
            Array(
                ReleaseAreaPicker.menu(
                    area: .country(code: "US"),
                    reportingTo: BugReports(CoreBugReporter())
                ) { _ in }
                .prefix(16)
            )
        })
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

/// Opens the editor's artist field and waits for its search rows to appear.
@MainActor
private final class AlbumArtistPickerShot {
    let example: ShotScene.ArtistPickerExample
    private let artistName: String
    private let search = SearchFocus()
    private var opened = false
    private var typed = false

    init(_ example: ShotScene.ArtistPickerExample) {
        self.example = example
        artistName =
            bridgeCreditLine(
                credits: ShotScene.artistPickerField(example).credits
                    .map(\.credited)
            )
            .text
    }

    func isDrawn(in host: NSView) -> Bool {
        guard let sheet = host.window?.attachedSheet else { return false }
        if !opened {
            guard let nodes = try? AccessibilityTree.layerNodes(in: sheet),
                let button = nodes.first(where: {
                    $0.role == NSAccessibility.Role.button.rawValue
                        && $0.enabled
                        && $0.controlName?.hasPrefix(artistName) == true
                })
            else { return false }
            do {
                try HostedInput.click(button, in: sheet)
            }
            catch {
                preconditionFailure("Cannot open the artist picker: \(error)")
            }
            opened = true
            return false
        }
        guard let panel = sheet.childWindows?.first(where: { $0 is NSPanel }),
            let content = panel.contentView,
            let nodes = try? AccessibilityTree.layerNodes(in: panel),
            nodes.contains(where: { $0.controlName == "Person" })
        else { return false }
        ShotMenuWindows.add(panel, readBefore: String(localized: "Album year"))
        if example.searches, !typed {
            typed = search.types(ShotScene.artistPickerQuery, in: content)
            return false
        }
        guard searchRowsAreDrawn(nodes) else { return false }
        return panel.makeFirstResponder(nil)
    }

    private func searchRowsAreDrawn(_ nodes: [AccessibilityTree.Node]) -> Bool {
        switch example {
        case .open, .typedNew:
            true
        case .suggested:
            nodes.contains { $0.words == "Suggested" }
        case .searching:
            nodes.contains { $0.controlName?.hasPrefix("Mara Quinn") == true }
        case .catalogsAnswering:
            nodes.contains {
                $0.controlName?.hasPrefix("Mara Quill Quartet") == true
            }
        case .catalogsBusy:
            nodes.contains { $0.words?.contains("MusicBrainz is busy") == true }
        case .catalogsUnreachable:
            nodes.contains { $0.words?.contains("cannot reach") == true }
        case .catalogsFailed:
            nodes.contains {
                $0.words?.contains("Something went wrong") == true
            }
        }
    }
}
