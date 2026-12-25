import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosNotice` in each tone; with a subtitle; with Retry; with Details
    /// and Retry; with no fill; and centred in what failed.
    static var iosNoticeScenes: [ShotScene] {
        [
            notice("ios.component.notice.neutral", tone: .neutral),
            notice("ios.component.notice.info", tone: .info),
            notice("ios.component.notice.success", tone: .success),
            notice("ios.component.notice.warning", tone: .warning),
            notice("ios.component.notice.danger"),
            notice(
                "ios.component.notice.danger-title-and-subtitle",
                subtitle: Text("Your changes stay on this iPhone.")
            ),
            notice("ios.component.notice.danger-retry", retry: true),
            notice("ios.component.notice.danger-details-and-retry", retry: true, details: true),
            notice("ios.component.notice.danger-quiet", look: .quiet),
            notice(
                "ios.component.notice.danger-centred-a-failed-view",
                look: .centered,
                retry: true,
                details: true
            ),
            // The app draws a failed tail as it draws a failed view: the notice
            // takes the height of its words and buttons in both.
            notice(
                "ios.component.notice.danger-centred-compact-a-failed-tail",
                look: .centered,
                retry: true,
                details: true
            ),
            component("ios.component.notice.danger-centred-stage") {
                IosNotice(
                    Text("Could not reach the cloud."),
                    tone: .danger,
                    look: .centeredOnStage,
                    primary: IosNoticeButton(label: Text("Retry"), action: {}),
                    secondary: IosNoticeButton(label: Text("Details"), action: {})
                )
                .padding(.vertical, ThemeSpace.section)
                .background(Theme.backdrop)
            },
        ]
    }

    private static func notice(
        _ id: String,
        tone: StatusTone = .danger,
        look: NoticeLook = .filled,
        subtitle: Text? = nil,
        retry: Bool = false,
        details: Bool = false
    ) -> ShotScene {
        component(id) {
            IosNotice(
                Text("Could not reach the cloud."),
                subtitle: subtitle,
                tone: tone,
                look: look,
                primary: retry ? IosNoticeButton(label: Text("Retry"), action: {}) : nil,
                secondary: details ? IosNoticeButton(label: Text("Details"), action: {}) : nil
            )
        }
    }
}
