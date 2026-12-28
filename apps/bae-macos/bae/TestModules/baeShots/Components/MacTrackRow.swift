import BaeKit
import BaeKitStore
import SwiftUI

@testable import AlbumTracks
@testable import MacServices
@testable import Playlists
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacTrackRow`, a track in an album's list, under each rating system, and
    /// a track in each list that has a cover.
    public static let macTrackRowScenes: [ShotScene] = [
        trackRow(
            "mac.component.track-row.resting",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            )
        ),
        trackRow(
            "mac.component.track-row.hover",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            hover: true
        ),
        trackRow(
            "mac.component.track-row.current",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            current: true
        ),
        trackRow(
            "mac.component.track-row.hover-on-current",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            hover: true,
            current: true
        ),
        trackRow(
            "mac.component.track-row.compilation",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000,
                displayArtist: "Mara Quill"
            ),
            artist: "Mara Quill"
        ),
        trackRow(
            "mac.component.track-row.picked",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            picked: true
        ),
        trackRow(
            "mac.component.track-row.picked-and-current",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            current: true,
            picked: true
        ),
        trackRow(
            "mac.component.track-row.rated",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            rating: .stars(mine: .four)
        ),
        trackRow(
            "mac.component.track-row.rated-and-hover",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            hover: true,
            rating: .stars(mine: .four)
        ),
        trackRow(
            "mac.component.track-row.heart-system",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            rating: .heart(hearted: true)
        ),
        trackRow(
            "mac.component.track-row.none-system",
            track: PreviewData.previewTrack(
                title: "Low Tide Hours",
                position: "4",
                durationMs: 303_000
            ),
            rating: .hidden
        ),
        listedTrackRow("mac.component.track-row.in-a-list"),
        listedTrackRow(
            "mac.component.track-row.remove-on-hover",
            hover: true,
            removes: true
        ),
        listedTrackRow(
            "mac.component.track-row.playlist-number",
            margin: 32,
            lead: .hanging(text: "4", width: MacPlaylistPage.numberWidth)
        ),
        listedTrackRow(
            "mac.component.track-row.history",
            margin: 68,
            lead: .hanging(text: "9:41 PM", width: 56),
            who: BridgeMemberRef(
                member: "person-ana",
                name: "Ana",
                initials: "A",
                avatarVersion: nil
            )
        ),
        listedTrackRow(
            "mac.component.track-row.on-a-page",
            margin: 8,
            hover: true,
            bleed: true
        ),
        listedTrackRow("mac.component.track-row.lifted", lift: .lifted),
        listedTrackRow("mac.component.track-row.dragging", lift: .dragging),
        listedTrackRow("mac.component.track-row.saving", saved: 0.4),
    ]

    private static func trackRow(
        _ id: String,
        track: Track,
        artist: String? = nil,
        hover: Bool = false,
        current: Bool = false,
        picked: Bool = false,
        rating: BridgeTrackRating = .stars(mine: nil)
    ) -> ShotScene {
        // The board's row is as wide as its preview cell: 842 points.
        var track = track
        track.current = current ? .playing : nil
        return component(id, width: 842, height: 70) {
            MacTrackRow(
                track: track,
                artist: artist,
                positionWidth: MacTrackRow.leadingSlotMinWidth,
                hover: hover,
                picked: picked,
                rating: rating,
                onPlay: {},
                onTogglePlayPause: {}
            )
            .frame(width: 842, height: artist == nil ? 40 : 52)
        }
    }

    /// A track in a list that has a cover, under `margin` points of the list's
    /// own left margin, which a hanging lead hangs into.
    private static func listedTrackRow(
        _ id: String,
        margin: CGFloat = 0,
        lead: MacTrackRow.Lead = .none,
        hover: Bool = false,
        bleed: Bool = false,
        who: BridgeMemberRef? = nil,
        lift: MacTrackRow.Lift = .resting,
        removes: Bool = false,
        saved: Double? = nil
    ) -> ShotScene {
        // The board's row is as wide as its preview cell: 842 points.
        component(id, width: 842, height: 70, images: coverStore()) {
            MacTrackRow(
                listed: BridgeListedTrack(
                    trackId: "track-low-tide-hours",
                    display: BridgeTrackDisplay(
                        title: "Low Tide Hours",
                        artistLine: .named("Mara Quill"),
                        albumId: "album-northbound",
                        releaseId: "release-northbound",
                        albumTitle: "Northbound",
                        coverImage: cover("Northbound")
                    ),
                    durationClock: BridgeDurationClock(
                        negative: false,
                        hours: nil,
                        minutes: 5,
                        seconds: 3
                    ),
                    durationMs: 303_000,
                    rating: .stars(mine: nil)
                ),
                lead: lead,
                current: nil,
                hover: hover,
                who: who,
                lift: lift,
                bleed: bleed,
                onRemove: removes ? {} : nil
            )
            .padding(.leading, margin)
            .frame(width: 842, height: MacTrackRow.listedHeight)
            // How far the running save of the row's track has got; no row
            // of a scene without one is saving.
            .environment(
                \.trackSaves,
                .trackSaveShares(
                    holding: saved.map { ["track-low-tide-hours": $0] } ?? [:]
                )
            )
        }
    }
}
