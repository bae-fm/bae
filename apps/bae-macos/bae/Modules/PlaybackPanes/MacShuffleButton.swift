import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The shuffle control used in the transport and the queue heading.
public struct MacShuffleButton: View {
    @CountsBody(MacShuffleButton.self)
    private var countsBody

    /// The current shuffle mode and the command that sets it.
    public struct Shuffle {
        let on: Bool
        let set: (Bool) -> Void

        public init(
            on: Bool,
            set: @escaping (Bool) -> Void
        ) {
            self.on = on
            self.set = set
        }
    }

    let shuffle: Shuffle
    var glyph: ThemeIcon = .large

    public init(
        shuffle: Shuffle,
        glyph: ThemeIcon = .large
    ) {
        self.shuffle = shuffle
        self.glyph = glyph
    }

    public var body: some View {
        MacIconButton(
            symbol: "shuffle",
            label: shuffle.on ? "Turn off shuffle" : "Shuffle",
            active: shuffle.on,
            iconSize: glyph
        ) {
            shuffle.set(!shuffle.on)
        }
        .countsLayout(countsBody)
    }
}
