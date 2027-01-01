import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// Import settings as a new library has them: each catalog asked at the
    /// bae mirror, and automatic import off.
    static var importSettingsScene: ShotScene {
        ShotScene(
            id: "mac.settings.import",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(discogs: .mirror, status: .notConfigured)
            )
        }
    }

    /// Import settings on the Mac that keeps the library, where an import
    /// stays in its folder.
    static var importSettingsKeptHereScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.kept-here",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(
                    discogs: .mirror,
                    status: .notConfigured,
                    storage: .ownComputer(computer: nil)
                )
            )
        }
    }

    /// Import settings with discogs.com picked, no key saved and automatic
    /// import off.
    static var importNoKeyScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.no-key",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(
                    discogs: .official,
                    status: .notConfigured
                ),
                // The key field takes the keyboard as it shows.
                isDrawn: keyFieldHasTheKeyboard
            )
        }
    }

    /// Import settings with discogs.com picked and its key saved, in the
    /// field, and importing when identified on.
    static var importDiscogsConnectedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.discogs-connected",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                importWindow(
                    config: importConfig(
                        discogs: .official,
                        status: .valid,
                        importWhenIdentified: true
                    ),
                    discogs: savedKey
                ),
                isDrawn: showsTheSavedKey
            )
        }
    }

    /// Import settings after Discogs turned down the key: the key in the
    /// field, at rest, over Invalid key.
    static var importSettingsKeyRejectedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.key-rejected",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let key = StoredKey()
            return ShotStage(
                importWindow(
                    config: importConfig(
                        discogs: .official,
                        status: .rejected
                    ),
                    discogs: savedKey
                ),
                isDrawn: key.isAtRest(in:)
            )
        }
    }

    /// Import settings with a key saved that Discogs has not confirmed.
    static var importSettingsKeyUnvalidatedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.key-unvalidated",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                importWindow(
                    config: importConfig(
                        discogs: .official,
                        status: .unvalidated
                    ),
                    discogs: savedKey
                ),
                isDrawn: showsTheSavedKey
            )
        }
    }

    /// Import settings with a saved key that this Mac's keychain does not
    /// give back.
    static var importSettingsKeyUnreadableScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.unreadable",
            size: CGSize(width: 690, height: 650),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                importWindow(
                    config: importConfig(
                        discogs: .official,
                        status: .unvalidated
                    ),
                    discogs: Discogs(
                        revalidateDiscogsToken: {},
                        getDiscogsToken: {
                            throw BridgeError.Diagnostic(
                                category: .keyring,
                                detail: "the keychain refused the read"
                            )
                        }
                    )
                ),
                isDrawn: { host in
                    showsTheFailedRead(
                        host,
                        size: CGSize(width: 690, height: 650)
                    )
                }
            )
        }
    }

    /// Import settings in baeium, which has no mirrors, with Discogs on and no
    /// key saved.
    static var importSettingsBaeiumScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.baeium",
            size: CGSize(width: 690, height: 700),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: PreviewData.makeConfigStore(
                    libraryFullWidth: false,
                    discogsUsable: false,
                    storage: PreviewData.previewStorage
                ),
                isDrawn: keyFieldHasTheKeyboard
            )
        }
    }

    /// The library of the Import boards, which has the mirrors, with Discogs
    /// asked at `discogs` and its key as `status`, kept at `storage`.
    static func importConfig(
        discogs: BridgeCatalogServer,
        status: BridgeDiscogsTokenStatus,
        importWhenIdentified: Bool = false,
        storage: BridgeStorageLocation = PreviewData.previewStorage
    ) -> ConfigStore {
        PreviewData.makeConfigStore(
            libraryFullWidth: false,
            musicBrainz: .mirror,
            discogs: discogs,
            discogsTokenStatus: status,
            mirrors: true,
            importWhenIdentified: importWhenIdentified,
            storage: storage
        )
    }

    /// Discogs with a key saved, which the field reads back.
    private static var savedKey: Discogs {
        Discogs(
            revalidateDiscogsToken: {},
            getDiscogsToken: { savedKeyText }
        )
    }

    private nonisolated static let savedKeyText = "3f9c0d1e7a2b45c8"

    /// Whether a field of `host` shows the saved key.
    private static func showsTheSavedKey(_ host: NSView) -> Bool {
        if let field = host as? NSTextField, field.stringValue == savedKeyText {
            return true
        }
        return host.subviews.contains(where: showsTheSavedKey)
    }

    /// Import settings over `config`, which the shot takes once `isDrawn`
    /// says so, when it has such a wait.
    private static func importStage(
        config: ConfigStore,
        isDrawn: (@MainActor (NSView) -> Bool)? = nil
    ) -> ShotStage {
        let window = importWindow(config: config, discogs: Discogs.stub())
        return if let isDrawn {
            ShotStage(window, isDrawn: isDrawn)
        }
        else {
            ShotStage(window)
        }
    }

    private static func keyFieldHasTheKeyboard(_ host: NSView) -> Bool {
        host.window?.firstResponder is NSTextView
    }

    /// Whether the notice that the key could not be read shows, and the check
    /// that follows the read has ended.
    private static func showsTheFailedRead(_ host: NSView, size: CGSize)
        -> Bool
    {
        let labels = elementLabels(in: host, size: size)
        return labels.contains {
            $0.hasPrefix("Could not read the stored Discogs key")
        }
            && !labels.contains("Checking the key with Discogs…")
    }

    private static func importWindow(
        config: ConfigStore,
        discogs: Discogs
    ) -> some View {
        SettingsWindowShot(
            on: .import,
            keptHere: config.home == .thisComputer,
            page: MacSettingsImport()
                .environment(config)
                .environment(discogs)
                .environment(Importer.stub())
                .environment(UiStore())
        )
    }

    /// Import settings while Discogs checks a key just saved: no key was
    /// stored, the field has the key, and the save never answers.
    static var importSettingsCheckingKeyScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.checking-key",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let key = TypedKey("3f9c0d1e7a2b45c8")
            return ShotStage(
                SettingsWindowShot(
                    on: .import,
                    page: MacSettingsImport()
                        .environment(
                            importConfig(
                                discogs: .official,
                                status: .notConfigured
                            )
                        )
                        .environment(
                            Discogs(
                                saveDiscogsToken: { _ in
                                    try await Task.sleep(for: .seconds(86_400))
                                    throw CancellationError()
                                },
                                revalidateDiscogsToken: {},
                                getDiscogsToken: { nil }
                            )
                        )
                        .environment(Importer.stub())
                        .environment(UiStore())
                ),
                isDrawn: key.isBeingSaved(in:)
            )
        }
    }
}

/// A key a shot types into the field that takes the keyboard by itself, and
/// saves.
@MainActor
private final class TypedKey {
    private let key: String
    private var typed = false
    private var saved = false

    init(_ key: String) {
        self.key = key
    }

    /// Types the key once the field of `host` has the keyboard, as a person
    /// would, leaves the field, as the board draws it, and presses Save; true
    /// once the pane says that it checks the key.
    func isBeingSaved(in host: NSView) -> Bool {
        if saved {
            return ShotScene.elementLabels(in: host, size: host.bounds.size)
                .contains(String(localized: "Checking the key with Discogs…"))
        }
        if typed {
            pressSave(in: host)
            return false
        }
        guard let editor = host.window?.firstResponder as? NSTextView else {
            return false
        }
        editor.insertText(
            key,
            replacementRange: NSRange(
                location: 0,
                length: editor.string.utf16.count
            )
        )
        host.window?.makeFirstResponder(nil)
        typed = true
        return false
    }

    private func pressSave(in host: NSView) {
        guard let window = host.window,
            let nodes = try? AccessibilityTree.layerNodes(in: window),
            let save = nodes.first(where: {
                $0.role == NSAccessibility.Role.button.rawValue
                    && $0.enabled
                    && $0.controlName == String(localized: "Save")
            })
        else { return }
        do {
            try HostedInput.click(save, in: window)
        }
        catch {
            preconditionFailure("Cannot press Save: \(error)")
        }
        saved = true
    }
}

/// The key a shot's pane reads into the field that takes the keyboard by
/// itself.
@MainActor
private final class StoredKey {
    private var left = false

    /// Leaves the field once it shows the stored key, as the board draws it;
    /// true once that is done.
    func isAtRest(in host: NSView) -> Bool {
        if left { return true }
        guard let editor = host.window?.firstResponder as? NSTextView,
            !editor.string.isEmpty
        else { return false }
        host.window?.makeFirstResponder(nil)
        left = true
        return false
    }
}
