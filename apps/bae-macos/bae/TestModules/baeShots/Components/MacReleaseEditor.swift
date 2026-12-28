import BaeKit
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// Every editor state uses the same Northbound pressing and its CUE image.
    public static let macReleaseEditorScenes: [ShotScene] = [
        editorScene(
            "mac.component.release-editor.import",
            actionRow: .importing(commitControls())
        ),
        editorScene(
            "mac.component.release-editor.two-labels",
            secondLabel: true,
            actionRow: .importing(commitControls())
        ),
        editorScene(
            "mac.component.release-editor.import-to-the-cloud",
            syncs: true,
            actionRow: .importing(commitControls())
        ),
        editorScene(
            "mac.component.release-editor.import-with-a-folder-check",
            content: .unlisted,
            actionRow: .importing(
                commitControls(folderCheck: .sourceTracksUnknown)
            )
        ),
        editorScene(
            "mac.component.release-editor.import-audio-left-out",
            actionRow: .importing(
                commitControls(leftOutAudio: PreviewData.northboundLeftOutAudio)
            )
        ),
        editorScene(
            "mac.component.release-editor.retry-import",
            actionRow: .importing(
                commitControls(
                    importStatus: .error(
                        error: .Diagnostic(
                            category: .import,
                            detail: "decode verification failed for 1 track"
                        )
                    )
                )
            )
        ),
        editorScene(
            "mac.component.release-editor.nothing-to-import",
            content: .blank,
            actionRow: .importing(nil)
        ),
        editorScene(
            "mac.component.release-editor.import-nothing-read",
            content: .unread,
            actionRow: .importing(nil)
        ),
        editorScene(
            "mac.component.release-editor.identifying",
            actionRow: .importing(commitControls()),
            searching: true
        ),
        editorScene(
            "mac.component.release-editor.save",
            actionRow: .saving(saveRow(changed: false))
        ),
        editorScene(
            "mac.component.release-editor.save-changed",
            actionRow: .saving(saveRow(changed: true))
        ),
        editorScene(
            "mac.component.release-editor.save-reading-a-file",
            actionRow: .saving(
                saveRow(
                    changed: true,
                    reading: "Reading Northbound (2019 rip).flac…",
                    measured: 0.4
                )
            ),
            editable: false
        ),
        editorScene(
            "mac.component.release-editor.save-musicbrainz-busy",
            actionRow: .saving(
                saveRow(
                    changed: false,
                    applying: FixedCatalogApply(step: .musicBrainzBusy)
                )
            ),
            editable: false
        ),
        editorScene(
            "mac.component.release-editor.save-album-picker-open",
            actionRow: .saving(saveRow(changed: false)),
            openAlbum: true
        ),
        editorScene(
            "mac.component.release-editor.save-data-from-discogs",
            actionRow: .saving(saveRow(changed: false)),
            fromDiscogs: true
        ),
    ]

    static func saveRow(
        changed: Bool,
        reading: String? = nil,
        measured: Double? = nil,
        applying: (any CatalogApplySource)? = nil
    ) -> ReleaseSaveRow {
        ReleaseSaveRow(
            controls: {
                ReleaseEditControls(
                    changed: changed,
                    isBusy: measured != nil || applying != nil,
                    measuring: measured.map { share in
                        LatestStream<Double>
                            .releaseSaveShares(
                                holding: [Data("release".utf8): share]
                            )
                            .source(for: "release")
                    },
                    reading: reading,
                    onCancel: {},
                    onSave: {}
                )
            },
            applying: { applying.map { CatalogApplying(apply: $0) } },
            notice: { nil }
        )
    }

    private static let editorWidth: CGFloat = 720

    /// The Discogs record of the release a save applied values from Discogs
    /// to.
    private static let discogsRecord = BridgeReleaseRecord(
        catalog: .discogs,
        url: PreviewData.web("https://www.discogs.com/release/board-northbound")
    )

    /// Find online for the editor's release, which nothing answered to: its
    /// Disc ID, its title search, and its catalog number left to activate,
    /// with no barcode or ISRC.
    private static let northboundNotFound = PreviewData.searchState(
        identifyState: .notFoundAnywhere(
            run: BridgeIdentifyRun(
                providers: [.musicBrainz, .discogs],
                discId: .read(discs: [
                    BridgeDiscIdRow(
                        discId: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-",
                        lookup: .noMatch,
                        chip: .init(look: .on, trailing: .nothing)
                    )
                ]),
                barcode: .noCodes,
                catalog: .numbers(
                    rows: [],
                    candidates: [BridgeCatalogCandidate(value: "HR-0412")]
                ),
                isrc: .absent,
                search: .searched(
                    album: "Northbound",
                    artist: "Mara Quill",
                    chip: .init(look: .on, trailing: .nothing)
                ),
                foundKinds: [],
                readingArtwork: false,
                artworkImage: nil
            )
        ),
        signals: PreviewData.settledSignals
    )

    private enum EditorContent { case identified, unlisted, blank, unread }

    private static func editorScene(
        _ id: String,
        syncs: Bool = false,
        content: EditorContent = .identified,
        secondLabel: Bool = false,
        actionRow: ReleaseEditorActionRow,
        editable: Bool = true,
        openAlbum: Bool = false,
        searching: Bool = false,
        fromDiscogs: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: editorWidth,
            height: content == .unread ? 480 : 1100,
            images: PreviewData.artImageStore()
        ) {
            let importDraft = isImport(actionRow)
            let release = cueRelease(importDraft ? .importing : .rebound)
            let draft = release.draft
            let identified = content == .identified || content == .unlisted
            let scanned = content != .unread
            let art =
                scanned
                ? try PreviewData.boardImage("cover.jpg", art: "Northbound")
                : nil
            let values = editorValues(
                release.values,
                content: content,
                secondLabel: secondLabel
            )
            let album = identified ? draft.album : nil
            ZStack(alignment: .topLeading) {
                importStores(
                    MacReleaseEditor(
                        actionRow: actionRow,
                        commands: inertEditorCommands,
                        card: editorCard(
                            values: values,
                            draft: draft,
                            art: art,
                            identified: identified
                        ),
                        catalogs: editorCatalogs(
                            draft: draft,
                            identified: identified,
                            fromDiscogs: fromDiscogs
                        ),
                        tracks: editorTracks(
                            draft: draft,
                            content: content,
                            art: art,
                            importDraft: importDraft
                        ),
                        editingCommands: EditingCommitCommands(),
                        editable: .value(editable),
                        searching: searching,
                        search: {
                            MacFindOnline.preview(state: northboundNotFound)
                                .frame(maxWidth: .infinity)
                                .card()
                        }
                    ),
                    syncs: syncs
                )
                if openAlbum, let album {
                    albumMenu(album, x: 214.5, y: 147)
                }
            }
            // The preview's row cell is wider than the editor's 720-point
            // box, which holds the editor at its top left.
            .frame(width: editorWidth, alignment: .topLeading)
        }
    }

    private static func editorCard(
        values: BridgeRawReleaseEdit,
        draft: PreviewReleaseParts,
        art: BridgeMappingImage?,
        identified: Bool
    ) -> ReleaseEditorCard {
        let scanned = art != nil
        let album = identified ? draft.album : nil
        return ReleaseEditorCard(
            values: { values },
            pressingOffers: { draft.facts.pressingOffers },
            albumPeople: { identified ? draft.albumPeople : nil },
            writer: ReleaseFieldWriter.withoutForm(),
            cover: ReleaseCover(
                content: { art.map { .localFile($0.file) } },
                onEdit: scanned ? {} : nil,
                drop: nil
            ),
            sourceAudio: { scanned ? draft.head.sourceAudio : nil },
            album: { album },
            albumActions: inertAlbumActions
        )
    }

    private static func editorCatalogs(
        draft: PreviewReleaseParts,
        identified: Bool,
        fromDiscogs: Bool
    ) -> Reading<ReleaseEditorCatalogs> {
        .value(
            ReleaseEditorCatalogs(
                records: identified
                    ? (draft.head.records ?? [])
                        + (fromDiscogs ? [discogsRecord] : [])
                    : nil,
                discogsPage: fromDiscogs ? discogsRecord.url : nil,
                link: nil
            )
        )
    }

    private static func isImport(_ row: ReleaseEditorActionRow) -> Bool {
        return
            switch row
        {
        case .importing: true
        case .saving: false
        }
    }

    private static func editorTracks(
        draft: PreviewReleaseParts,
        content: EditorContent,
        art: BridgeMappingImage?,
        importDraft: Bool
    ) -> ReleaseEditorTracks {
        let mapping = inertMappingActions()
        let actions = ReleaseTrackTableActions(
            sheetCaption: mapping.sheetCaption,
            audition: importDraft
                ? mapping.audition
                : TrackAuditionActions(
                    preview: { _ in },
                    stopPreview: {},
                    playTrack: { _ in }
                ),
            editTrack: mapping.trackTable.editTrack,
            changeTasks: .uncounted
        )
        return ReleaseEditorTracks(
            images: { art.map { [ImportImage($0, open: { _ in })] } },
            sides: {
                content == .unread
                    ? nil : editorSides(draft.sides, content: content)
            },
            files: { content == .unread ? nil : draft.files },
            actions: actions
        )
    }

    private static func editorValues(
        _ source: BridgeRawReleaseEdit,
        content: EditorContent,
        secondLabel: Bool
    ) -> BridgeRawReleaseEdit {
        guard content == .identified || content == .unlisted else {
            return blankEdit()
        }
        guard secondLabel else { return source }
        var values = source
        values.pressing.labels = [
            BridgeLabelRow(
                label: BridgeRawLabelEdit(
                    name: "Harbor Records",
                    catalogNumber: "HR-0412"
                ),
                place: .first,
                removalName: "Harbor Records"
            ),
            BridgeLabelRow(
                label: BridgeRawLabelEdit(
                    name: "Tidewater Music",
                    catalogNumber: "TW-88"
                ),
                place: .last,
                removalName: "Tidewater Music"
            ),
        ]
        return values
    }

    private static func editorSides(
        _ sides: [BridgeTrackTableSide]?,
        content: EditorContent
    ) -> [BridgeTrackTableSide]? {
        guard content == .blank || content == .unlisted else { return sides }
        func unlisted(_ row: BridgeTrackTableRow) -> BridgeTrackTableRow {
            var row = row
            row.listedLength = nil
            if content == .blank {
                row.track.title = ""
                row.artist = .empty
            }
            return row
        }
        return sides?
            .map { side in
                var side = side
                side.runs = side.runs.map { run in
                    switch run {
                    case .track(let row): .track(row: unlisted(row))
                    case .sheet(let sheet, let rows):
                        .sheet(sheet: sheet, rows: rows.map(unlisted))
                    }
                }
                return side
            }
    }

    private static let inertEditorCommands = ReleaseEditorCommands(
        identifyAutomatically: {},
        search: {},
        metadataCommand: { _ in },
        unlink: {},
        identifyEnabled: .value(true)
    )
}
