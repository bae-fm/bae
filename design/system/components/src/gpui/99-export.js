  // ---- Windows and Linux ----
  // The Windows and Linux app's components: the Mac app's, made for this platform (MAC in mac/10-controls.js says how the two differ).
  var GPUI = { glyphs: 'gpui', localDevice: 'This computer', addedPicture: 'From this computer', appIcon: 'linux', alertIconSize: 52, sheetClass: 'bae-g-scrim-sheet', face: 'bae-g', windowControls: 'buttons', passwordAutoFill: false, middleCutStart: 2 / 3, qrCodes: GPUI_QR };
  Object.assign(GPUI, {
    revealFolder: 'Show in file manager',
    deviceName: 'this computer',
    cameraDenied: 'Camera access is off. Give your user account access to the camera.',
    cameraUnavailable: 'No camera available.',
    cameraNoMediaFoundation: 'The camera needs Windows’ Media Feature Pack. Add it in Windows Settings under Optional features.',
    cameraStartingSpinner: true,
    selectedPaneChip: 'solid',
    // A popover is drawn over the window inside it, so it is a dialog of that window.
    popoverRole: 'dialog',
    // A folder in the folder picker is a button, and on OneDrive its chevron is a second one, since GPUI gives a button no further actions.
    pickerFoldersAreButtons: true,
    syncSetupNotices: {
      key: { title: 'Key rejected', subtitle: 'Check the access key ID and secret access key.' },
      denied: { title: 'Access denied', subtitle: 'Give this key read and write access to this S3 storage, or use another key.' },
      notEmpty: { title: 'Folder occupied', subtitle: 'Choose an empty folder or make a new one.' }
    },
    unreadableLibraryRemove: { kind: 'borderless', destructive: true },
    keptPictureAddLabel: '+ Add',
    // The picked row of a catalog's matches reads as selected.
    catalogMatchSelected: true,
    otherNameRemove: { kind: 'borderless', destructive: true },
    inviteOwnKeyNote: 'To remove them later, make a new key for yourself and enter it on each of your devices.',
    // GPUI names each of the invite form's two radio groups, which AppKit's group does not.
    inviteChoicesNamed: true
  });
  [desktopControls, desktopCodes, desktopLibrary, desktopPersonPages, desktopPersonEdit, desktopPersonPictures, desktopSearchQueue, desktopStorageSync, desktopStorageManager, desktopRestoreCode, desktopWelcomeSync, desktopImport, desktopAlbumActions, desktopRatingsLists].forEach(function (make) { desktopParts(GPUI, make(GPUI)); });
  desktopParts(GPUI, desktopLibrarySetup(GPUI));
  desktopParts(GPUI, desktopReleaseEditing(GPUI));
  GPUI.MenuBar = GpuiMenuBar;
  var GpuiAlert = GPUI.Alert, GpuiSheet = GPUI.Sheet, GpuiSheetFooter = GPUI.SheetFooter, GpuiModalHeader = GPUI.ModalHeader;
  var GpuiPopover = GPUI.Popover, GpuiPopUpButton = GPUI.PopUpButton, GpuiSavePanelFormat = GPUI.SavePanelFormat;
  var GpuiSection = GPUI.Section, GpuiBox = GPUI.Box, GpuiNote = GPUI.Note, GpuiDivider = GPUI.Divider;
  var GpuiCopyText = GPUI.CopyText, GpuiFactsGrid = GPUI.FactsGrid, GpuiDisclosure = GPUI.Disclosure;
  var GpuiTextField = GPUI.TextField, GpuiPortField = GPUI.PortField, GpuiPinField = GPUI.PinField, GpuiFormField = GPUI.FormField, GpuiToken = GPUI.Token, GpuiErrorLine = GPUI.ErrorLine;
  var GpuiBackButton = GPUI.BackButton, GpuiItem = GPUI.Item, GpuiButton = GPUI.Button, GpuiSegmentedControl = GPUI.SegmentedControl, GpuiSpinner = GPUI.Spinner, GpuiMenu = GPUI.Menu;
  var GpuiMenuItem = GPUI.MenuItem, GpuiSeekBar = GPUI.SeekBar, GpuiIconButton = GPUI.IconButton, GpuiMoreMenu = GPUI.MoreMenu, GpuiPlayPause = GPUI.PlayPause, GpuiTransport = GPUI.Transport;
  var GpuiVolumeSlider = GPUI.VolumeSlider, GpuiNowPlayingBar = GPUI.NowPlayingBar, GpuiSectionTabs = GPUI.SectionTabs, GpuiActivityButton = GPUI.ActivityButton, GpuiAvatarButton = GPUI.AvatarButton, GpuiTitleBar = GPUI.TitleBar;
  var GpuiMainWindow = GPUI.MainWindow, GpuiLibraryHeading = GPUI.LibraryHeading, GpuiAlbumGrid = GPUI.AlbumGrid, GpuiAlbumTile = GPUI.AlbumTile, GpuiTrackLead = GPUI.TrackLead, GpuiTrackRow = GPUI.TrackRow;
  var GpuiEyebrow = GPUI.Eyebrow, GpuiCloseButton = GPUI.CloseButton, GpuiReleasePicker = GPUI.ReleasePicker, GpuiAlbumHeader = GPUI.AlbumHeader, GpuiHelpTag = GPUI.HelpTag, GpuiAlbumPanel = GPUI.AlbumPanel;
  var GpuiTrackColumns = GPUI.TrackColumns, GpuiSortPill = GPUI.SortPill, GpuiSortCriteria = GPUI.SortCriteria, GpuiCheckbox = GPUI.Checkbox, GpuiArtistGroupHeading = GPUI.ArtistGroupHeading, GpuiSidePause = GPUI.SidePause;
  var GpuiActivity = GPUI.Activity, GpuiTransferLine = GPUI.TransferLine, GpuiSearchCard = GPUI.SearchCard;
  var GpuiLibraryRow = GPUI.LibraryRow, GpuiTrackCredits = GPUI.TrackCredits;
  var GpuiPictureSections = GPUI.PictureSections, GpuiPictureViewer = GPUI.PictureViewer;
  var GpuiContentUnavailable = GPUI.ContentUnavailable, GpuiNotice = GPUI.Notice, GpuiSearchField = GPUI.SearchField, GpuiPersonTag = GPUI.PersonTag;
  var GpuiSwitch = GPUI.Switch, GpuiRadio = GPUI.Radio, GpuiPictureChoice = GPUI.PictureChoice, GpuiStepper = GPUI.Stepper, GpuiAccentPicker = GPUI.AccentPicker;
  var GpuiProgress = GPUI.Progress, GpuiProgressLine = GPUI.ProgressLine, GpuiPlaceholderLine = GPUI.PlaceholderLine, GpuiErrorDetails = GPUI.ErrorDetails;
  var GpuiStorageWindow = GPUI.StorageWindow, GpuiStorageToolbar = GPUI.StorageToolbar, GpuiTable = GPUI.Table;
  var GpuiReleaseCell = GPUI.ReleaseCell, GpuiStorageCell = GPUI.StorageCell, GpuiStorageChip = GPUI.StorageChip;
  var GpuiStorageFooter = GPUI.StorageFooter, GpuiTransferQueueRate = GPUI.TransferQueueRate;
  var GpuiTransferSummary = GPUI.TransferSummary, GpuiTransferReadout = GPUI.TransferReadout;
  var GpuiFileRow = GPUI.FileRow, GpuiFileDetails = GPUI.FileDetails, GpuiFailedTransferRow = GPUI.FailedTransferRow, GpuiOutputRow = GPUI.OutputRow, GpuiOriginalNotice = GPUI.OriginalNotice, GpuiProgressRing = GPUI.ProgressRing;
  var GpuiSettingsWindow = GPUI.SettingsWindow, GpuiSettingsSidebar = GPUI.SettingsSidebar, GpuiPageHeading = GPUI.PageHeading;
  var GpuiNested = GPUI.Nested, GpuiFieldRow = GPUI.FieldRow, GpuiFileNameField = GPUI.FileNameField;
  var GpuiWelcomeWindow = GPUI.WelcomeWindow, GpuiWelcomeHome = GPUI.WelcomeHome, GpuiWelcomeLibraryList = GPUI.WelcomeLibraryList;
  var GpuiWelcomeActions = GPUI.WelcomeActions, GpuiQRScanner = GPUI.QRScanner;
  var GpuiCloudHome = GPUI.CloudHome, GpuiKeptHere = GPUI.KeptHere, GpuiKeptOn = GPUI.KeptOn, GpuiS3Form = GPUI.S3Form, GpuiFolderPicker = GPUI.FolderPicker;
  var GpuiInviteFields = GPUI.InviteFields, GpuiSyncStatus = GPUI.SyncStatus, GpuiStorageUsage = GPUI.StorageUsage, GpuiUsageKey = GPUI.UsageKey;
  var GpuiBrowseSplit = GPUI.BrowseSplit, GpuiLibraryPage = GPUI.LibraryPage;
  var GpuiArtistAlbumGrid = GPUI.ArtistAlbumGrid, GpuiArtistAlbumTile = GPUI.ArtistAlbumTile;
  var GpuiListHeading = GPUI.ListHeading, GpuiWorkDetail = GPUI.WorkDetail, GpuiPersonPage = GPUI.PersonPage;
  var GpuiEditForm = GPUI.EditForm, GpuiEditSection = GPUI.EditSection, GpuiSourceField = GPUI.SourceField;
  var GpuiKeptPictures = GPUI.KeptPictures, GpuiOtherNames = GPUI.OtherNames, GpuiLinkedRecords = GPUI.LinkedRecords, GpuiCatalogMatches = GPUI.CatalogMatches;
  var GpuiAlbumArtistField = GPUI.AlbumArtistField, GpuiAlbumPicker = GPUI.AlbumPicker, GpuiAnswerAction = GPUI.AnswerAction;
  var GpuiFindOnline = GPUI.FindOnline, GpuiFormHeading = GPUI.FormHeading, GpuiIdentifierBand = GPUI.IdentifierBand;
  var GpuiIdentifierChip = GPUI.IdentifierChip, GpuiIdentifyBar = GPUI.IdentifyBar, GpuiImportDestination = GPUI.ImportDestination;
  var GpuiImportFolderLine = GPUI.ImportFolderLine, GpuiImportImages = GPUI.ImportImages, GpuiImportQueuedLine = GPUI.ImportQueuedLine;
  var GpuiImportReleaseSummary = GPUI.ImportReleaseSummary, GpuiImportSheetCaption = GPUI.ImportSheetCaption, GpuiImportTable = GPUI.ImportTable;
  var GpuiImportTrackRow = GPUI.ImportTrackRow, GpuiInlineField = GPUI.InlineField, GpuiInvalidCandidateCard = GPUI.InvalidCandidateCard;
  var GpuiNarrowedOut = GPUI.NarrowedOut, GpuiPeoplePicker = GPUI.PeoplePicker, GpuiPressingNote = GPUI.PressingNote;
  var GpuiPressingRow = GPUI.PressingRow, GpuiPressingTable = GPUI.PressingTable, GpuiReleaseCard = GPUI.ReleaseCard;
  var GpuiReleaseEditor = GPUI.ReleaseEditor, GpuiReleaseFields = GPUI.ReleaseFields, GpuiReleaseFileRow = GPUI.ReleaseFileRow;
  var GpuiReleaseFiles = GPUI.ReleaseFiles, GpuiReleaseGroup = GPUI.ReleaseGroup, GpuiReleaseIdentity = GPUI.ReleaseIdentity;
  var GpuiSearchSourceLine = GPUI.SearchSourceLine, GpuiSourcedValue = GPUI.SourcedValue;
  window.Bae = Object.assign(window.Bae || {}, {
    GpuiSettingsWindow: GpuiSettingsWindow, GpuiSettingsSidebar: GpuiSettingsSidebar, GpuiPageHeading: GpuiPageHeading,
    GpuiNested: GpuiNested, GpuiFieldRow: GpuiFieldRow, GpuiFileNameField: GpuiFileNameField,
    GpuiWelcomeWindow: GpuiWelcomeWindow, GpuiWelcomeHome: GpuiWelcomeHome, GpuiWelcomeLibraryList: GpuiWelcomeLibraryList,
    GpuiWelcomeActions: GpuiWelcomeActions, GpuiQRScanner: GpuiQRScanner,
    GpuiCloudHome: GpuiCloudHome, GpuiKeptHere: GpuiKeptHere, GpuiKeptOn: GpuiKeptOn, GpuiS3Form: GpuiS3Form, GpuiFolderPicker: GpuiFolderPicker,
    GpuiInviteFields: GpuiInviteFields, GpuiSyncStatus: GpuiSyncStatus, GpuiStorageUsage: GpuiStorageUsage, GpuiUsageKey: GpuiUsageKey,
    GpuiAlert: GpuiAlert, GpuiSheet: GpuiSheet, GpuiSheetFooter: GpuiSheetFooter, GpuiModalHeader: GpuiModalHeader,
    GpuiPopover: GpuiPopover, GpuiPopUpButton: GpuiPopUpButton, GpuiSavePanelFormat: GpuiSavePanelFormat,
    GpuiSection: GpuiSection, GpuiBox: GpuiBox, GpuiNote: GpuiNote, GpuiDivider: GpuiDivider,
    GpuiCopyText: GpuiCopyText, GpuiFactsGrid: GpuiFactsGrid, GpuiDisclosure: GpuiDisclosure,
    GpuiTextField: GpuiTextField, GpuiPortField: GpuiPortField, GpuiPinField: GpuiPinField, GpuiFormField: GpuiFormField, GpuiToken: GpuiToken, GpuiErrorLine: GpuiErrorLine,
    GpuiBackButton: GpuiBackButton, GpuiItem: GpuiItem, GpuiButton: GpuiButton, GpuiSegmentedControl: GpuiSegmentedControl, GpuiSpinner: GpuiSpinner, GpuiMenu: GpuiMenu,
    GpuiSidePane: GPUI.SidePane, GpuiSidePaneHeader: GPUI.SidePaneHeader, GpuiQueueSection: GPUI.QueueSection, GpuiQueuePlaceholderRow: GPUI.QueuePlaceholderRow,
    GpuiPlaylistHeader: GPUI.PlaylistHeader, GpuiPlaylistPage: GPUI.PlaylistPage, GpuiCastRow: GPUI.CastRow, GpuiCastPopover: GPUI.CastPopover,
    GpuiMenuBar: GpuiMenuBar, GpuiMenuItem: GpuiMenuItem, GpuiSeekBar: GpuiSeekBar, GpuiIconButton: GpuiIconButton, GpuiMoreMenu: GpuiMoreMenu, GpuiPlayPause: GpuiPlayPause, GpuiTransport: GpuiTransport,
    GpuiVolumeSlider: GpuiVolumeSlider, GpuiNowPlayingBar: GpuiNowPlayingBar, GpuiSectionTabs: GpuiSectionTabs, GpuiActivityButton: GpuiActivityButton, GpuiAvatarButton: GpuiAvatarButton, GpuiTitleBar: GpuiTitleBar,
    GpuiMainWindow: GpuiMainWindow, GpuiLibraryHeading: GpuiLibraryHeading, GpuiAlbumGrid: GpuiAlbumGrid, GpuiAlbumTile: GpuiAlbumTile, GpuiTrackLead: GpuiTrackLead, GpuiTrackRow: GpuiTrackRow,
    GpuiEyebrow: GpuiEyebrow, GpuiCloseButton: GpuiCloseButton, GpuiReleasePicker: GpuiReleasePicker, GpuiAlbumHeader: GpuiAlbumHeader, GpuiHelpTag: GpuiHelpTag, GpuiAlbumPanel: GpuiAlbumPanel,
    GpuiTrackColumns: GpuiTrackColumns, GpuiSortPill: GpuiSortPill, GpuiSortCriteria: GpuiSortCriteria, GpuiCheckbox: GpuiCheckbox, GpuiArtistGroupHeading: GpuiArtistGroupHeading, GpuiSidePause: GpuiSidePause,
    GpuiActivity: GpuiActivity, GpuiTransferLine: GpuiTransferLine, GpuiSearchCard: GpuiSearchCard,
    GpuiLibraryRow: GpuiLibraryRow, GpuiTrackCredits: GpuiTrackCredits,
    GpuiBrowseSplit: GpuiBrowseSplit, GpuiLibraryPage: GpuiLibraryPage,
    GpuiArtistAlbumGrid: GpuiArtistAlbumGrid, GpuiArtistAlbumTile: GpuiArtistAlbumTile,
    GpuiListHeading: GpuiListHeading, GpuiWorkDetail: GpuiWorkDetail, GpuiPersonPage: GpuiPersonPage,
    GpuiEditForm: GpuiEditForm, GpuiEditSection: GpuiEditSection, GpuiSourceField: GpuiSourceField,
    GpuiKeptPictures: GpuiKeptPictures, GpuiOtherNames: GpuiOtherNames, GpuiLinkedRecords: GpuiLinkedRecords, GpuiCatalogMatches: GpuiCatalogMatches,
    GpuiPictureSections: GpuiPictureSections, GpuiPictureViewer: GpuiPictureViewer,
    GpuiContentUnavailable: GpuiContentUnavailable, GpuiNotice: GpuiNotice, GpuiSearchField: GpuiSearchField, GpuiPersonTag: GpuiPersonTag,
    GpuiSwitch: GpuiSwitch, GpuiRadio: GpuiRadio, GpuiPictureChoice: GpuiPictureChoice, GpuiStepper: GpuiStepper, GpuiAccentPicker: GpuiAccentPicker,
    GpuiReleaseDetails: GPUI.ReleaseDetails, GpuiReleaseFileTable: GPUI.ReleaseFileTable,
    GpuiStorageBand: GPUI.StorageBand, GpuiStorageState: GPUI.StorageState,
    GpuiCoverGallery: GPUI.CoverGallery, GpuiCoverTile: GPUI.CoverTile, GpuiCoverPreview: GPUI.CoverPreview,
    GpuiRow: GPUI.Row, GpuiSiteLinks: GPUI.SiteLinks, GpuiDiscogsDataNotice: GPUI.DiscogsDataNotice,
    GpuiRecordLinks: GPUI.RecordLinks, GpuiSearchSection: GPUI.SearchSection, GpuiQueueInsertLine: GPUI.QueueInsertLine,
    GpuiAlbumSketch: GPUI.AlbumSketch, GpuiStep: GPUI.Step, GpuiStepActions: GPUI.StepActions,
    GpuiScanCode: GPUI.ScanCode, GpuiMatchCode: GPUI.MatchCode, GpuiRestoreCode: GPUI.RestoreCode,
    GpuiThumbnailStrip: GPUI.ThumbnailStrip, GpuiLightbox: GPUI.Lightbox, GpuiLightboxCaption: GPUI.LightboxCaption,
    GpuiPickList: GPUI.PickList, GpuiS3KeyFields: GPUI.S3KeyFields,
    GpuiStorageWindow: GpuiStorageWindow, GpuiStorageToolbar: GpuiStorageToolbar, GpuiTable: GpuiTable,
    GpuiReleaseCell: GpuiReleaseCell, GpuiStorageCell: GpuiStorageCell, GpuiStorageChip: GpuiStorageChip,
    GpuiStorageFooter: GpuiStorageFooter, GpuiTransferQueueRate: GpuiTransferQueueRate,
    GpuiTransferSummary: GpuiTransferSummary, GpuiTransferReadout: GpuiTransferReadout,
    GpuiFileRow: GpuiFileRow, GpuiFileDetails: GpuiFileDetails, GpuiFailedTransferRow: GpuiFailedTransferRow, GpuiOutputRow: GpuiOutputRow, GpuiOriginalNotice: GpuiOriginalNotice,
    GpuiAlbumArtistField: GpuiAlbumArtistField, GpuiAlbumPicker: GpuiAlbumPicker, GpuiAnswerAction: GpuiAnswerAction,
    GpuiFindOnline: GpuiFindOnline, GpuiFormHeading: GpuiFormHeading, GpuiIdentifierBand: GpuiIdentifierBand,
    GpuiIdentifierChip: GpuiIdentifierChip, GpuiIdentifyBar: GpuiIdentifyBar, GpuiImportDestination: GpuiImportDestination,
    GpuiImportTabs: GPUI.ImportTabs, GpuiImportFilterRow: GPUI.ImportFilterRow, GpuiImportSidebar: GPUI.ImportSidebar,
    GpuiImportEmptyState: GPUI.ImportEmptyState, GpuiImportWindow: GPUI.ImportWindow, GpuiImportGroupHeader: GPUI.ImportGroupHeader,
    GpuiImportRow: GPUI.ImportRow, GpuiBulkActionRow: GPUI.BulkActionRow, GpuiImportBulk: GPUI.ImportBulk,
    GpuiImportFolderLine: GpuiImportFolderLine, GpuiImportImages: GpuiImportImages, GpuiImportQueuedLine: GpuiImportQueuedLine,
    GpuiImportReleaseSummary: GpuiImportReleaseSummary, GpuiImportSheetCaption: GpuiImportSheetCaption, GpuiImportTable: GpuiImportTable,
    GpuiImportTrackRow: GpuiImportTrackRow, GpuiInlineField: GpuiInlineField, GpuiInvalidCandidateCard: GpuiInvalidCandidateCard,
    GpuiNarrowedOut: GpuiNarrowedOut, GpuiPeoplePicker: GpuiPeoplePicker, GpuiPressingNote: GpuiPressingNote,
    GpuiPressingRow: GpuiPressingRow, GpuiPressingTable: GpuiPressingTable, GpuiReleaseCard: GpuiReleaseCard,
    GpuiReleaseEditor: GpuiReleaseEditor, GpuiReleaseFields: GpuiReleaseFields, GpuiReleaseFileRow: GpuiReleaseFileRow,
    GpuiReleaseFiles: GpuiReleaseFiles, GpuiReleaseGroup: GpuiReleaseGroup, GpuiReleaseIdentity: GpuiReleaseIdentity,
    GpuiSearchSourceLine: GpuiSearchSourceLine, GpuiSourcedValue: GpuiSourcedValue,
    GpuiProgressRing: GpuiProgressRing,
    GpuiProgress: GpuiProgress, GpuiProgressLine: GpuiProgressLine, GpuiPlaceholderLine: GpuiPlaceholderLine, GpuiErrorDetails: GpuiErrorDetails
  });

  // The empty frame behind sheets and alerts shows the window buttons without the library toolbar.
  window.Bae.previewWindow = GPUI.Window;

  // Shared desktop previews keep one set of row names. The shot renderer
  // sets the body class when it requests the Windows and Linux form.
  window.Bae.previewDesktop = function (rows) {
    function DesktopPreview() {
      var gpuiShot = document.body.classList.contains(GPUI.face);
      var [gpui, setGpui] = React.useState(gpuiShot || location.hash === '#gpui');
      return h(React.Fragment, null,
        gpuiShot ? null : h('label', { style: { alignSelf: 'flex-start', display: 'flex', gap: 'var(--space-line)', alignItems: 'center' } },
          h('input', { type: 'checkbox', checked: gpui, onChange: function (event) { setGpui(event.target.checked); } }), 'Windows and Linux'),
        h('div', { className: gpui ? GPUI.face : undefined, style: { display: 'contents' } }, rows(gpui)));
    }
    ReactDOM.createRoot(document.getElementById('root')).render(h(DesktopPreview));
  };
