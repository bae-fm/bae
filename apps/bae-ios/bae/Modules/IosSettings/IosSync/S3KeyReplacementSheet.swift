import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// The S3 key sheet that Replace key and Sign in to S3 open: a new key for
/// the library's S3 storage, which bae checks with the storage before it uses
/// it. Save stays off until both fields hold text and while bae checks. The
/// typed key stays while bae checks it, so a refused key shows the fields
/// again as typed, with why above them. Cancel closes the sheet and stops a
/// check that runs.
public struct S3KeyReplacementSheet: View {
    @CountsBody(S3KeyReplacementSheet.self)
    private var countsBody

    /// What the fields hold as the sheet opens.
    public struct Typed {
        var keyId = ""
        var secret = ""

        public init(
            keyId: String = "",
            secret: String = ""
        ) {
            self.keyId = keyId
            self.secret = secret
        }
    }

    let replacement: S3KeyReplacement

    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var keyId: String
    @State
    private var secret: String
    @FocusState
    private var focus: IosS3KeyField?

    init(replacement: S3KeyReplacement, typed: Typed) {
        self.replacement = replacement
        _keyId = State(initialValue: typed.keyId)
        _secret = State(initialValue: typed.secret)
    }

    /// The sheet's height, as the board draws it.
    private static var height: CGFloat { 400 }

    public var body: some View {
        IosSheet(
            Text("S3 key"),
            end: .action(Text("Save"), off: !canSave) {
                replacement.save(
                    accessKey: keyId,
                    secretKey: secret,
                    sync: sync,
                    counting: commandCount
                )
            },
            onCancel: replacement.cancel,
            height: IosSheetHeight(points: Self.height, aboveKeyboard: true)
        ) {
            ScrollView {
                IosS3KeyFields(
                    keyId: $keyId,
                    secret: $secret,
                    note: Text("Enter a key that can use this library’s S3 storage."),
                    refusal: refusal,
                    checking: isChecking,
                    focus: $focus
                )
            }
        }
        // The caret starts in the first field left to fill.
        .onAppear { focus = keyId.isEmpty ? .id : .secret }
        .countsLayout(countsBody)
    }

    private var isChecking: Bool { replacement.sheet == .checking }

    private var canSave: Bool {
        !isChecking && !keyId.isEmpty && !secret.isEmpty
    }

    /// What to show above the fields when the save fails.
    private var refusal: Text? {
        guard case .fields(let failure?) = replacement.sheet else { return nil }
        switch failure {
        case .refused:
            return Text("Check the access key ID and secret access key.")
        case .failed(let error):
            return Text(verbatim: error.line)
        }
    }
}
