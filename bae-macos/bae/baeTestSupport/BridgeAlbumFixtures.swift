import BaeKit
import Foundation

@testable import bae

func makeBridgeAlbum(
    id: String = "album-1",
    title: String = "Album Title",
    year: Int32? = 2024,
    artistNames: String = "Artist Name",
    releaseIds: [String]? = nil,
    primaryReleaseId: String = "release-1",
    cover: BridgeImageRef? = nil
) -> BridgeAlbum {
    BridgeAlbum(
        id: id,
        title: title,
        year: year,
        isCompilation: false,
        artistLine: .named(artistNames),
        releaseIds: releaseIds ?? [primaryReleaseId],
        primaryReleaseId: primaryReleaseId,
        cover: cover
    )
}
func makeBridgeRelease(
    id: String = "release-1",
    albumId: String = "album-1",
    displayName: String = "Release One",
    media: [BridgeMediaCount] = PreviewData.media(.cd),
    storageState: BridgeReleaseStorageState = .inStorage(pinned: false),
    storageActions: [BridgeReleaseStorageAction] = [],
    transitioning: Bool = false,
    totalDuration: BridgeDurationUnits? = .hoursAndMinutes(
        hours: 1,
        minutes: 45
    ),
    fileCount: Int64 = 0,
    totalSize: UInt64 = 0,
    cover: BridgeImageRef? = nil,
    distinctYear: Int32? = nil,
    credits: [BridgeCreditRow] = []
) -> BridgeRelease {
    let facts = PreviewData.pressingFacts(media: media)
    return BridgeRelease(
        id: id,
        albumId: albumId,
        name: .named(name: displayName),
        editionTerms: bridgeEditionTerms(
            year: distinctYear.map { .year(year: $0) },
            labels: [],
            area: facts.area
        ),
        facts: facts,
        mediaTerms: bridgeMediaTerms(media: facts.media),
        pressingDetails: bridgePressingDetails(facts: facts),
        storageState: storageState,
        storageActions: storageActions,
        upload: nil,
        transitioning: transitioning,
        tracks: [],
        trackGroups: [],
        credits: credits,
        sourceAudio: nil,
        otherFiles: [],
        hasOtherFiles: false,
        imageFiles: [],
        galleryItems: [],
        galleryItemCount: 0,
        playability: .playable,
        offersPlayback: true,
        showsTransferLines: false,
        moveToThisDevice: nil,
        downloadStatus: nil,
        records: [],
        hasRecords: false,
        totalDuration: totalDuration,
        fileCount: fileCount,
        totalSize: totalSize,
        cover: cover
    )
}
