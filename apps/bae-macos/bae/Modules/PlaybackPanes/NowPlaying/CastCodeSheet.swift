import BaeKitServices
import BaeKitViews
import SwiftUI

extension View {
    /// Shows the sheet that asks for an AirPlay receiver's PIN or password
    /// over this view while `CastStart.codeSheet` is set.
    public func castCodeSheet(_ castStart: CastStart) -> some View {
        modifier(CastCodeSheet(castStart: castStart))
    }
}

/// `castCodeSheet`'s host. SwiftUI reads a `Binding(get:set:)` as it is built,
/// so this modifier builds it, and a change of the sheet runs this body again
/// and not the body of the view that presents the sheet.
private struct CastCodeSheet: ViewModifier {
    @CountsBody(CastCodeSheet.self)
    private var countsBody

    let castStart: CastStart

    func body(content: Content) -> some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        content.sheet(
            item: Binding(
                get: { castStart.codeSheet },
                set: { if $0 == nil { castStart.cancelCode() } }
            )
        ) { sheet in
            MacPlaybackCastPin(
                sheet: sheet,
                onPair: { castStart.pair(code: $0) },
                onCancel: { castStart.cancelCode() }
            )
        }
    }
}
