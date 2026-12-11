import BaeKit
import BaeKitViews
import SwiftUI

/// A port number for a server bae runs: a field five digits wide, at the
/// row's trailing edge, that takes digits only. It saves on Return or on
/// leaving the field, and takes what is wrong with it from its row, which says
/// so on its second line.
public struct MacPortField: View {
    @CountsBody(MacPortField.self)
    private var countsBody

    /// The port as stored.
    let value: String
    /// The server can't use this port: the field's edge turns red.
    var invalid = false
    /// Send the typed port to wherever it lives.
    let onCommit: @MainActor (String) async -> Void

    public init(
        value: String,
        invalid: Bool = false,
        onCommit: @escaping @MainActor (String) async -> Void
    ) {
        self.value = value
        self.invalid = invalid
        self.onCommit = onCommit
    }

    /// The most digits a port has.
    private static let digits = 5

    /// Five digits wide, as the widest digits set.
    public static let width: CGFloat = {
        let widest = String(repeating: "0", count: digits) as NSString
        let text = widest.size(withAttributes: [.font: ThemeText.body.nsFont])
        return ceil(text.width) + 2 * ThemeSpace.fieldInset + 4
    }()

    /// What typing leaves of the text: the first five digits.
    public static func digitsOnly(_ text: String) -> String {
        String(text.filter(\.isASCII).filter(\.isNumber).prefix(digits))
    }

    public var body: some View {
        CommittedTextField(
            placeholder: "",
            value: value,
            fillsWidth: true,
            invalid: invalid,
            filter: Self.digitsOnly,
            onCommit: onCommit
        )
        .frame(width: Self.width)
        .accessibilityLabel(Text("Port"))
        .countsLayout(countsBody)
    }
}
