import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

@testable import AlbumTracks
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// `MacSearchCard`, one shot for each row of its preview.
    public static let macSearchCardScenes: [ShotScene] = [
        searchCard(
            "mac.component.search-card.results",
            height: 240,
            results: SearchResults(
                bridge: BridgeSearchResults(
                    albums: [
                        BridgeAlbumSearchResult(
                            id: "album-low-tide",
                            title: "Low Tide Hours",
                            year: 1992,
                            artistLine: .named("Mara Quill"),
                            cover: cover("Low Tide Hours")
                        )
                    ],
                    artists: [],
                    tracks: [
                        BridgeListedTrack(
                            trackId: "track-harbor-lights",
                            display: BridgeTrackDisplay(
                                title: "Harbor Lights",
                                artistLine: .named("Mara Quill"),
                                albumId: "album-low-tide",
                                releaseId: "release-low-tide",
                                albumTitle: "Low Tide Hours",
                                coverImage: cover("Low Tide Hours")
                            ),
                            durationClock: BridgeDurationClock(
                                negative: false,
                                hours: nil,
                                minutes: 4,
                                seconds: 32
                            ),
                            durationMs: 272_000,
                            rating: .stars(mine: nil)
                        )
                    ]
                    .map { BridgeTrackRow(track: $0, current: nil) },
                    composers: [],
                    works: [],
                    found: true,
                    sectionCounts: BridgeSearchSectionCounts(
                        albums: 1,
                        artists: 0,
                        tracks: 1,
                        composers: 0,
                        works: 0
                    )
                ),
                query: "low tide"
            )
        ),
        searchCard(
            "mac.component.search-card.no-results",
            height: 270,
            results: SearchResults(
                bridge: BridgeSearchResults(
                    albums: [],
                    artists: [],
                    tracks: [],
                    composers: [],
                    works: [],
                    found: false,
                    sectionCounts: BridgeSearchSectionCounts(
                        albums: 0,
                        artists: 0,
                        tracks: 0,
                        composers: 0,
                        works: 0
                    )
                ),
                query: "harbr"
            )
        ),
    ]

    private static func searchCard(
        _ id: String,
        height: CGFloat,
        results: SearchResults
    ) -> ShotScene {
        let images = coverStore()
        let albumCovers = results.albums.compactMap(\.cover)
        let trackCovers = results.tracks.compactMap {
            $0.track.display.coverImage
        }
        let displayScale = CGFloat(ShotRenderer.scale)
        return component(
            id,
            width: 440,
            height: height,
            images: images,
            isDrawn: { _ in
                albumCovers.allSatisfy {
                    images.cachedImage(
                        .libraryImage($0),
                        pointSize: ThemeSize.rowArtwork,
                        displayScale: displayScale
                    ) != nil
                }
                    && trackCovers.allSatisfy {
                        images.cachedImage(
                            .libraryImage($0),
                            pointSize: MacTrackRow.coverSize,
                            displayScale: displayScale
                        ) != nil
                    }
            },
            view: {
                MacSearchCard(
                    results: results,
                    onSelectAlbum: { _ in },
                    onSelectTrack: { _ in },
                    onSelectArtist: { _ in },
                    onSelectComposer: { _ in },
                    onSelectWork: { _ in }
                )
                .frame(maxWidth: .infinity, alignment: .trailing)
            }
        )
    }
}
