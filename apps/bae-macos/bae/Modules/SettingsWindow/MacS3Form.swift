import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// S3 setup: the endpoint, region and bucket, then the access key. coven
/// knows a service by its endpoint and fills in how to talk to it. The library
/// takes the whole bucket. A failed setup leaves the fields as typed, with the
/// reason under the field it names.
struct MacS3Form: View {
    @CountsBody(MacS3Form.self)
    private var countsBody

    let leave: () -> Void
    let onConnected: (BridgeStorageLocation) -> Void

    @Environment(Sync.self)
    private var sync

    @State
    private var fields: S3SetupFields
    #if DEBUG
        /// The failure the form opens showing at the top, which a shot stages.
        private var stagedFailure: DisplayError?
    #endif

    init(
        leave: @escaping () -> Void,
        onConnected: @escaping (BridgeStorageLocation) -> Void
    ) {
        _fields = State(initialValue: S3SetupFields())
        self.leave = leave
        self.onConnected = onConnected
    }

    #if DEBUG
        // periphery:ignore - called by baeShots
        /// The form with `fields` typed in, any reason a failed setup gave
        /// under the field it names, and `failure` at the top.
        init(staged fields: S3SetupFields, failure: DisplayError? = nil) {
            self.stagedFailure = failure
            _fields = State(initialValue: fields)
            leave = {}
            onConnected = { _ in }
        }
    #endif

    var body: some View {
        @Bindable
        var fields = fields
        let step = SetupStep(
            ready: fields.ready,
            operation: { [sync, fields] setup in
                fields.clearFailure()
                return try await sync.saveSyncConfig(fields.config, setup)
                    .location
            },
            leave: leave,
            onConnected: onConnected,
            claim: { fields.place($0) },
            describe: { error in
                S3SetupFields.keyRejection(error)
                    .map {
                        DisplayError(line: $0.words)
                    }
            },
            fields: {
                Form {
                    MacSection("Location") {
                        field("Endpoint", text: $fields.endpoint, under: nil)
                        field("Region", text: $fields.region, under: .region)
                        field("Bucket", text: $fields.bucket, under: .bucket)
                    }
                    MacSection("Key") {
                        field(
                            "Access key ID",
                            text: $fields.accessKey,
                            under: nil,
                            contentType: .username
                        )
                        field(
                            "Secret access key",
                            text: $fields.secretKey,
                            under: nil,
                            secret: true
                        )
                    }
                }
                .formStyle(
                    .settingsInSheet(
                        sectionGap: RowMetrics.sectionGap + ThemeSpace.related
                            + ThemeSpace.line
                    )
                )
                .fitsItsContent()
            }
        )
        return
            step
            #if DEBUG
                .opening(on: stagedFailure)
            #endif
            .countsLayout(countsBody)
    }

    /// A boxed field in a row whose label takes a 120-point column, and under
    /// the field the reason a failed setup gives for `field`, when it names
    /// this one. `secret` hides what is typed, and `contentType` is what
    /// AutoFill offers for the field.
    private func field(
        _ title: LocalizedStringKey,
        text: Binding<String>,
        under field: S3SetupFields.Field?,
        secret: Bool = false,
        contentType: NSTextContentType? = nil
    ) -> some View {
        let failed =
            field.map { fields.fieldFailure?.field == $0 } ?? false
        return MacFieldRow(title, labelWidth: 120) {
            MacTextField(
                title,
                error: failed ? fields.fieldFailure?.error.line : nil,
                labelHidden: true
            ) {
                BoxedField(
                    text: text,
                    kind: secret ? .secret : .plain(),
                    invalid: failed,
                    contentType: contentType
                )
            }
        }
        .accessibilityElement(children: .contain)
        .settingsRowInset(ThemeSpace.compact)
    }
}

extension S3SetupFields.KeyRejection {
    /// What the form says at the top about the refused key.
    var words: String {
        switch self {
        case .notAccepted:
            String(
                localized:
                    "This key was not accepted. Check the access key ID and secret access key.",
                comment:
                    "S3 setup, at the top of the form: the service refused the access key."
            )
        case .cannotUseBucket:
            String(
                localized:
                    "This key cannot use this S3 storage. Give it read and write access, or use another key.",
                comment:
                    "S3 setup, at the top of the form: S3 storage refused a valid key."
            )
        }
    }
}
