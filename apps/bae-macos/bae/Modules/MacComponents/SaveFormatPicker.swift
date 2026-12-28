import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import Combine
import MacServices
import Observation
import os.log

private let logger = Logger.bae("SaveFormatPicker")

/// The Format pop-up of a save panel: the formats by name, then a separator
/// and Edit formats…, which hands off to `openFormats` and leaves the choice
/// where it was.
///
/// The pop-up draws one live read of core: the formats in menu order, with
/// the one the pop-up shows marked chosen, which is the format the person
/// selected while a format row holds it, else the format the last save used.
/// The picker holds only the selection, which it passes to the read: the
/// format the person picks, or the format added in Settings, which every open
/// panel selects when it hears the add. A selection whose row has not arrived
/// shows the last used format until it does. `onChange` hears the chosen
/// format each time the read answers. A read that fails shows through `host`,
/// and the pop-up draws the format it had chosen. Call `stop()` when the panel
/// closes.
///
/// Each item is keyed by its preset's id, never by its title: a format name
/// is unique in core, but `NSPopUpButton.addItems(withTitles:)` keeps one item
/// per title and the id is what a save needs.
@MainActor
public final class SaveFormatPicker: NSObject {
    /// What the pop-up asks of the window that shows it.
    public struct Host {
        /// Open the settings page that sets the save formats.
        let openFormats: @MainActor () -> Void
        /// Show why a read of the formats failed.
        let showError: @MainActor (any Error) -> Void

        public init(
            openFormats: @escaping @MainActor () -> Void,
            showError: @escaping @MainActor (any Error) -> Void
        ) {
            self.openFormats = openFormats
            self.showError = showError
        }
    }

    public let popup: NSPopUpButton

    private let host: Host
    private let onChange: @MainActor (SaveFormatChoice) -> Void
    private let choiceRead: SaveChoiceRead?
    private var choices: [SaveFormatChoice]
    private var chosenIndex: Int
    private var subscription: ScreenSubscription<PulledValues<SaveChoices>>?
    private var addedSubscription: AnyCancellable?

    /// The id of the format the panel saves with: the one it draws chosen.
    public var selectedPresetId: String { selectedChoice.presetId }

    /// The format the panel saves with, as the pop-up draws it.
    public var selectedChoice: SaveFormatChoice { choices[chosenIndex] }

    /// Starts with the last used format alone, as the saving read holds it, until the
    /// read answers with every format.
    public init(
        configStore: ConfigStore,
        outputs: Outputs,
        frame: NSRect,
        host: Host,
        onChange: @escaping @MainActor (SaveFormatChoice) -> Void
    ) {
        let last = configStore.lastSavePreset
        self.host = host
        self.onChange = onChange
        choices = SaveFormatChoice.choices(presets: [last])
        chosenIndex = 0
        choiceRead = Self.open(host) {
            try outputs.subscribeSaveChoice(last.id)
        }
        popup = NSPopUpButton(frame: frame, pullsDown: false)
        super.init()
        popup.target = self
        popup.action = #selector(popupChanged(_:))
        rebuildItems()
        follow(outputs)
    }

    /// Stop following core: the panel is closed.
    public func stop() {
        subscription = nil
        addedSubscription = nil
    }

    private static func open<Read>(
        _ host: Host,
        _ make: () throws -> Read
    ) -> Read? {
        do {
            return try make()
        }
        catch is CancellationError {
            return nil
        }
        catch {
            log(error)
            host.showError(error)
            return nil
        }
    }

    private func follow(_ outputs: Outputs) {
        if let choiceRead {
            subscription = ScreenSubscription(
                choiceRead.values,
                onValue: { [weak self] read in self?.draw(read) },
                onError: { [weak self] error in self?.failed(error) }
            )
        }
        // The add returns on any thread, so the event hops to the main queue.
        addedSubscription = outputs.addedSavePresets
            .receive(on: DispatchQueue.main)
            .sink { [weak self] id in
                MainActor.assumeIsolated { self?.select(id) }
            }
    }

    private static func log(_ error: any Error) {
        logger.error(
            "a save panel's read of the formats failed: \(String(reflecting: error))"
        )
    }

    private func failed(_ error: any Error) {
        Self.log(error)
        host.showError(error)
        // An item the person picked is not the format the panel saves with.
        drawChosen()
    }

    /// Ask the choice read for the format `presetId`.
    private func select(_ presetId: String) {
        do {
            try choiceRead?.select(presetId)
        }
        catch {
            failed(error)
        }
    }

    private func draw(_ read: SaveChoices) {
        choices = SaveFormatChoice.choices(presets: read.presets)
        chosenIndex = read.chosen
        rebuildItems()
        onChange(selectedChoice)
    }

    private func rebuildItems() {
        popup.removeAllItems()
        for choice in choices {
            let item = NSMenuItem(
                title: choice.title,
                action: nil,
                keyEquivalent: ""
            )
            item.representedObject = choice.presetId
            popup.menu?.addItem(item)
        }
        popup.menu?.addItem(.separator())
        let edit = NSMenuItem(
            title: String(localized: "Edit formats…"),
            action: nil,
            keyEquivalent: ""
        )
        popup.menu?.addItem(edit)
        drawChosen()
    }

    private func drawChosen() {
        popup.selectItem(at: chosenIndex)
    }

    @objc
    private func popupChanged(_ sender: NSPopUpButton) {
        guard let presetId = sender.selectedItem?.representedObject as? String
        else {
            // Edit formats…: the choice stays where it was.
            drawChosen()
            host.openFormats()
            return
        }
        select(presetId)
    }
}
