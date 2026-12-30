import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// Import settings as a new library has them: each mirror and
    /// musicbrainz.org asked, discogs.com off, and automatic import off.
    static var importSettingsScene: ShotScene {
        ShotScene(
            id: "mac.settings.import",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(discogs: .off, status: .notConfigured)
            )
        }
    }

    /// Import settings with discogs.com on, no key saved and automatic import
    /// off.
    static var importNoKeyScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.no-key",
            size: CGSize(width: 690, height: 700),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(
                    discogs: .notConfigured,
                    status: .notConfigured
                ),
                // The key field takes the keyboard as it shows.
                isDrawn: keyFieldHasTheKeyboard
            )
        }
    }

    /// Import settings with discogs.com's key saved, so no key field shows,
    /// and importing when identified on.
    static var importDiscogsConnectedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.discogs-connected",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(
                    discogs: .on,
                    status: .valid,
                    importWhenIdentified: true
                )
            )
        }
    }

    /// Import settings after Discogs turned down the key: the key in the
    /// field, at rest, over Invalid key.
    static var importSettingsKeyRejectedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.key-rejected",
            size: CGSize(width: 690, height: 750),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let key = StoredKey()
            return ShotStage(
                importWindow(
                    config: importConfig(
                        discogs: .notConfigured,
                        status: .rejected
                    ),
                    discogs: Discogs(
                        revalidateDiscogsToken: {},
                        getDiscogsToken: { "3f9c0d1e7a2b45c8" }
                    )
                ),
                isDrawn: key.isAtRest(in:)
            )
        }
    }

    /// Import settings with a key saved that Discogs has not confirmed.
    static var importSettingsKeyUnvalidatedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.key-unvalidated",
            size: CGSize(width: 690, height: 720),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            importStage(
                config: importConfig(discogs: .on, status: .unvalidated)
            )
        }
    }

    /// Import settings with a saved key that this Mac's keychain does not
    /// give back.
    static var importSettingsKeyUnreadableScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.unreadable",
            size: CGSize(width: 690, height: 790),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                importWindow(
                    config: importConfig(discogs: .on, status: .unvalidated),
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
                        size: CGSize(width: 690, height: 790)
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

    /// The library of the Import boards, which has the mirrors, with
    /// discogs.com as `discogs` and its key as `status`.
    static func importConfig(
        discogs: BridgeSourceAvailability,
        status: BridgeDiscogsTokenStatus,
        importWhenIdentified: Bool = false
    ) -> ConfigStore {
        PreviewData.makeConfigStore(
            libraryFullWidth: false,
            discogs: discogs,
            discogsTokenStatus: status,
            mirrors: true,
            importWhenIdentified: importWhenIdentified,
            storage: PreviewData.previewStorage
        )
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
            page: MacSettingsImport()
                .environment(config)
                .environment(discogs)
                .environment(Importer.stub())
                .environment(UiStore())
        )
    }

    /// Import settings while Discogs checks a key just typed: no key is
    /// stored yet, the field has the key, and the check never answers.
    static var importSettingsCheckingKeyScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.checking-key",
            size: CGSize(width: 690, height: 730),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let key = TypedKey("3f9c0d1e7a2b45c8")
            return ShotStage(
                SettingsWindowShot(
                    on: .import,
                    page: MacSettingsImport()
                        .environment(
                            importConfig(
                                discogs: .notConfigured,
                                status: .notConfigured
                            )
                        )
                        .environment(
                            Discogs(
                                revalidateDiscogsToken: {
                                    try await Task.sleep(for: .seconds(86_400))
                                },
                                getDiscogsToken: { nil }
                            )
                        )
                        .environment(Importer.stub())
                        .environment(UiStore())
                ),
                isDrawn: key.isTyped(in:)
            )
        }
    }
}

/// A key a shot types into the field that takes the keyboard by itself.
@MainActor
private final class TypedKey {
    private let key: String
    private var typed = false

    init(_ key: String) {
        self.key = key
    }

    /// Types the key once the field of `host` has the keyboard, as a person
    /// would, and then leaves the field, as the board draws it; true once
    /// that is done.
    func isTyped(in host: NSView) -> Bool {
        if typed { return true }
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
