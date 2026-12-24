import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// The sheet that asks for the PIN or password an AirPlay receiver wants
/// while a cast to it connects: core's line under the title, the PIN's boxes
/// or a password field, and core's line under the field when the last code
/// was wrong. Once the person presses Pair, the field and Pair turn off and
/// the sheet shows Pairing… until core asks again or the cast ends.
public struct MacPlaybackCastPin: View {
    @CountsBody(MacPlaybackCastPin.self)
    private var countsBody

    let sheet: CastStart.CodeSheet
    let typed: String
    let onPair: (String) -> Void
    let onCancel: () -> Void

    /// The sheet for `sheet`, its field holding `typed`.
    public init(
        sheet: CastStart.CodeSheet,
        typed: String = "",
        onPair: @escaping (String) -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.sheet = sheet
        self.typed = typed
        self.onPair = onPair
        self.onCancel = onCancel
    }

    public var body: some View {
        MacPlaybackCastCodeEntry(
            sheet: sheet,
            typed: typed,
            onPair: onPair,
            onCancel: onCancel
        )
        // One cast's sheet stays open across its requests, so each kind of
        // code gets a field and state of its own.
        .id(sheet.request.code)
        .countsLayout(countsBody)
    }
}

/// What the sheet shows while the receiver asks for one kind of code, with
/// what the person typed for it.
private struct MacPlaybackCastCodeEntry: View {
    @CountsBody(MacPlaybackCastCodeEntry.self)
    private var countsBody

    let sheet: CastStart.CodeSheet
    let onPair: (String) -> Void
    let onCancel: () -> Void

    /// What the person typed. A wrong code stays in the field, under core's
    /// line saying it was wrong.
    @State
    private var code: String
    /// Whether the person changed the code since core last asked, which
    /// takes away core's line about the code it refused.
    @State
    private var editedSinceAsked = false

    init(
        sheet: CastStart.CodeSheet,
        typed: String,
        onPair: @escaping (String) -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.sheet = sheet
        self.onPair = onPair
        self.onCancel = onCancel
        _code = State(initialValue: typed)
    }

    var body: some View {
        MacSheet(
            title: Text("Pair with \(sheet.receiver.name)"),
            message: Text(
                verbatim: sheet.request.localizedMessage(
                    receiver: sheet.receiver.name
                )
            ),
            width: 420
        ) {
            // Two parts of the sheet, with the 10 points the sheet puts
            // between its parts, as the board draws them.
            field
                .disabled(sheet.pairing)
            if sheet.pairing {
                MacSpinner("Pairing…")
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { onCancel() }
                    .keyboardShortcut(.cancelAction)
                MacButton("Pair", kind: .primary) { onPair(code) }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!canPair)
            }
        }
        // Core asks again once the code it was sent fails.
        .onChange(of: sheet.pairing) { editedSinceAsked = false }
        .onChange(of: code) { editedSinceAsked = true }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var field: some View {
        if let digits = sheet.request.digits {
            MacPinField(
                digits: Int(digits),
                value: $code,
                error: fieldLine,
                focusesWhenOn: true
            )
        }
        else {
            FieldColumn {
                MacTextField("Password", off: sheet.pairing) {
                    VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                        BoxedField(
                            text: $code,
                            secret: true,
                            invalid: fieldLine != nil,
                            focusesWhenOn: true
                        )
                        if let fieldLine {
                            Text(verbatim: fieldLine)
                                .themeText(.detail)
                                .foregroundStyle(Theme.danger)
                                .fixedSize(horizontal: false, vertical: true)
                        }
                    }
                }
            }
        }
    }

    /// Core's line about the code it refused, until the person edits it or
    /// sends another.
    private var fieldLine: String? {
        editedSinceAsked || sheet.pairing
            ? nil : sheet.request.localizedFieldLine
    }

    /// A PIN with all its digits, or any password, while no code is out.
    private var canPair: Bool {
        !sheet.pairing
            && bridgeAirplayCodeFits(code: sheet.request.code, entered: code)
    }
}
