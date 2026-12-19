import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// Appearance: Theme and Tone with their values, each opening its choices,
/// and the accent's swatches. Each choice writes the appearance preferences,
/// which the whole app follows at once.
struct AppearanceSettingsScreen: View {
    @CountsBody(AppearanceSettingsScreen.self)
    private var countsBody

    let back: Text

    private var preferences = AppearancePreferences()
    @State
    private var choosing: AppearanceChoice?

    init(back: Text) {
        self.back = back
    }

    var body: some View {
        IosScreen(Text("Appearance"), back: back) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection {
                        IosList {
                            IosRow(
                                Text("Theme"),
                                value: Text(verbatim: preferences.mode.title),
                                press: .opens { choosing = .theme }
                            )
                            IosRow(
                                Text("Tone"),
                                value: Text(verbatim: preferences.tone.title),
                                press: .opens { choosing = .tone }
                            )
                        }
                    }
                    IosSection(Text("Accent")) {
                        IosList {
                            IosAccentPicker(selected: preferences.accent) {
                                preferences.accent = $0
                            }
                        }
                    }
                }
            }
        }
        .navigationDestination(item: $choosing) { choice in
            switch choice {
            case .theme:
                SettingsChoiceScreen(
                    title: Text("Theme"),
                    back: Text("Appearance"),
                    choices: AppearanceMode.allCases,
                    chosen: preferences.mode,
                    words: { Text(verbatim: $0.title) },
                    choose: { preferences.mode = $0 }
                )
            case .tone:
                SettingsChoiceScreen(
                    title: Text("Tone"),
                    back: Text("Appearance"),
                    choices: SurfaceTone.allCases,
                    chosen: preferences.tone,
                    words: { Text(verbatim: $0.title) },
                    choose: { preferences.tone = $0 }
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The Appearance setting whose choices show.
private enum AppearanceChoice: Hashable {
    case theme
    case tone
}
