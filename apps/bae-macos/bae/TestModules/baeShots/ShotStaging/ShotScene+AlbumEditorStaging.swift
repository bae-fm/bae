import BaeKit
import SwiftUI

@testable import AlbumPage
@testable import Fixtures
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness

extension ShotScene {
    enum CueExample { case original, rebound, importing }

    /// The image the edited release's sheet carves, and the rip of it the
    /// release carries beside it.
    static let cueImage = (
        id: "Northbound.flac", name: "Northbound.flac"
    )

    static let cueRip = (
        id: "Northbound (2019 rip).flac",
        name: "Northbound (2019 rip).flac"
    )

    /// The release the editor opens on: Northbound as its import made it,
    /// with a change made, so the editor offers Cancel and Save, and the rip
    /// log its folder carried.
    static var editedRelease: PreviewReleaseEdit {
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
                    release.tracks[index],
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

    static func cueSheet(bound container: BridgeMappingContainer)
        -> BridgeSheetGroup
    {
        let line = BridgeSheetLine(
            fileReference: cueImage.name,
            bound: container,
            choices: .listed(
                options: [cueImage, cueRip]
                    .map { file in
                        BridgeSheetBindingOption(
                            fileId: file.id,
                            name: file.name,
                            offer: .offered
                        )
                    }
            )
        )
        return BridgeSheetGroup(
            sheetId: "Northbound.cue",
            name: "Northbound.cue",
            bound: .describes(container: container),
            boundAudio: .one(line: line),
            unboundReferences: .none,
            assigned: .disc(1),
            sideChoices: BridgeSheetSideChoice.discs(1)
        )
    }

    /// The audio file `name` of the release, which no track plays from.
    static func carriedAudio(_ name: String) -> BridgeMappingFile {
        PreviewData.mappingFile(
            PreviewData.previewFile(
                name: name,
                size: 121_000_000
            ),
            role: .audio
        )
    }

    static func person(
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
}
