import BaeKit
import BaeKitViews
import SwiftUI

/// The arrow a row draws after its title when its facts were read from a
/// catalog record — the same glyph the records row links out with.
///
/// An empty box of the same size when the facts came from anywhere else, so
/// the title line keeps its width whichever reading a row has, and nothing
/// reaches VoiceOver. It states a fact and answers nothing, so it takes no
/// hits and opens nothing.
struct RecordArrow: View {
    @CountsBody(RecordArrow.self)
    private var countsBody

    let readFromRecord: Bool

    /// The icon's square, the width the title line keeps with no arrow.
    private static let width = ThemeIcon.medium.size

    var body: some View {
        Group {
            if readFromRecord {
                Image(systemName: "arrow.up.right")
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.textSecondary)
                    .accessibilityIdentifier("identified-glyph")
                    .accessibilityLabel(
                        localizedCoreString("core.identity.identified")
                    )
            }
            else {
                Color.clear
            }
        }
        .frame(width: Self.width, height: Self.width)
        .allowsHitTesting(false)
        .fixedSize()
        .countsLayout(countsBody)
    }
}

extension BridgeTriageReading {
    /// The album title and credits the row shows; `nil` for an
    /// `unidentified` row, which shows its folder.
    public var album: BridgeAlbumLine? {
        switch self {
        case .unidentified: nil
        case .prefilled(let album), .identified(let album, _),
            .identifiedAlbum(let album, _):
            album
        }
    }

    /// Whether the candidate is linked to a catalog's pressing or album.
    var readFromRecord: Bool {
        switch self {
        case .identified, .identifiedAlbum: true
        case .prefilled, .unidentified: false
        }
    }
}
