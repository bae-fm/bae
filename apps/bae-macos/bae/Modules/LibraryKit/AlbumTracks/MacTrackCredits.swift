import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// A track's Credits, the popover its menu's Credits item opens: the track's
/// title with its number under it, the work it performs, then the Musicians
/// and Production credits that cover it. The popover follows the track's own
/// live read, whose rows core grouped.
///
/// A popover is hosted in a window of its own, so the view takes its read and
/// its navigation as values, not from the environment. Two values for one
/// track's reads are equal, so the popover does not draw its credits again when
/// the row that opened it rebuilds its closures.
public struct MacTrackCredits: View, Equatable {
    @CountsBody(MacTrackCredits.self)
    private var countsBody

    /// The width of the popover's content, and the padding beside it.
    nonisolated static let width: CGFloat = 420
    nonisolated static let sidePadding = ThemeSpace.group + ThemeSpace.line

    let reads: AlbumDetailsReads
    let trackId: String
    /// Open the page of a name, a work or the like, which also closes the
    /// popover.
    let onOpen: (BridgePersonLink) -> Void
    let onOpenWork: (BridgeWorkPage) -> Void
    let onClose: () -> Void

    public init(
        reads: AlbumDetailsReads,
        trackId: String,
        onOpen: @escaping (BridgePersonLink) -> Void,
        onOpenWork: @escaping (BridgeWorkPage) -> Void,
        onClose: @escaping () -> Void
    ) {
        self.reads = reads
        self.trackId = trackId
        self.onOpen = onOpen
        self.onOpenWork = onOpenWork
        self.onClose = onClose
    }

    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.reads === rhs.reads && lhs.trackId == rhs.trackId
    }

    @State
    private var credits: BridgeTrackCredits?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeTrackCredits>?

    public var body: some View {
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
        .padding(.horizontal, Self.sidePadding)
        .padding(.top, ThemeSpace.inline)
        .padding(.bottom, ThemeSpace.group + ThemeSpace.line)
        .readOnAppear { show() }
        .onDisappear { reader?.close() }
        .countsLayout(countsBody)
    }

    private func content(_ credits: BridgeTrackCredits) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: credits.title)
                    .themeText(.heading)
                Text("Track \(credits.positionText)")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            VStack(alignment: .leading, spacing: ThemeSpace.edge) {
                MacCreditSections(
                    sections: credits.sections,
                    narrow: true,
                    onOpen: onOpen,
                    onOpenWork: onOpenWork
                )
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
