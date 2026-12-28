import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosTrackRow`: an album's track, two in a run, the current track playing and paused, and with its artist; a
    /// listed track, two in a run and the current one; History's, with its
    /// time and who played it; one a move is writing; and one of an album the library lacks. The long-pressed
    /// row with its menu open has no shot: a shot draws no press.
    static let iosTrackRowScenes: [ShotScene] = [
        component("ios.component.track-row.default") {
            VStack(spacing: 0) {
                albumRow()
                albumRow()
            }
        },
        component("ios.component.track-row.playing") {
            albumRow(current: .playing)
        },
        component("ios.component.track-row.paused") {
            albumRow(current: .paused)
        },
        component("ios.component.track-row.artist") {
            albumRow(line: "Mara Quill")
        },
        pictured("ios.component.track-row.listed") {
            VStack(spacing: 0) {
                listedRow()
                listedRow()
            }
        },
        pictured("ios.component.track-row.no-cover") {
            listedRow(cover: .cover(nil))
        },
        // A track of an album the library lacks: no action and no menu.
        component("ios.component.track-row.still") {
            IosTrackRow(
                lead: .position("4"),
                cover: .none,
                title: "Low Tide Hours",
                line: nil,
                duration: "5:03",
                current: nil,
                menu: nil,
                tap: nil
            )
        },
        pictured("ios.component.track-row.listed-playing") {
            listedRow(current: .playing)
        },
        pictured("ios.component.track-row.history") {
            VStack(spacing: 0) {
                listedRow(lead: .time("9:41 PM"), who: ana)
                listedRow(lead: .time("9:37 PM"), who: ana)
            }
        },
        pictured("ios.component.track-row.dragging") {
            VStack(spacing: 0) {
                listedRow()
                listedRow(dragging: true)
                listedRow()
            }
        },
    ]

    private static var ana: BridgeMemberRef {
        BridgeMemberRef(member: "member-ana", name: "Ana", initials: "A", avatarVersion: nil)
    }

    private static var menuActions: IosTrackMenuActions {
        IosTrackMenuActions(
            play: {},
            playNext: {},
            addToQueue: {},
            addToPlaylist: {},
            credits: {},
            goToAlbum: {},
            remove: nil
        )
    }

    /// An album's track: its number leads.
    private static func albumRow(
        line: String? = nil,
        current: BridgeCurrentTrackState? = nil
    ) -> IosTrackRow {
        IosTrackRow(
            lead: .position("4"),
            cover: .none,
            title: "Low Tide Hours",
            line: line,
            duration: "5:03",
            current: current,
            menu: IosTrackMenuActions(
                play: {},
                playNext: {},
                addToQueue: {},
                addToPlaylist: {},
                credits: {},
                goToAlbum: nil,
                remove: nil
            ),
            tap: {}
        )
    }

    /// A track of any other list: its album's cover leads.
    private static func listedRow(
        lead: IosTrackLead = .none,
        who: BridgeMemberRef? = nil,
        current: BridgeCurrentTrackState? = nil,
        dragging: Bool = false,
        cover: IosLibraryRowArt = .cover(picture("Northbound"))
    ) -> IosTrackRow {
        IosTrackRow(
            lead: lead,
            cover: cover,
            title: "Low Tide Hours",
            line: "Mara Quill, Northbound",
            duration: "5:03",
            who: who,
            current: current,
            dragging: dragging,
            menu: menuActions,
            tap: {}
        )
    }
}
