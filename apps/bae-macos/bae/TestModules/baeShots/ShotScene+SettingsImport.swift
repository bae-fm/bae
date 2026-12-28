import AppKit
import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// Import settings with no Discogs key and automatic import off.
    static var importSettingsScene: ShotScene {
        ShotScene(
            id: "mac.settings.import",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(importSettingsWindow())
        }
    }

    /// Import settings with each search's ⓘ popover open under it.
    static let importSettingsInfoScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.import.musicbrainz-info",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            infoStage(top: 150, trailing: 170) {
                MusicBrainzInfoText()
            }
        },
        ShotScene(
            id: "mac.settings.import.discogs-info",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            infoStage(top: 190, trailing: 196) {
                DiscogsInfoText()
            }
        },
    ]

    /// The Import pane as `mac.settings.import` draws it, under the popover
    /// an ⓘ opens with `text`, centred under its ⓘ.
    private static func infoStage(
        top: CGFloat,
        trailing: CGFloat,
        @ViewBuilder text: () -> some View
    ) -> ShotStage {
        ShotStage(
            OverWindow.popover(
                MacInfoTipPopover(content: text),
                top: top,
                trailing: trailing,
                arrowFromTrailing: 156,
                over: importSettingsWindow()
            )
        )
    }

    /// The Import pane with no Discogs key and automatic import off.
    private static func importSettingsWindow() -> some View {
        SettingsWindowShot(
            on: .import,
            page: MacSettingsImport()
                .environment(
                    PreviewData.makeConfigStore(
                        libraryFullWidth: false,
                        discogsUsable: false,
                        discogs: .off,
                        storage: PreviewData.previewStorage
                    )
                )
                .environment(Discogs.stub())
                .environment(Importer.stub())
                .environment(UiStore())
        )
    }

    /// Import settings with Discogs on, no key saved and automatic import off.
    static var importNoKeyScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.no-key",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                SettingsWindowShot(
                    on: .import,
                    page: MacSettingsImport()
                        .environment(
                            PreviewData.makeConfigStore(
                                libraryFullWidth: false,
                                discogsUsable: false,
                                storage: PreviewData.previewStorage
                            )
                        )
                        .environment(Discogs.stub())
                        .environment(Importer.stub())
                        .environment(UiStore())
                ),
                // The key field takes the keyboard as it shows.
                isDrawn: { host in host.window?.firstResponder is NSTextView }
            )
        }
    }

    /// Import settings with Discogs on and its key saved, so no key field
    /// shows, and importing when identified on.
    static var importDiscogsConnectedScene: ShotScene {
        ShotScene(
            id: "mac.settings.import.discogs-connected",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                SettingsWindowShot(
                    on: .import,
                    page: MacSettingsImport()
                        .environment(
                            PreviewData.makeConfigStore(
                                libraryFullWidth: false,
                                importWhenIdentified: true,
                                storage: PreviewData.previewStorage
                            )
                        )
                        .environment(Discogs.stub())
                        .environment(Importer.stub())
                        .environment(UiStore())
                )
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
                keySettingsWindow(
                    status: .rejected,
                    // A rejected key leaves Discogs on and not asked, so
                    // MusicBrainz can't be turned off.
                    availability: .notConfigured,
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
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                keySettingsWindow(
                    status: .unvalidated,
                    availability: .on,
                    discogs: Discogs.stub()
                )
            )
        }
    }

    /// The Import pane with Discogs on and its key in the state `status`.
    private static func keySettingsWindow(
        status: BridgeDiscogsTokenStatus,
        availability: BridgeSourceAvailability,
        discogs: Discogs
    ) -> some View {
        SettingsWindowShot(
            on: .import,
            page: MacSettingsImport()
                .environment(
                    PreviewData.makeConfigStore(
                        libraryFullWidth: false,
                        discogs: availability,
                        discogsTokenStatus: status,
                        storage: PreviewData.previewStorage
                    )
                )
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
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let key = TypedKey("3f9c0d1e7a2b45c8")
            return ShotStage(
                SettingsWindowShot(
                    on: .import,
                    page: MacSettingsImport()
                        .environment(
                            PreviewData.makeConfigStore(
                                libraryFullWidth: false,
                                discogsUsable: false,
                                storage: PreviewData.previewStorage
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
