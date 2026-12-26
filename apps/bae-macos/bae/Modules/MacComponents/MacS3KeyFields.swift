import BaeKit
import BaeKitViews
import FormFields
import SwiftUI

/// An S3 key's two fields, as every S3 key sheet asks for it: the access key
/// ID and the secret. The field the person types in next takes the focus as
/// the fields show: the ID while it is empty, else the secret. `above` is what
/// the sheet says about the key it was given, such as why S3 storage refused
/// it.
public struct MacS3KeyFields<Above: View>: View {
    @CountsBody(MacS3KeyFields.self)
    private var countsBody

    let accessKey: TextEdits
    let secretKey: TextEdits
    private let above: Above

    private enum Field {
        case accessKey
        case secretKey
    }

    /// The field that takes the keyboard, chosen as the fields show. A choice
    /// that the body computed would move to the secret field as the person
    /// types the first character of the ID.
    @State
    private var takesKeyboard: Field

    public init(
        accessKey: Binding<String>,
        secretKey: Binding<String>,
        @ViewBuilder above: () -> Above = { EmptyView() }
    ) {
        self.accessKey = TextEdits(accessKey)
        self.secretKey = TextEdits(secretKey)
        self.above = above()
        _takesKeyboard = State(
            initialValue: accessKey.wrappedValue.isEmpty
                ? .accessKey : .secretKey
        )
    }

    public var body: some View {
        VStack(
            alignment: .leading,
            spacing: ThemeSpace.related + ThemeSpace.line
        ) {
            above
            FieldColumn(
                labelWidth: 120,
                rowSpacing: ThemeSpace.related + ThemeSpace.line
            ) {
                MacTextField("Access key ID") {
                    BoxedField(
                        text: accessKey.binding,
                        focusesWhenOn: takesKeyboard == .accessKey,
                        contentType: .username
                    )
                }
                MacTextField("Secret access key") {
                    BoxedField(
                        text: secretKey.binding,
                        kind: .secret,
                        focusesWhenOn: takesKeyboard == .secretKey
                    )
                }
            }
        }
        .countsLayout(countsBody)
    }
}
