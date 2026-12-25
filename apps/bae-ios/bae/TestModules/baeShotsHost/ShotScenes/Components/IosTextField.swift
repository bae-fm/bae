import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosTextField`, alone in an `IosList`: empty, filled, with focus,
    /// titled, as a secret, as a code, and turned off.
    static var iosTextFieldScenes: [ShotScene] {
        [
            component("ios.component.text-field.placeholder") {
                IosList {
                    IosTextField(
                        text: .constant(""),
                        placeholder: Text("Library name"),
                        label: Text("Library name")
                    )
                }
            },
            component("ios.component.text-field.value") {
                IosList {
                    IosTextField(
                        text: .constant("Home"),
                        placeholder: Text("Library name"),
                        label: Text("Library name")
                    )
                }
            },
            ShotScene(id: "ios.component.text-field.focused", frame: .component) {
                ShotStage(
                    focusing: IosList {
                        IosTextField(
                            text: .constant("Home"),
                            placeholder: Text("Library name"),
                            label: Text("Library name")
                        )
                        .shotFocused()
                    }
                )
            },
            component("ios.component.text-field.title") {
                IosList {
                    IosTextField(
                        text: .constant("Home"),
                        placeholder: Text("Library name"),
                        title: Text("Library name")
                    )
                }
            },
            component("ios.component.text-field.title-width") {
                IosList {
                    IosTextField(
                        text: .constant("Home"),
                        placeholder: Text("Library name"),
                        title: Text("Library name"),
                        titleWidth: 150
                    )
                }
            },
            component("ios.component.text-field.secret") {
                IosList {
                    IosTextField(
                        text: .constant("Home"),
                        placeholder: Text("Library name"),
                        title: Text("Library name"),
                        kind: .secret
                    )
                }
            },
            component("ios.component.text-field.code") {
                IosList {
                    IosTextField(
                        text: .constant("Home"),
                        placeholder: Text("Library name"),
                        label: Text("Library name"),
                        kind: .code
                    )
                }
            },
            component("ios.component.text-field.off") {
                IosList {
                    IosTextField(
                        text: .constant("Home"),
                        placeholder: Text("Library name"),
                        title: Text("Library name")
                    )
                    .disabled(true)
                }
            },
        ]
    }
}
