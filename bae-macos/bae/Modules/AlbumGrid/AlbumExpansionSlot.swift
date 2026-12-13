import BaeKit
import BaeKitViews
import SwiftUI

/// The open album's detail in the grid, drawn across its own row, whose
/// width and full height the grid lays the slot's view out at. The slot's
/// layer shows it only as far down as the row has opened, so that the detail
/// opens with its row on the detail's spring.
struct AlbumExpansionSlot<ExpansionContent: View>: View {
    @CountsBody(AlbumExpansionSlot.self)
    private var countsBody

    let albumId: String
    let expansionContent: (String) -> ExpansionContent
    /// Takes the detail's height each time it lays out once it has what it
    /// shows (`AlbumExpansionArrival`).
    let onHeight: (CGFloat) -> Void

    var body: some View {
        // The slot's area is the row at the height it ends at. The detail
        // stands at the top of it at its own height: a hosting view centres
        // content that overflows its frame, so the detail is an overlay of a
        // view that fills exactly the area.
        Color.clear
            .overlay(alignment: .topLeading) {
                expansionContent(albumId)
                    .stoppingAlignmentQuestions()
                    .modifier(
                        AlbumExpansionArrival(
                            albumId: albumId,
                            onHeight: onHeight
                        )
                    )
            }
            // The slot's layer shows the content only as far down as the row
            // has opened, and draws the frame the panel reports; the grid
            // draws the panel's shadow beside the slot
            // (`AlbumGridShadowView`).
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier("album-detail")
            .countsLayout(countsBody)
    }
}

/// Hides the slot's detail until it has what it shows, and gives its height
/// from then on. The modifier keeps what the detail reports, apart from the
/// slot's body, so that a change of it builds no detail again.
private struct AlbumExpansionArrival: ViewModifier {
    let albumId: String
    /// Takes the detail's height. While the detail reads, it is drawn hidden
    /// and gives no height, so a detail built again as it comes back into view
    /// keeps the height its row has.
    let onHeight: (CGFloat) -> Void

    /// A detail reads until it says it has what it shows: its first layout,
    /// whose height arrives before what it says, gives no height.
    @State
    private var reading = true
    @State
    private var height: CGFloat = 0
    /// The album the detail draws now, which is another's while the detail
    /// that stands in this row has not yet read the album it changed to.
    @State
    private var showing: String?

    /// The height, once the detail has what it shows and has laid out: a
    /// detail built again can say it has its content before its first layout.
    private func giveHeight() {
        if !reading, height > 0, showing == albumId { onHeight(height) }
    }

    func body(content: Content) -> some View {
        content
            .frame(maxWidth: .infinity)
            // The detail's own height, which the rows learn, whatever height
            // its row has opened to.
            .fixedSize(horizontal: false, vertical: true)
            .onPreferenceChange(AlbumExpansionReadingKey.self) {
                reading = $0
                giveHeight()
            }
            .onPreferenceChange(AlbumExpansionShowingKey.self) {
                showing = $0
                giveHeight()
            }
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                height = $0
                giveHeight()
            }
            .opacity(reading ? 0 : 1)
            // The panel's frame reaches the slot with the contents: a hidden
            // panel reports none.
            .transformPreference(MacAlbumPanelFrameKey.self) {
                if reading { $0 = nil }
            }
    }
}

/// Whether an album's detail still reads what it shows: it has neither what
/// it shows nor a failure to show. The grid keeps the row of a detail that
/// opens closed until then, so the row opens once, at its full height. A
/// detail reads until it says otherwise (`albumExpansionReading`).
struct AlbumExpansionReadingKey: PreferenceKey {
    static let defaultValue = true

    static func reduce(value: inout Bool, nextValue: () -> Bool) {
        value = value && nextValue()
    }
}

/// The album a detail draws: the one it has read, which stays the last one
/// while it reads another.
struct AlbumExpansionShowingKey: PreferenceKey {
    static let defaultValue: String? = nil

    static func reduce(value: inout String?, nextValue: () -> String?) {
        value = nextValue() ?? value
    }
}

extension View {
    /// Tells the grid's detail slot which album this detail draws.
    public func albumExpansionShowing(_ albumId: String?) -> some View {
        preference(key: AlbumExpansionShowingKey.self, value: albumId)
    }

    /// Tells the grid's detail slot whether this detail still reads what it
    /// shows.
    public func albumExpansionReading(_ reading: Bool) -> some View {
        preference(key: AlbumExpansionReadingKey.self, value: reading)
    }
}
