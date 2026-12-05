import BaeKit
import SwiftUI

/// The library's collapsing header: Back, when the Library has somewhere to go
/// back to, then the mode heading and the mode's controls, sized between full
/// and compact by `collapseProgress`. Over a page opened in place the heading
/// is Back alone. It spans the library's capped column: the album grid places
/// it above its cards, and the Library places it in the column above its
/// other pages (`HeadingInsetLayout`).
struct MacLibraryHeading<Back: View, Trailing: View>: View {
    let collapseProgress: Double
    /// The Back the heading shows first, when the Library has somewhere to go
    /// back to. The Library passes `MacLibraryBack`, which reads its own place.
    @ViewBuilder
    let back: Back
    /// Whether the heading shows the mode and its controls, which a page
    /// opened in place leaves out.
    var showsMode = true
    @ViewBuilder
    let trailing: Trailing

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.related) {
            back
                .alignmentGuide(.firstTextBaseline) {
                    $0[VerticalAlignment.center]
                }
            if showsMode {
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
            else {
                Spacer()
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
