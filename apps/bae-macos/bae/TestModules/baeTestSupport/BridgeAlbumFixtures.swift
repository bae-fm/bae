import BaeKit
import Foundation

@testable import MacServices

func makeBridgeAlbum(
    id: String = "album-1",
    title: String = "Album Title",
    year: Int32? = 2024,
    artistNames: String = "Artist Name",
    primaryReleaseId: String = "release-1",
    cover: BridgeImageRef? = nil
) -> BridgeAlbum {
    BridgeAlbum(
        id: id,
        title: title,
        year: year,
        isCompilation: false,
        artistLine: .named(artistNames),
        primaryReleaseId: primaryReleaseId,
        cover: cover
    )
}
func makeBridgeRelease(
    id: String = "release-1",
    albumId: String = "album-1",
    displayName: String = "Release One",
    media: [BridgeMediaCount] = PreviewData.media(.cd),
    totalDuration: BridgeDurationUnits? = .hoursAndMinutes(
        hours: 1,
        minutes: 45
    ),
    cover: BridgeImageRef? = nil,
    distinctYear: Int32? = nil,
    discogsPage: URL? = nil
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
        mediaTerms: bridgeMediaTerms(media: facts.media),
        pressingDetails: bridgePressingDetails(facts: facts),
        galleryItemCount: 0,
        playability: .playable,
        offersPlayback: true,
        totalDuration: totalDuration,
        cover: cover,
        discogsPage: discogsPage
    )
}
