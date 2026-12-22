import BaeKitViews

/// What the person starts and then leaves, or follows with another action,
/// while core still works on it.
enum LeavingInteraction: Hashable, Sendable {
    /// Pin, then the album's page closes, then the pin fails.
    case closeAlbumPageWhilePinning
    /// A track's Save as…, then the album's page closes, then the save fails.
    case closeAlbumPageWhileSavingTrack
    /// Save on the Discogs key, then another Settings pane, then Discogs
    /// turns the key down.
    case leaveImportPaneWhileSavingKey
    /// The MCP switch, then another Settings pane, then the save fails.
    case leaveAutomationPaneWhileSaving
    /// The MCP switch while Rotate token's write runs.
    case switchMcpWhileRotatingToken
    /// A format's new name, then Done, then core refuses the name.
    case closeSaveFormatWhileRenaming
}

extension WorkBudgets {
    static let leaveImportPaneWhileSavingKeyExceptions = exceptions(
        of: .leaving(.leaveImportPaneWhileSavingKey),
        [
            (
                "The click on Appearance opens that pane, whose accent and Detail pickers run again once their swatches and sketches report where they are, which places the radio buttons that assistive technology reads.",
                [
                    "MacAccentPicker": [.body: 2],
                    "MacPictureChoice": [.body: 2],
                ]
            )
        ]
    )

    static let leaveAutomationPaneWhileSavingExceptions = exceptions(
        of: .leaving(.leaveAutomationPaneWhileSaving),
        [
            (
                "The switch draws its new value, and the click on Appearance opens that pane, whose accent and Detail pickers run again once their swatches and sketches report where they are, which places the radio buttons that assistive technology reads.",
                [
                    "MacAccentPicker": [.body: 2],
                    "MacPictureChoice": [.body: 2],
                    "MacSwitch": [.body: 2],
                ]
            )
        ]
    )

    static let switchMcpWhileRotatingTokenExceptions = exceptions(
        of: .leaving(.switchMcpWhileRotatingToken),
        [
            (
                "The pane redraws as Rotate token turns its buttons off, as the switch draws its new value, as the token's write ends with the line that says so, and as the save ends and its status read starts and answers.",
                [
                    "AutomationSettingsContent": [.body: 5],
                    "MacBoxRows": [.body: 12],
                    // Repeats count 18 or 20.
                    "MacButton": [.body: 20],
                    "MacFieldRow": [.body: 5],
                    // Repeats count 10 or 11.
                    "MacRow": [.body: 11],
                    "MacSection": [.body: 10],
                    "MacSwitch": [.body: 5],
                    // Repeats count 5 or 6.
                    "McpStatusRow": [.body: 6],
                    "SettingsFormSection": [.body: 12],
                    "SettingsPane": [.body: 5],
                ]
            )
        ]
    )

    static let closeSaveFormatWhileRenamingExceptions = exceptions(
        of: .leaving(.closeSaveFormatWhileRenaming),
        [
            (
                "Typing the name and pressing Return redraws the editor as the name's write starts, and Done closes the sheet, which returns focus to the form's controls.",
                [
                    // Repeats count 1 or 2.
                    "BoxedField": [.body: 2],
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacSwitch": [.body: 12],
                    "MacTextField": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                    "SettingToggleRow": [.body: 12],
                ]
            )
        ]
    )

    static let leavingTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .leaving(.switchMcpWhileRotatingToken),
            turns: 3,
            reason:
                "the switch draws its new value, the token's write adds the line that says it was copied, and the save's status read answers"
        )
    ]
}
