import SwiftUI

extension View {
    /// The Left and Right keys on this view step through pictures. Each goes
    /// where the arrow on its side goes: the arrows mirror from right to left,
    /// so there Left runs `next` and Right runs `previous`.
    public func onPictureArrowKeys(
        previous: @escaping () -> KeyPress.Result,
        next: @escaping () -> KeyPress.Result
    ) -> some View {
        modifier(PictureArrowKeys(previous: previous, next: next))
    }
}

private struct PictureArrowKeys: ViewModifier {
    let previous: () -> KeyPress.Result
    let next: () -> KeyPress.Result

    @Environment(\.layoutDirection)
    private var layoutDirection

    func body(content: Content) -> some View {
        content
            .onKeyPress(.leftArrow) {
                layoutDirection == .rightToLeft ? next() : previous()
            }
            .onKeyPress(.rightArrow) {
                layoutDirection == .rightToLeft ? previous() : next()
            }
    }
}
