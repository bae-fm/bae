import BaeKit
import SwiftUI

@testable import MacComponents
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacCopyText` in a Subsonic address row.
    public static let macCopyTextScenes: [ShotScene] = [
        copyText(
            "mac.component.copy-text.one-address",
            [("http://192.168.1.20:4533", nil)],
            hover: false
        ),
        copyText(
            "mac.component.copy-text.hovered",
            [("http://192.168.1.20:4533", nil)],
            hover: true
        ),
        copyText(
            "mac.component.copy-text.several-addresses",
            [
                ("http://192.168.1.20:4533", "(Wi-Fi)"),
                ("http://100.64.0.3:4533", "(Tailscale)"),
            ],
            hover: false
        ),
    ]

    private static func copyText(
        _ id: String,
        _ addresses: [(String, String?)],
        hover: Bool
    ) -> ShotScene {
        component(id, height: 130) {
            ShotBox {
                // The settings row the app shows the addresses in, with the
                // note the Subsonic tab writes under its title.
                SubsonicFieldRow(title: "Available on") {
                    if addresses.count == 1 {
                        HStack(spacing: ThemeSpace.inline) {
                            Text("Apps connect at")
                            MacCopyText(
                                text: addresses[0].0,
                                after: addresses[0].1,
                                hover: hover,
                                copy: { _ in }
                            )
                        }
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                    }
                    else {
                        VStack(alignment: .leading, spacing: 0) {
                            Text("Apps connect at:")
                            VStack(alignment: .leading, spacing: 0) {
                                ForEach(addresses, id: \.0) { address in
                                    HStack(
                                        alignment: .firstTextBaseline,
                                        spacing: ThemeSpace.inline
                                    ) {
                                        Text(verbatim: "•")
                                            // The board indents each address
                                            // 16 pt from the note.
                                            .frame(
                                                width: 16 - ThemeSpace.inline,
                                                alignment: .trailing
                                            )
                                            .accessibilityHidden(true)
                                        MacCopyText(
                                            text: address.0,
                                            after: address.1,
                                            hover: hover,
                                            copy: { _ in }
                                        )
                                    }
                                }
                            }
                            .padding(.top, ThemeSpace.line)
                        }
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                    }
                } control: {
                    EmptyView()
                }
            }
        }
    }
}
