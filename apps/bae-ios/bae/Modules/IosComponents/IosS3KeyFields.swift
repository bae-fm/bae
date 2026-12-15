import BaeKit
import BaeKitViews
import SwiftUI

/// One of the two fields of an S3 access key.
public enum IosS3KeyField: Hashable {
    case id
    case secret
}

/// The two fields of an S3 access key, as Replace key asks for them in its
/// sheet: the fields in a list, and `note` under it says what the key is for.
/// `focus` is the field with the caret. `refusal` says above the list why
/// the last key was not used: S3 storage turned it down, or another failure.
/// `checking`: bae is checking the key, with a spinner under the list in
/// place of the note, and the fields keep the key as typed.
public struct IosS3KeyFields: View {
    @CountsBody(IosS3KeyFields.self)
    private var countsBody

    @Binding
    private var keyId: String
    @Binding
    private var secret: String
    private let note: Text
    private let refusal: Text?
    private let isChecking: Bool
    private let focus: FocusState<IosS3KeyField?>.Binding

    /// The width of the fields' titles, which "Secret access key" needs.
    private static var titleWidth: CGFloat { 150 }

    public init(
        keyId: Binding<String>,
        secret: Binding<String>,
        note: Text,
        refusal: Text? = nil,
        checking: Bool = false,
        focus: FocusState<IosS3KeyField?>.Binding
    ) {
        self._keyId = keyId
        self._secret = secret
        self.note = note
        self.refusal = refusal
        self.isChecking = checking
        self.focus = focus
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let refusal {
                IosNotice(
                    Text("Could not use this key"),
                    subtitle: refusal,
                    tone: .danger,
                    look: .quiet
                )
                .padding(.top, ThemeSpace.section)
                .padding(.horizontal, ThemeSpace.edge)
            }
            IosSection(note: isChecking ? nil : note) {
                IosList {
                    IosTextField(
                        text: $keyId,
                        placeholder: Text(verbatim: ""),
                        title: Text("Access key ID"),
                        titleWidth: Self.titleWidth
                    )
                    // A key id is no word to correct or capitalize.
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .focused(focus, equals: .id)
                    IosTextField(
                        text: $secret,
                        placeholder: Text(verbatim: ""),
                        title: Text("Secret access key"),
                        titleWidth: Self.titleWidth,
                        kind: .secret
                    )
                    .focused(focus, equals: .secret)
                }
                .disabled(isChecking)
            }
            if isChecking {
                IosSpinner(Text("Checking the key…"))
                    .padding(.top, ThemeSpace.compact)
                    .padding(.horizontal, ThemeSpace.edge * 2)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }
}
