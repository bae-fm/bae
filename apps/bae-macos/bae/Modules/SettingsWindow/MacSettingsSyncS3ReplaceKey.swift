import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The S3 key sheet: a new key for the library's S3 storage, which bae
/// checks with the storage before it uses it. The typed key stays while
/// bae checks it, so a refused key shows the fields again as typed.
struct MacSettingsSyncS3ReplaceKey: View {
    @CountsBody(MacSettingsSyncS3ReplaceKey.self)
    private var countsBody

    let replacement: S3KeyReplacement

    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var accessKey = ""
    @State
    private var secretKey = ""

    init(replacement: S3KeyReplacement) {
        self.replacement = replacement
    }

    #if DEBUG
        // periphery:ignore - called by baeShots
        /// The sheet with `accessKey` and `secretKey` already typed, for a
        /// shot.
        init(
            replacement: S3KeyReplacement,
            accessKey: String,
            secretKey: String
        ) {
            self.replacement = replacement
            _accessKey = State(initialValue: accessKey)
            _secretKey = State(initialValue: secretKey)
        }
    #endif

    var body: some View {
        MacSheet(
            "S3 key",
            message: "Enter a key that can use this library’s S3 storage.",
            width: 440
        ) {
            if replacement.sheet == .checking {
                MacProgress(
                    title: String(localized: "Checking the key…"),
                    bar: ProgressTrackBar(progress: nil)
                )
            }
            else {
                MacS3KeyFields(accessKey: $accessKey, secretKey: $secretKey) {
                    if case .fields(let failure?) = replacement.sheet {
                        failureNotice(failure)
                    }
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { replacement.cancel() }
                    .keyboardShortcut(.cancelAction)
                if replacement.sheet != .checking {
                    MacButton("Save", kind: .primary) {
                        replacement.save(
                            accessKey: accessKey,
                            secretKey: secretKey,
                            sync: sync,
                            counting: commandCount
                        )
                    }
                    .keyboardShortcut(.defaultAction)
                    .disabled(accessKey.isEmpty || secretKey.isEmpty)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func failureNotice(_ failure: S3KeyReplacement.Failure) -> MacNotice
    {
        let title = String(localized: "Could not use this key")
        switch failure {
        case .refused:
            return MacNotice(
                title: title,
                advice: String(
                    localized: "Check the access key ID and secret access key."
                ),
                error: nil,
                look: .quiet
            )
        case .failed(let error):
            return MacNotice(
                title: title,
                advice: error.line,
                error: error,
                look: .quiet
            )
        }
    }
}
