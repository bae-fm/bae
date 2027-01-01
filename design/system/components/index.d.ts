import type * as React from 'react';

// ---- macOS ----

/** The Settings window: the pane list on the left, the pane on the right. title heads the pane; back names the pane a Back button returns to. status puts a short status beside statusPane in the pane list, in statusTone. A MacSheet with overlay inside covers the whole window. The window is 600 pt tall; a pane taller than that runs under its bottom edge, and scroll (px) draws it scrolled that far, and the heading stays in place. */
export interface MacSettingsWindowProps { pane: 'Appearance' | 'Library' | 'Playback' | 'Transfers' | 'Storage' | 'Import' | 'Save as' | 'Subsonic' | 'Automation' | 'About'; title: string; back?: string; statusPane?: string; status?: string; statusLabel?: string; statusTone?: 'warning' | 'danger' | 'success'; keptHere?: boolean; width?: number; height?: number; front?: boolean; children?: React.ReactNode }
export declare function MacSettingsWindow(props: MacSettingsWindowProps): React.ReactElement;

/** A window as AppKit draws one whose content reaches under its title bar: the rounded window, the traffic lights at AppKit's place, and the content. A MacSheet with overlay inside is attached to it. */
export interface MacWindowProps { width?: number; height?: number; children?: React.ReactNode }
export declare function MacWindow(props: MacWindowProps): React.ReactElement;

/** A plain macOS window with traffic lights and no sidebar (the welcome window). A MacAlert inside covers it. */
export interface MacWelcomeWindowProps { width?: number; height?: number; children?: React.ReactNode }
export declare function MacWelcomeWindow(props: MacWelcomeWindowProps): React.ReactElement;

/** A window that walks through one step, centred: a headline, an optional line under it, then the step's content and its MacStepActions. */
export interface MacStepProps { title: string; text?: string; children?: React.ReactNode }
export declare function MacStep(props: MacStepProps): React.ReactElement;
/** A step's buttons, side by side and centred, the default last. */
export declare function MacStepActions(props: { children?: React.ReactNode }): React.ReactElement;

/** A macOS alert: title, message, and its buttons stacked full width as children. */
export interface MacAlertProps { title: string; warning?: string; message?: string; details?: string; suppress?: string; suppressOn?: boolean; overSheet?: boolean; children?: React.ReactNode }
export declare function MacAlert(props: MacAlertProps): React.ReactElement;

/** A segmented control; options is comma-separated, selected names the chosen one. */
export interface MacSegmentedControlProps { options: string; selected?: string; off?: boolean; /** Names the group, as VoiceOver reads it. */ label?: string }
export declare function MacSegmentedControl(props: MacSegmentedControlProps): React.ReactElement;

/** A heading over what follows it, usually one MacBox. */
export interface MacSectionProps { title?: string; children?: React.ReactNode }
export declare function MacSection(props: MacSectionProps): React.ReactElement;

/** A rounded group of rows; draws a hairline between its children. empty is the sentence shown when it has none. */
export interface MacBoxProps { empty?: string; children?: React.ReactNode }
export declare function MacBox(props: MacBoxProps): React.ReactElement;

/** One line of a MacBox: label on the left, then value (grey, or in tone with a dot), controls passed as children, and a chevron when it opens something. action draws the label as an accent action ("Invite…"); destructive colors it danger, for an action that removes something. */
export interface MacRowProps { label?: string; destructive?: boolean; strong?: boolean; tag?: string; note?: string; /** Text after the note, as MacCopyText: selectable, with a copy button on hover. A list of more than one ends the note in a colon and puts each in a bullet under it, with `after` words that aren't copied (“(Wi-Fi)”). */ copy?: string | { text: string; after?: string }[]; copyHover?: boolean; noteTone?: 'danger' | 'warning' | 'success'; value?: string; tone?: 'success' | 'warning' | 'danger' | 'accent'; chevron?: boolean | 'open-folder'; selected?: boolean; action?: boolean; nested?: boolean; off?: boolean; onClick?: () => void; /** A row the person clicks that neither `chevron`, `action` nor `destructive` marks: a Welcome library. It reads as a button named by its words. */ button?: boolean; children?: React.ReactNode }
/** What belongs to the row above it and is more than one setting (a field with its explanation): joined to that row with no line, text in secondary. */
export declare function MacNested(props: { children?: React.ReactNode }): React.ReactElement;
/** How Save as… names each track's file, one pattern for every format: chips, pieces to add, a preview. */
export declare function MacFileNameField(props: { label: string; /** The pattern's text, each value in brackets: "[Artist] - [Album]". */ pattern?: string; add?: string; preview?: string; /** Why the typed text makes no name; shown under the field, in place of the preview. */ error?: string }): React.ReactElement;
export declare function MacRow(props: MacRowProps): React.ReactElement;
/** A port number: a field five digits wide, digits only, its label hidden. What's wrong with it goes on the row's second line. */
/** A PIN as one box per digit (digits, from core); value is what the person has typed so far. The field shows error under the boxes when state is error. */
export interface MacPinFieldProps { digits?: number; value?: string; label?: string; state?: 'normal' | 'focused' | 'error' | 'off'; error?: string }
export declare function MacPinField(props: MacPinFieldProps): React.ReactElement;
export declare function MacPortField(props: { value?: string; label?: string; state?: 'normal' | 'focused' | 'error' | 'off' }): React.ReactElement;
/** Text someone may paste elsewhere (an address): selectable, with a copy button after it while the pointer is over it. `hover` draws that state. */
export declare function MacCopyText(props: { text?: string; after?: string; label?: string; hover?: boolean; children?: React.ReactNode }): React.ReactElement;
export declare function MacItem(props: { lead?: React.ReactNode; trail?: React.ReactNode; centerLead?: boolean; centerTrail?: boolean; /** The lead sits at the column's left edge, not its centre. */ startLead?: boolean; wide?: boolean; children?: React.ReactNode }): React.ReactElement;

/** A MacBox row holding a field: the label in a column labelWidth px wide (90), the field filling the rest, then any controls. Leave out label for a field with its label inside. alignText moves the field left by its inner padding so its text lines up with the rows around it. */
export interface MacFieldRowProps { label?: string; labelWidth?: number; alignText?: boolean; children?: React.ReactNode }
export declare function MacFieldRow(props: MacFieldRowProps): React.ReactElement;

/** size alert is the button of a MacAlert; tinted is a secondary button on a filled notice. kind: primary is the one action a screen is for; secondary is everything else; borderless is words with no chrome, for an action at the end of a row; icon is a glyph-only button (label is its accessible name); beside words, label names a button whose words do not say what it does. destructive colors the words danger. */
export interface MacButtonProps { kind?: 'primary' | 'secondary' | 'borderless' | 'icon'; icon?: 'copy' | 'check'; size?: 'small' | 'regular' | 'large' | 'alert' | 'field'; label?: string; /** Shift the label a quarter point toward the leading edge. */ labelTowardStart?: boolean; destructive?: boolean; muted?: boolean; /** On the image viewer's stage: dark mode's colours in both modes. */ stage?: boolean; neutral?: boolean; tinted?: boolean; /** With size alert: as wide as its label needs, as a wide MacAlert's buttons. */ fitted?: boolean; off?: boolean; /** It opens a menu, as Add library… does: read as a pop-up button. */ menu?: boolean; onClick?: () => void; children?: React.ReactNode }
export declare function MacButton(props: MacButtonProps): React.ReactElement;

/** A text field with its label on the left (labelWidth px), or the label as a placeholder (labelHidden). note is a grey line under it; error a red one, shown when state is error. Leave out label when a MacFieldRow holds the field and gives the label. Children sit after the field. */
export interface MacTextFieldProps { label?: string; value?: string; placeholder?: string; code?: boolean; state?: 'normal' | 'focused' | 'selected' | 'off' | 'error'; secret?: boolean; note?: string; error?: string; labelHidden?: boolean; labelWidth?: number | 'auto'; children?: React.ReactNode }
export declare function MacTextField(props: MacTextFieldProps): React.ReactElement;
/** A labelled control in a sheet's form: label above the control (the child), note under it, all on one left edge. */
export declare function MacFormField(props: { label: string; note?: string; children?: React.ReactNode }): React.ReactElement;

/** One choice of several, as a row of a MacBox. */
export interface MacRadioProps { label: string; note?: string; checked?: boolean; onClick?: () => void }
export declare function MacRadio(props: MacRadioProps): React.ReactElement;

/** A pop-up menu showing its current choice. */
export interface MacPopUpButtonProps { /** Names the pop-up by what it chooses (Import to, Album). */ label?: string; value?: string; width?: number; off?: boolean; children?: React.ReactNode; /** Its menu drawn open, as macOS opens it: the chosen item over the control. */ open?: boolean; /** The choices, comma-separated ("-" for a line). */ items?: string; chosen?: string; highlighted?: string; /** Keeps the menu inside a board's window: its right edge at the control's. */ menuInside?: boolean; /** With `menuInside`, the menu's right edge against the control's, when the app keeps it on screen elsewhere (negative reaches past the control). */ menuRight?: number; /** The menu's top against the control's, when macOS would move it to stay on screen. */ menuTop?: number }
export declare function MacPopUpButton(props: MacPopUpButtonProps): React.ReactElement;

/** An on/off switch; label is its accessible name. */
export interface MacSwitchProps { on?: boolean; label: string; off?: boolean }
export declare function MacSwitch(props: MacSwitchProps): React.ReactElement;

/** The eight accent swatches in the order the appearance settings offer them; selected names the chosen one. */
export interface MacAccentPickerProps { selected?: 'blue' | 'orchid' | 'pink' | 'lime' | 'mint' | 'sky'; label?: string }
export declare function MacAccentPicker(props: MacAccentPickerProps): React.ReactElement;

/** A menu as it shows when open: MacMenuItems in a panel. */
export interface MacMenuProps { children?: React.ReactNode }
export declare function MacMenu(props: MacMenuProps): React.ReactElement;
/** The system stepper: an up and a down arrow in a small rounded box, named by what it counts (label). */
export declare function MacStepper(props: { label: string; value?: number | string; off?: boolean }): React.ReactElement;

/** One choice in a MacMenu: checked marks the current choice, highlighted the one under the pointer. */
export interface MacMenuItemProps { checked?: boolean; highlighted?: boolean; divider?: boolean; children?: React.ReactNode; /** Can't be chosen now: greyed, as NSMenu disables an item. */ off?: boolean; /** Heads the group below. */ heading?: boolean; /** A › opens more items. */ submenu?: boolean; /** On a submenu, the glyph before the ›. */ accessory?: 'problem' | 'scanning' | 'network'; /** For the `scanning` accessory, the share, from 0 to 1, of the folder's scan, on its ring. */ scanned?: number; /** The accessory's hover text. */ help?: string; /** The keys that do the same as picking the item, at the line's end. */ shortcut?: string }
export declare function MacMenuItem(props: MacMenuItemProps): React.ReactElement;
/** The Windows and Linux app's menu bar; `open` names the title whose menu is open. */
export declare function GpuiMenuBar(props: { open?: string }): React.ReactElement;

/** A ▸ label that shows its children when opened. open sets how it starts. */
export interface MacDisclosureProps { label?: string; open?: boolean; children?: React.ReactNode }
export declare function MacDisclosure(props: MacDisclosureProps): React.ReactElement;

/** A sheet: title, divider, content, and a MacSheetFooter last. overlay dims what is under it and sits it at the top. height makes a large sheet (an editor or a gallery): a fixed width and height with no padding. nested, with overlay, hangs the sheet from the sheet under it, which has dimmed, and dims only that sheet. dimmed lays macOS's grey over the face of a sheet another hangs from. */
export interface MacSheetProps { title?: string; message?: string; overlay?: boolean; nested?: boolean; dimmed?: boolean; width?: number; height?: number; children?: React.ReactNode }
export declare function MacSheet(props: MacSheetProps): React.ReactElement;

/** A sheet's buttons, on the right. split puts the first child on the left. */
export interface MacSheetFooterProps { split?: boolean | number; children?: React.ReactNode }
export declare function MacSheetFooter(props: MacSheetFooterProps): React.ReactElement;

/** A step that waits: its words over a bar. Without value the bar moves; with value (0 to 1) it fills. */
export interface MacProgressProps { label?: string; name?: string; value?: number | string }
export declare function MacProgress(props: MacProgressProps): React.ReactElement;
export interface MacSpinnerProps { label?: string; size?: number }
export declare function MacSpinner(props: MacSpinnerProps): React.ReactElement;

/** A grey line under a box or control. */
export interface MacNoteProps { children?: React.ReactNode }
export declare function MacNote(props: MacNoteProps): React.ReactElement;

// ---- Android ----

/** A screen: the top bar with Back and the title, then the content. A screen without a title has no top bar. The screen draws an AndroidDialog or AndroidSheet among its children last, over the whole screen. */
export interface AndroidScreenProps { title?: string; back?: boolean; backLabel?: string; keyboard?: boolean; width?: number; height?: number; children?: React.ReactNode }
export declare function AndroidScreen(props: AndroidScreenProps): React.ReactElement;

/** A label in capitals over the card that follows. */
export interface AndroidSectionProps { title?: string; children?: React.ReactNode }
export declare function AndroidSection(props: AndroidSectionProps): React.ReactElement;

/** A rounded group of rows; draws a hairline between its children. */
export interface AndroidCardProps { children?: React.ReactNode }
export declare function AndroidCard(props: AndroidCardProps): React.ReactElement;

/** A screen that walks through one step, centred: a headline, an optional line under it, then the step's content and buttons. */
/** The six digits two devices both show while one lets the other in, centred; `waiting` is what the device waits for, beside a spinner. */
export interface MatchCodeProps { code: string; waiting?: string; dialog?: boolean }
export declare function MacMatchCode(props: MatchCodeProps): React.ReactElement;
/** `dialog` is the smaller size for inside a dialog. */
export declare function AndroidMatchCode(props: MatchCodeProps): React.ReactElement;

export interface AndroidStepProps { title: string; text?: string; top?: boolean; children?: React.ReactNode }
export declare function AndroidStep(props: AndroidStepProps): React.ReactElement;

/** One line of a card: title (with a tag chip after it), a subtitle under it (in tone with a dot), controls as children, and an icon on the right. action draws the title as an accent action; destructive colors it danger, for an action that removes something. place and joinsNext are AndroidCard's: it passes each row its place among its rows (first, middle, last, alone), which sets the row's tile and corners, and whether the next row is nested under it. */
export interface AndroidRowProps { title: string; tag?: string; subtitle?: string; value?: string; tone?: 'success' | 'warning' | 'danger' | 'accent'; icon?: 'chevron' | 'edit' | 'expand' | 'more' | 'refresh'; leadingIcon?: 'add'; action?: boolean; destructive?: boolean; selected?: boolean; nested?: boolean; place?: 'first' | 'middle' | 'last' | 'alone'; joinsNext?: boolean; onClick?: () => void; /** A row the person taps that none of `icon`, `action`, `destructive` marks: a Settings page's entry, a row that opens a dialog. It reads as a button named by its words. */ button?: boolean; /** On a row that opens and closes rows under it: whether they show. */ expanded?: boolean; /** Dims a row that can't be used for now, such as the other libraries while one is being removed; a tappable one reads as a disabled button. */ off?: boolean; children?: React.ReactNode }
export declare function AndroidRow(props: AndroidRowProps): React.ReactElement;

/** kind: filled for the action a screen is for, outlined beside it, text in dialogs and rows. large is the full-width size on the welcome screen. */
export interface MacImportImagesProps { /** "artwork title|file name", comma-separated. */ images?: string }
export declare function MacImportImages(props: MacImportImagesProps): React.ReactElement;
export interface MacReleaseFilesProps { /** "name|size[|kind]", comma-separated; kind is `other` (opens nothing), `audio` (plays), `ignored:audio` (a CUE sheet set to Ignored, drawn as its caption) or `damaged:why`. */ files?: string }
export declare function MacReleaseFiles(props: MacReleaseFilesProps): React.ReactElement;
export interface AndroidKeyboardProps {}
export declare function AndroidKeyboard(props: AndroidKeyboardProps): React.ReactElement;
export interface AndroidButtonProps { kind?: 'filled' | 'tonal' | 'outlined' | 'text'; label?: string; large?: boolean; /** Material's small button, a 32dp shape. */ small?: boolean; icon?: string; /** Opens a menu: the down arrow after the words. */ menu?: boolean; alignTo?: 'text' | 'field'; destructive?: boolean; neutral?: boolean; /** On the gallery's backdrop: dark mode's colours in both modes. */ stage?: boolean; off?: boolean; name?: string; onClick?: () => void; children?: React.ReactNode }
export declare function AndroidButton(props: AndroidButtonProps): React.ReactElement;

/** A 48 dp glyph button: a Material Symbol by name (back, close, more, search, …). label is its accessible name. tone colours the glyph (secondary text, the accent, or the warning); box sets the touch box's side when it isn't 48. */
export interface AndroidIconButtonProps { icon: string; label?: string; size?: number; tonal?: boolean; tone?: 'muted' | 'accent' | 'warning' | 'onfill'; box?: 40 | 56; className?: string; /** It opens a menu: read as a menu button. */ menu?: boolean; /** Dimmed and disabled while its action can't run. */ off?: boolean }
export declare function AndroidIconButton(props: AndroidIconButtonProps): React.ReactElement;

/** An on/off switch; label is its accessible name. */
/** An icon level with a line of text, its touch area overhanging the row's padding: a notice's ×, a download's Cancel. */
export declare function AndroidInlineIconButton(props: { icon?: string; label: string; tone?: 'muted' | 'accent' }): React.ReactElement;
export interface AndroidSwitchProps { on?: boolean; label: string }
export declare function AndroidSwitch(props: AndroidSwitchProps): React.ReactElement;

/** The eight accent swatches in the order the appearance settings offer them; selected names the chosen one. */
export interface AndroidAccentPickerProps { selected?: 'blue' | 'orchid' | 'pink' | 'lime' | 'mint' | 'sky'; label?: string }
export declare function AndroidAccentPicker(props: AndroidAccentPickerProps): React.ReactElement;

/** An outlined text field with its label on the border. helper is a grey line under it; error a red one, shown when state is error. */
/** A PIN as one box per digit (digits, from core); value is what the person has typed so far. The field shows error under the boxes when state is error. */
export interface AndroidPinFieldProps { digits?: number; value?: string; label?: string; state?: 'normal' | 'focused' | 'error'; error?: string }
export declare function AndroidPinField(props: AndroidPinFieldProps): React.ReactElement;
export interface AndroidTextFieldProps { label: string; value?: string; placeholder?: string; code?: boolean; secret?: boolean; state?: 'normal' | 'focused' | 'error'; helper?: string; error?: string }
export declare function AndroidTextField(props: AndroidTextFieldProps): React.ReactElement;

/** One choice of several, in a dialog. */
export interface AndroidRadioProps { label: string; checked?: boolean }
export declare function AndroidRadio(props: AndroidRadioProps): React.ReactElement;

/** A dialog over a dimmed screen: title, content, and AndroidDialogActions last. Put it among the children of the screen it opens over (AndroidScreen, AndroidLibraryScreen, AndroidDetailScreen); the screen draws it over everything, bars included. */
export interface AndroidDialogProps { title?: string; message?: string; width?: number; children?: React.ReactNode }
export declare function AndroidDialog(props: AndroidDialogProps): React.ReactElement;

/** A dialog's buttons, on the right. */
export interface AndroidDialogActionsProps { children?: React.ReactNode }
export declare function AndroidDialogActions(props: AndroidDialogActionsProps): React.ReactElement;

/** A grey line under a card. */
export interface AndroidNoteProps { children?: React.ReactNode }
export declare function AndroidNote(props: AndroidNoteProps): React.ReactElement;
/** An empty or unavailable screen's one sentence, centred in what's left of the screen, in secondary text, with no glyph above it. children are its actions, under it. */
export declare function AndroidContentUnavailable(props: { title: string; children?: React.ReactNode }): React.ReactElement;

/** What is happening now, over a bar. value from 0 to 1 when the length is known. */
export interface AndroidProgressProps { label?: string; value?: number }
export declare function AndroidProgress(props: AndroidProgressProps): React.ReactElement;
export interface AndroidSpinnerProps { label?: string; size?: number }
export declare function AndroidSpinner(props: AndroidSpinnerProps): React.ReactElement;
/** MacProgressRing at `size` dp, 16 unless given; `stage` in the dark colours. */
export declare function AndroidProgressRing(props: { value?: number | string; turns?: boolean; size?: number; stage?: boolean }): React.ReactElement;

// ---- Both ----

export type StatusTone = 'neutral' | 'accent' | 'info' | 'success' | 'warning' | 'danger';
/** A short label on its tone's tint: a status, a count, a tag or a role. */
export interface StatusChipProps { tone?: StatusTone; appearance?: 'on-accent' | 'solid'; android?: boolean; children?: React.ReactNode }
export declare function StatusChip(props: StatusChipProps): React.ReactElement;

/** A code to scan, centered: what to do, the QR code, the buttons that hand over the code (children), then when it ends. size is the QR code's width in points. */
export interface MacScanCodeProps { instruction?: string; /** The picture's side on a printed page; without it the code is as wide as its squares need. */ size?: number; children?: React.ReactNode }
export declare function MacScanCode(props: MacScanCodeProps): React.ReactElement;
export interface AndroidScanCodeProps { instruction?: string; size?: number; children?: React.ReactNode }
export declare function AndroidScanCode(props: AndroidScanCodeProps): React.ReactElement;

/** A message on its tone's tint. */
/** A tinted box in a tone, led by the tone's glyph unless `icon` is false; `set: 'mac'` draws macOS's glyph, top-aligned. */
export interface NoticeProps { tone?: StatusTone; title?: string; subtitle?: string; action?: string; secondary?: string; layout?: 'paragraph' | 'centered'; buttons?: 'inline' | 'below'; dismiss?: boolean; opens?: boolean; quiet?: boolean; stage?: boolean; icon?: boolean; children?: React.ReactNode }
/** A tone's glyph in the tone's colour, a ring with its mark; `set: 'mac'` draws the tone's SF Symbol at the app caller's size, weight and frame. Neutral and accent draw nothing. */
/** Material's disclosure row: its own card, expand_more or expand_less at the end; the AndroidRows it shows join the card. */
export declare function AndroidDisclosure(props: { label: string; summary?: string; open?: boolean; children?: React.ReactNode }): React.ReactElement;
export declare function StatusGlyph(props: { tone: StatusTone; set?: 'mac' | 'ring'; muted?: boolean; /** The ring at 1.19 times the text beside it. */ inline?: boolean; /** An icon role, or points on macOS. */ size?: string | number; /** macOS: the weight of the app's font, one the SF table traces. */ weight?: 'regular' | 'medium' | 'semibold'; /** macOS: the frame the app sets, [width, height] in points. */ frame?: [number, number]; /** macOS: the name VoiceOver reads. */ label?: string; className?: string }): React.ReactElement | null;

/** A cover or picture. Boards give each title its own stand-in colors; `missing` is a plain tile. */
export interface ArtworkProps { title?: string; seed?: string; size?: number; radius?: number; round?: boolean; missing?: boolean; shadow?: 'tile' | 'bar'; ring?: boolean; /** The picture's name, for one that is itself what a screen shows (a gallery's image). Without it the picture is decorative, as beside its title. */ label?: string; children?: React.ReactNode }
export declare function Artwork(props: ArtworkProps): React.ReactElement;
export interface NowPlayingProps { trackTitle?: string; trackArtist?: string; trackAlbum?: string; playing?: boolean; waiting?: boolean; position?: number; held?: number | string; elapsed?: string; duration?: string; repeat?: boolean; casting?: string }
export interface MacMainWindowProps extends NowPlayingProps { section?: 'Library' | 'Import'; search?: string; searchFocused?: boolean; sync?: 'moving' | 'attention' | 'paused'; syncProgress?: number | string; shuffle?: boolean; queueOpen?: boolean; inactive?: boolean; width?: number; height?: number; children?: React.ReactNode }
export declare function MacMainWindow(props: MacMainWindowProps): React.ReactElement;
export interface MacNowPlayingBarProps { title?: string; artist?: string; album?: string; playing?: boolean; waiting?: boolean; position?: number; held?: number | string; elapsed?: string; duration?: string; shuffle?: boolean; repeat?: boolean; casting?: string; queueOpen?: boolean; volume?: number; noCover?: boolean; /** Windows and Linux: why bae can't read what plays, in the track's place. */ error?: string }
export declare function MacNowPlayingBar(props: MacNowPlayingBarProps): React.ReactElement;
export interface SeekBarProps { position?: number; held?: number | string; elapsed?: string; duration?: string; off?: boolean; large?: boolean }
export declare function MacSeekBar(props: SeekBarProps): React.ReactElement;
export declare function AndroidSeekBar(props: SeekBarProps): React.ReactElement;
export interface MacPlayPauseProps { playing?: boolean; waiting?: boolean }
export declare function MacPlayPause(props: MacPlayPauseProps): React.ReactElement;
export interface MacIconButtonProps { icon: string; label?: string; active?: boolean; faint?: boolean; small?: boolean; boxed?: boolean; size?: number; /** It opens a menu: read as a menu button, `active` while the menu is open. */ menu?: boolean; /** Dimmed and disabled while it can't be used. */ off?: boolean }
export declare function MacIconButton(props: MacIconButtonProps): React.ReactElement;
export interface MacLibraryHeadingProps { view?: 'Albums' | 'Artists' | 'Composers'; collapsed?: boolean; back?: string; children?: React.ReactNode }
export declare function MacLibraryHeading(props: MacLibraryHeadingProps): React.ReactElement;
export interface MacAlbumGridProps { children?: React.ReactNode }
export declare function MacAlbumGrid(props: MacAlbumGridProps): React.ReactElement;
export interface MacAlbumTileProps { /** Only another device holds the album's files: its cover and words show dimmed, and the tile still opens it. */ unplayable?: boolean; title: string; /** The credit line; with none, the tile draws no credit line. */ artist?: string; year?: string; noCover?: boolean; hover?: boolean; /** Windows and Linux: the options button has keyboard focus, and the tile draws it with the focus ring. */ focused?: boolean; open?: boolean; selected?: boolean }
export declare function MacAlbumTile(props: MacAlbumTileProps): React.ReactElement;
export interface MacTrackRowProps { /** The album page's lead: the track's number, Play under the pointer, the speaker on the current track. */ position?: string; /** A playlist's number, hung left of the cover. */ number?: string; /** When History's play started, hung left of the cover. */ time?: string; /** The album's title: its 40pt cover, in every list but the album page. */ cover?: string; title: string; artist?: string; /** Joined to the artist with a comma on the credit line. */ album?: string; /** History's listener. */ who?: string; duration?: string; /** The share of a running Save as of the track, 0 to 1: its ring stands in the length's place, in the same width. */ saving?: number | string; current?: boolean; playing?: boolean; hover?: boolean; /** The label of the button that takes the row out of its list (Remove from queue), shown while `hover`. */ remove?: string; /** Among the tracks picked together. */ picked?: boolean; /** A row with a cover on a page: the cover lines up with the page's edge, the fill reaching past it. */ bleed?: boolean; /** The row a move left in its place, faded. */ lifted?: boolean; /** The copy under the pointer while a move drags it. */ dragging?: boolean; /** The stars you gave the track, 1 to 5; the row keeps their slot after it, empty without them. */ rating?: number | string; /** The library's system for tracks: `heart` puts a heart in the slot at three stars or more, `none` draws no slot. */ ratingSystem?: 'stars' | 'heart' | 'none'; }
export declare function MacTrackRow(props: MacTrackRowProps): React.ReactElement;
export declare function MacEyebrow(props: { children?: React.ReactNode }): React.ReactElement;
/** A playlist's page inside the side pane's Playlists tab (the pane's back button returns to the list), its header laid out as the album page's: the picture beside the name (two lines at most), the owner, the facts line (count, length), then Play and the ⋯ under the text; the ⋯ menu offers Shuffle, then the owner's options. sharing: on the person's own playlist, who sees it, as a lock or people glyph; none on a playlist someone else shared. Its tracks (MacTrackRow) are its children. */
export interface MacPlaylistPageProps { name: string; covers?: string; owner: string; count: string; length: string; sharing?: 'Only me' | 'Everyone'; options?: string; optionsOpen?: boolean; highlighted?: string; children?: React.ReactNode }
export declare function MacPlaylistPage(props: MacPlaylistPageProps): React.ReactElement;
/** The round back button before a page's heading, named Back to and where it goes (to). */
export declare function MacBackButton(props: { to: string }): React.ReactElement;
export interface AndroidLibraryScreenProps extends NowPlayingProps { view?: 'Albums' | 'Artists' | 'Composers'; collapsed?: boolean; searching?: boolean; search?: string; sync?: 'moving' | 'attention' | 'paused'; syncProgress?: number | string; width?: number; height?: number; children?: React.ReactNode }
export declare function AndroidLibraryScreen(props: AndroidLibraryScreenProps): React.ReactElement;
export interface AndroidDetailScreenProps extends NowPlayingProps { back?: string; previous?: boolean; menu?: boolean; menuLabel?: string; width?: number; height?: number; children?: React.ReactNode }
export declare function AndroidDetailScreen(props: AndroidDetailScreenProps): React.ReactElement;
/** The album page below its bar: its blocks in a 16dp column, 8dp apart. Put it as AndroidDetailScreen's content, with the page's dialogs and sheets beside it. */
export interface AndroidAlbumPageContentProps { children?: React.ReactNode }
export declare function AndroidAlbumPageContent(props: AndroidAlbumPageContentProps): React.ReactElement;
export interface AndroidNowPlayingBarProps { title?: string; artist?: string; album?: string; playing?: boolean; waiting?: boolean; position?: number; held?: number | string; elapsed?: string; duration?: string; repeat?: boolean; casting?: string; castOff?: boolean }
export declare function AndroidNowPlayingBar(props: AndroidNowPlayingBarProps): React.ReactElement;
export interface AndroidPlayPauseProps { playing?: boolean; waiting?: boolean; size?: number }
export declare function AndroidPlayPause(props: AndroidPlayPauseProps): React.ReactElement;
export declare function AndroidAlbumGrid(props: { children?: React.ReactNode }): React.ReactElement;
export interface AndroidAlbumTileProps { /** Only another device holds the album's files: its cover and words show dimmed, and the tile still opens it. */ unplayable?: boolean; title: string; line?: string; noCover?: boolean }
export declare function AndroidAlbumTile(props: AndroidAlbumTileProps): React.ReactElement;
export interface AndroidArtistGroupHeadingProps { name: string; pinned?: boolean; noImage?: boolean }
export declare function AndroidArtistGroupHeading(props: AndroidArtistGroupHeadingProps): React.ReactElement;
export interface AndroidTrackRowProps { position?: string; time?: string; cover?: string; title: string; artist?: string; album?: string; who?: string; duration?: string; current?: boolean; playing?: boolean; dragging?: boolean; /** The row long-pressed, with its menu open: its actions as a comma list, "-" between groups. */ menu?: string; /** The menu opens over the row, for a row near the screen's foot. */ menuAbove?: boolean; }
export declare function AndroidTrackRow(props: AndroidTrackRowProps): React.ReactElement;
export declare function AndroidEyebrow(props: { children?: React.ReactNode }): React.ReactElement;
export interface AndroidAlbumHeaderProps { /** Only another device holds the files: Not on this device in place of Play, with an info button that opens a sheet naming the device. */ unplayable?: string; title: string; artist?: string; year?: string; /** The release shown, when the album holds more than one: a button after the year that opens the menu of the album's releases. */ release?: string; /** The picture's title, when the title is not the album's name. */ cover?: string; rating?: number | string; noCover?: boolean; children?: React.ReactNode; /** The library lacks the album: Not in your library stands where Play stood. */ notInLibrary?: boolean; /** The library's rating system for albums: `heart` shows one heart at three stars or more in place of the rating, `none` shows no rating. */ ratingSystem?: 'stars' | 'heart' | 'none'; }
export declare function AndroidAlbumHeader(props: AndroidAlbumHeaderProps): React.ReactElement;
export interface AndroidPinControlProps { state?: 'queued' | 'downloading' | 'waiting' | 'failed'; reason?: string; progress?: number; bytes?: string }
export declare function AndroidPinControl(props: AndroidPinControlProps): React.ReactElement;
export declare function AndroidUploadLine(props: { phase?: string; missing?: string }): React.ReactElement;
export interface MacAlbumPanelProps { title: string; artist?: string; year?: string; releases?: string; release?: string; unplayable?: string; unplayableHover?: boolean; noCover?: boolean; options?: string; optionsOpen?: boolean; highlighted?: string; /** The album's stars, 0 while no one has rated it; leave it out to draw no rating. */ rating?: number | string; children?: React.ReactNode; /** The library's rating system for albums: `heart` shows one heart at three stars or more in place of the rating, `none` shows no rating. */ ratingSystem?: 'stars' | 'heart' | 'none'; /** The release shows data from Discogs: the notice under the tracks. */ discogsNotice?: boolean }
/** A line of progress: the phase, a bar filling the rest of the line, an optional count. No `value` is a wait of no known length. */
export declare function MacProgressLine(props: { label: string; value?: number | string; detail?: string }): React.ReactElement;
/** Every catalog that describes a release, as a wrapped row of links (`records`: catalog names, comma-separated). */
export declare function MacRecordLinks(props: { records: string; /** Each catalog is a button, as on a found album's card. */ buttons?: boolean }): React.ReactElement;
/** A row's ⋯ / ⋮ button with the row's actions in its menu; `open` draws the menu, `items` its entries ("-" for a line). */
export interface MoreMenuProps { open?: boolean; items?: string; /** macOS: the item under the pointer. */ highlighted?: string; off?: boolean; label?: string; /** macOS: draws the button on a control's fill, beside a page's Play. */ boxed?: boolean; /** macOS: round on a dark fill, for a place on a cover. */ overlay?: boolean; /** Windows and Linux: the button has keyboard focus, and draws the focus ring. */ focused?: boolean }
export declare function MacMoreMenu(props: MoreMenuProps): React.ReactElement;
export declare function AndroidMoreMenu(props: MoreMenuProps): React.ReactElement;
/** The close control of a docked pane and of an open album. */
export declare function MacCloseButton(props: { label?: string }): React.ReactElement;
export declare function MacAlbumPanel(props: MacAlbumPanelProps): React.ReactElement;
export declare function MacTrackColumns(props: { children?: React.ReactNode }): React.ReactElement;
export declare function MacBrowseSplit(props: { children?: React.ReactNode }): React.ReactElement;
export declare function MacLibraryPage(props: { besideList?: boolean; children?: React.ReactNode }): React.ReactElement;
export interface MacArtistAlbumTileProps { /** Only another device holds the album's files: its cover and words show dimmed, and the tile still opens it. */ unplayable?: boolean; /** The library lacks the album: its cover and words show dimmed, and a screen reader says Not in your library after them. */ notInLibrary?: boolean; title: string; year?: string; noCover?: boolean }
export declare function MacArtistAlbumTile(props: MacArtistAlbumTileProps): React.ReactElement;
export interface MacSortCriteriaProps { criteria?: string; fields?: string }
export declare function MacSortCriteria(props: MacSortCriteriaProps): React.ReactElement;
export interface MacCheckboxProps { label: string; on?: boolean }
export declare function MacCheckbox(props: MacCheckboxProps): React.ReactElement;
export declare function MacArtistGroupHeading(props: { name: string; /** The artist has no picture. */ noImage?: boolean; /** The strip the grid keeps under the Library heading while the artist's albums scroll. */ pinned?: boolean }): React.ReactElement;
export interface AndroidMenuProps { top?: number; left?: number; right?: number; width?: number; children?: React.ReactNode }
export declare function AndroidMenu(props: AndroidMenuProps): React.ReactElement;
export interface AndroidMenuItemProps { selected?: boolean; check?: boolean; heading?: boolean; divider?: boolean; pressed?: boolean; children?: React.ReactNode }
export declare function AndroidMenuItem(props: AndroidMenuItemProps): React.ReactElement;
export interface MacSearchCardProps { top?: number; right?: number; empty?: boolean; children?: React.ReactNode }
export declare function MacSearchCard(props: MacSearchCardProps): React.ReactElement;
export declare function MacSearchSection(props: { title: string }): React.ReactElement;
/** part (Android) indents a work under its group's heading work; inset (Android) is the composer and work pages' rows today, whose text carries a second 16dp padding inside the row's own. */
/** One row of a library list on the Mac: Search's results, the artist and composer lists, the composer and work pages' rows. */
export interface MacLibraryRowProps { title?: string; subtitle?: string; art?: string; missing?: boolean; hover?: boolean; selected?: boolean; loading?: boolean; bleed?: boolean; part?: boolean; top?: number; /** The library lacks the album or work: its cover and words show dimmed, and the row opens a page about it. */ notInLibrary?: boolean }
export declare function MacLibraryRow(props: MacLibraryRowProps): React.ReactElement;
export declare function AndroidSearchSection(props: { title: string; count?: number | string; /** How many of the count the library holds, when it lacks some. */ inLibrary?: number | string; seeAll?: boolean }): React.ReactElement;
/** One row of a library list: Search's results, the artist and composer lists, the composer and work pages' rows. */
export interface AndroidLibraryRowProps { title: string; subtitle?: string; trailing?: string; art?: string; noArt?: boolean; missing?: boolean; part?: boolean; inset?: boolean; /** The picture round, as a person's. */ round?: boolean; /** The title in the accent, as a name in an album page's credits. */ accent?: boolean; /** The title a link that opens the page, as a musician's name is. */ link?: boolean; /** The library lacks the album or work: its cover and words show dimmed, and the row opens a page about it. */ notInLibrary?: boolean }
export declare function AndroidLibraryRow(props: AndroidLibraryRowProps): React.ReactElement;
export interface MacSidePaneProps { tab?: 'Queue' | 'Playlists' | 'History'; back?: string; hang?: number; title?: string; artist?: string; album?: string; playing?: boolean; position?: number; elapsed?: string; /** Turns Go to now playing off while the track has no album to go to. */ goOff?: boolean; empty?: boolean; whose?: string; children?: React.ReactNode }
export declare function MacSidePane(props: MacSidePaneProps): React.ReactElement;
export interface MacQueueSectionProps { title: string; clear?: string; shuffle?: boolean; menu?: string; day?: boolean }
export declare function MacQueueSection(props: MacQueueSectionProps): React.ReactElement;
export declare function MacQueuePlaceholderRow(props: {}): React.ReactElement;
export declare function AndroidQueuePlaceholderRow(): React.ReactElement;
export declare function MacQueueInsertLine(props: {}): React.ReactElement;
export interface SidePauseProps { kind?: 'side' | 'disc'; label?: string; countdown?: number; unchecked?: boolean }
export declare function MacSidePause(props: SidePauseProps): React.ReactElement;
export interface MacCastPopoverProps { devices?: string; casting?: string; connecting?: string; ownerDeciding?: boolean; right?: number; bottom?: number }
export declare function MacCastPopover(props: MacCastPopoverProps): React.ReactElement;
export interface MacCastRowProps { name: string; kind?: 'cast' | 'airplay' | 'upnp'; active?: boolean; menu?: boolean; /** The words of a wait on this receiver, such as Connecting…: a spinner at the row's end and the words in place of its kind. */ waiting?: string }
export declare function MacCastRow(props: MacCastRowProps): React.ReactElement;
export declare function AndroidSheet(props: { top?: number; title?: string; /** One sentence of secondary text under the title. */ note?: string; children?: React.ReactNode }): React.ReactElement;
export interface AndroidQueueSectionProps { title: string; clear?: string; shuffle?: boolean }
export declare function AndroidQueueSection(props: AndroidQueueSectionProps): React.ReactElement;
export interface AndroidFullPlayerProps { /** The track's menu drawn open under More: its actions as a comma list. */ menu?: string; /** A track no longer in the library: no More. */ removed?: boolean; title: string; artist?: string; album?: string; playing?: boolean; waiting?: boolean; position?: number; held?: number | string; elapsed?: string; duration?: string; repeat?: boolean; noCover?: boolean; noVolume?: string; volume?: number | string }
export declare function AndroidFullPlayer(props: AndroidFullPlayerProps): React.ReactElement;
export interface AndroidCastRowProps { name?: string; kind?: 'cast' | 'airplay' | 'upnp'; active?: boolean; menu?: boolean; menuOpen?: boolean; /** The words of a wait. On a receiver (`name`): a spinner at the row's end and the words in place of its kind, such as Connecting…. With no receiver: the list's own wait, such as Looking for devices…. */ waiting?: string }
export declare function AndroidCastRow(props: AndroidCastRowProps): React.ReactElement;
export interface AndroidCheckboxProps { label: string; on?: boolean }
export declare function AndroidCheckbox(props: AndroidCheckboxProps): React.ReactElement;
/** A row of a composer's page or a work's: cover, title, second line. credit is the text-only row; part indents a work; top is the gap above it. */
export interface MacListHeadingProps { title: string; top?: number; bottom?: number; count?: number | string; /** How many of the count the library holds, when it lacks some. */ inLibrary?: number | string; seeAll?: boolean }
export declare function MacListHeading(props: MacListHeadingProps): React.ReactElement;
export declare function MacWorkDetail(props: { title: string; children?: React.ReactNode }): React.ReactElement;
export declare function MacDivider(props: {}): React.ReactElement;
export declare function MacContentUnavailable(props: { title: string; description?: string; children?: React.ReactNode }): React.ReactElement;
export declare function MacStorageWindow(props: { filter?: string; filters?: string; search?: string; inspector?: boolean; disabled?: boolean; empty?: boolean; width?: number; height?: number; children?: React.ReactNode }): React.ReactElement;
export declare function MacTable(props: { columns: string; rows?: string; selected?: number | string; loading?: number }): React.ReactElement;
export declare function MacStorageCell(props: { value?: string; numeric?: boolean; state?: string; place?: string; progress?: number | string }): React.ReactElement;
export declare function MacReleaseCell(props: { title: string }): React.ReactElement;
export declare function MacStorageChip(props: { state?: 'local' | 'pinned' | 'cloud' | 'uploading' | 'pinning' | 'detaching' | 'downloadFailed' | 'moveFailed' | 'moveToThisDeviceFailed' | 'queued' | 'uploadQueued' | 'uploadBlocked' | 'moveToThisDeviceQueued' | 'on' | 'onlyOn' | 'missing' | 'changed'; place?: string; progress?: number; file?: string; long?: boolean }): React.ReactElement;
export declare function MacFailedTransferRow(props: { kind?: 'pin' | 'moveToThisDevice'; title?: string; detail?: string; ago?: string }): React.ReactElement;
/** On the computer that keeps the library, a release's originals that are gone or changed: a file's name or a count, and what to do. */
export declare function MacOriginalNotice(props: { missing?: string; changed?: string; inspector?: boolean }): React.ReactElement;
/** A release's export or save in the Storage Manager's inspector. */
export declare function MacOutputRow(props: { state?: 'queued' | 'active' | 'failed'; save?: boolean; percent?: string; title?: string; detail?: string; ago?: string }): React.ReactElement;
/** What bae keeps on this device, heading Settings → Storage: the total, one bar split by kind, a legend line per kind. parts: "Label:size:share,…" in the kinds' fixed order; each kind keeps its colour. */
export interface StorageUsageProps { total?: string; of?: string; parts?: string }
export declare function MacStorageUsage(props: StorageUsageProps): React.ReactElement;
export declare function AndroidStorageUsage(props: StorageUsageProps): React.ReactElement;
export declare function MacStorageFooter(props: { releases?: string; total?: string; uploads?: string; pins?: string; exports?: string; uploadsWait?: string; pinsWait?: string; exportsWait?: string }): React.ReactElement;
export declare function MacTransferSummary(props: { kind?: 'upload' | 'pin' | 'moveToThisDevice'; waiting?: boolean; counts?: string; bytes?: string; rate?: string; progress?: number; cancel?: boolean }): React.ReactElement;
export declare function MacTransferReadout(props: { kind?: 'upload' | 'pin' | 'moveToThisDevice'; bytes?: string; rate?: string; progress?: number }): React.ReactElement;
export declare function MacFileRow(props: { name: string; size?: string; state?: 'rest' | 'queued' | 'pin-queued' | 'move-queued' | 'sending' | 'pinning' | 'moving' | 'error' | 'waiting' | 'missing' | 'changed'; progress?: number; selected?: boolean }): React.ReactElement;
export declare function MacFileDetails(props: { name: string; folder?: string; kind?: string; format?: string; size?: string }): React.ReactElement;
export declare function MacNotice(props: NoticeProps): React.ReactElement;
/** An error's causes, one a line, in an inset panel with Copy in its corner (an alert's `details`). */
export declare function MacErrorDetails(props: { details: string }): React.ReactElement;
/** MacErrorDetails on Android: a copy icon button at the corner; in an AndroidDialog. */
export declare function AndroidErrorDetails(props: { details: string }): React.ReactElement;
export declare function MacPopover(props: { width?: number; top?: number; right?: number; children?: React.ReactNode }): React.ReactElement;
export declare function MacActivity(props: { children?: React.ReactNode; attention?: string; error?: string; syncing?: boolean; uploads?: string; uploadProgress?: number; uploadsWait?: string; pins?: string; pinProgress?: number; movingToThisDevice?: string; moveToThisDeviceProgress?: number; downloadsWait?: string; /** How many people's metadata is downloaded of the batch, such as 3 of 12 people. */ metadata?: string; metadataProgress?: number; /** What the metadata downloads wait for, in place of their count. */ metadataWait?: string }): React.ReactElement;
export declare function AndroidNotice(props: NoticeProps): React.ReactElement;
export declare function AndroidActivity(props: { children?: React.ReactNode; attention?: string; error?: string; syncing?: boolean; uploads?: string; uploadProgress?: number; uploadsWait?: string; pins?: string; pinProgress?: number; downloadsWait?: string; /** How many people's metadata is downloaded of the batch, such as 3 of 12 people. */ metadata?: string; metadataProgress?: number; /** What the metadata downloads wait for, in place of their count. */ metadataWait?: string }): React.ReactElement;
export declare function AndroidSegmentedControl(props: { options: string; selected?: string; /** What the choice is, over the buttons. */ label?: string; /** What the chosen option means, under the buttons. */ helper?: string }): React.ReactElement;
export declare function AndroidPinningBar(props: { failed?: boolean; paused?: boolean; idle?: boolean }): React.ReactElement;
export declare function AndroidPinningRow(props: { title?: string; detail?: string; state?: 'queued' | 'active' | 'waiting' | 'failed'; reason?: string; progress?: number; bytes?: string }): React.ReactElement;
export declare function AndroidSnackbar(props: { message: string; action?: string; close?: boolean; lift?: number }): React.ReactElement;
export declare function MacImportSidebar(props: { tab?: 'Found' | 'Imported' | 'Skipped'; found?: string; imported?: string; skipped?: string; filter?: string; narrowed?: string; identifying?: number; importing?: boolean; /** The share, from 0 to 1, of the folders the scans listed that they have read, on a ring. */ scanning?: number; filtered?: boolean; empty?: string; /** The list at its 410-point floor, as the window's smallest width leaves it. */ narrow?: boolean; children?: React.ReactNode }): React.ReactElement;
export declare function MacImportGroupHeader(props: { name: string; closed?: boolean }): React.ReactElement;
export declare function MacImportRow(props: { title?: string; artist?: string; folder?: string; cover?: string; noCover?: boolean; record?: boolean; badge?: string; badgeTone?: 'warning' | 'danger'; state?: 'identifyQueued' | 'identifying' | 'importQueued' | 'importing' | 'uploading'; step?: string; progress?: number; /** MusicBrainz keeps the row's identification waiting, which a line says. */ busy?: boolean; error?: string; grouped?: boolean; selected?: boolean }): React.ReactElement;
export declare function MacImportFolderLine(props: { tab?: string; folder: string }): React.ReactElement;
/** Where an import goes (`to`): This Mac, or Cloud or the name of the computer that keeps the library. One stored choice, wherever it shows. */
export declare function MacImportDestination(props: { to: string; off?: boolean }): React.ReactElement;
/** The release editor, in the import pane and in the album's Edit release sheet: Identify and the action row (`actions`: import with where it goes, or save with Cancel and Save); the identity and fields; the records with Unlink; the images; the track table, its children; the Files list. */
export declare function MacReleaseEditor(props: { title?: string; artist?: string; artistChip?: string; year?: string; audio?: string; album?: string; albumInLibrary?: boolean; albumPicked?: boolean; albumOpen?: boolean; cover?: string; pressingYear?: string; media?: string; labels?: string; country?: string; countryOpen?: string; barcodes?: string; status?: string; packaging?: string; details?: string; records?: string; /** The release shows values or a cover from Discogs, so the Discogs data notice goes under the records. */ discogsNotice?: boolean; images?: string; files?: string; searching?: boolean; children?: React.ReactNode } & ({ actions: 'import'; check?: string; cloud?: boolean; to?: string; retry?: boolean; blank?: boolean } | { actions: 'save'; changed?: boolean; reading?: string; /** The share, from 0 to 1, of the release's audio a save has measured, on a ring; the bar is off while it shows. */ measured?: number; /** The line that names the read of a picked release before the editor applies it. */ applying?: string })): React.ReactElement;
/** A skipped folder's card, read-only: why bae can't import it, then its cover and what its tags call the release, or its folder's name. */
export declare function MacInvalidCandidateCard(props: { reason: string; advice: string; cover?: string; title?: string; artist?: string; folder?: string }): React.ReactElement;
export declare function MacImportTable(props: { children?: React.ReactNode }): React.ReactElement;
export declare function MacImportTrackRow(props: { file?: string; start?: string; position?: string; title?: string; artist?: string; artistChip?: 'Library' | 'New'; inherited?: boolean; length?: string; listed?: string; playing?: boolean }): React.ReactElement;
export declare function MacImportQueuedLine(props: { /** The words; Queued to import by default. */ label?: string }): React.ReactElement;
export declare function MacImportSheetCaption(props: { disc?: string; sheet?: string; bound?: string; unbound?: boolean }): React.ReactElement;
export declare function MacFindOnline(props: { /** Windows and Linux: the form an editor shows it in, at a set height, the open section taking the room left. */ pane?: boolean; open?: 'Automatic' | 'Search'; discogsBar?: boolean; /** Why the pane's last command failed, in a notice with Details under the Discogs bar. */ commandFailure?: string; /** MusicBrainz keeps the identification run or the typed search waiting, which a progress line says above the two sections. */ busy?: boolean; /** Why the read of the run's state failed, in a notice with Details in the Automatic section. */ runFailure?: string; /** Why the read of the matches failed, in a notice with Details where they go. */ matchesFailure?: string; /** Why a read of the typed search failed, in a notice with Details under the form. */ searchFailure?: string; automatic?: 'unread' | 'not-started' | 'queued' | 'working' | 'failed' | 'failure-lines' | 'error' | 'nothing-found' | 'no-signals' | 'awaiting-catalog' | 'found'; sentence?: string; /** The reasons of `failure-lines`, separated by |, or the words of `error`. */ failures?: string; chips?: string; titleSearch?: string; offered?: string; /** The artwork is still being read, which the band's last chip says: `true` before the run has read an image, or the image it reads, as in '3 of 9'. */ scanning?: boolean | string; dimmed?: string; children?: React.ReactNode }): React.ReactElement;
export declare function MacIdentifierBand(props: { chips: string; titleSearch?: string; /** The artwork is still being read, which the band's last chip says: `true` before the run has read an image, or the image it reads, as in '3 of 9'. */ scanning?: boolean | string; offered?: string; candidates?: 'folded' | 'shown'; open?: string }): React.ReactElement;
/** Find online's pressings as one table: the albums (MacReleaseGroup) on one grid, with a column for each identifier kind the band found. */
export declare function MacPressingTable(props: { kinds?: string; children?: React.ReactNode }): React.ReactElement;
/** A found album's header in the table: its cover, title and artist, on a rule. */
export declare function MacReleaseCard(props: { title: string; artist?: string }): React.ReactElement;
/** A found album with its pressings, in a MacPressingTable. */
export declare function MacReleaseGroup(props: { title: string; artist?: string; /** One of the pressings is from Discogs, so the Discogs data notice goes under them. */ discogsNotice?: boolean; children?: React.ReactNode }): React.ReactElement;
/** A found pressing, a row of the table: year, label, catalog number, country, format and details, a dot for each identifier kind that names it, and the chevron. */
export declare function MacPressingRow(props: { year?: string; label?: string; catalog?: string; country?: string; format?: string; /** The lead record's details, comma-separated, each drawn as its own word. */ details?: string; /** The notes of the pressing's records, in italics after the details. */ notes?: string; matches?: string; inLibrary?: boolean; selected?: boolean; /** The network read a pick waits on, as the step line says it. */ reading?: string; /** The run's own pick is being read in full. */ readingFull?: boolean }): React.ReactElement;
/** The line closing the list when agreement set releases aside: their count, or Show fewer while they show. */
export declare function MacNarrowedOut(props: { count?: number; shown?: boolean }): React.ReactElement;
/** A line of words under a found pressing's row. */
export declare function MacPressingNote(props: { warning?: boolean; children?: React.ReactNode }): React.ReactElement;
export declare function MacImportBulk(props: { count?: number; ready?: number; running?: string; cloud?: boolean; to?: string }): React.ReactElement;
export declare function MacModalHeader(props: { title: string; subtitle?: string; large?: boolean; children?: React.ReactNode }): React.ReactElement;
export declare function MacCoverGallery(props: { title?: string; album?: string; files?: string; embedded?: string; catalogs?: string; cover?: string; selected?: string; remote?: 'unlinked' | 'fetching' | 'failed'; /** The words a `failed` notice shows for why. */ failure?: string; scrolled?: string }): React.ReactElement;
export declare function MacLightbox(props: { /** `Source:picture,picture;Other source:picture`, in the Change cover sheet's order; a picture is its name, and a name with "booklet" is a 2:1 spread. */ groups?: string; /** The shown picture, `Source:name` (the first unless given). */ selected?: string; /** The release's cover, `Source:name`, drawn as artwork seeded by `album`. */ cover?: string; album?: string; /** Each picture's artwork seed, in order, where a board's other lists draw the same files under their own seeds. */ seeds?: string; /** Sources whose picture list this device has not stored: each a name and a spinner. */ unknown?: string; /** Sources whose pictures are still downloading: grey tiles that pulse. */ loading?: string; /** The words Live Text reads in the shown picture, lines split by `|`. */ text?: string; /** Where those words are, `left,top,width,height` in percent of the picture; `text` needs it. */ textBox?: string; state?: 'loading' | 'failed'; /** The share of the picture's file read, 0 to 1, while loading. */ share?: number; details?: boolean }): React.ReactElement;
export declare function MacLightboxCaption(props: { /** The shown picture's name. */ label: string; /** The line for Discogs' data notice, when a picture of the gallery is from Discogs: `shown` draws the notice, `kept` keeps its height. */ discogs?: 'shown' | 'kept' }): React.ReactElement;
export declare function MacStorageBand(props: { state?: 'local' | 'pinned' | 'cloud' | 'uploading' | 'waiting' | 'on' | 'onlyOn'; place?: string; missing?: string; changed?: string; download?: 'queued' | 'downloading' | 'waiting' | 'failed'; moveToThisDevice?: 'queued' | 'moving' | 'failed'; reason?: string; progress?: number; actions?: string }): React.ReactElement;
export declare function Stars(props: { value?: number; size?: number; who?: string }): React.ReactElement;
/** A rating under the Heart system, read-only: filled when `on` (three stars or more). */
export declare function Heart(props: { /** macOS and the iPhone draw the SF Symbol, Android the Material one. */ set?: 'mac' | 'ios'; on?: boolean; size?: number }): React.ReactElement;
export declare function Avatar(props: { name: string; image?: string; size?: number; android?: boolean }): React.ReactElement;
export declare function AndroidListRow(props: { title: string; sub?: string; album?: string; trailing?: string }): React.ReactElement;

// ---- Logo and app icons ----

/** The logo in one of its three forms: pair is the sheep over the word, sheep the sheep alone, word the word alone, small the drawing for 32 pixels and under. size is the sheep's width. */
export declare function Logo(props: { kind?: 'pair' | 'inline' | 'sheep' | 'word' | 'small'; size?: number; bob?: boolean; glow?: boolean; /** Sets the sheep's slot in whole pixels, as Compose does. */ android?: boolean }): React.ReactElement;
/** An app icon as a platform shows it. macOS, iOS and Android put the sheep on the pale pink tile; Windows and Linux show it with no tile. mask is Android's launcher shape. */
export declare function AppIcon(props: { platform?: 'macos' | 'ios' | 'android' | 'windows' | 'linux'; size?: number; mask?: 'circle' | 'squircle' | 'rounded'; /** Adds the shadow that macOS draws under the alert icon. */ shadow?: boolean }): React.ReactElement;

// ---- Pieces that several screens share ----

/** The welcome window's first choices when this Mac has no library: Create new library…, Scan code and Enter code. */
export declare function MacWelcomeActions(props: {}): React.ReactElement;
/** The welcome screen's first choices when this device has no library: Scan code and Enter code. */
export declare function AndroidWelcomeActions(props: {}): React.ReactElement;

/** The libraries on this Mac, as the welcome window lists them, with Add library… under them. state: '' (both open), removing (bae is leaving the first), open-failed (the first could not open), unreadable or damaged-join (a third row bae cannot read). */
export interface MacWelcomeLibraryListProps { state?: '' | 'removing' | 'open-failed' | 'unreadable' | 'damaged-join'; resetFrom?: string }
export declare function MacWelcomeLibraryList(props: MacWelcomeLibraryListProps): React.ReactElement;
/** The libraries on this device, as the welcome screen lists them, with Add library as the card's last row. */
export interface AndroidWelcomeLibraryListProps { state?: '' | 'removing' | 'unreadable' | 'damaged-join' }
export declare function AndroidWelcomeLibraryList(props: AndroidWelcomeLibraryListProps): React.ReactElement;

/** The welcome window's content: the logo over "Your music, everywhere", then MacWelcomeLibraryList (state) and children under them. empty: no library yet, so a larger logo sits over MacWelcomeActions. */
export interface MacWelcomeHomeProps { empty?: boolean; state?: MacWelcomeLibraryListProps['state']; resetFrom?: string; children?: React.ReactNode }
export declare function MacWelcomeHome(props: MacWelcomeHomeProps): React.ReactElement;
/** The welcome screen's content, as MacWelcomeHome's; empty puts AndroidWelcomeActions at the bottom. */
export interface AndroidWelcomeHomeProps { empty?: boolean; state?: AndroidWelcomeLibraryListProps['state']; children?: React.ReactNode }
export declare function AndroidWelcomeHome(props: AndroidWelcomeHomeProps): React.ReactElement;

/** The library's restore code in Settings, hidden but for its ends until shown, with Show or Hide, Print… and Copy. s3 adds that an S3 library also needs its key; keptOn names the computer that keeps the library, which the code needs. */
export interface RestoreCodeProps { shown?: boolean | 'true'; s3?: boolean | 'true'; keptOn?: string }
export declare function MacRestoreCode(props: RestoreCodeProps): React.ReactElement;
export declare function AndroidRestoreCode(props: RestoreCodeProps): React.ReactElement;

/** An S3 library's cloud home in Settings: provider, endpoint, region, bucket and the access key ID with Replace key. oldKey: the key just replaced, which a notice asks the person to delete. */
export interface CloudHomeProps { keyId?: string; oldKey?: string }
export declare function MacCloudHome(props: CloudHomeProps & { provider?: 's3' | 'dropbox' | 'onedrive' | 'icloud'; endpoint?: string; region?: string; bucket?: string; account?: string; folder?: string; bare?: boolean }): React.ReactElement;
export declare function AndroidCloudHome(props: CloudHomeProps): React.ReactElement;

/** The Sync settings of a library kept on this Mac: the networks devices reach it on, its port, its external address, and what stops them. relay adds the switch for bae's relay. */
export interface MacKeptHereProps { network?: string; addresses?: string | { text: string; after?: string }[]; port?: string; external?: string; externalInvalid?: boolean; problem?: 'port-taken' | 'network-gone' | 'failed' | 'firewall' | 'firewall-wifi' | 'not-announced' | 'local-network-off'; relay?: 'off' | 'on'; open?: boolean; items?: string; chosen?: string; menuRight?: number }
export declare function MacKeptHere(props: MacKeptHereProps): React.ReactElement;

/** The computer that keeps the library, on its other devices, and how this device reaches it. bare: the one row Kept on. */
export interface KeptOnProps { name: string; via?: 'local' | 'internet' | 'relay'; bare?: boolean }
export declare function MacKeptOn(props: KeptOnProps): React.ReactElement;
export declare function AndroidKeptOn(props: KeptOnProps): React.ReactElement;

/** The two fields of an S3 access key. focus names the focused field (secret by default); refused shows that S3 storage turned the key down. */
export interface S3KeyFieldsProps { keyId?: string; secret?: string; refused?: boolean | 'true'; focus?: 'id' | 'secret' }
export declare function MacS3KeyFields(props: S3KeyFieldsProps): React.ReactElement;
export declare function AndroidS3KeyFields(props: S3KeyFieldsProps): React.ReactElement;

/** The S3 storage form for a new library, with Cancel and Set up. error says what S3 storage refused, where it refused it. */
export interface MacS3FormProps { error?: 'none' | 'key' | 'denied' | 'region' | 'bucket' | 'occupied' }
export declare function MacS3Form(props: MacS3FormProps): React.ReactElement;

/** The folder picker for a Dropbox or OneDrive library, with New folder…, Look again, Cancel and Set up. */
export interface MacFolderPickerProps { provider?: 'dropbox' | 'onedrive'; state?: 'list' | 'naming' | 'taken' | 'made' | 'notEmpty' | 'empty' }
export declare function MacFolderPicker(props: MacFolderPickerProps): React.ReactElement;

/** The invite form's fields: the account email, or on S3 the key the person joins with, then their role and how long the invite lasts. */
export interface MacInviteFieldsProps { storage?: 'dropbox' | 'onedrive' | 'icloud' | 's3' | 'computer'; keyOwner?: 'theirs' | 'mine' }
export declare function MacInviteFields(props: MacInviteFieldsProps): React.ReactElement;
export interface AndroidInviteFieldsProps { storage?: 'dropbox' | 'onedrive' | 's3' | 'computer'; keyOwner?: 'theirs' | 'mine' }
export declare function AndroidInviteFields(props: AndroidInviteFieldsProps): React.ReactElement;

/** How the library syncs: the status in its tone, what caused it (cause) with the time left before sync tries again under it (countdown), a button that does it (fix), and when this device last synced. */
export interface SyncStatusProps { status: string; tone?: '' | 'success' | 'warning' | 'danger'; cause?: string; countdown?: string; fix?: string; lastSynced?: string }
export declare function MacSyncStatus(props: SyncStatusProps): React.ReactElement;
export declare function AndroidSyncStatus(props: SyncStatusProps): React.ReactElement;

/** The Save as panel's Format line: "Format:" and the format pop-up; value, open, items and chosen are MacPopUpButton's. */
export interface MacSavePanelFormatProps { value: string; open?: boolean; items?: string; chosen?: string }
export declare function MacSavePanelFormat(props: MacSavePanelFormatProps): React.ReactElement;
/** A search or filter field: the magnifier, then the text. kind search is the title bar's rounded field, filter a toolbar's 160pt field, inline a field with no box that fills the rest of its row. label names it and shows while it is empty. off dims a field that has nothing to filter. */
export declare function MacSearchField(props: { kind?: 'search' | 'filter' | 'inline'; label?: string; value?: string; focused?: boolean; off?: boolean }): React.ReactElement;
/** A ring that fills clockwise from the top with value, from 0 to 1, in the accent, or turns a quarter arc with turns. label names it for VoiceOver. */
export declare function MacProgressRing(props: { value?: number | string; turns?: boolean; label?: string; stage?: boolean }): React.ReactElement;
/** Found, Imported and Skipped, each a tab with its count; tab is the open one. */
export declare function MacImportTabs(props: { tab?: 'Found' | 'Imported' | 'Skipped'; found?: string; imported?: string; skipped?: string }): React.ReactElement;
/** The import list's filter row: the Filter field, the narrowed count, the identifying ring, importing, scanning and the ⋯ menu with its filter dot. */
export declare function MacImportFilterRow(props: { filter?: string; narrowed?: string; identifying?: number | string; importing?: boolean; /** The share, from 0 to 1, of the folders the scans listed that they have read, on a ring. */ scanning?: number; filtered?: boolean }): React.ReactElement;
/** The release a folder holds, beside its cover in the import pane: title (or the placeholder), artist, facts line, audio line. */
export declare function MacImportReleaseSummary(props: { title?: string; placeholder?: boolean; artist?: string; edition?: string; copy?: string; audio?: string }): React.ReactElement;
/** A way to answer a folder that waits on you: a small button over the line saying what it does. */
export declare function MacAnswerAction(props: { title: string; subtitle: string; off?: boolean }): React.ReactElement;
/** A catalog a typed search still waits on: searching, or failed with Retry. */
export declare function MacSearchSourceLine(props: { catalog?: string; failed?: boolean; reason?: string }): React.ReactElement;
/** The Import section before any folder is added: the line, Import folder… and, without a Discogs key, Add Discogs key…. */
export declare function MacImportEmptyState(props: { discogs?: boolean }): React.ReactElement;
/** The Import window's content: the list column (the first child) beside the pane (the other children). noSelection draws the pane's Select a folder state instead. */
export declare function MacImportWindow(props: { noSelection?: boolean; children?: React.ReactNode }): React.ReactElement;
/** A field drawn as its value until the pointer is over it or it has focus. large sets it in the album title's size; quiet draws its value in the tertiary colour. */
export declare function MacInlineField(props: { label: string; value?: string; placeholder?: string; large?: boolean; quiet?: boolean; fit?: boolean }): React.ReactElement;
/** A ruled heading over a part of a form: Release, Images, Files, Credits. */
export declare function MacFormHeading(props: { children?: React.ReactNode }): React.ReactElement;
/** The release editor's top row: Identify with Automatic, Search and the Metadata menu, then the action row: where the import goes and Import or Retry import, or Cancel once something changed and Save. */
export declare function MacIdentifyBar(props: ({ actions?: 'import'; untitled?: number; blank?: boolean; retry?: boolean; cloud?: boolean; to?: string } | { actions: 'save'; changed?: boolean; reading?: string; /** The share, from 0 to 1, of the release's audio a save has measured, on a ring; the bar is off while it shows. */ measured?: number; /** The editor reads a picked release before it applies it, which turns the bar off. */ applying?: string })): React.ReactElement;
/** An artist field: a button showing the artists and their Library or New chip, drawn as its value until the pointer is over it. */
export declare function MacAlbumArtistField(props: { artist?: string; chip?: 'Library' | 'New'; placeholder?: string; inherited?: boolean; secondary?: boolean; column?: boolean }): React.ReactElement;
/** The Album pop-up showing the album as it stands; open draws its menu: that album, New album, Use the release's album, Choose another album. */
export declare function MacAlbumPicker(props: { album: string; inLibrary?: boolean; picked?: boolean; open?: boolean }): React.ReactElement;
/** The release's cover beside its album title, album artist and album year, then its children: the audio line and the album picker. */
export declare function MacReleaseIdentity(props: { cover?: string; title?: string; artist?: string; artistChip?: 'Library' | 'New'; year?: string; children?: React.ReactNode }): React.ReactElement;
/** The release's fields under a Release heading: Year, Media, Label with catalog number, Country, Barcode, Status, Packaging and Details. */
export declare function MacReleaseFields(props: { year?: string; media?: string; labels?: string; country?: string; countryOpen?: string; barcodes?: string; status?: string; packaging?: string; details?: string }): React.ReactElement;
/** One file of a release: name and size; kind opens (a button that opens it), audio (with Play) or other; damaged says why the file is damaged. */
export declare function MacReleaseFileRow(props: { name: string; size?: string; kind?: 'opens' | 'audio' | 'other'; damaged?: string }): React.ReactElement;
/** One identifier the files state: label and value, or a dash, in the look off, on or found; or the title search's fields ("Artist=…,Title=…"). */
export declare function MacIdentifierChip(props: { label?: string; value?: string; state?: 'off' | 'on' | 'found' | 'dash'; /** What follows the value while a lookup of it is out or has failed. */ trailing?: 'searching' | 'reading' | 'waiting' | 'failed'; /** Why the lookup failed, on the warning's hover. */ reason?: string; toggles?: boolean; fields?: string; moreShown?: boolean; moreOpen?: boolean }): React.ReactElement;
/** A pressing fact, each record's value followed by its catalog when the records differ ("1992:MusicBrainz|1993:Discogs"). */
export declare function MacSourcedValue(props: { value: string }): React.ReactElement;
/** One bulk action with how many selected folders it applies to; a child sits before the count. */
export declare function MacBulkActionRow(props: { icon: string; label: string; count?: number; strong?: boolean; children?: React.ReactNode }): React.ReactElement;
export declare function MacTransport(props: { playing?: boolean; waiting?: boolean; shuffle?: boolean; repeat?: boolean }): React.ReactElement;
export declare function MacVolumeSlider(props: { volume?: number; /** The receiver that sets the volume, when it takes none from bae. */ noVolume?: string }): React.ReactElement;
export declare function MacSectionTabs(props: { section?: 'Library' | 'Import' }): React.ReactElement;
export declare function MacActivityButton(props: { state?: 'moving' | 'attention' | 'paused'; progress?: number | string }): React.ReactElement | null;
export declare function MacAvatarButton(props: { name?: string; image?: string }): React.ReactElement;
export interface MacTitleBarProps { section?: 'Library' | 'Import'; search?: string; searchFocused?: boolean; sync?: 'moving' | 'attention' | 'paused'; syncProgress?: number | string; avatar?: string; avatarImage?: string }
export declare function MacTitleBar(props: MacTitleBarProps): React.ReactElement;
export declare function MacTrackLead(props: { position?: string; hover?: boolean; current?: boolean; playing?: boolean }): React.ReactElement;
export declare function MacReleasePicker(props: { releases?: string; selected?: string }): React.ReactElement | null;
/** A help tag: the short words macOS shows under a control the pointer rests on. */
export interface MacHelpTagProps { text?: string; children?: React.ReactNode }
export declare function MacHelpTag(props: MacHelpTagProps): React.ReactElement;
export interface MacAlbumHeaderProps { title: string; artist?: string; year?: string; releases?: string; release?: string; /** Where the files are when only another device holds them; Play gives way to an inert Not on this device. */ unplayable?: string; /** Draws the help tag that names the device. */ unplayableHover?: boolean; options?: string; optionsOpen?: boolean; highlighted?: string; rating?: number | string; ratingWho?: string; /** The library's rating system for albums: `heart` shows one heart at three stars or more in place of the rating, `none` shows no rating. */ ratingSystem?: 'stars' | 'heart' | 'none'; /** The release lines under the artist, one per entry, separated by semicolons. */ lines?: string; /** Leaves out Play, Details and the ⋯ menu, as the Details sheet draws the head. */ noActions?: boolean; /** The library lacks the album: Not in your library stands where the actions would be. */ notInLibrary?: boolean; }
export declare function MacAlbumHeader(props: MacAlbumHeaderProps): React.ReactElement;
export declare function MacSortPill(props: { field: string; direction?: 'up' | 'down'; removable?: boolean }): React.ReactElement;
export declare function MacPersonTag(props: { name: string; /** A playlist header's owner line. */ strong?: boolean }): React.ReactElement;
export declare function MacPlaylistHeader(props: Omit<MacPlaylistPageProps, 'children'>): React.ReactElement;
export declare function MacArtistAlbumGrid(props: { children?: React.ReactNode }): React.ReactElement;
export declare function MacCoverTile(props: { name: string; image?: string; detail?: string; ratio?: number; cover?: boolean; selected?: boolean }): React.ReactElement;
export declare function MacCoverPreview(props: { name?: string; image?: string; ratio?: number; source?: string; position?: number; count?: number; saved?: boolean; empty?: boolean }): React.ReactElement;
export declare function MacThumbnailStrip(props: { /** `Source:picture,picture;Other source:picture`, in the Change cover sheet's order; a picture is its name, and a name with "booklet" is a 2:1 spread. */ groups?: string; /** The shown picture, `Source:name` (the first unless given). */ selected?: string; /** The release's cover, `Source:name`, drawn as artwork seeded by `album`. */ cover?: string; album?: string; /** Each picture's artwork seed, in order, where a board's other lists draw the same files under their own seeds. */ seeds?: string; /** Sources whose picture list this device has not stored: each a name and a spinner. */ unknown?: string; /** Sources whose pictures are still downloading: grey tiles that pulse. */ loading?: string }): React.ReactElement;
export declare function MacStorageState(props: { state?: 'local' | 'pinned' | 'cloud' | 'on' | 'onlyOn'; place?: string }): React.ReactElement;
export interface AndroidLibraryHeaderProps { view?: string; collapsed?: boolean; searching?: boolean; search?: string; sync?: 'moving' | 'attention' | 'paused'; syncProgress?: number | string; avatar?: string; avatarImage?: string }
export declare function AndroidLibraryHeader(props: AndroidLibraryHeaderProps): React.ReactElement;
export declare function AndroidSearchBar(props: { search?: string }): React.ReactElement;
export declare function AndroidActivityButton(props: { state?: 'moving' | 'attention' | 'paused'; progress?: number | string }): React.ReactElement | null;
export declare function AndroidTransport(props: { playing?: boolean; waiting?: boolean; /** The full player's. */ large?: boolean }): React.ReactElement;
export declare function AndroidNowPlayingTrack(props: { title: string; artist?: string; album?: string; noCover?: boolean }): React.ReactElement;
export declare function AndroidTrackLead(props: { position?: string; time?: string; current?: boolean; playing?: boolean }): React.ReactElement;
/** A grey bar where text or a picture will be while it loads. */
export declare function MacPlaceholderLine(props: { width: number | string; height: number | string; radius?: number | string; fixed?: boolean }): React.ReactElement;
/** The Settings window's list of panes, with the traffic lights inside it. */
export declare function MacSettingsSidebar(props: { pane?: string; status?: string; statusLabel?: string; statusPane?: string; statusTone?: string; keptHere?: boolean }): React.ReactElement;
/** A Settings pane's heading, with the back button on a page inside a pane. */
export declare function MacPageHeading(props: { title: string; back?: string }): React.ReactElement;
/** One value of a file name pattern, as macOS's token field draws it. */
export declare function MacToken(props: { children?: React.ReactNode }): React.ReactElement;
/** A red line under a field that says what is wrong. */
export declare function MacErrorLine(props: { children?: React.ReactNode }): React.ReactElement;
/** A transfer in the Activity panel: label, count or hold, Pause or Resume, bar. */
export declare function MacTransferLine(props: { label: string; count?: string; progress?: number | string; pausable?: boolean; paused?: boolean }): React.ReactElement;
/** A transfer in Android's Activity sheet. */
export declare function AndroidTransferLine(props: { label: string; count?: string; progress?: number | string; pausable?: boolean; paused?: boolean; opens?: boolean }): React.ReactElement;
/** A release's files in its Storage sheet: "name|audio|size|kind" per file, separated by semicolons. */
export declare function MacReleaseFileTable(props: { files: string; sort?: string }): React.ReactElement;
/** Label and value pairs in two columns. */
export declare function MacFactsGrid(props: { facts: string | [string, string | undefined][]; numeric?: string; wide?: boolean }): React.ReactElement;
/** One transfer queue's rate or hold under the Storage Manager's list, with Pause or Resume. */
export declare function MacTransferQueueRate(props: { kind: 'uploads' | 'pins' | 'exports'; rate?: string; wait?: string }): React.ReactElement;
/** The Storage Manager's toolbar. */
export declare function MacStorageToolbar(props: { filter?: string; filters?: string; search?: string; inspector?: boolean; disabled?: boolean }): React.ReactElement;
/** One kind in a storage legend: dot, label, size. */
export declare function MacUsageKey(props: { label: string; size: string }): React.ReactElement;
/** One kind in a storage legend on Android. */
export declare function AndroidUsageKey(props: { label: string; size: string }): React.ReactElement;
export interface AndroidTopBarProps { title?: string; back?: boolean; backLabel?: string; menu?: string; more?: string }
export declare function AndroidTopBar(props: AndroidTopBarProps): React.ReactElement;
export interface MacSidePaneHeaderProps { tab?: 'Queue' | 'Playlists' | 'History'; back?: string }
export declare function MacSidePaneHeader(props: MacSidePaneHeaderProps): React.ReactElement;
export interface AndroidVolumeSliderProps { value?: number | string }
export declare function AndroidVolumeSlider(props: AndroidVolumeSliderProps): React.ReactElement;
export interface AndroidPlaceholderLineProps { width: number | string; height: number | string; radius?: number | string; fixed?: boolean }
export declare function AndroidPlaceholderLine(props: AndroidPlaceholderLineProps): React.ReactElement;
export interface AndroidPlaylistHeaderProps { name: string; facts?: string; covers?: string }
export declare function AndroidPlaylistHeader(props: AndroidPlaylistHeaderProps): React.ReactElement;
export interface AndroidPinsAtOnceProps { selected?: number | string; limit?: number | string }
export declare function AndroidPinsAtOnce(props: AndroidPinsAtOnceProps): React.ReactElement;
export interface AndroidLightboxProps { /** `Source:picture,picture;Other source:picture`, in the Change cover sheet's order; a picture is its name, and a name with "booklet" is a 2:1 spread. */ groups?: string; /** The shown picture, `Source:name` (the first unless given). */ selected?: string; /** The release's cover, `Source:name`, drawn as artwork seeded by `album`. */ cover?: string; album?: string; /** Each picture's artwork seed, in order, where a board's other lists draw the same files under their own seeds. */ seeds?: string; /** Sources whose picture list this device has not stored: each a name and a spinner. */ unknown?: string; /** Sources whose pictures are still downloading: grey tiles that pulse. */ loading?: string; state?: 'loading' | 'failed'; /** The share of the picture's file read, 0 to 1, while loading. */ share?: number; details?: boolean; /** A failure that trying again does not mend: no Retry. */ final?: boolean }
export declare function AndroidLightbox(props: AndroidLightboxProps): React.ReactElement;
export interface AndroidLightboxCaptionProps { label?: string; /** The line for Discogs' data notice in a gallery with a Discogs picture: the notice, or its height kept empty. */ discogs?: 'shown' | 'kept' }
export declare function AndroidLightboxCaption(props: AndroidLightboxCaptionProps): React.ReactElement;
export declare function AndroidThumbnailStrip(props: { /** `Source:picture,picture;Other source:picture`, in the Change cover sheet's order; a picture is its name, and a name with "booklet" is a 2:1 spread. */ groups?: string; /** The shown picture, `Source:name` (the first unless given). */ selected?: string; /** The release's cover, `Source:name`, drawn as artwork seeded by `album`. */ cover?: string; album?: string; /** Each picture's artwork seed, in order, where a board's other lists draw the same files under their own seeds. */ seeds?: string; /** Sources whose picture list this device has not stored: each a name and a spinner. */ unknown?: string; /** Sources whose pictures are still downloading: grey tiles that pulse. */ loading?: string }): React.ReactElement;
export interface AndroidSidePauseProps { kind?: 'side' | 'disc'; label?: string; countdown?: number | string; unchecked?: boolean }
export declare function AndroidSidePause(props: AndroidSidePauseProps): React.ReactElement;
export interface AndroidErrorLineProps { children?: React.ReactNode }
export declare function AndroidErrorLine(props: AndroidErrorLineProps): React.ReactElement;
export interface AndroidItemProps { lead?: React.ReactNode; trail?: React.ReactNode; children?: React.ReactNode }
export declare function AndroidItem(props: AndroidItemProps): React.ReactElement;
/** Material's HorizontalDivider: a 1dp line across the screen or list. */
export declare function AndroidDivider(): React.ReactElement;
/** The album page's Files: the files no track plays from, under the Files eyebrow (files: "name|kind" entries separated by semicolons). */
/** The camera screen that scans a restore code or an invite: the camera's picture, and at its foot the instructions over Cancel. */
export declare function AndroidQRScanner(props: { instructions?: string; width?: number | string; height?: number | string }): React.ReactElement;
/** The camera's picture in the Scan a code sheet: starting, camera access off, no camera, or the picture. */
export declare function MacQRScanner(props: { state?: 'starting' | 'denied' | 'unavailable' | 'camera' }): React.ReactElement;

/** The Details sheet's content, for a large MacSheet: the album's title and artist, then the release's facts, catalogs and files at the left and its credits at the right. */
export interface ReleaseDetailsProps { title: string; artist?: string; /** "label|value" entries separated by semicolons. */ release?: string; /** Catalog names, comma-separated, each a link. */ catalogs?: string; /** "name|role|tracks" entries; no tracks: the credit covers every track. */ musicians?: string; /** "title|composers|tracks" entries; "+" starts a part of the work above. */ works?: string; production?: string; other?: string; /** Names with no page, comma-separated, drawn as plain text. */ plain?: string; /** The link drawn under the pointer. */ hover?: string; /** The release shows data from Discogs: the notice under the catalogs. */ discogsNotice?: boolean; /** The head of an album the library lacks. */ notInLibrary?: boolean; /** The page of an album the library lacks, in place of the sheet: no Done and no padding of its own. */ page?: boolean; /** The album's tracks on that page, between the head and the credits. */ children?: React.ReactNode }
export interface MacSiteLinksProps { /** Site names, comma-separated, in order. */ links?: string }
export declare function MacSiteLinks(props: MacSiteLinksProps): React.ReactElement;
export declare function MacReleaseDetails(props: ReleaseDetailsProps): React.ReactElement;
/** The notice "Data provided by Discogs." next to data from Discogs: one link to the page that has the data, wrapping where its width is short. */
export declare function MacDiscogsDataNotice(props: { /** Drawn under the pointer. */ hover?: boolean; /** On the lightbox's dark ground. */ stage?: boolean }): React.ReactElement;
/** The notice "Data provided by Discogs." as the Windows and Linux app draws it. */
export declare function GpuiDiscogsDataNotice(props: { /** Drawn under the pointer. */ hover?: boolean; /** On the lightbox's dark ground. */ stage?: boolean }): React.ReactElement;
/** The release's details on a phone's album page, under its last track: the release lines, the credits and the links. */
export interface PhoneReleaseDetailsProps { /** "label|value" entries separated by semicolons. */ release?: string; /** Site names, comma-separated, each a link. */ catalogs?: string; /** "name|role|tracks" entries; no tracks: the credit covers every track. */ musicians?: string; /** "title|composers|tracks" entries; "+" starts a part of the work above. */ works?: string; production?: string; other?: string; /** The release shows data from Discogs: the notice under the links. */ discogsNotice?: boolean }
export declare function AndroidReleaseDetails(props: PhoneReleaseDetailsProps): React.ReactElement;
export declare function IosReleaseDetails(props: PhoneReleaseDetailsProps): React.ReactElement;
/** The notice "Data provided by Discogs." next to data from Discogs: one link to the page that has the data, wrapping where its width is short. */
export declare function IosDiscogsDataNotice(props: { /** On the lightbox's dark ground. */ stage?: boolean }): React.ReactElement;
export declare function AndroidDiscogsDataNotice(props: { /** On the lightbox's dark ground. */ stage?: boolean }): React.ReactElement;
/** A track's credits: its title and number, its work, and the Musicians and Production credits that cover it. */
export interface TrackCreditsProps { title: string; position: number | string; works?: string; musicians?: string; production?: string; plain?: string }
export declare function MacTrackCredits(props: TrackCreditsProps & { top?: number; bottom?: number; right?: number; arrow?: number }): React.ReactElement;
export declare function AndroidTrackCredits(props: TrackCreditsProps & { top?: number }): React.ReactElement;
export declare function IosTrackCredits(props: TrackCreditsProps): React.ReactElement;
