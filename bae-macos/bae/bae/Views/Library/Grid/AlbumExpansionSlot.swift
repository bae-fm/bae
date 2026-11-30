import BaeKit
import SwiftUI

/// The open album's detail in the grid, drawn across its own row.
struct AlbumExpansionSlot<ExpansionContent: View>: View {
    let albumId: String
    /// The width of the row the detail is drawn across.
    let width: CGFloat
    let expansionContent: (String) -> ExpansionContent
    /// Takes the detail's height each time it lays out, or nil while the
    /// detail reads what it shows, which it draws hidden.
    let onHeight: (CGFloat?) -> Void

    @State
    private var reading = false
    @State
    private var height: CGFloat = 0

    var body: some View {
        expansionContent(albumId)
            .frame(width: width)
            .onPreferenceChange(AlbumExpansionReadingKey.self) {
                reading = $0
                onHeight(reading ? nil : height)
            }
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                height = $0
                onHeight(reading ? nil : height)
            }
            .opacity(reading ? 0 : 1)
    }
}

/// Whether an album's detail still reads what it shows: it has neither what
/// it shows nor a failure to show. The grid keeps the detail's row closed
/// until then, so the row opens once, at its full height.
extension Animation {
    /// The spring an album's detail opens and closes on, which the rows
    /// below it move on.
    static let albumDetail = Animation.spring(
        response: 0.3,
        dampingFraction: 0.85
    )
}

struct AlbumExpansionReadingKey: PreferenceKey {
    static let defaultValue = false

    static func reduce(value: inout Bool, nextValue: () -> Bool) {
        value = value || nextValue()
    }
}

#if DEBUG
    private func previewExpansion(_ id: String) -> some View {
        RoundedRectangle(cornerRadius: ThemeRadius.card)
            .fill(Theme.surface)
            .frame(height: 120)
            .overlay(Text(verbatim: "Expansion for \(id)"))
            .padding(.vertical, ThemeSpace.related)
    }

    #Preview("Album Expansion Slot") {
        AlbumExpansionSlot(
            albumId: "album-0",
            width: 448,
            expansionContent: previewExpansion,
            onHeight: { _ in }
        )
        .frame(width: 448, alignment: .leading)
        .padding()
        .frame(width: 480)
    }
#endif
