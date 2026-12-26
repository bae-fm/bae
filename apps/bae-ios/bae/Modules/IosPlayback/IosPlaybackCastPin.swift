import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The sheet that asks for the PIN or password an AirPlay receiver wants
/// while bae connects to it, titled Pair with and the receiver's name, with
/// Cancel and Pair. A PIN takes one box per digit the receiver asks for, a
/// password a secret field; Pair stays off until the code is whole. While bae
/// pairs the field is off and says Pairing…; a wrong code keeps the sheet and
/// the code and says why, until the person edits the code.
struct IosPlaybackCastPin: View {
    @CountsBody(IosPlaybackCastPin.self)
    private var countsBody

    let sheet: CastStart.CodeSheet
    let typed: String

    /// The sheet asking `sheet`'s code, with `typed` already in its field,
    /// as a shot draws the board's field.
    init(sheet: CastStart.CodeSheet, typed: String = "") {
        self.sheet = sheet
        self.typed = typed
    }

    var body: some View {
        IosPlaybackCastCodeEntry(sheet: sheet, typed: typed)
            // One cast's sheet stays open across its requests, so each kind of
            // code gets a field and state of its own.
            .id(sheet.request.code)
            .presentationDetents([.medium])
            .interactiveDismissDisabled()
            .countsLayout(countsBody)
    }
}

/// What the sheet shows while the receiver asks for one kind of code, with
/// what the person typed for it.
private struct IosPlaybackCastCodeEntry: View {
    @CountsBody(IosPlaybackCastCodeEntry.self)
    private var countsBody

    let sheet: CastStart.CodeSheet

    @Environment(CastStart.self)
    private var castStart
    /// The code as typed, which stays through a refused code of the same
    /// kind. Kept in memory only: a password never goes into saved state. Its
    /// field gets a key path's binding, which SwiftUI compares: a binding made
    /// of closures runs the field's body again whenever the focus reports.
    @State
    private var typed: TypedCode
    /// The sheet gives its code field the keyboard when the field shows.
    @FocusState
    private var pinFocused: Bool
    @FocusState
    private var passwordFocused: Bool

    init(sheet: CastStart.CodeSheet, typed: String) {
        self.sheet = sheet
        self._typed = State(initialValue: TypedCode(typed))
    }

    var body: some View {
        IosSheet(
            Text("Pair with \(sheet.receiver.name)"),
            end: .action(
                Text("Pair"),
                off: !canPair,
                run: { castStart.pair(code: typed.code) }
            )
        ) {
            IosSection(
                note: Text(verbatim: sheet.request.localizedMessage(receiver: sheet.receiver.name))
            ) {
                field
            }
        }
        .onChange(of: sheet) { typed.askedAgain() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var field: some View {
        if let digits = sheet.request.digits {
            IosPinField(
                code: $typed.code,
                digits: Int(digits),
                label: Text("PIN"),
                focus: $pinFocused,
                error: fieldLine.map { Text(verbatim: $0) },
                waiting: sheet.pairing ? Text("Pairing…") : nil,
                off: sheet.pairing
            )
            .onAppear { pinFocused = !sheet.pairing }
        }
        else {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                IosList {
                    IosTextField(
                        text: $typed.code,
                        placeholder: Text(verbatim: ""),
                        title: Text("Password"),
                        kind: .secret
                    )
                    .focused($passwordFocused)
                    .disabled(sheet.pairing)
                }
                Group {
                    if let fieldLine {
                        Text(verbatim: fieldLine)
                            .themeText(.detail)
                            .foregroundStyle(Theme.danger)
                    }
                    if sheet.pairing {
                        IosSpinner(Text("Pairing…"))
                    }
                }
                .padding(.horizontal, ThemeSpace.edge)
            }
            .onAppear { passwordFocused = !sheet.pairing }
        }
    }

    /// Core's line about the code it refused, until the person edits it.
    private var fieldLine: String? {
        guard !typed.editedSinceAsked, !sheet.pairing else { return nil }
        return sheet.request.localizedFieldLine
    }

    /// Pair is on once the PIN has every digit, or the password a
    /// character, and bae is not pairing.
    private var canPair: Bool {
        !sheet.pairing && bridgeAirplayCodeFits(code: sheet.request.code, entered: typed.code)
    }
}

/// The code in the sheet's field, and whether the person edited it since core
/// last asked for one, which hides core's line about the code it refused.
private struct TypedCode {
    private(set) var editedSinceAsked = false

    var code: String {
        // The field writes back the code it was given when it takes focus,
        // which is no edit.
        didSet { if code != oldValue { editedSinceAsked = true } }
    }

    init(_ code: String) {
        self.code = code
    }

    mutating func askedAgain() {
        editedSinceAsked = false
    }
}

extension View {
    /// Show the pairing sheet over this view while `shown` and a receiver
    /// asks for its code. Cancel closes it and calls the cast off.
    public func castCodeSheet(shown: Bool) -> some View {
        modifier(CastCodeSheetModifier(isShown: shown))
    }
}

private struct CastCodeSheetModifier: ViewModifier {
    let isShown: Bool

    @Environment(CastStart.self)
    private var castStart

    func body(content: Content) -> some View {
        content.environmentSheet(
            item: Binding(
                get: { isShown ? castStart.codeSheet : nil },
                set: { if $0 == nil { castStart.cancelCode() } }
            )
        ) { sheet in
            IosPlaybackCastPin(sheet: sheet)
        }
    }
}
