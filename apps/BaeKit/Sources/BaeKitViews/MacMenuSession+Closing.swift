#if canImport(AppKit)
    import AppKit

    extension MacMenuSession {
        /// Why a menu closed, which the menu's log line names.
        enum Closing: CustomStringConvertible {
            /// The person picked one of its lines.
            case picked(String)
            case escape
            /// A click outside its faces, at a point on the screen.
            case clickOutside(NSPoint)
            /// Another menu opened in its place.
            case replaced
            /// bae stopped being the active app, with what held the keys
            /// then.
            case appResignedActive(KeyHolder)
            /// A window other than the menu's parent and panels became key,
            /// named by its type and number.
            case anotherWindowBecameKey(String)
            case parentMiniaturizing
            case parentMoved
            case parentResized
            case parentClosing
            /// The code that opened it closed it.
            case byOpener
            /// The button that opened it left the window.
            case buttonLeft

            var description: String {
                switch self {
                case .picked(let title): "the line \(title) was picked"
                case .escape: "Escape was pressed"
                case .clickOutside(let point):
                    "a click at \(point.x), \(point.y) landed outside it"
                case .replaced: "another menu opened"
                case .appResignedActive(let holder):
                    "bae stopped being active; \(holder)"
                case .anotherWindowBecameKey(let window):
                    "the window \(window) became key"
                case .parentMiniaturizing: "its window minimized"
                case .parentMoved: "its window moved"
                case .parentResized: "its window resized"
                case .parentClosing: "its window closed"
                case .byOpener: "the code that opened it closed it"
                case .buttonLeft: "the button that opened it left the window"
                }
            }
        }

        /// Whether bae was active, and which of its windows was key, as a
        /// menu's open and close logs read them.
        struct KeyHolder: CustomStringConvertible {
            let appIsActive: Bool
            let keyWindow: String?

            /// What holds the keys now.
            @MainActor
            static var now: KeyHolder {
                KeyHolder(
                    appIsActive: NSApp.isActive,
                    keyWindow: NSApp.keyWindow.map {
                        "\(type(of: $0)) \($0.windowNumber)"
                    }
                )
            }

            var description: String {
                "bae was \(appIsActive ? "active" : "inactive"), and its key window was \(keyWindow ?? "none")"
            }
        }
    }
#endif
