import BaeKit
import BaeKitViews
import SwiftUI

struct AboutSettingsTab: View {
    @CountsBody(AboutSettingsTab.self)
    private var countsBody

    let canCheckForUpdates: Bool
    let onCheckForUpdates: () -> Void

    var body: some View {
        SettingsPane(.about) {
            content
        }
        .countsLayout(countsBody)
    }

    private var content: some View {
        VStack(spacing: ThemeSpace.related) {
            Logo(size: 96, bob: true, glow: false)
            if let version = Bundle.main.infoDictionary?[
                "CFBundleShortVersionString"
            ] as? String {
                Text("Version \(version)")
                    .foregroundStyle(Theme.textSecondary)
            }
            if let commit = Bundle.main.infoDictionary?["BaeGitCommit"]
                as? String
            {
                Text(commit)
                    .themeText(.mono)
                    .foregroundStyle(Theme.textTertiary)
            }
            MacButton("Check for updates…") {
                onCheckForUpdates()
            }
            .disabled(!canCheckForUpdates)
        }
        .padding(.top, ThemeSpace.page + ThemeSpace.related)
        .frame(maxWidth: .infinity, alignment: .top)
    }
}
