import BaeKit
import SwiftUI

/// The library's collapsing header: the mode heading and the mode's controls,
/// sized between full and compact by `collapseProgress`.
struct MacLibraryHeading<Trailing: View>: View {
    let collapseProgress: Double
    /// Span the window instead of centering in the shared capped column
    /// (`Config.libraryFullWidth`).
    let fullWidth: Bool
    /// The page below is the album grid, whose cards move between the
    /// places of the side pane's closed and open state as the pane moves:
    /// the heading's column moves the same way, on the same frames.
    var followsGrid = false
    @Environment(\.motionClock)
    private var clock
    @Environment(\.mainContentRest)
    private var contentRest
    @ViewBuilder
    let trailing: Trailing

    var body: some View {
        HeadingInsetLayout(inset: columnInset) { row }
            .frame(maxWidth: .infinity)
    }

    /// The space left of the capped column in a container `width` wide.
    /// While the side pane moves and the page is the grid, the column's
    /// place is the grid's: between its places with the pane closed and
    /// open, as far along as the window has placed the pane.
    private func columnInset(_ width: CGFloat) -> CGFloat {
        func inset(_ width: CGFloat) -> CGFloat {
            AlbumGridMetrics(width: width, fullWidth: fullWidth).leadingInset
        }
        guard followsGrid, let share = clock?.appliedPaneShare,
            let rest = contentRest
        else { return inset(width) }
        let open =
            rest.sidePaneShown
            ? rest.width : rest.width - MacSidePaneLayout.width
        let closed = open + MacSidePaneLayout.width
        return inset(closed) + (inset(open) - inset(closed)) * CGFloat(share)
    }

    private var row: some View {
        HStack(alignment: .firstTextBaseline) {
            LibraryModeHeading(collapseProgress: collapseProgress)
            Spacer()
            HStack(spacing: ThemeSpace.related) {
                trailing
            }
            .alignmentGuide(.firstTextBaseline) { dimensions in
                dimensions[explicit: AccentCheckboxStyle.boxBottomAlignment]
                    ?? dimensions[.firstTextBaseline]
            }
        }
        #if DEBUG
            .background(HeadingProbe())
        #endif
        // Lines up with the album art: container padding plus the card's inset.
        .padding(
            .horizontal,
            LibraryContentContainer.horizontalPadding + ThemeSpace.compact
        )
        .padding(
            .top,
            collapsing(from: 2 * ThemeSpace.page, to: ThemeSpace.group)
        )
        // Shrinks on collapse so the compact heading sits low in the band.
        .padding(
            .bottom,
            collapsing(from: ThemeSpace.page, to: ThemeSpace.group)
        )
    }

    /// A length from its full-size value to its collapsed one.
    private func collapsing(from full: CGFloat, to collapsed: CGFloat)
        -> CGFloat
    {
        full + (collapsed - full) * collapseProgress
    }
}

#if DEBUG
    /// Stands where the heading draws, so that a UI test's recording of each
    /// layout pass can say where the heading is (`MotionRecorder`).
    private struct HeadingProbe: NSViewRepresentable {
        func makeNSView(context: Context) -> NSView {
            let view = NSView()
            context.environment.motionRecorder?.heading = view
            return view
        }

        func updateNSView(_ view: NSView, context: Context) {
            context.environment.motionRecorder?.heading = view
        }
    }
#endif
