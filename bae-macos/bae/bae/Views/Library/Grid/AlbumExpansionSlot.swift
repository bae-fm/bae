import BaeKit
import SwiftUI

/// The open album's detail in the grid, drawn across its own row.
struct AlbumExpansionSlot<ExpansionContent: View>: View {
    let albumId: String
    /// The width of the row the detail is drawn across.
    let width: CGFloat
    let expansionContent: (String) -> ExpansionContent

    var body: some View {
        expansionContent(albumId)
            .frame(width: width)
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
            expansionContent: previewExpansion
        )
        .frame(width: 448, alignment: .leading)
        .padding()
        .frame(width: 480)
    }
#endif
