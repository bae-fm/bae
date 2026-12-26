#if os(macOS)
    import AppKit
    import SwiftUI

    /// Where a view learns whether macOS's Keyboard navigation setting (System
    /// Settings, Keyboard) is on.
    public enum KeyboardNavigationSetting: Equatable, Sendable {
        /// From the Mac.
        case system
        /// From a test or a shot, which answers for itself so that its picture
        /// does not follow the Mac's setting.
        case fixed(Bool)

        @MainActor
        public var isOn: Bool {
            switch self {
            case .system: NSApp.isFullKeyboardAccessEnabled
            case .fixed(let isOn): isOn
            }
        }
    }

    extension EnvironmentValues {
        @Entry
        public var keyboardNavigation = KeyboardNavigationSetting.system
    }
#endif
