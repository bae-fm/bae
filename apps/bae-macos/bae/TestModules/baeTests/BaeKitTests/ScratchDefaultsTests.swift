import AppKit
import ScratchDefaults
import SwiftUI
import Testing
import os

@testable import ShotsHarness

@MainActor
struct ScratchDefaultsTests {
    @Test(
        "what is set reads back, and the process's preferences stay as they were"
    )
    func readsBack() {
        let defaults = ScratchDefaults()
        defaults.set(true, forKey: "scratch.flag")
        defaults.set("light", forKey: "scratch.text")
        defaults.set(Data("[]".utf8), forKey: "scratch.data")
        defaults.set(["display": "one"], forKey: "scratch.fields")

        #expect(defaults.bool(forKey: "scratch.flag"))
        #expect(defaults.object(forKey: "scratch.flag") as? Bool == true)
        #expect(defaults.string(forKey: "scratch.text") == "light")
        #expect(
            defaults.object(forKey: "scratch.data") as? Data == Data("[]".utf8)
        )
        #expect(
            defaults.object(forKey: "scratch.fields") as? [String: String]
                == ["display": "one"]
        )
        #expect(UserDefaults.standard.object(forKey: "scratch.text") == nil)

        defaults.removeObject(forKey: "scratch.text")
        #expect(defaults.object(forKey: "scratch.text") == nil)
    }

    // The app has keys with a dot and without one, and key-value observing
    // reads a dot as a key path.
    @Test(
        "a view that reads a preference shows a change to it",
        arguments: ["scratch.mode", "scratchMode"]
    )
    func aViewShowsAChange(key: String) async throws {
        let defaults = ScratchDefaults()
        var shown: String?
        let host = NSHostingView(
            rootView: ShownPreference(key) { shown = $0 }
                .defaultAppStorage(defaults)
        )
        host.frame = CGRect(x: 0, y: 0, width: 10, height: 10)
        try await Wait.until {
            host.layoutSubtreeIfNeeded()
            return shown == "unset"
        }

        defaults.set("light", forKey: key)

        try await Wait.until {
            host.layoutSubtreeIfNeeded()
            return shown == "light"
        }
    }

    @Test("an observer of a key and one of the preferences hear a change")
    func observersHear() {
        let defaults = ScratchDefaults()
        let keyObserver = KeyObserver()
        defaults.addObserver(
            keyObserver,
            forKeyPath: "scratchMode",
            options: [.new],
            context: nil
        )
        defer {
            defaults.removeObserver(keyObserver, forKeyPath: "scratchMode")
        }
        let posted = OSAllocatedUnfairLock(initialState: 0)
        let token = NotificationCenter.default.addObserver(
            forName: UserDefaults.didChangeNotification,
            object: defaults,
            queue: nil
        ) { _ in posted.withLock { $0 += 1 } }
        defer { NotificationCenter.default.removeObserver(token) }

        defaults.set("light", forKey: "scratchMode")

        #expect(keyObserver.heard == ["light"])
        #expect(posted.withLock { $0 } == 1)
    }
}

private struct ShownPreference: View {
    @AppStorage
    private var value: String
    private let show: (String) -> Void

    init(_ key: String, show: @escaping (String) -> Void) {
        _value = AppStorage(wrappedValue: "unset", key)
        self.show = show
    }

    var body: some View {
        show(value)
        return Color.clear
    }
}

/// Hears a key by its name, which no key path spells.
private final class KeyObserver: NSObject {
    private(set) var heard: [String?] = []

    // swiftlint:disable:next block_based_kvo
    override func observeValue(
        forKeyPath keyPath: String?,
        of object: Any?,
        change: [NSKeyValueChangeKey: Any]?,
        context: UnsafeMutableRawPointer?
    ) {
        heard.append(change?[.newKey] as? String)
    }
}
