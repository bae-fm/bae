import BaeKit
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// The fields a playlist sheet asks for: its name, and who sees it with what
/// that choice means. The New playlist and Edit playlist sheets share them.
struct PlaylistFields: View {
    @CountsBody(PlaylistFields.self)
    private var countsBody

    @Binding
    var name: String
    @Binding
    var sharing: BridgeSharing

    fileprivate nonisolated static let choices: [BridgeSharing] = [
        .private, .household,
    ]

    var body: some View {
        VStack(
            alignment: .leading,
            spacing: ThemeSpace.related + ThemeSpace.line
        ) {
            MacFormField("Name") {
                BoxedField(text: $name)
            }
            MacFormField("Who sees it", note: Text(sharing.note)) {
                MacSegmentedControl(
                    selectedIndex: $sharing.playlistSegment,
                    segments: Self.choices.map {
                        .init(label: $0.label, systemImage: nil)
                    }
                )
            }
        }
        .countsLayout(countsBody)
    }
}

extension BridgeSharing {
    /// The segment of the playlist sheets' sharing control that shows this
    /// choice. A binding projected through it stays equal while the sharing
    /// stays the same, so the control runs its body only when it changes.
    /// Each index is the choice's place in `PlaylistFields.choices`.
    fileprivate var playlistSegment: Int {
        get {
            switch self {
            case .private: 0
            case .household: 1
            }
        }
        set { self = PlaylistFields.choices[newValue] }
    }
}
