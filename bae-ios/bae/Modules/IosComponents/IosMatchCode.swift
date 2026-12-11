import BaeKit
import BaeKitViews
import SwiftUI

/// The code both devices show while one joins the other: the digits in the
/// figure's size, spaced apart, and, with `waiting`, a spinner with those
/// words under them. `dialog` sets it inside an alert's words.
public struct IosMatchCode: View {
    @CountsBody(IosMatchCode.self)
    private var countsBody

    private let code: String
    private let waiting: Text?
    private let isDialog: Bool

    /// The space between the digits, as the design system's code draws it.
    private static var tracking: CGFloat { 3 }

    public init(_ code: String, waiting: Text? = nil, dialog: Bool = false) {
        self.code = code
        self.waiting = waiting
        self.isDialog = dialog
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.edge) {
            Text(verbatim: code)
                .themeText(.figure)
                .tracking(Self.tracking)
                .foregroundStyle(Theme.textPrimary)
            if let waiting {
                IosSpinner(waiting)
            }
        }
        .multilineTextAlignment(.center)
        .padding(.top, isDialog ? ThemeSpace.related : 0)
        .countsLayout(countsBody)
    }
}
