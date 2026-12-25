import BaeKit
import MacServices
import SwiftUI

/// Where each built tile of the gallery's list stands, and the picture at the
/// list's top, which the list keeps in place while its rows are grouped again.
/// The layout groups the rows as the width or a picture's shape changes, so no
/// value says beforehand that a row will move, as `KeptRows` needs: this
/// remembers the top picture from the last scroll, and scrolls after its tile
/// when the tile moves.
@MainActor
@Observable
final class KeptTopPicture {
    /// The name of the coordinate space of the list's content, which a scroll
    /// does not move.
    nonisolated static let space = "cover-tiles"

    var position = ScrollPosition()

    @ObservationIgnored
    private var frames: [BridgeCoverKey: CGRect] = [:]
    /// The picture at the top when the list was last scrolled, and how far
    /// its tile's top was from the list's, negative above it. None while the
    /// list is at its top, where it stays.
    @ObservationIgnored
    private var top: (key: BridgeCoverKey, below: CGFloat)?

    /// The list scrolled to `offset`, over `sections`.
    func scrolled(to offset: CGFloat, over sections: [GallerySection]) {
        guard offset > 0 else {
            top = nil
            return
        }
        top =
            sections.lazy.flatMap(\.items)
            .compactMap { picture in
                self.frames[picture.id].map { (picture.id, $0) }
            }
            .first { $0.1.maxY > offset }
            .map { (key: $0.0, below: $0.1.minY - offset) }
    }

    /// The tile of the picture `key` names stands at `frame`.
    func placed(_ key: BridgeCoverKey, at frame: CGRect) {
        frames[key] = frame
        if let top, top.key == key {
            position.scrollTo(y: frame.minY - top.below)
        }
    }

    func removed(_ key: BridgeCoverKey) {
        frames[key] = nil
    }
}

extension EnvironmentValues {
    @Entry
    fileprivate var keptTopPicture: KeptTopPicture?
}

extension View {
    /// Mark the tile of the picture `key` names, which the list can keep at
    /// its top.
    func keptPicture(_ key: BridgeCoverKey) -> some View {
        modifier(KeptPicture(key: key))
    }
}

private struct KeptPicture: ViewModifier {
    let key: BridgeCoverKey

    @Environment(\.keptTopPicture)
    private var kept

    func body(content: Content) -> some View {
        content
            .onGeometryChange(for: CGRect.self) {
                $0.frame(in: .named(KeptTopPicture.space))
            } action: {
                kept?.placed(key, at: $0)
            }
            .onDisappear { kept?.removed(key) }
    }
}

/// Keeps the picture at the top of the list of `sections` in place while the
/// rows are grouped again. Only this modifier reads the scroll position, so a
/// scroll redraws nothing else.
struct KeepsTopPicture: ViewModifier {
    let sections: [GallerySection]

    @State
    private var kept = KeptTopPicture()

    /// How far the list is scrolled, and the sizes that a scroll leaves as
    /// they were.
    private struct Place: Equatable {
        let offset: CGFloat
        let content: CGSize
        let container: CGSize
    }

    func body(content: Content) -> some View {
        @Bindable
        var kept = kept
        content
            .environment(\.keptTopPicture, kept)
            .scrollPosition($kept.position)
            .onScrollGeometryChange(for: Place.self) {
                Place(
                    offset: $0.contentOffset.y + $0.contentInsets.top,
                    content: $0.contentSize,
                    container: $0.containerSize
                )
            } action: { old, new in
                // A change of a size is a change of the layout, which may
                // move the offset without the person scrolling.
                if old.content == new.content, old.container == new.container {
                    kept.scrolled(to: new.offset, over: sections)
                }
            }
    }
}
