import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosTrackRow`: an album's track, two in a run, the hairline between
    /// them, the current track playing and paused, and with its artist; a
    /// listed track, two in a run and the current one; History's, with its
    /// time and who played it; one a finger has lifted; and the track menu
    /// open under More of an album's track, under a listed track's with a
    /// list's removal, and above a listed track's at the screen's foot.
    static let iosTrackRowScenes: [ShotScene] = [
        component("ios.component.track-row.default") {
            VStack(spacing: 0) {
                albumRow(first: true)
                albumRow(first: false)
            }
        },
        component("ios.component.track-row.playing") {
            albumRow(current: true, playing: true)
        },
        component("ios.component.track-row.paused") {
            albumRow(current: true)
        },
        component("ios.component.track-row.artist") {
            albumRow(line: "Mara Quill")
        },
        pictured("ios.component.track-row.listed") {
            VStack(spacing: 0) {
                listedRow(first: true)
                listedRow(first: false)
            }
        },
        pictured("ios.component.track-row.listed-playing") {
            listedRow(current: true)
        },
        pictured("ios.component.track-row.history") {
            VStack(spacing: 0) {
                listedRow(lead: .time("9:41 PM"), who: ana, first: true)
                listedRow(lead: .time("9:37 PM"), who: ana, first: false)
            }
        },
        pictured("ios.component.track-row.dragging") {
            VStack(spacing: 0) {
                listedRow(first: true)
                listedRow(dragging: true, first: false)
                listedRow(first: false)
            }
        },
        ShotScene(
            id: "ios.component.track-row.menu",
            frame: .component,
            taps: "Options for Low Tide Hours"
        ) {
            ShotStage(albumRow().frame(height: 320, alignment: .top))
        },
        ShotScene(
            id: "ios.component.track-row.menu-listed",
            frame: .component,
            taps: "Options for Low Tide Hours"
        ) {
            ShotStage(
                listedRow(remove: IosTrackRemoval(label: Text("Remove from playlist")) {})
                    .frame(height: 440, alignment: .top),
                images: BoardArtwork.store()
            )
        },
        ShotScene(
            id: "ios.component.track-row.menu-above",
            frame: .component,
            taps: "Options for Low Tide Hours"
        ) {
            ShotStage(
                listedRow().frame(height: 420, alignment: .bottom),
                images: BoardArtwork.store()
            )
        },
    ]

    private static var ana: BridgePersonRef {
        BridgePersonRef(person: "member-ana", name: "Ana", initials: "A", avatarVersion: nil)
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
        current: Bool = false,
        playing: Bool = false,
        first: Bool = true
    ) -> IosTrackRow {
        IosTrackRow(
            lead: .position("4"),
            cover: .none,
            title: "Low Tide Hours",
            line: line,
            duration: "5:03",
            current: current,
            playing: playing,
            first: first,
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
        lead: IosTrackRowLead = .none,
        who: BridgePersonRef? = nil,
        current: Bool = false,
        dragging: Bool = false,
        remove: IosTrackRemoval? = nil,
        first: Bool = true
    ) -> IosTrackRow {
        var actions = menuActions
        actions.remove = remove
        return IosTrackRow(
            lead: lead,
            cover: .cover(picture("Northbound")),
            title: "Low Tide Hours",
            line: "Mara Quill, Northbound",
            duration: "5:03",
            who: who,
            current: current,
            dragging: dragging,
            first: first,
            menu: actions,
            tap: {}
        )
    }
}
