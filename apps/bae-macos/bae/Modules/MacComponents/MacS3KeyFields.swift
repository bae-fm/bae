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

    let accessKey: EditedText
    let secretKey: EditedText
    private let above: Above

    private enum Field {
        case accessKey
        case secretKey
    }

    @FocusState
    private var focused: Field?

    public init(
        accessKey: Binding<String>,
        secretKey: Binding<String>,
        @ViewBuilder above: () -> Above = { EmptyView() }
    ) {
        self.accessKey = EditedText(accessKey)
        self.secretKey = EditedText(secretKey)
        self.above = above()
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
                        focus: $focused,
                        equals: .accessKey
                    )
                }
                MacTextField("Secret access key") {
                    BoxedField(
                        text: secretKey.binding,
                        focus: $focused,
                        equals: .secretKey,
                        secret: true
                    )
                }
            }
        }
        .onAppear {
            focused =
                accessKey.binding.wrappedValue.isEmpty
                ? .accessKey : .secretKey
        }
        .countsLayout(countsBody)
    }
}
