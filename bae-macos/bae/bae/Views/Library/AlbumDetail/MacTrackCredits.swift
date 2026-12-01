import BaeKit
import SwiftUI

/// A track's Credits, the popover its menu's Credits item opens: the track's
/// title with its number under it, the work it performs, then the Musicians
/// and Production credits that cover it. The popover follows the track's own
/// live read, whose rows core grouped.
///
/// A popover is hosted in a window of its own, so the view takes its read and
/// its navigation as values, not from the environment.
struct MacTrackCredits: View {
    nonisolated static let width: CGFloat = 420

    let reads: AlbumDetailsReads
    let trackId: String
    let positionText: String
    /// Open the page of a name, a work or the like, which also closes the
    /// popover.
    let onOpen: (BridgePersonLink) -> Void
    let onOpenWork: (String) -> Void
    let onClose: () -> Void

    @State
    private var credits: BridgeTrackCredits?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeTrackCredits>?

    var body: some View {
        // A stack, so the popover has a view for the read to start from
        // before the first value arrives.
        VStack(alignment: .leading, spacing: 0) {
            if let error {
                MacNotice(error: error, look: .centered)
            }
            else if let credits {
                content(credits)
            }
        }
        .frame(width: Self.width, alignment: .leading)
        .onAppear { show() }
        .onDisappear { reader?.close() }
    }

    private func content(_ credits: BridgeTrackCredits) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: credits.title)
                    .themeText(.heading)
                Text("Track \(positionText)")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            VStack(alignment: .leading, spacing: ThemeSpace.edge) {
                worksSection(credits)
                MacCreditsSection(
                    title: "Musicians",
                    credits: credits.musicians,
                    narrow: true,
                    onOpen: onOpen
                )
                MacCreditsSection(
                    title: "Production",
                    credits: credits.production,
                    narrow: true,
                    onOpen: onOpen
                )
            }
        }
        .padding(ThemeSpace.group)
    }

    @ViewBuilder
    private func worksSection(_ credits: BridgeTrackCredits) -> some View {
        if !credits.works.isEmpty {
            MacCreditSection(title: "Work") {
                ForEach(credits.works, id: \.workId) { work in
                    MacCreditRow(narrow: true) {
                        MacLinkText(text: work.title) {
                            onOpenWork(work.workId)
                        }
                    } role: {
                        MacPeopleText(people: work.composers, onOpen: onOpen)
                    }
                }
            }
        }
    }

    private func show() {
        let reader =
            reader
            ?? DetailReader(
                open: reads.trackCredits,
                onValue: { _, read in
                    // A track the library no longer has closes the popover.
                    guard let read else {
                        onClose()
                        return
                    }
                    credits = read
                    error = nil
                },
                onError: { _, failure in error = DisplayError(failure) }
            )
        self.reader = reader
        reader.show(trackId)
    }
}
