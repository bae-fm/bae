import BaeKit
import BaeKitViews
import SwiftUI

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacRow`, one shot for each row of its preview.
    public static let macRowScenes: [ShotScene] = [
        component("mac.component.row.label", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {}
            }
        },
        component("mac.component.row.value", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync", value: "Synced")
            }
        },
        component("mac.component.row.long-value", width: 580, height: 90) {
            ShotBox {
                MacRow(
                    "Sync",
                    value:
                        "Synced with the Mac in the study, the laptop in the kitchen, the phone in the hall, the tablet in the bedroom, the television in the living room and the computer at the office a moment ago"
                )
                .wrapsValue()
            }
        },
        component("mac.component.row.tone", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {
                    ToneDotValue(text: "Synced", tone: .success)
                }
            }
        },
        component("mac.component.row.opens-something", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {}
                    .pressing(.opens {})
            }
        },
        component("mac.component.row.open-folder", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {
                    Button(action: {}) {
                        Image(systemName: "chevron.forward")
                            .themeIcon(.small)
                    }
                    .buttonStyle(.accentBorderless)
                }
                .pressing(.label(showsChevron: false, action: {}))
                .accessibilityRepresentation {
                    Button("Sync") {}
                        .accessibilityActions { Button("Open folder") {} }
                }
            }
        },
        component("mac.component.row.strong", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {}
                    .strong()
            }
        },
        component("mac.component.row.tag", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {}
                    .chip("Member")
            }
        },
        component(
            "mac.component.row.destructive-action",
            width: 580,
            height: 70
        ) {
            ShotBox {
                MacRow("Sync") {}
                    .pressing(.removes {})
            }
        },
        component("mac.component.row.controls", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {
                    MacButton("Set up") {}
                }
            }
        },
        pauseRows("mac.component.row.nested", off: false),
        pauseRows("mac.component.row.nested-off", off: true),
        component("mac.component.row.note", width: 580, height: 90) {
            ShotBox {
                MacRow("Sync") {}
                    .note(Text("This library is only on this Mac."))
            }
        },
        component("mac.component.row.selected", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {}
                    .selected(true)
            }
        },
        component("mac.component.row.info", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {}
                    .info {
                        MacInfoTip(label: "About Sync") {
                            Text(verbatim: "This library is only on this Mac.")
                        }
                    }
            }
        },
        component("mac.component.row.note-tone-danger", width: 580, height: 90)
        {
            ShotBox {
                MacRow("Sync") {}
                    .note(
                        Text("This library is only on this Mac."),
                        tone: .danger
                    )
            }
        },
        component("mac.component.row.tone-danger", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {
                    ToneDotValue(text: "Synced", tone: .danger)
                }
            }
        },
        component("mac.component.row.tone-warning", width: 580, height: 70) {
            ShotBox {
                MacRow("Sync") {
                    ToneDotValue(text: "Synced", tone: .warning)
                }
            }
        },
    ]

    /// The Pause row and Resume automatically under it, which is off while
    /// the pause is.
    private static func pauseRows(_ id: String, off: Bool) -> ShotScene {
        component(id, width: 580, height: 120) {
            ShotBox {
                MacRow("Pause between sides and discs") {
                    MacSwitch(
                        "Pause between sides and discs",
                        isOn: !off,
                        action: SwitchAction(),
                        set: { _ in }
                    )
                }
                MacRow("Resume automatically") {
                    MacPopUpButton(
                        "Resume automatically",
                        selection: .constant(0)
                    ) {
                        MacPopUpOption(verbatim: "Never", value: 0)
                    }
                    .fixedSize()
                }
                .nested()
                .disabled(off)
            }
        }
    }
}
