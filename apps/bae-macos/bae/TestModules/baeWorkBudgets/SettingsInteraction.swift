/// What the person does in Settings.
enum SettingsInteraction: Hashable, Sendable {
    /// Click Appearance to see the theme, tone, accent and Detail choices.
    case openAppearanceSettings
    /// Click Playback to see playback preferences and Play on other devices.
    case openPlaybackSettings
    /// Click Transfers to see the pause switches and concurrency limits.
    case openTransfersSettings
    /// Click Import to see the catalog and automatic import settings.
    case openImportSettings
    /// Click Save as to see formats, names and extras.
    case openSaveAsSettings
    /// Click Subsonic to see the server settings and sign-in fields.
    case openSubsonicSettings
    /// Click Automation to see the MCP server settings.
    case openAutomationSettings
    /// Click About to see the version and update button.
    case openAboutSettings
    /// Choose a theme in the Appearance pane.
    case changeSettingsTheme
    /// Choose a theme in the Appearance pane with the library's window open.
    case changeSettingsThemeBesideTheLibrary
    /// Choose a tone in the Appearance pane.
    case changeSettingsTone
    /// Click a swatch to choose an accent.
    case changeSettingsAccent
    /// Click a Detail choice when core refuses the write.
    case refuseAlbumDetail
    /// Turn on pausing between sides and discs.
    case toggleSettingsSidePause
    /// Choose when a pause between sides resumes.
    case changeSettingsSideCountdown
    /// Turn on restoration of playback on launch.
    case toggleSettingsRestorePlayback
    /// Click a Loudness choice in Playback.
    case changeSettingsLoudness
    /// Click a Loudness choice whose write core refuses, which opens an alert.
    case refuseSettingsLoudness
    /// Click a Loudness choice, and another before core answers the first,
    /// which it refuses.
    case replaceSettingsLoudness
    /// Turn on Play on other devices.
    case enableSettingsCast
    /// Turn off Play on other devices while no receiver plays.
    case disableSettingsCast
    /// Choose the conversion format a receiver gets.
    case changeSettingsCastFormat
    /// Click Pause uploads to pause the upload queue.
    case toggleSettingsUploads
    /// Click Pause downloads to pause the download queue.
    case toggleSettingsDownloads
    /// Choose how many files upload at once.
    case changeSettingsUploadLimit
    /// Choose how many files download at once.
    case changeSettingsDownloadLimit
    /// Turn off automatic identification in Import.
    case toggleSettingsIdentify
    /// Turn off MusicBrainz in Import.
    case toggleSettingsMusicBrainz
    /// Turn off Discogs when it has no saved key.
    case toggleSettingsDiscogs
    /// Turn off Discogs when it has a saved key.
    case askToDisableSettingsDiscogs
    /// Cancel on the question about turning Discogs off.
    case cancelDisableSettingsDiscogs
    /// Turn off embedding cover art in saved tracks.
    case toggleSettingsEmbedCover
    /// Turn off saving a cover image beside a release.
    case toggleSettingsCoverFile
    /// Turn off saving ReplayGain tags.
    case toggleSettingsLoudnessTags
    /// Turn on Subsonic without credentials.
    case toggleSettingsSubsonic
    /// Choose the networks Subsonic serves.
    case changeSettingsSubsonicNetwork
    /// Turn the MCP server on or off.
    case toggleSettingsMcp
    /// Turn the MCP server on, then off before the first save returns.
    case toggleSettingsMcpWhileSaving
    /// Save a valid key in the Discogs section.
    case saveSettingsDiscogsKey
    /// Submit the Subsonic port.
    case changeSettingsSubsonicPort
    /// Leave the Subsonic port field.
    case leaveSettingsSubsonicPort
    /// Pause in typing the Subsonic port.
    case pauseInSettingsSubsonicPort
    /// Submit the Subsonic username.
    case changeSettingsSubsonicName
    /// Leave the Subsonic username field after editing it.
    case leaveSettingsSubsonicName
    /// Submit the Subsonic password.
    case changeSettingsSubsonicPassword
    /// Submit the MCP port.
    case changeSettingsMcpPort
    /// Click a receiver to play on it.
    case playOnSettingsReceiver
    /// Click a receiver whose owner decides whether to accept the cast.
    case playOnReceiverWhileItsOwnerDecides
    /// Choose Disconnect in the playing receiver’s menu.
    case disconnectSettingsReceiver
    /// Choose Details in a receiver’s menu.
    case showSettingsReceiverDetails
    /// Turn off Play on other devices while a receiver plays.
    case askToDisableSettingsCast
    /// Confirm turning off Play on other devices.
    case confirmDisableSettingsCast
    /// Add a value to the file name pattern.
    case addSettingsFilenameValue
    /// Add a value to the folder name pattern.
    case addSettingsFolderValue
    /// Type text into the file name pattern.
    case typeSettingsFilename
    /// Confirm turning off Discogs and clearing the stored key.
    case confirmDisableSettingsDiscogs
    /// Ask Discogs to check an unvalidated key again.
    case checkSettingsDiscogsKey
    /// Ask Discogs to check the key while bae still reads the stored one.
    case checkSettingsDiscogsKeyWhileReading
    /// Save a key that Discogs rejects.
    case rejectSettingsDiscogsKey
    /// Save a key, turn Discogs off while core answers, then the refusal.
    case turnOffDiscogsWhileSavingKey
    /// Click Copy beside a running Subsonic server’s address.
    case copySettingsSubsonicAddress
    /// Turn on the MCP server when its settings write is refused.
    case refuseSettingsMcp
    /// Click Copy token when the pasteboard refuses the token.
    case refuseSettingsTokenCopy
    /// Drag a catalog's source onto its other source in Import.
    case dragSettingsSource
    /// Press an arrow key on a source's grip in Import.
    case pressSettingsSourceArrowKey
    /// Move a source by its grip's accessibility action in Import.
    case moveSettingsSourceByAction
    /// Press an arrow key on a source's grip when core refuses the order.
    case refuseSettingsSourceOrder
    /// Click the switch of the last source that can be asked.
    case pressLastSettingsSource
    /// Turn off discogs.com when it has no saved key.
    case turnOffSettingsSource
    /// Turn discogs.com on, which shows its key field.
    case turnOnSettingsSource
    /// A click on a link under a catalog's sources opens the link's page.
    case openSettingsSourceLink
    /// Details beside a server that did not start says why in an alert.
    case openSettingsServerFailureDetails
    /// Copy token in Settings' Automation pane copies the MCP token.
    case copySettingsMcpToken
    /// A click on Available on in Settings' Subsonic pane opens its menu.
    case openSettingsSubsonicNetworkMenu
    /// Tab out of the emptied Subsonic password field.
    case leaveSettingsSubsonicEmptiedPassword
    /// Down in Settings' list of panes opens the next pane.
    case chooseSettingsPaneByArrowKey
    /// A click on Check for updates… in Settings' About pane.
    case checkSettingsForUpdates
    /// Type text into the folder name pattern.
    case typeSettingsFolderName
    /// Press Delete with the whole file name pattern selected.
    case clearSettingsFilename
    /// Press Delete after a file name value.
    case deleteSettingsFilenameValue
    /// Press Forward Delete before a file name value.
    case forwardDeleteSettingsFilenameValue
    /// Delete a file name value, then Undo once that write returns.
    case undoSettingsFilename
    /// Show in Finder in Settings' Library pane, when Finder shows no
    /// folder, opens an alert.
    case showLibraryFolderRefused
    /// Clear cache in Storage settings removes the cached files.
    case clearStorageCache
    /// Choosing a size in Storage settings' Keep up to sets the cache limit.
    case chooseStorageCacheLimit
    /// The Ask before unpinning switch saves the choice.
    case toggleAskBeforeUnpinning
    /// Retry under a failed storage measurement reads it again.
    case retryStorageRead
    /// Retry under a failed read of the MCP server's status reads it again.
    case retryMcpStatusRead
}
