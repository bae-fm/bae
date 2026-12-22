import BaeKit
import BaeKitViews
import SwiftUI

struct MacSettingsAbout: View {
    @CountsBody(MacSettingsAbout.self)
    private var countsBody

    let canCheckForUpdates: Bool
    let onCheckForUpdates: () -> Void
    /// The app's version, which a shot names as the board draws it.
    var version =
        Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String

    var body: some View {
        SettingsPane(.about) {
            content
        }
        .countsLayout(countsBody)
    }

    private var content: some View {
        VStack(spacing: ThemeSpace.related) {
            Logo(size: 96, bob: true, glow: false)
            if let version {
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
