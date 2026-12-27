import BaeKit
import Foundation

@testable import MacServices

/// The track table, the files no track plays and the images of a fixture
/// folder together, as the fixtures write them. Core's reads return each part
/// on its own: [`CandidateDraft.fixture`] splits a table into them.
struct PreviewMappingTable {
    var images: [BridgeMappingImage]?
    var trackSides: [BridgeTrackTableSide]?
    var files: [BridgeMappingFileRow]?
    var trackCount: UInt32
    var untitledTrackCount: UInt32
}

extension PreviewMappingTable {
    /// A table of `trackSides`, holding as many track rows as they draw, as
    /// core counts them, and each list as core hands it: `nil` when empty.
    init(
        images: [BridgeMappingImage],
        trackSides: [BridgeTrackTableSide],
        files: [BridgeMappingFileRow],
        untitledTrackCount: UInt32
    ) {
        self.init(
            images: images.isEmpty ? nil : images,
            trackSides: trackSides.isEmpty ? nil : trackSides,
            files: files.isEmpty ? nil : files,
            trackCount: UInt32(trackSides.flatMap(\.rows).count),
            untitledTrackCount: untitledTrackCount
        )
    }

    /// Every track row in table order.
    var trackRows: [BridgeTrackTableRow] {
        (trackSides ?? []).flatMap(\.rows)
    }
}

extension BridgeTrackTableSide {
    /// The rows on this side, in table order.
    var rows: [BridgeTrackTableRow] {
        runs.flatMap(\.rows)
    }
}

// swiftlint:disable function_parameter_count
extension CandidateDraft {
    /// The draft core's reads return for a fixture folder: its summary, with
    /// `mapping`'s counts and the folder's `sourceAudio`, its album artists,
    /// its track table, its files and images, the album it files under and the
    /// audio it leaves out, each part as core hands it: `nil` when empty.
    static func fixture(
        pickedLibraryStatus: BridgeLibraryStatus? = nil,
        album: BridgeDraftAlbum,
        metadataDraft: BridgeRawReleaseEdit,
        pressingOffers: BridgePressingOffers,
        releaseLines: BridgeDraftReleaseLines? = nil,
        albumPeople: BridgeArtistField? = nil,
        metadataDraftIsBlank: Bool,
        metadataProvenance: BridgeMetadataProvenance?,
        releaseLink: BridgeReleaseLink?,
        mapping: PreviewMappingTable,
        leftOutAudio: BridgeLeftOutAudio? = nil,
        cover: BridgeCoverImageSource? = nil,
        records: [BridgeReleaseRecord]? = nil,
        discogsPage: URL? = nil,
        hasCoverOptions: Bool = false,
        sourceAudio: BridgeSourceAudioSummary? = nil
    ) -> CandidateDraft {
        CandidateDraft(
            summary: BridgeCandidateDraftSummary(
                pickedLibraryStatus: pickedLibraryStatus,
                metadataDraft: metadataDraft,
                albumLine: albumLine(of: metadataDraft, by: albumPeople),
                pressingOffers: pressingOffers,
                releaseLines: releaseLines,
                metadataDraftIsBlank: metadataDraftIsBlank,
                metadataProvenance: metadataProvenance,
                releaseLink: releaseLink,
                cover: cover,
                hasCoverOptions: hasCoverOptions,
                sourceAudio: sourceAudio,
                trackCount: mapping.trackCount,
                untitledTrackCount: mapping.untitledTrackCount,
                records: records,
                discogsPage: discogsPage
            ),
            albumArtists: albumPeople,
            tracks: mapping.trackSides.map { BridgeCandidateTracks(sides: $0) },
            files: mapping.files.map { BridgeCandidateUnplayedFiles(rows: $0) },
            images: mapping.images.map { BridgeCandidateImages(images: $0) },
            filedAlbum: album,
            leftOut: leftOutAudio
        )
    }

    /// `draft`'s album line by `albumPeople`, as core's summary read states
    /// it.
    private static func albumLine(
        of draft: BridgeRawReleaseEdit,
        by albumPeople: BridgeArtistField?
    ) -> BridgeAlbumLine {
        let credits = albumPeople?.credits.map(\.credited) ?? []
        let artistLine =
            credits.isEmpty ? nil : bridgeCreditLine(credits: credits)
        if draft.albumTitle.isEmpty {
            return .untitled(artistLine: artistLine)
        }
        guard let artistLine else {
            return .titleAlone(title: draft.albumTitle)
        }
        return .titleAndPeople(title: draft.albumTitle, artistLine: artistLine)
    }
}
// swiftlint:enable function_parameter_count

extension CandidateDraft {
    /// The draft's track table, files and images together, with the tallies of
    /// its summary, for the tests that check them as one table.
    var mapping: PreviewMappingTable {
        PreviewMappingTable(
            images: images?.images,
            trackSides: tracks?.sides,
            files: files?.rows,
            trackCount: summary?.trackCount ?? 0,
            untitledTrackCount: summary?.untitledTrackCount ?? 0
        )
    }
}
