import BaeKit

/// The code in the pairing sheet's field, and whether the person edited it
/// since core last asked for one, which hides core's line about the code it
/// refused.
public struct TypedCastCode: Equatable {
    private var editedSinceAsked = false

    public var code: String {
        // The iPhone's field writes back the code it was given when it takes
        // focus, which is no edit.
        didSet { if code != oldValue { editedSinceAsked = true } }
    }

    public init(_ code: String) {
        self.code = code
    }

    /// What the open sheet asks changed: the person's code went out, or core
    /// asks again.
    public mutating func askedAgain() {
        editedSinceAsked = false
    }

    /// Core's line about the code it refused, until the person edits the code
    /// or sends it.
    public func fieldLine(for sheet: CastStart.CodeSheet) -> String? {
        editedSinceAsked || sheet.pairing
            ? nil : sheet.request.localizedFieldLine
    }

    /// Whether Pair is on: the PIN has all its digits, or the password a
    /// character, and no code is out.
    public func canPair(for sheet: CastStart.CodeSheet) -> Bool {
        !sheet.pairing
            && bridgeAirplayCodeFits(code: sheet.request.code, entered: code)
    }
}
