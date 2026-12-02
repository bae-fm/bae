import BaeKit
import OSLog
import SwiftUI

/// The rows of a person's section: tiles or work rows from the first to the
/// `limit`th, or all of them when `limit` is `nil`. Each row on screen keeps
/// the list loading it, so a long list reads only the rows near the screen.
struct MacPersonSectionRows: View {
    let list: PersonSectionList
    let limit: Int?
    /// How many tiles a row holds.
    let columns: Int

    var body: some View {
        switch list {
        case .albums(let albums):
            MacArtistAlbumGrid(
                positions: shown,
                columns: columns,
                entry: { albums.row(at: $0) },
                hold: { await albums.holdPage(containing: $0) }
            )
        case .members(let members):
            LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                ForEach(0..<shown, id: \.self) { index in
                    MacPersonMemberRow(row: members.row(at: index))
                        .task(
                            id: RowLoadID(
                                epoch: members.loadEpoch,
                                index: index
                            )
                        ) {
                            await members.holdPage(containing: index)
                        }
                }
            }
        case .works(let works):
            LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                ForEach(0..<shown, id: \.self) { index in
                    MacPersonWorkRow(row: works.row(at: index))
                        .task(
                            id: RowLoadID(
                                epoch: works.loadEpoch,
                                index: index
                            )
                        ) {
                            await works.holdPage(containing: index)
                        }
                }
            }
        }
    }

    /// How many positions show: the list's count, once it has answered,
    /// capped at `limit`.
    private var shown: Int {
        min(limit ?? list.positionCount, list.positionCount)
    }
}

/// A work's row in a person's Works section; it opens the work. A row core
/// has not delivered yet draws as a gap of a row's height.
struct MacPersonWorkRow: View {
    let row: BridgeComposerDetailRow?
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports

    private let logger = Logger.bae("MacPersonWorkRow")

    var body: some View {
        if let row {
            switch row.item {
            case .work(let work, let part):
                MacLibraryRowButton(
                    picture: work.representativeCover,
                    title: work.title,
                    subtitle: work.composerNames,
                    bleed: true,
                    part: part,
                    action: { uiStore.navigateToWork(work.workId) }
                )
            case .releaseCredit, .trackCredit:
                // Core reads the Works section as works alone.
                Color.clear
                    .frame(height: ThemeSize.rowArtwork)
                    .onAppear { reportNotAWork(row.id) }
            }
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork)
        }
    }

    private func reportNotAWork(_ id: Int64) {
        let error = logger.reportBug(
            operation: "draw a person's works",
            detail: "row \(id) of the Works section is not a work",
            to: bugReports
        )
        uiStore.showError(error)
    }
}

/// A member's row in a person's Members or Member of section: the picture,
/// the name and what the person plays there; it opens the person. A row core
/// has not delivered yet draws as a gap of a row's height.
struct MacPersonMemberRow: View {
    let row: BridgePersonMember?
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        if let row {
            MacLibraryRowButton(
                picture: row.picture,
                title: row.name,
                subtitle: ListFormatter.localizedString(
                    byJoining: row.instruments
                ),
                bleed: true,
                action: { uiStore.navigateToArtist(row.artistId) }
            )
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork)
        }
    }
}
