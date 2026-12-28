import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SettingsWindow
import SwiftUI

/// A library in a popover off its row, its name the title of its one
/// section: how it stands with its storage, when it last synced, and where it
/// is stored. The bridge answers from the open library's live sync status, or
/// for one that isn't open reads it as this Mac last knew it without opening
/// it. A library that never synced says so and has nothing more to show.
struct MacWelcomeLibraryDetails: View {
    @CountsBody(MacWelcomeLibraryDetails.self)
    private var countsBody

    let library: BridgeLibrary
    /// Reads how a library stands with its storage, by its id.
    let readStanding:
        @Sendable (_ libraryId: String) async throws ->
            BridgeLibraryStanding
    /// The library's standing, read as the popover appears; only a
    /// library with storage has one.
    @State
    private var standing = LibraryStandingRead()
    @Environment(\.clockNow)
    private var clockNow

    private var storage: BridgeStorageLocation? {
        if case .openable(let storage) = library.state { return storage }
        return nil
    }

    /// The popover's own inset, as the boards draw it: 14 at the sides and
    /// bottom, and the title 18 down.
    private let popoverInset: CGFloat = 14

    var body: some View {
        SettingsTitledBox(title: Text(verbatim: library.title)) {
            rows
        }
        .padding(.horizontal, popoverInset)
        .padding(.top, popoverInset + ThemeSpace.inline)
        .padding(.bottom, popoverInset)
        .frame(width: 348)
        .background(Theme.surfaceElevated)
        .readTaskUntilComplete(id: library.id, reads: storage != nil) {
            if storage != nil {
                await standing.load(library.id, using: readStanding)
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var rows: some View {
        if let storage {
            switch standing.status {
            case .loading:
                MacSpinner()
            case .failed(let failure):
                MacNotice(error: failure)
            case .loaded(let status):
                MacRow(
                    "Status",
                    value: status.statusLine,
                    tone: status.statusTone
                )
                if let lastSynced = status.lastSynced {
                    MacRow(
                        "Last synced",
                        value: lastSynced.agoLine(
                            now: CurrentMoment.resolve(clockNow)
                        )
                    )
                }
            }
            MacCloudHome(location: storage, shown: .bare)
        }
        else {
            MacRow("Status", value: String(localized: "Not synced"))
        }
    }
}
