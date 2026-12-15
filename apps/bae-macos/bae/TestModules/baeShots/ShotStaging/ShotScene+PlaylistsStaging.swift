import BaeKit
import SwiftUI

@testable import MacServices
@testable import Playlists
@testable import ShotsHarness

extension ShotScene {
    static func owner(_ name: String) -> BridgeMemberRef {
        BridgeMemberRef(
            member: "person-\(name)",
            name: name,
            initials: String(name.prefix(1)),
            avatarVersion: nil
        )
    }

    static func summary(
        _ name: String,
        tracks: UInt64,
        sharing: BridgeSharing,
        minutes: UInt64,
        cover: BridgePlaylistCover
    ) -> BridgePlaylistSummary {
        BridgePlaylistSummary(
            card: BridgePlaylistCard(
                id: "playlist-"
                    + name.lowercased().replacingOccurrences(of: " ", with: "-"),
                name: name,
                sharing: sharing,
                trackCount: BridgeCountLabel(
                    key: "core.library.track_count",
                    count: tracks
                ),
                cover: cover
            ),
            owner: owner("Ana"),
            yours: true,
            headerSharing: sharing,
            totalDuration: .minutesOnly(minutes: minutes)
        )
    }

    /// A playlist on four different releases, whose covers are the
    /// placeholder art named after each.
    static func fourReleases(_ albums: [String]) -> BridgePlaylistCover {
        .grid(covers: albums.map { cover($0) })
    }

    static let boardPlaylistListing: [BridgePlaylistSummary] = [
        summary(
            "Late night",
            tracks: 12,
            sharing: .household,
            minutes: 54,
            cover: fourReleases([
                "Low Tide Hours", "Copper Sky", "Small Hours",
                "Paper Lanterns",
            ])
        ),
        summary(
            "Kitchen radio",
            tracks: 40,
            sharing: .household,
            minutes: 168,
            cover: fourReleases([
                "Copper Sky", "Winter Kitchen", "Glass Harbor",
                "Field Recordings",
            ])
        ),
        summary(
            "Running",
            tracks: 18,
            sharing: .private,
            minutes: 72,
            cover: .single(cover: cover("Small Hours"))
        ),
        summary(
            "For Ana",
            tracks: 9,
            sharing: .private,
            minutes: 38,
            cover: .single(cover: cover("Glass Harbor"))
        ),
    ]
}
