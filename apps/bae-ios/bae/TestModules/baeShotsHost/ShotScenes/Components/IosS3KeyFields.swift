import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosS3KeyFields` empty with the caret in Access key ID, typed with
    /// it in the secret, typed with it in the id, refused, and checking.
    static let iosS3KeyFieldsScenes: [ShotScene] = [
        focused("ios.component.s3-key-fields.empty", typed: false, focus: .id),
        focused("ios.component.s3-key-fields.typed", typed: true, focus: .secret),
        focused("ios.component.s3-key-fields.id-focused", typed: true, focus: .id),
        focused(
            "ios.component.s3-key-fields.refused",
            typed: true,
            focus: .secret,
            refusal: Text("Check the access key ID and secret access key.")
        ),
        component("ios.component.s3-key-fields.checking") {
            KeyFieldsWithFocus(typed: true, focus: nil, refusal: nil, checking: true)
        },
    ]

    private static func focused(
        _ id: String,
        typed: Bool,
        focus: IosS3KeyField,
        refusal: Text? = nil
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            ShotStage(
                focusing: KeyFieldsWithFocus(
                    typed: typed,
                    focus: focus,
                    refusal: refusal,
                    checking: false
                )
            )
        }
    }
}

/// The key fields with the board's key typed or not, and the caret in
/// `focus` once they show.
private struct KeyFieldsWithFocus: View {
    let typed: Bool
    let focus: IosS3KeyField?
    let refusal: Text?
    let checking: Bool

    @FocusState
    private var focused: IosS3KeyField?

    var body: some View {
        IosS3KeyFields(
            keyId: .constant(typed ? "AKIA4EXAMPLENEW" : ""),
            secret: .constant(typed ? "abcdefghijkl" : ""),
            note: Text("Enter a key that can use this library’s S3 storage."),
            refusal: refusal,
            checking: checking,
            focus: $focused
        )
        .onAppear { focused = focus }
    }
}
