  // ---- Windows and Linux ----
  // The Windows and Linux app's components: the Mac app's, made for this platform (MAC in mac/10-controls.js says how the two differ). The app has no queue panel yet.
  var GPUI = { glyphs: 'gpui', face: 'bae-g', windowControls: 'buttons', passwordAutoFill: false, QueuePanel: null };
  [desktopControls, desktopLibrary, desktopSearchQueue, desktopStorageSync, desktopImport, desktopRatingsLists].forEach(function (make) { desktopParts(GPUI, make(GPUI)); });
  var GpuiSection = GPUI.Section, GpuiBox = GPUI.Box, GpuiNote = GPUI.Note, GpuiDivider = GPUI.Divider;
  var GpuiCopyText = GPUI.CopyText, GpuiFactsGrid = GPUI.FactsGrid, GpuiDisclosure = GPUI.Disclosure;
  var GpuiTextField = GPUI.TextField, GpuiPortField = GPUI.PortField, GpuiPinField = GPUI.PinField, GpuiFormField = GPUI.FormField, GpuiToken = GPUI.Token, GpuiErrorLine = GPUI.ErrorLine;
  // The Windows and Linux preview names point to the shared drawings, with the desktop face and glyphs where those drawings use them.
  function gpuiMark(draw, variant) {
    return function (props) { return withFace(draw(Object.assign({}, props, variant)), GPUI.face); };
  }
  function GpuiAppIcon(props) { return AppIcon(Object.assign({ platform: 'windows' }, props)); }
  var GpuiArtwork = gpuiMark(Artwork), GpuiLogo = gpuiMark(Logo), GpuiPlaylistPicture = gpuiMark(PlaylistPicture);
  var GpuiAvatar = gpuiMark(Avatar, { set: GPUI.glyphs });
  var GpuiHeart = gpuiMark(Heart, { set: GPUI.glyphs });
  var GpuiMergePreview = gpuiMark(MergePreview, { platform: 'gpui' });
  var GpuiPictureTile = gpuiMark(PictureTile);
  var GpuiSiteMark = gpuiMark(SiteMark, { set: GPUI.glyphs });
  var GpuiStars = gpuiMark(Stars, { set: GPUI.glyphs });
  var GpuiStatusChip = gpuiMark(StatusChip);
  var GpuiStatusGlyph = gpuiMark(StatusGlyph, { set: GPUI.glyphs });
  var GpuiBackButton = GPUI.BackButton, GpuiItem = GPUI.Item, GpuiButton = GPUI.Button, GpuiSegmentedControl = GPUI.SegmentedControl, GpuiSpinner = GPUI.Spinner, GpuiMenu = GPUI.Menu;
  var GpuiMenuItem = GPUI.MenuItem, GpuiSeekBar = GPUI.SeekBar, GpuiIconButton = GPUI.IconButton, GpuiMoreMenu = GPUI.MoreMenu, GpuiPlayPause = GPUI.PlayPause, GpuiTransport = GPUI.Transport;
  var GpuiVolumeSlider = GPUI.VolumeSlider, GpuiNowPlayingBar = GPUI.NowPlayingBar, GpuiSectionTabs = GPUI.SectionTabs, GpuiActivityButton = GPUI.ActivityButton, GpuiAvatarButton = GPUI.AvatarButton, GpuiTitleBar = GPUI.TitleBar;
  var GpuiMainWindow = GPUI.MainWindow, GpuiLibraryHeading = GPUI.LibraryHeading, GpuiAlbumGrid = GPUI.AlbumGrid, GpuiAlbumTile = GPUI.AlbumTile, GpuiTrackLead = GPUI.TrackLead, GpuiTrackRow = GPUI.TrackRow;
  var GpuiEyebrow = GPUI.Eyebrow, GpuiCloseButton = GPUI.CloseButton, GpuiReleasePicker = GPUI.ReleasePicker, GpuiAlbumHeader = GPUI.AlbumHeader, GpuiHelpTag = GPUI.HelpTag, GpuiAlbumPanel = GPUI.AlbumPanel;
  var GpuiTrackColumns = GPUI.TrackColumns, GpuiSortPill = GPUI.SortPill, GpuiSortCriteria = GPUI.SortCriteria, GpuiCheckbox = GPUI.Checkbox, GpuiArtistGroupHeading = GPUI.ArtistGroupHeading, GpuiSidePause = GPUI.SidePause;
  var GpuiContentUnavailable = GPUI.ContentUnavailable, GpuiNotice = GPUI.Notice, GpuiSearchField = GPUI.SearchField, GpuiPersonTag = GPUI.PersonTag;
  var GpuiSwitch = GPUI.Switch, GpuiRadio = GPUI.Radio, GpuiPictureChoice = GPUI.PictureChoice, GpuiStepper = GPUI.Stepper, GpuiAccentPicker = GPUI.AccentPicker;
  var GpuiProgress = GPUI.Progress, GpuiProgressLine = GPUI.ProgressLine, GpuiPlaceholderLine = GPUI.PlaceholderLine, GpuiErrorDetails = GPUI.ErrorDetails;
  window.Bae = Object.assign(window.Bae || {}, {
    GpuiSection: GpuiSection, GpuiBox: GpuiBox, GpuiNote: GpuiNote, GpuiDivider: GpuiDivider,
    GpuiCopyText: GpuiCopyText, GpuiFactsGrid: GpuiFactsGrid, GpuiDisclosure: GpuiDisclosure,
    GpuiTextField: GpuiTextField, GpuiPortField: GpuiPortField, GpuiPinField: GpuiPinField, GpuiFormField: GpuiFormField, GpuiToken: GpuiToken, GpuiErrorLine: GpuiErrorLine,
    GpuiAppIcon: GpuiAppIcon, GpuiArtwork: GpuiArtwork, GpuiAvatar: GpuiAvatar, GpuiHeart: GpuiHeart, GpuiLogo: GpuiLogo, GpuiMergePreview: GpuiMergePreview,
    GpuiPictureTile: GpuiPictureTile, GpuiPlaylistPicture: GpuiPlaylistPicture, GpuiSiteMark: GpuiSiteMark, GpuiStars: GpuiStars, GpuiStatusChip: GpuiStatusChip, GpuiStatusGlyph: GpuiStatusGlyph,
    GpuiBackButton: GpuiBackButton, GpuiItem: GpuiItem, GpuiButton: GpuiButton, GpuiSegmentedControl: GpuiSegmentedControl, GpuiSpinner: GpuiSpinner, GpuiMenu: GpuiMenu,
    GpuiMenuItem: GpuiMenuItem, GpuiSeekBar: GpuiSeekBar, GpuiIconButton: GpuiIconButton, GpuiMoreMenu: GpuiMoreMenu, GpuiPlayPause: GpuiPlayPause, GpuiTransport: GpuiTransport,
    GpuiVolumeSlider: GpuiVolumeSlider, GpuiNowPlayingBar: GpuiNowPlayingBar, GpuiSectionTabs: GpuiSectionTabs, GpuiActivityButton: GpuiActivityButton, GpuiAvatarButton: GpuiAvatarButton, GpuiTitleBar: GpuiTitleBar,
    GpuiMainWindow: GpuiMainWindow, GpuiLibraryHeading: GpuiLibraryHeading, GpuiAlbumGrid: GpuiAlbumGrid, GpuiAlbumTile: GpuiAlbumTile, GpuiTrackLead: GpuiTrackLead, GpuiTrackRow: GpuiTrackRow,
    GpuiEyebrow: GpuiEyebrow, GpuiCloseButton: GpuiCloseButton, GpuiReleasePicker: GpuiReleasePicker, GpuiAlbumHeader: GpuiAlbumHeader, GpuiHelpTag: GpuiHelpTag, GpuiAlbumPanel: GpuiAlbumPanel,
    GpuiTrackColumns: GpuiTrackColumns, GpuiSortPill: GpuiSortPill, GpuiSortCriteria: GpuiSortCriteria, GpuiCheckbox: GpuiCheckbox, GpuiArtistGroupHeading: GpuiArtistGroupHeading, GpuiSidePause: GpuiSidePause,
    GpuiContentUnavailable: GpuiContentUnavailable, GpuiNotice: GpuiNotice, GpuiSearchField: GpuiSearchField, GpuiPersonTag: GpuiPersonTag,
    GpuiSwitch: GpuiSwitch, GpuiRadio: GpuiRadio, GpuiPictureChoice: GpuiPictureChoice, GpuiStepper: GpuiStepper, GpuiAccentPicker: GpuiAccentPicker,
    GpuiProgress: GpuiProgress, GpuiProgressLine: GpuiProgressLine, GpuiPlaceholderLine: GpuiPlaceholderLine, GpuiErrorDetails: GpuiErrorDetails
  });
