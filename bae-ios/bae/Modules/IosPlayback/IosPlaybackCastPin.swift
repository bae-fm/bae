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

    @Environment(CastStart.self)
    private var castStart
    /// The code as typed, which stays through a wrong code. Kept in memory
    /// only: a password never goes into saved state.
    @State
    private var code: String
    /// Whether the person edited the code since core last asked, which
    /// hides core's line about the code it refused.
    @State
    private var editedSinceAsked = false
    /// Whether the password field has the keyboard, which it takes as the
    /// sheet opens, as the PIN field does.
    @FocusState
    private var passwordFocused: Bool

    /// The sheet asking `sheet`'s code, with `typed` already in its field,
    /// as a shot draws the board's field.
    init(sheet: CastStart.CodeSheet, typed: String = "") {
        self.sheet = sheet
        self._code = State(initialValue: typed)
    }

    var body: some View {
        IosSheet(
            Text("Pair with \(sheet.receiver.name)"),
            end: .action(
                Text("Pair"),
                off: !canPair,
                run: { castStart.pair(code: code) }
            )
        ) {
            IosSection(
                note: Text(verbatim: sheet.request.localizedMessage(receiver: sheet.receiver.name))
            ) {
                field
            }
        }
        .presentationDetents([.medium])
        .interactiveDismissDisabled()
        .onChange(of: sheet) { editedSinceAsked = false }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var field: some View {
        if let digits = sheet.request.digits {
            IosPinField(
                code: edited,
                digits: Int(digits),
                label: Text("PIN"),
                error: fieldLine.map { Text(verbatim: $0) },
                waiting: sheet.pairing ? Text("Pairing…") : nil,
                off: sheet.pairing
            )
        }
        else {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                IosList {
                    IosTextField(
                        text: edited,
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

    /// The code, marking it edited as the person types.
    private var edited: Binding<String> {
        Binding(
            get: { code },
            set: { typed in
                // The field writes back the code it was given when it takes
                // focus, which is no edit.
                guard typed != code else { return }
                code = typed
                editedSinceAsked = true
            }
        )
    }

    /// Core's line about the code it refused, until the person edits it.
    private var fieldLine: String? {
        guard !editedSinceAsked, !sheet.pairing else { return nil }
        return sheet.request.localizedFieldLine
    }

    /// Pair is on once the PIN has every digit, or the password a
    /// character, and bae is not pairing.
    private var canPair: Bool {
        guard !sheet.pairing else { return false }
        if let digits = sheet.request.digits {
            return code.count == Int(digits)
        }
        return !code.isEmpty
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
