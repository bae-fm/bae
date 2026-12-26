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
    private var typed: TypedCastCode

    init(
        sheet: CastStart.CodeSheet,
        typed: String,
        onPair: @escaping (String) -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.sheet = sheet
        self.onPair = onPair
        self.onCancel = onCancel
        _typed = State(initialValue: TypedCastCode(typed))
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
                MacButton("Pair", kind: .primary) { onPair(typed.code) }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!typed.canPair(for: sheet))
            }
        }
        .onChange(of: sheet) { typed.askedAgain() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var field: some View {
        let fieldLine = typed.fieldLine(for: sheet)
        if let digits = sheet.request.digits {
            MacPinField(
                digits: Int(digits),
                value: $typed.code,
                error: fieldLine,
                focusesWhenOn: true
            )
        }
        else {
            FieldColumn {
                MacTextField(
                    "Password",
                    error: fieldLine,
                    off: sheet.pairing
                ) {
                    BoxedField(
                        text: $typed.code,
                        kind: .secret,
                        invalid: fieldLine != nil,
                        focusesWhenOn: true
                    )
                }
            }
        }
    }
}
