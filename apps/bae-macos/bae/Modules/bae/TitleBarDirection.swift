import SwiftUI

/// The direction of a window's title bar. macOS puts the window's buttons at
/// the side where the title bar starts, which it takes from the system's
/// language, so the direction can differ from that of the language bae is in.
@Observable
@MainActor
final class TitleBarDirection {
    var layoutDirection: LayoutDirection = .leftToRight
}
