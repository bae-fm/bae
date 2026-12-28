# bae

**This document is a draft.** bae's design still changes often, and parts of
this text are wrong. bae's coding rules (the rules its developers and agents
follow) outrank this document: where it states a shape or a behavior that a
rule forbids, the rule holds and the text here is a mistake.

When work that bae's author asked for or decided differs from this text, edit
this document in the commit that does the work, and ask no one. The same holds
in these cases:

- An app differs from its board. Change the app to match the board, unless the
  agent that finds the difference judges that the app is right: that agent then
  redraws the board.
- An app and its board differ on a behavior that neither the board nor this text
  settles. Pick the behavior that makes sense, and make the app and the board
  agree.
- Working code does something sensible, and this text differs only on a detail,
  such as how a person reaches the same outcome. Edit the text to say what the
  code does.
- bae's project instructions have agents settle the choice, as they do for many
  choices in the iOS app. Settle it as they say.

Any other change that nobody decided goes to bae's author: say which text looks
wrong and why, offer the edit, and make it only after the author agrees.

bae is a music library and player for a household. It plays the household's
own files, describes them with what MusicBrainz and Discogs say about them, and
keeps one library on every device the household owns. The spec explains what
bae does and says, for someone deciding how bae should behave or changing it.
The boards and design system describe how the screens look.

bae keeps its data in SQLite and syncs it through
[coven](https://github.com/bae-fm/coven). This document does not repeat how
coven works. Where bae relies on coven's rules, it links to the section of
[coven's spec](https://github.com/bae-fm/coven/blob/main/spec/coven.md) that
explains them.

The examples follow one household. Ana, Ben and Carol share a library called
Household, stored in a Dropbox folder. Each has a laptop and a phone. Dan joins
later. Their records:

- **Ana's CD rip.** A 1979 CD of *Album Title* by *Artist Name*, ripped to one
  FLAC file per track with a CUE sheet and a rip log. The back of the case
  prints the barcode 0 12345 67890 5 and the catalog number LBL-1001.
- **Ben's download.** The same album, bought as MP3s from a download store.
- **Carol's box.** *Box Set Title*, two CDs, each ripped to one FLAC disc
  image with its CUE sheet, in folders `CD1/` and `CD2/`.
- **Ben's vinyl rip.** A 2×Vinyl rip of *Double Album Title*, at 96 kHz, one
  FLAC per track, sides A to D.

Names of artists, albums and songs in this document are placeholders. The
words bae puts on screen, and what each means, are in [words.md](words.md).

## Contents

- [1. What bae is](#1-what-bae-is)
- [2. Library](#2-library)
- [3. Import](#3-import)
- [4. Files](#4-files)
- [5. People](#5-people)
- [6. Sync](#6-sync)
- [7. Playback](#7-playback)
- [8. Servers](#8-servers)
- [9. Across the apps](#9-across-the-apps)
- [11. Crates and conventions](#11-crates-and-conventions)
- [Appendix A. Schema](#appendix-a-schema)
- [Appendix B. Synced tables](#appendix-b-synced-tables)
- [Appendix C. Settings](#appendix-c-settings)
- [Appendix D. Subsonic endpoints](#appendix-d-subsonic-endpoints)
- [Appendix E. MCP tools](#appendix-e-mcp-tools)
- [Appendix G. Errors and states](#appendix-g-errors-and-states)
- [Appendix H. Catalogs and vocabularies](#appendix-h-catalogs-and-vocabularies)

---

## 1. What bae is

A household's music is scattered. Ana's rips sit on her laptop, Ben's downloads
on his, and Carol's box set on an external drive. Tags are wrong or missing.
Nobody can play another's records, and nothing says that Ana's FLAC rip and
Ben's MP3s are the same album.

bae solves this in four steps:

- **It plays the household's own music.** bae is a music library and player for
  a household. The macOS, Windows, Linux, iOS and Android apps play the files the
  household already has. bae offers no music store or streaming catalog.
- **It looks folders up.** bae can look up a folder of audio files on
  MusicBrainz and Discogs. A match links the album, its edition and its artists
  to their entries there. Those entries link on to other linked data, such as
  Wikidata, so a release in bae can name its page on many catalogs at once.
- **It keeps the files where they are.** Ana's FLAC files stay in her music
  folder. bae reads them, measures them and plays them; it never copies, moves
  or rewrites them (§3, §4).
- **It syncs the library.** The library syncs between the household's devices
  using coven, through cloud storage the household already pays for. There is
  no bae server (§6).

### 1.1 Desktops and phones

Not every device does every job. A desktop finds, identifies and imports
releases. A phone browses, downloads and plays them.

| | Desktop (macOS; Windows and Linux) | Phone (Android; iOS) |
|---|---|---|
| Watch folders and import | yes | no |
| Identify on MusicBrainz and Discogs | yes | no |
| Edit a release's metadata | yes | no |
| Browse, search, play | yes | yes |
| Pin a release for offline play | yes | yes |
| Play on AirPlay and Chromecast receivers | yes | yes |
| Play on UPnP receivers | yes | Android; iOS once Apple grants bae the multicast entitlement (§ Play on other devices) |
| Subsonic and MCP servers | yes | no |
| Export and save files | yes | no |

The macOS app is the full desktop app. The Windows and Linux app,
`apps/bae-gpui`, is a Rust program drawn with GPUI. On Linux it serves both
Wayland and X11: it opens its window on Wayland when `WAYLAND_DISPLAY` names a
display, and otherwise on X11 when `DISPLAY` names one. At launch it opens a
window titled "bae" with the chosen tone's background in light or dark mode.
The window centres a spinner with the translated message “Finding your libraries…”.
While bae opens or closes a library, a spinner names the operation until a
step arrives. The stage then shows the step's name and progress.
The app opens the first listed library when it can open as it stands. The
main window then shows the library's albums. With no
library open, the window shows the welcome: bae's logo, “Your music,
everywhere” and the libraries on this computer, with **Create new library…**,
**Scan code** and **Enter code** when it has none. The two code actions open the
Mac's sheets and steps, the scanner included, and a join or restore under way
goes on as the welcome first shows (§5.6). The name of the computer is the name this device goes
by in a library it creates. The welcome says above the rest why this build
cannot sign in to Dropbox or OneDrive, when it cannot. A library that failed to
open says why under its row, with **Retry** when the same open can get past the
failure. A failed read of the libraries and a removal that left files on this
computer each say why, with **Retry**. On a Mac, Windows and Linux, the welcome
states a failed read of the libraries once. After a launch that could not read
the libraries, **Retry** shows *Finding your libraries…* while bae reads them
again. An alert reports a close that failed (§9.1).

On Windows and Linux, bae draws the caption when the desktop uses client
decorations. Its buttons minimize, maximize or restore, and close the window.
The blank caption can move the window, open the desktop window menu, or
toggle maximize on a double-click. Interactive controls in the caption keep
their own pointer and keyboard actions. The desktop handles edge resizing
and window transitions. Windows supplies Snap through the caption's maximize
button. When Linux supplies server decorations, the desktop draws the caption
and resize handles.

bae rounds the corners of a window whose frame it draws, and draws a line
around it. A maximized or full-screen window has square corners and no line.
On Linux, a window that the desktop tiles has a square corner wherever one of
the corner's two edges is tiled, in each part that draws into that corner.

On Windows and Linux, one player runs for the person's home directory. A
later launch of the same edition asks the desktop to bring the main window
forward or reopen it. The player queues launches that arrive while its window
starts and handles them in the order it accepted them. If the other edition
is running, the new launch asks the person to quit it. If the running player
exits before it accepts the launch, the later launch can start a new player
after the old one releases its lock. If delivery fails, the later launch
shows what to do and offers the cause under Details. If the player may have
accepted the launch, the notice asks the person to check whether the player
window came forward before trying again. If the running player stops
accepting later launches, it stays open and shows how to restore reopening.
If the player accepts a launch but cannot open its main window, it shows
“Could not reopen” and offers the cause under Details. It still accepts
later launches.

A launch of the Windows and Linux app can name folders to import. The player
takes them in once its library is open (§3.1): it reads a relative path from
the launch's folder and a `file:` address on this computer as its path, and
says that another address is not a folder on this computer. While it finds,
opens, closes or resets a library, as in the launch that names the folders, the
folders wait, and the player takes them into the library that is then open.
While no library is open, as at the welcome view, the app says to open one and
takes in none of them. During an update's install on Windows, bae does not take
in a folder whose name isn't valid Unicode (Appendix C).

Opening the macOS app while it runs, as a click on its Dock icon does, brings
its open windows forward. When no window is open, the app opens its main window.

The macOS app takes in the folders that macOS opens with it, from Finder's Open
With or a drop on its Dock icon (§3.1). While it finds, opens, closes or resets
a library, as in the launch that such a folder starts, the folders wait, and
the app takes them into the library that is then open. While no library is open,
as at the welcome view, the app says in an alert to open one and add the folder
again, and takes in none of them.

The Windows and Linux app draws the macOS app's
screens with the same layout, colours and controls, with these differences:

- The app loads Inter Variable, upright and italic, before the first layout. It
  bundles Noto Sans Arabic, Noto Sans Hebrew, Droid Sans Mono and Noto Sans
  faces for Simplified Chinese, Traditional Chinese, Japanese and Korean. The
  app prefers the translation's CJK face among the CJK fallbacks.
- The app draws its glyphs from Material Symbols, because Apple licenses SF
  Symbols for Apple's platforms only. A status glyph takes its name from the
  state it represents when it appears without a label.
- The desktop logo shows the sheep and word above and below one another.
  The logo exposes one image named bae. The word's width rounds to a whole
  point. In the floating variant the sheep and word rise and fall over six
  seconds, with the word two seconds behind the sheep. The word tilts two
  degrees each way about its centre over 7.3 seconds. The sheep keeps its
  angle because GPUI draws the full-colour picture without rotation.
  The glow stays in place. The logo rests with reduced motion or a fixed clock.
- The app keeps the section tabs centred and narrows the search field to fit
  the caption buttons when it draws them at the top right, which is the top left
  in Arabic and Hebrew.
- Shortcuts use Ctrl where the macOS app's use ⌘. The Windows and Linux
  app keeps the Mac's reading order for settings groups and its keyboard
  access to disclosure headers and Copy buttons (§9.5, §9.6).
- The library window opens without text selected. Tab and Shift-Tab move
  among enabled controls in the active scope. A focused text field takes text
  editing keys before window shortcuts or playback commands. An input method
  accepts or cancels marked text before the field handles Enter or Escape.
  The field discards remaining marked text when focus leaves it.
- In a text field, Home and End move the caret to the start and the end of the
  line it is on, and Shift with either selects to there. In a field that wraps
  its text, a line is one wrapped row. Where a row wraps, one place in the text
  ends the upper row and starts the lower one, and the caret shows on the row
  that End, a click, Up or Down moves it to, or that a screen reader, a braille
  display or voice control names. A caret among spaces that hang past a row
  stays at the field's edge. Ctrl+Home and Ctrl+End move to the start and the
  end of the whole text, and with Shift they select to there.
- A search field sends each accepted edit to its caller. Marked text stays
  in the field until the input method accepts it. Escape goes to the caller
  after composition ends. An outside click on the search can still act on
  its destination.
- A name pattern's field draws its values as chips among the typed text
  (§4.6).
- Fields use the chosen accent for selections and the caret. A field can show
  its label above the editor, inside it or in a column beside it. An error
  replaces the field's note and wraps below the editor. A disabled field
  leaves keyboard traversal. A password field masks its text and disables cut
  and copy from the selection.
- A field's text reads from right to left when its first letter does, as in
  Arabic and Hebrew, and from left to right otherwise, on each row where the
  field wraps it. In the Arabic and Hebrew translations, a field's text and its
  hint are at the field's right edge, also when the text reads from left to
  right, and in the other translations they are at its left edge. A field with
  chips reads in the translation's direction, so in Arabic and Hebrew its first
  chip is at the right. The dots of a password start at the same edge as a text.
  The boxes of a PIN are at that edge too, with the first digit in the leftmost
  box in each language. The caret, a selection and a click follow the letters,
  also in a line with letters of both directions, where a selection can show as
  several blocks. Where the two directions meet, the caret is beside the letter
  that reads as the line does.
  The Left and Right arrow keys move the caret the way they point, and with
  text selected they put it at the selection's end on that side. Home and End
  go to the line's first and last letter, and Backspace deletes the letter
  before the caret in reading order. In a line with right-to-left letters, a
  tab shows as a space, and a pasted embedding, override or isolate character
  has no effect.
- A name outside a field reads from right to left when its first letter does, as
  in Arabic and Hebrew, and from left to right otherwise. A title, a sentence or
  a name other than a file's or a folder's that is too long keeps its start and
  ends with an ellipsis, which is on the left in a text that reads from right to
  left. A paragraph's lines follow each other in reading order. A click on a
  link's words opens the link, and the pointer selects the letters it passes
  over. In a text with letters of both directions, a link or a selection can show
  as several blocks.
- A field without the focus shows the start of a value that is too long for it.
- In Arabic and Hebrew, linked names on one row start at the right and follow
  each other to the left.
- Tab reaches each linked name that shows. When a line of names is cut, a screen
  reader reads the names past the cut as words and not as links.
- One Undo in a field takes back a run of typing, with the completion or the
  grouping that the typing brought. A deletion, a paste, a cut, a drop, an
  added chip, a value that a screen reader or voice control sets and a move of
  the caret each start a new step, and consecutive deletions are one step of
  their own. A pause that sends the draft does not end a run. On Windows and
  Linux a password field keeps no earlier text, so Undo does nothing there.
- A field for a stored setting keeps its accepted draft while focused.
  Outside focus, the field follows stored updates once it has sent what the
  person typed and bae has stored it. Once bae has stored the text and the
  person has left the field, the field shows the stored value, also when that
  value is the one from before the edit. A field keeps a text that bae could not
  store, also when the stored value changes, and sends it again on Enter, when
  focus leaves the field and when a screen awaits its edit. An empty field keeps
  its hint. An empty-value mark disappears while the field has focus. The field
  sends a changed draft, including an intentional clear, after 400 ms without
  an accepted edit, on Enter or when focus leaves. The Subsonic password field
  differs (§8.1). A screen can finish and
  await a pending edit before it changes values. The resulting blur does not
  send a second save. When the person sends another text during that wait, the
  wait ends once the latest write has answered, and with its answer. A save format's name and the two name patterns send as
  §4.6 says instead: the name on Enter, when focus leaves, when the person
  chooses a codec or when its sheet closes, and a pattern as each change is
  made.
- Storage move labels say *This computer* on Windows and Linux and *This Mac*
  on macOS.
  Settings and the welcome screen use *this computer* and *this Mac* in running text.
- Library settings offers *Open folder* to open the library folder in the
  file manager. On Linux bae asks the file manager to show the folder. When no
  file manager answers, bae asks the desktop portal, which opens the directory
  that contains the library folder. A folder that the system can't open shows
  "Could not show the folder in the file manager." in the Settings window, and a
  folder that is no longer there shows "The folder is no longer there." Like the Mac, Windows and Linux support local libraries and
  cloud setup. On Windows and Linux, bae offers S3, Dropbox and OneDrive
  for sync (§6.2). The app cannot join or restore an iCloud library.
- The welcome screen lets the person scan, type or paste a code (§5.6).
  Linux offers *Copy code* for invites and device pairing. Windows also
  offers *Share…* (§5.6).
- The app draws menus, popovers, sheets and alerts inside the window. Sheets
  and alerts use opaque panels in bae's colours. A sheet centres in the
  window. An alert stays inside the window. When the window is too short for
  the whole alert, the box of causes shrinks first, down to one line, and then
  the message does. Both scroll, and the title and the buttons stay in place.
  A sheet or an alert dims the whole window behind it, title bar included.
  When a sheet opens another sheet or an alert, bae dims the covered sheet and
  keeps the window's existing dimming.
- A menu or popover opens beside the control it belongs to and stays inside
  the window. It opens above the control when there is no room below. A menu
  that a right click opens has its corner at the pointer and runs from there in
  the reading direction: to the right in English, and to the left in Arabic and
  Hebrew. A press outside closes it and does nothing else. It also closes when the window
  stops being active or changes size, and when the control leaves the window.
  Escape closes a popover, and closes a menu one submenu at a time. While a
  sheet or an alert is open, the window behind it takes no click and no key.
  Closing a menu, popover, sheet or alert returns the keyboard focus to the
  control that had it before, or to the next control when that one is gone.
  When both are gone, the sheet or alert still open under it takes the focus.
- Up and Down move a menu's highlight past the lines that are off and wrap at
  its ends, and Home and End move to its first and last line. Typing
  highlights the first line that starts with the typed letters, and a pause
  longer than a second starts the letters again. Return chooses the
  highlighted line, and so does Space when no letters are typed. The Right
  arrow key opens a submenu, as resting the pointer on its line for 180 ms
  does; in right-to-left text the Left arrow key opens it. A submenu that a
  key opens highlights its first line. A submenu that the pointer opens
  highlights no line until the pointer or a key reaches one. A right click,
  the Menu key and Shift-F10 open a row's or a card's menu.
- Windows opens Explorer's file dialogs. Linux opens the desktop portal's
  file chooser. The dialog belongs to the window that opened it. bae asks
  for one folder to import or use as a destination, one existing picture,
  or one output file. On Windows, the picker also accepts paths on network
  shares. The picture picker offers JPEG, PNG, GIF and WebP.
  The picker uses the starting folder when it can open that folder. The
  save dialog uses the suggested file name. Cancelling leaves the library
  unchanged. bae ignores a result if its window has closed or its library
  session has ended. bae reports a failed picker, an invalid selection or
  an unreadable picture
  in the originating window. When Linux cannot reach the file chooser, bae
  asks the person to check their desktop portal and try again.
- The import picker labels the local destination *This computer* on Windows
  and Linux and *This Mac* on macOS.
- The import pane names the folder button *Show in file manager* on Windows
  and Linux and *Reveal in Finder* on macOS. On Windows and Linux it opens
  the file manager with the folder selected. When a Linux file manager cannot
  select a folder, bae opens the folder that contains it and says that it
  could not select the folder. bae also says when the folder is no longer
  there, and when the system could not show it.

In a menu of the Mac app, typing highlights the first line that starts with the
typed letters, and a pause longer than a second starts the letters again.
Return chooses the highlighted line, and so does Space when no letters are
typed. A submenu opens when the pointer rests on its line for 180 ms, and not
when the pointer leaves the line or the person presses a key sooner. A submenu
that a key or VoiceOver opens highlights its first line. One that the pointer
opens highlights no line until the pointer or a key reaches one, and Return,
Space or the arrow key that opens a submenu then highlights its first line.

In Arabic and Hebrew, the Mac app's controls and its AppKit views put their
leading content on the right. A menu that the Mac app opens under a button puts
its leading edge on the button's, a right-click menu opens with its top leading
corner at the pointer, and a submenu opens at its parent's trailing side. The
Right arrow key opens a submenu and the Left arrow key closes it, and in Arabic
and Hebrew the two keys change places.

The GPUI app uses the first device language preference that matches a shipped
translation. It tries each preference's language and script or region before
moving to the next preference. It uses English when none match. The translation
sets the grammar and reading direction. In Arabic and Hebrew, the windows are
laid out from the right: a row starts at the right, and a column's narrower
parts stand at the right. A text that starts at the left in English starts at
the right, also a name in Latin letters, which still reads from left to right.
A centered text stays centered. Navigation arrows are reversed. Timelines,
clocks, artwork, the PIN's boxes and a hidden restore code keep their physical
direction, and playback controls keep their order (§7.6). Where this document
names the left or the right of a window's layout, it means English, and Arabic
and Hebrew mirror it on Windows and Linux, except for what keeps its order.
A translated text reads in the translation's direction, whichever word it starts
with, and so does a list that the app joins in the translation's language. A
line of credited artists reads as a name does, except a line of linked names,
which reads in the translation's direction. A term that a translation leaves in
Latin letters, such as the name of a key, reads from left to right. So do a
number with a Latin unit, such as "12 MB", and a text of digits and signs alone,
such as "+5". Within translated display text, the app isolates each name and
path that the text around it would reorder: one with a letter of the other
direction, and in Arabic and Hebrew also one of digits and signs. Such a name
keeps its own order and its punctuation. The marks that do this are not in what
a person copies or edits, nor in what a screen reader reads. The titles that the
system draws for a window or a file dialog and the printed page of a restore
code keep them. The system's number and time locales set regional formats.
Each defaults to the first valid device language, then US English.
On Linux, `LC_ALL` takes precedence over `LC_MESSAGES`, `LC_NUMERIC` and
`LC_TIME` for their respective categories, and each defaults to `LANG`.
`LANGUAGE` adds earlier translation preferences unless the effective message
setting is C or POSIX. C and POSIX use US English in their categories and the
Unicode root collation order when either is the message setting. The app
rereads preferences when its window becomes active and refreshes text when they
change. When a Windows locale query fails on activation, the app logs the
failed operation and keeps the last successful preferences. Section 11.2
describes what the app shows when the first query fails.
Linux environment changes normally take effect at the next launch.

On macOS, when a menu opens in the focused window, the window keeps focus.
The open menu handles arrow keys, Return and Escape.

On macOS, VoiceOver also reads what a control shows beyond its name, such as
the line under a menu item's title, the file count under an embedded picture in
*Change cover* or the size of a release's document.

On macOS, Windows and Linux, a screen reader reads with a watched folder's line
in the import list's menu what the line's glyph shows: that bae is scanning the
folder, why the scan failed or bae is not watching it, and how often bae checks
a network folder.

On Windows and Linux, the opening window starts with the keyboard on the
window background. Return there presses the window's default button. Ctrl+W
closes the window while its shortcuts are active. The window stays open while
its file picker is open.

In windows with controls, Tab and Shift-Tab move forward and back through
visible, enabled controls in visual order. The focused control shows a ring.
On the Mac, buttons, checkboxes, switches and radio groups join Tab's order
while macOS's Keyboard navigation setting is on, as a Mac app's controls do.
A radio group puts its selected enabled option in the Tab order. If the group
has no selected enabled option, its first enabled option takes that place.
Arrow keys move and select within the group, skipping disabled options and
wrapping at the ends. Left and Right move to the choice on their side, in
Arabic and Hebrew too. Segments, picture choices and accent swatches follow
the same rules. Activating the selected choice keeps it selected.
On Windows and Linux, a button acts when the person releases the mouse over
it after pressing it, presses Space while it has focus or invokes its
bound default action. Disabling a control cancels its press. A checkbox
shares a target with its label. Disabled plain buttons and checkboxes draw
at 40 percent opacity. Disabled switches draw at 45 percent. A checkbox or
switch shows its new state on the input frame. A stepper accepts counts from
1 through 99 and disables the step that would leave that range.
Screen readers announce each control's name and state, including whether
it can act. When one part of a window redraws, a screen reader still finds and
presses the controls of the other parts. A menu button reports whether its
menu is open. On Windows and Linux, a screen reader opens and closes a menu, a
pop-up button and each other control that says whether it is open. A glyph
button offers help and a screen reader skips a decorative glyph within its
control. On Windows and Linux, a screen reader reads the texts a window shows,
in the order the window shows them. The screen reader reads a button, link,
tab, menu item, field, picture or heading by its name and value, and an import
row by a name that lists the row's words, and does not read the words drawn
inside these a second time. On Windows and Linux,
a screen reader reads a text field's text by character, by word and by line, and
reads where the caret and the selection are. Punctuation is a word of its own.
There, a screen reader, a braille display or voice control also moves a field's
caret and selects a range of its text, and on Windows it gives a field a new
value. The field takes the focus. A range over part of a chip's name selects the
whole chip. A new value leaves the chips whose names it keeps at its start and
end, and the rest becomes typed text. The screen reader reads a password field
as its dots, a value that the field
cuts with an ellipsis in full, and a text that an input method is still
composing with the rest. On the Mac, a value that a screen reader or voice
control sets in a field goes in as typed text does, so the field keeps what its
kind takes and sends it, and the field takes the focus. A field that is off
reads as off there and takes no value. What a control shows beyond its name,
such as the value under a menu item's title or why a file is damaged, is its
description. On
Windows and Linux, a menu item's keys are its keyboard shortcut, and the count
on the *Identifying* button is its value.
When a list changes, bae keeps the focused row visible by its identity.
If the list removes that row, focus moves to the next surviving row, then the
previous surviving row, then the list itself.

An open menu gets the first chance to handle a key. The focused editor handles
editing keys and input method events before a sheet, the window and the app
handle their shortcuts. A sheet keeps Tab within its controls and blocks
pointer and accessibility actions on the covered controls. Return presses the
enabled default button of the window, sheet or alert that has the keyboard,
also while another of its buttons has the focus. A focused control that
answers Return itself, such as a menu, a section header or a search field,
takes it first. With no enabled default button, Return does nothing. Escape
dismisses the top menu or sheet. When it closes, bae returns focus to the
control that opened it. If that control is gone, focus moves to the next
control, or to the scope underneath when no next control is left. On Windows
and Linux, a focused control that turns off keeps the keyboard and its place in
Tab's order: Tab moves to the control after it and Shift-Tab to the one before
it. A text field that turns off gives the keyboard to the sheet, alert or window
around it. In both cases Tab, Return and Escape go on working.

On the Mac, macOS's AutoFill offers what the person has saved in three kinds of
field: an email address, the ID of an S3 key the person connects with, and a
password or secret key. bae tells macOS that its other text fields, such as the
name of a new folder, take nothing that AutoFill stores, so macOS opens no
AutoFill list over what is under them.

Outside an editor, slash focuses Library search when the Library has the
keyboard. An outside click dismisses a menu and stops there, so it leaves the
search results as they are. With no menu open, an outside click dismisses the
search results and reaches the clicked control. A turn of the wheel outside the
search results hides them and leaves the focus in the field.
When the person changes the text, the results show again as the answer for it
arrives. They also show again when the person types back to the text that they
answer. A press or a turn of the wheel in a menu, popover, sheet or alert that
is open over the window leaves the search results as they are. On Windows and
Linux, bae also leaves them as they are for a press or a turn of the wheel
anywhere else in the window while one of those is open. On Windows and
Linux, a press on a menu of the window's menu bar leaves the search results and
the focus as they are, so that an *Edit* command reaches the search field.
Desktop shortcuts preserve text selection, AltGr input and system window
shortcuts.

The Windows and Linux app shows a menu bar in the window under the caption:
*bae*, *File*, *Edit*, *View*, *Playback*, *Window* and *Help*. F10 opens the
*bae* menu, Left and Right move across the menus and wrap at the ends, and
Escape closes the menu and gives the keys back to the control that had them.
The welcome, opening and recovery screens show the menu bar too, with the
library's commands off. A window that says bae could not start shows none.
The menus offer the macOS app's commands with these differences. *Check for
updates…*, *Settings…* and *Quit bae* are under *bae*, and *About bae* is under
*Help*. No menu offers
Services or Hide commands, a help book, or the *Edit* menu's Find, spelling,
substitution, transformation and speech submenus. *File* offers *Open library
folder* where the Mac reveals the library in Finder. *Window* offers
*Minimize*, *Maximize* or *Restore*, and each open window of the app. *About
bae* opens *Settings* on its About page. *Open library folder* opens the open
library's folder in the desktop's file manager, and an alert says why when it
does not open, as an alert does on a Mac when Finder does not show the folder.
*Close library* closes the open library and shows the welcome
view. *New library…* shows the welcome view's choices, and *Scan code…* and
*Enter code…* start those steps: in the welcome view with no library open, and
otherwise in a sheet over the main window. The sheet closes when another
library opens, Escape closes it except while bae creates a library, and it
offers no removal of the open library.

Each line shows its keys, with the names the keyboard prints in the app's
language:

| Command | Keys |
|---|---|
| *Settings…*, *Quit bae* | Ctrl+, and Ctrl+Q |
| *New library…* | Ctrl+Shift+N |
| The first nine libraries of *Open library* | Ctrl+Shift+1 to Ctrl+Shift+9 |
| *Previous library*, *Next library* | Ctrl+Shift+[ and Ctrl+Shift+] |
| *Import folder…* | Ctrl+I |
| *Close library*, *Close* | Ctrl+Shift+W and Ctrl+W |
| *Undo*, *Redo* | Ctrl+Z, and Ctrl+Shift+Z or Ctrl+Y |
| *Cut*, *Copy*, *Paste*, *Paste and match style* | Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+Shift+V |
| *Delete*, *Select all* | Delete and Ctrl+A |
| *Library*, *Import*, *Storage manager* | Ctrl+1, Ctrl+2, Ctrl+0 |
| *Search* | / |
| *Go to Now Playing*, *Toggle queue* | Ctrl+L and Ctrl+Shift+S |
| *Enter full screen*, *Exit full screen* | F11 |
| *Play / pause* | Space |
| *Next track*, *Previous track* | Ctrl+Shift+Right and Ctrl+Shift+Left |
| *Mute*, *Cycle repeat mode* | Ctrl+Shift+M and Ctrl+R |

A focused text field takes slash, Space and Ctrl+Shift with Left or Right, a
focused control takes Space, and an open menu, sheet or alert keeps every key.
*Open library* lists the computer's libraries as the menu opens, with the open
one checked, and keeps that order while the menu is open. A choice opens that
library by its id, so the open of a library that has gone since fails as any
other open does. bae reads the list again when a library opens, when the open
library takes a new name and when the window comes to the front. In place of the
libraries, *Open library* shows that bae is reading the list, or why the read
failed. A command is off while it cannot be used: each command for
the library and *About bae* with no library open, *New library…*, *Scan code…*
and *Enter code…* while bae opens or closes a library or a step that adds one
shows, *New library…* on a welcome view that already shows its choices,
*Rename library…* for a member, *Go to Now Playing* with nothing playing, *Shuffle library* with no track, *Previous
library* and *Next library* with no other library to open, and an *Edit*
command while no text field has the keys. *Cut* and *Copy* are also off while
the field has no text selected, or hides its text, and *Paste* and *Paste and
match style* while the clipboard has no text.

The Android app is the full phone app. On iOS, bae-ios contains the phone
app's start-up and release machinery, the welcome and opening screens and
the library screens. Each phone screen that bae-ios adds matches its iOS
board, not the Android app's screen. No iOS list draws a line between its rows: headings
and spacing group them. On iOS, a page's title and the title and text of a step
that fills the screen wrap in balanced lines, on as few lines as the words need.
A word breaks only when it is wider than the line the screen offers. iOS text
follows the text size that the person sets for the iPhone, and changes when the
person changes the setting. That includes text that changes by itself, such as
the times under the full player's position line and a pin's progress. At launch
the iOS app opens the first
library on the iPhone and shows the library screen, as the Android app
does: the Albums, Artists and Composers views, the artist, composer, work
and album pages, the Libraries screen, the mini player and Activity, with
errors in alerts. On Android, a track's title or artists too long for the
mini player end in an ellipsis. The mini player's track opens the full player, which
opens the queue and the Play on sheet, and the person's menu opens Your devices with Add
device's sheet, Invite someone for an admin, Playlists and History. The person's menu, after a divider,
and the library screen's More menu, after Libraries, open Settings and its
pages (§9.5), and the Activity sheet's Pinning line opens the Pinning screen
(§4.3). The Activity sheet's sync failure
opens the Sync page, which shows the sync status and its fix, the cloud
home with Replace key on S3, and the restore code with Show code, Copy and
Print, and whose fixes reset, restore or remove the library as the Android
app's do. The Settings Library page opens People and devices, which lists
the library's people and the person's devices, and lets the person change
their picture, name and listening history, and an admin invite and manage
people, as the Android app's does (§5.6).
The lock screen and Control Center show the playing track and play, pause,
skip and seek it, as Android's media session does. A pushed screen closes
with a swipe from the screen's leading edge. When the iPhone has no
library, the iOS app opens on the welcome, and the screens of §5.6 and
§6.4 restore, join, add this iPhone, open, reset and remove libraries as
the Android app's do. The other phone features in the table don't run on
iOS yet.

### 1.2 Two editions

bae builds in two editions from one source:

- **bae** signs in to Dropbox and OneDrive, uses iCloud on Apple
  devices, and sends typed telemetry (§11.2).
- **baeium** uses S3-compatible storage only, sends no telemetry, and needs
  nothing proprietary to build or run. On iOS it works with a free personal
  signing identity; on Android it reads barcodes with ZXing.

The build decides which edition a device runs, and a device never switches
editions while it runs.

---

## 2. Library

A library has to say what the household owns, in a shape every device agrees
on. Ana's CD rip and Ben's MP3s are one album but two sets of files. A box set
is one release in two folders. A disc image is one file holding eleven tracks.
This section describes the library's model; Appendix A lists its tables.

### 2.1 Albums and releases

An *album* groups releases. A *release* is one pressing whose audio the library
holds: a particular CD, vinyl record or download, with its own year, labels, catalog
numbers, barcodes, country, media, status and packaging. bae stores the
country as its ISO 3166-1 code (Appendix H), and the apps show the country's
name in the device's language wherever they print it. A pressing can be
printed with more than one barcode (an EAN and a UPC): it keeps every one its
source states, in order, each product once, and the editor shows one row per
barcode, each removable, as it does labels. *Add label* and *Add barcode*
each add an empty entry. Before the person adds a label or barcode, the
editor shows the corresponding button without an empty entry. For media
and details, the button opens a menu of what the person can add. It reads
*Add* after the entries, and *Add medium* or *Add detail* while there are
none. A release's
media list names each carrier and how many of it there are (two CDs, one
vinyl record). Its labels are a list of library labels (§2.3), each with the
catalog number it gives the pressing; a place may state a catalog number
alone. Its Discogs details (Appendix H) are a list naming each detail once.
Its labels, its barcodes, its media and its details are each kept one row per
place
in the list, and a save of the release writes each list as the editor then
holds it. The editor and the automation tools change the media one carrier at
a time: a change sets how many of one carrier the pressing holds, zero removes
the carrier, a carrier the list lacks joins its end, and the other counts stay
as they are. They change the details one at a time too: a change adds one
detail at the end of the list or removes one, and the other details stay as
they are. They change a draft's labels and barcodes one row at a time too: a
change adds one row at the end of the list, sets one row's label name, catalog
number or barcode, or removes one row, and the other rows stay as they are. A
saved CUE sheet's `CATALOG` line states the barcode when every one names the same
product, and none otherwise.

Ana imports her 1979 CD. bae makes an album, *Album Title*, and under it a
release with the CD's facts. Ben imports his MP3s. His files are different
contents of the same album, so they become a second release under the same
album:

```
album    Album Title, Artist Name
  release  1979 CD, LBL-1001, 0123456789012   (Ana's FLAC rip)
  release  download                           (Ben's MP3s)
```

An album's page shows its title, then the artist and year on one line (*Artist · 1979*), then offers Play,
then lists the tracks (§2.4, *The album page*). On a desktop Details and the
album's menu follow Play. The page also
shows the person's rating when they have rated the album. The release lines
name the selected release wherever bae names a release under its album,
except on the album page, where they lead the release's details: in Details on
a desktop, and under the last track on Android and iOS:

- The edition line holds what is printed on the release and what a person looks
  up: its own year, each label followed by the catalog numbers it gives the
  pressing, then its country, such as `2001 · Harbor Records HR-1042 · US`. A
  catalog number follows its label after a space, since the number is that
  label's code. A label's several numbers are joined by ", ", and so are the
  labels: `Harbor Records HR-1042, Tidewater TW-7 · US`. A number stated with
  no label stands alone in its label's place. The middle dot separates only the
  year, the labels and the country. Where
  the album's year appears with the release lines, as in Details, the
  edition line leaves out a year that matches it. The 1992 original of a 1992
  album reads `Harbor Records HR-1042 · US` there. A country shows in the short form
  the person's language commonly uses where one exists (US, UK, EE. UU. in
  Spanish) and by its full name otherwise.
- The copy line holds what the person has: the media and details, then the
  length, such as `CD · 52 min` or `2×Vinyl · Remastered · 52 min`.
- The audio line holds the files' audio as bae read it, such as
  `FLAC · 44.1 kHz · 16-bit · Stereo`.

A release line with nothing in it is left out. bae's core words the release
lines, and the apps show the lines core gives, so they read the same on each. The import pane's summary of the release a folder holds shows all
three, except that a draft read from the files' own tags has no edition or copy
line, so its summary shows the audio line alone. The release editor, in the
import pane and in the Edit release sheet, shows only the audio line with the
album's title, artists and year, because its fields define the edition and the
copy (*The audio line* in §3.8). The Edit release sheet names the release by
its title. Identify and a typed search list these facts of each pressing in
columns of their own instead (§3.5).

The person picks which of an album's releases its page shows: from the
release picker on a desktop, from the menu that the release button in the page's
head opens on iOS, and from the sheet that the button opens on Android. Each
lists the album's releases. The Android sheet has the title Release, checks the
release the page shows, and closes when the person picks one. A desktop's picker
draws a speaker on the release that holds the current track, which the read of
the album's releases marks as it marks the current track's row (§9.7). The page
shows the picked release while the album holds it, and the primary release
otherwise. Closing a desktop's album page closes the sheets and the
confirmation opened from it, on Windows and Linux the lightbox too, and leaves
what the person started running.
When a pin, an unpin or a move that the person started from that page fails, the
app's alert shows the error under *Transfer failed*; when an export or a
*Save as…* of the release or of one of its tracks fails, under *Export failed*.

On macOS, Windows and Linux a screen reader reads each row of the album page's
track list as one group, in the order its number, title, artists and length,
before moving to the next row, and reads a column from its first track to its
last before the next column. A row fills once the pointer has rested on it for
50 ms.

On macOS, Windows and Linux the person picks several tracks of the album page's
track list: cmd-click on macOS and Ctrl-click on Windows and Linux picks or
unpicks a row, shift-click picks the rows from the last pick to the one
clicked, and a plain click clears the picks. A shift-click picks the tracks
from the last pick to the one clicked in the order their release lists them, or
the clicked track alone when the last pick is not a track of the clicked
track's release. A pick or a clear that the person makes before a shift-click's
tracks show as picked cancels that shift-click. The page clears the picks when
it shows another release or closes. Screen readers identify each picked track
as selected. A row's menu acts on every pick when the row is among several, and
on the row alone otherwise. For several it offers *Play N tracks*, *Play next*,
*Add to queue* and *Add to playlist*. Each action takes the tracks in the order
their release lists them (by release, then position), each once, whatever order
the person picked them in. Play plays the tracks the library holds from the
first as a list of tracks (§7.1), Play next and Add to queue put the tracks the
library holds in Up next in that order, and Add to playlist appends the tracks
to the playlist in that order in one write: when the library lacks any of the
tracks, Add to playlist adds none of them. New playlist starts a playlist
holding the tracks the library holds.

The other Mac track lists (a playlist, the queue, History, search, a work's
recordings and a composer's track credits) pick tracks and open their menus on
the picks the same way. Each of these lists clears the picks when it appears and
when it goes. There a shift-click picks the tracks from the last pick
to the one clicked in the order the list shows them, as core reads them from the
list, and each action takes the picked tracks in that order, each once. A track
that two rows show, such as one played twice in History, is at its first row. The
queue's two lanes, Up next and Playing from, are two lists, and a range stays
within the lane. A pick that the list no longer shows goes after the others in
its release's order. In search a plain click
reveals the track in its album, so only cmd-click and shift-click pick. The
person drags the picked tracks, or the track under the pointer, out of any
track list on macOS, Windows and Linux to the queue or a playlist, except a
playlist the person owns and the queue, whose rows move by dragging them. Core
puts the dragged tracks in the order of the list they were picked in where they
land.

On macOS the person picks several albums in the album grid the same way:
cmd-click picks or unpicks an album, shift-click picks the albums of the cards
from the last pick's card to the one clicked, and a plain click clears the
picks, as does an album opened from anywhere else, such as search or a
person's page. A shift-click picks each album once, in the grid's order under its sort
and grouping, including albums whose cards are off screen. Grouped by artist,
each end is the card the person clicked, in its artist's group. A pick or a
clear that the person makes before a shift-click's albums show as picked
cancels that shift-click.

On Windows and Linux, Ctrl-click picks or unpicks an album or track.
Shift-click extends the picks in the source list's order. A plain click
on a track clears the picks, and a list of tracks clears its picks when
it appears and when it goes. Screen readers identify each picked track
as selected. In a grouped album grid, each end of a range uses the
artist's section the person clicked. Picks survive when rows scroll off
screen. Deleting an album removes its pick and clears the range anchor
when it named that album. A later pick or clear cancels a range that is
still reading. Menus and drags act on the picked items when the pointed
item is picked, and on the pointed item otherwise. For several picked
tracks a row's menu offers *Play N tracks*, *Play next*, *Add to queue*
and *Add to playlist*, and each action takes the tracks in the order the
list shows them, each once. The drop uses the source order. A list whose
rows move by dragging them offers no drag of picked tracks. A drag ends
when its library closes. The person uses Save as to put a track on disk.

On Windows and Linux, opening an album from elsewhere returns to Albums
and reveals its card. Opening at a track shows the release containing
that track and calls attention to the row. Choosing a release clears the
track reveal. The library heading tracks the first 64 logical points of
scroll and stays compact beyond them.

Every import is its own release, so the library can hold one pressing twice:
two folders of the same CD are two releases under one album (§2.7).

An album's *primary* release is the one whose cover it shows and that opens
and plays by default. It is not a stored pointer: each release holds a place in
its album's order (`releases.album_order`), and the primary is the release
first in that order, ties broken by release id. So every album with a release
has exactly one primary. A release joining an
album goes after the album's others, so an album's first release stays its
primary. "Set as primary release" moves a release before the album's others,
and bae refuses it for a release of another album. On desktops a failed *Set as
primary release* shows *Failed to set primary release* with the error on the
app's alert. Moving or deleting a release
writes nothing else: the next release in the order is then the primary.

A release with no stored name, year or media shows as "Release N", where N is
its place among its album's releases in that order, counted from 1, ties broken
by release id. The album page, the release page and the composer page's release
rows all show the same N.

Deleting a release deletes, in one write, its tracks and their places in the
queue, its files and its cover (§4.2), and is refused for a release the library
doesn't hold. Deleting an album deletes every release
it holds in one write, and is refused for an album holding none. An album
whose last release goes, by a delete or by moving to another album, is deleted
in the same write, with its credits and ratings (a release another device adds to
that album meanwhile goes with it, as a cascade does, and no device keeps it); so is a work no track performs
any more (§2.4) and an artist nothing credits and no band membership names any more (§2.3), each with what
hangs on it. A save that takes a credit out and writes it again deletes
nothing. Both
deletes ask first, saying that bae permanently deletes the release, or every
release of the album, from the person's devices and the cloud, and keeps the
original files in their folders. On desktops the
album page's menu offers *Delete release* and *Delete album…*, and a grid
card's menu offers *Delete album…* when it acts on one album; on Android and
iOS the album page's menu offers *Delete album…*, which on iOS asks in a
confirmation dialog. A delete that succeeds closes the page, and on iOS also
the screens that the person opened over it meanwhile. One that fails leaves the
page open. On Android and iOS the page shows the error under its
bar, which on iOS says *Album not deleted* and that its releases are still on
the person's devices and in the cloud, with Details and Retry. While a delete
from the album's page runs, the page keeps showing what it showed, and a delete
that fails leaves the page showing what the library has then. On desktops, an
album's page whose album leaves the library, through *Delete album…* on its
card, or through a delete or a merge on another device, keeps showing the album
until it closes. On Android and iOS, a page whose album leaves the library
through a delete or a merge on another device says *This album is not in your
library anymore.* and stays open until the person goes back. On desktops, when a
delete from the album's page or from a grid card's menu fails, an alert titled
*Delete failed* shows the error, also after the person closed the page. A
release delete that succeeds after the person opened another album leaves that
album's page open.

An album credited to the various-artists artist alone is a *compilation*, and
its tracks show their own artists. The flag is decided from the album's
credits at every write of them, an import's or an edit's, so it never outlives
an edit of the artists.

**The album grid** shows every album, newest first unless
the person sorts it by title, artist (§2.3), year or date
added, either way; an album of unknown year sorts after every year ascending
and before them descending, and albums the sort ties go by id. Grouped by
artist, the grid lists an album under each artist its credits show, once per
artist, the artists in order of sort name (else name) and then id, each
artist's albums in the grid's sort. Each artist's group carries the artist's
picture and name, with no album count, and each album listed in it carries its
other credits, those besides that artist, when there are any. The artist
list shows each person an album's credits show who has albums of their own,
sorted by name or album count, ties going by name and then id. A producer, a
mixer or another credited person with no album of their own is not on the list,
and their page opens only from their name in the release's details. On macOS, Windows and Linux, a list row, a
search result and a page header show no count: each section heading of a person's
page carries its count (§2.3). On Android and iOS, an artist's row in the artist list and in
search results shows how many albums credit the artist (*24 albums*). When
the grid is grouped by artist, the heading of the artist whose albums are at the top of the
screen stays pinned there while those albums scroll, as a slim strip of the artist's picture
and name with no count; it opens the artist like the full heading, and the full heading's
place in the grid is unchanged. On a Mac the strip stands under the library's heading, and
the next artist's heading, as it comes up, pushes the strip up and then takes its place. The Albums section of a person's page lists the
albums the library holds, then the ones it lacks (§2.3), each oldest first, an album
of unknown year after every year, and albums of one year by title.

On macOS, VoiceOver reads each tile's title, artist line and year in that
order, then offers the tile's *Album options* button, which opens the tile's
menu, before moving to the next tile. VoiceOver reads the grid row by row,
each row from the left, and reads the pinned artist strip before the cards.
In Arabic and Hebrew, the columns of the Mac, Windows and Linux grids run from
the right, the scroll bar is at the left, a card's words start at the right, its
⋯ button shows at the cover's left, and the library's heading has its name at
the right and its controls at the left. VoiceOver on macOS, and Tab on Windows
and Linux, then go through each row from the right.
An open album's detail comes after the row of its card. On Windows and Linux,
Tab moves through the grid in the same order.
Each artist heading, the pinned strip included, is one button named by the
artist. The tile's ⋯ button shows over its cover while
the pointer is over the tile, and stays while its menu is open.
On Windows and Linux, the button also shows while it has keyboard focus. Tab
and screen readers reach the button of a tile in view even while the button
doesn't show.
VoiceOver reads library search's results card (§2.3) after the rest of the window,
and each track in it as one button, named by the track's title, artist and album,
length and rating, and selected when the track is picked.

**Names order in the device's language.** Every list that sorts by a name
(album titles and artists in the grid, the artist and composer lists, a
composer's page, the Storage manager's album and artist columns, and the
order of library search's results and of an artist's albums and other printed
names, the playlists, the people and the Play on picker's receivers) orders them as a reader of the device's language
expects, by Unicode collation with that language's tailoring: in Swedish å, ä
and ö come after z, in Spanish ñ after n, in Russian "я" and "Я" sit together,
and in the root order accented letters sort with their base letter. Names
that differ only in case have different places, lowercase first. The device
holds its language in one local row. The app uses its first preferred language
on macOS, Windows and Linux, and its locale on Android. On Windows and Linux,
bae sets the language before it opens the library's reads and checks it again
when the window becomes active. The app sets the language at launch and when
its language changes. The library writes each listed name's collation key in
that language beside the name, and lists order by those keys. A change of language
reorders every list, the playlists, the people and the receivers among
them. A change of language, or of the collation data the keys were written with
(which bae checks when it opens the library, before any list shows), rewrites
every key in one write, so a list is in one order or the other and never
between them. The keys are device-local and
are not synced; every reader of the library file on the device (the app, MCP and
Subsonic) sees the one order.

**Browsing.** The library shows one view at a time: albums, artists or
composers. The view's name identifies its page, and its menu switches views.
On macOS the Library keeps one stack of pages and Import keeps none: switching
between Library and Import is no step in the stack and leaves it as it was. On
macOS, Windows and Linux the artists and composers views show their lists while
the person picked in the list is open. On Android and iOS they list one row for each person: the person's picture (round on iOS), their name, and under it how many albums credit an artist or how many works a composer is credited on (*3 albums*, *1 work*). A row opens the person's page, and an empty list reads *No artists* or *No composers*. On macOS, Windows and Linux the picked person's page is a
card with the panel radius on the window's background, inset from the window's
edges, with no rule beside the list. The list is 320 points wide, and the list
and the card stand in one column, 1240 points wide at most unless the library is
in full-width mode. A row shows the person's picture and name, and the row of
the picked person is selected. Picking a row shows that person's page in the
card in place of the view's name, and closes a section of a page that was open
to its whole list. The list shows beside a page only while the person browses the
artists or composers list. A person's or a work's page opened from anywhere
else (an album's Details, the album page, search or another page) opens in the
Library in place of what it showed, at full width, as the same card with no
list beside it. On macOS, Windows and Linux, Back is in the Library's content,
at the start of the heading above the page, and never in the title bar. On those
systems the heading collapses as far as the scroll view the person moved last
has scrolled. A list leads the heading as it appears, and a detail beside it
once the person scrolls it. Beside a list, Back comes before
the view's name. Over a page opened in place, Back is alone in the heading and
returns to what the Library showed before the page opened, named *Back to* and the
open album's title, the page's title or the view's name. A heading that shows Back alone
keeps the collapsed heading's height while the page scrolls. On macOS, VoiceOver reads the view menu by the
view's name alone. VoiceOver reads the menu for adding a sort criterion as
*Add sort criterion*. VoiceOver reads a criterion's direction button as
*Ascending* or *Descending*, and pressing the button reverses the direction.
Screen readers on Windows and Linux read both controls by the same names.
On macOS, Windows and Linux, each library view sorts by at least one field and
uses each field once, and bae saves the view's sort on the device. The view uses
its default sort when its saved criteria are empty or repeat a field. On Windows
and Linux, when bae can't read a saved sort, bae shows the error and the view
uses its default sort.
On macOS, Windows and Linux, a view of a library with no albums shows *No
albums*, *No artists* or *No composers* over *Import some music to get started*,
with *Import folder…* and, while bae can't ask Discogs, *Add Discogs key…*,
which opens the Import settings. When the library has albums but no credits for
a view, the view shows *No artist credits in your library* or *No composer
credits in your library* alone. Both use the standard empty-pane layout, whose
title and line screen readers read as two texts. Until
bae has counted the albums, the artists and composers views show *No artists*
or *No composers* alone. With a list and no selection,
the detail pane uses the same layout to show the view's name.
On macOS, Windows and Linux the main window's title bar has the *Library* and
*Import* tabs in its middle and, at its end, the search field, the Activity
button (§6.4) and the person's menu. Choosing a tab shows its section. On a
Mac, macOS puts the window's buttons at the left or the right by the system's
language, and the title bar leaves its room for them at that side, whatever
language bae is in. On Windows and Linux, Left and Right also move along the
two tabs, and the bar ends with the window's Minimize, Maximize and Close
buttons where the app draws them, faint while the window is not the active
one. Where a Linux window manager frames the window, its title line is above
bae's title bar, and bae's bar has no such buttons. On macOS, Windows and Linux
the search field narrows where the window is short of room, and an Activity
button that appears or goes leaves its width alone.

On macOS, Windows and Linux the main window opens with no field holding the
keyboard. The title bar's search field takes it when the person chooses *Search*
in the View menu or clicks the field. Escape takes it out. Its results show in a
card under the field as the answer for the field's text arrives. While the
person changes the text, the card keeps the last results until those for the new
text arrive. Escape in the field hides the card and keeps the text, as Escape in
the card does on Windows and Linux, and the card shows again when the field
takes the keyboard back. On macOS, Windows and Linux, when an answer arrives
once the field has lost the keyboard, a hidden card stays hidden until the field
takes it back, and a card that is still showing lists the new results. A result
opens in the Library: an album or a track opens in the album grid, and a person
or a work opens its page in place, with Back. Choosing a result empties the field
and takes the keyboard out of it. On Windows and Linux, Return on a focused
result chooses it. Search never switches the Library to the artists or composers
view. A search that fails says why in an alert, *Search failed:* before the
reason. On macOS, Windows and Linux, a search that fails after the person
cleared the field is logged, and nothing shows it.

On macOS, Windows and Linux, a search or filter field without the keyboard shows
the start of its text when the text does not fit, and ends it with "…".

On Android, the library offers Search, Activity (§6.4), and a menu named
*More options* for screen readers. The menu offers *Sort by* (the fields, the
direction, and for albums *Group by artist*), then *Shuffle library* and
*Libraries*. The
person's menu follows these controls. Screen readers name the back button
of an album, artist, composer or playlist page opened from the library
*Back to library*, and *Back* when the person opened the page elsewhere.
On Android and iOS, the page of an album, a work, a person (an artist or a
composer) or a playlist shows its subject in the bar as the page's header
scrolls under it: the subject's small picture and its name, at a strength in
step with how much of the header is gone, none while the header shows whole
and full once the header is wholly gone. A person's header is their head and
their bio. The picture takes
the shape the page's header draws it in: round for a person, the cover's
rounded square for an album or a work, and the playlist's picture, one cover
or four, for a playlist. A playlist with no cover has no picture, and its bar
shows its name alone. A name too long for the bar ends in an ellipsis. On iOS
the title stays centered and truncates before it reaches the back button or
the page's actions. A screen reader reads the title while it shows. The iOS
title reads the page's scroll position in UIKit, so no frame
of the scroll runs a SwiftUI body. When the scroll anchor cannot find the
page's scroll view, bae keeps the page open, hides the subject title, reports
the layout bug and shows "Something went wrong." On Android the bar reads the
scroll outside composition and takes the tint Material gives a bar once
content is under it.
On iOS, the system opens a bar's menu over its button, as a pull-down menu with a divider
between groups and an item's icon before its words. The library's menu offers
the same items as on Android, with no *Sort by* heading. On iOS, VoiceOver reads a page's bar from its leading edge: the back button,
the title, then the page's actions, such as More. On
iOS, a tap on the library's search field opens Search: the field takes the
keyboard and, with *Cancel*, the bar's place, and the field offers *Clear*
while it holds text. VoiceOver reads the field, then *Cancel*. The library's view stays under the field until the person
types, and then Search's results replace it, one section each for albums,
artists, tracks, composers and works, in that order. A track's row opens its
album. The last text's results stay until the new text's results arrive.
*Cancel* clears the text and closes Search.
On Android, the library's search field takes the keyboard when it shows, with
the cursor after the text in it, so when the person comes back to the field from
a result, what they type follows that text.
The album page offers Play and a menu named *Album options* for screen
readers. The menu offers *Shuffle*, *Play next*, *Add to queue*, *Rate*,
*Pin* or *Unpin* and the album's other items, then *Delete album…*. While a
pin of the shown release waits, runs or has failed, the page shows its
status and offers Cancel and, after a failure, Retry. The menu offers
neither Pin nor Unpin during that time. The iOS album page offers the same
menu and shows the same status with the same buttons. Under the Stars rating
system its *Rate* opens a submenu that names who rated the album, then lists
five stars down to one with the person's own checked, then *Clear rating*.
Under Heart the menu names who hearted the album over *Add heart* or *Remove
heart*, and shows the person's choice until its write returns. Under None it
offers no rating item. When the album grid groups by
artist, each group shows the artist's picture and name, with no album count, and
the group heading opens the artist. The grid keeps the current group's
artist identifiable while the person scrolls. Each album in a group shows
its year and, when it credits others besides the group's artist, "with"
them. The groups' headings come from one read that answers every group at
once, and it also says, for each album of each group, whether the album
credits others besides the group's artist; the grid's count says that every
card of the flat grid shows an artist line.

On Windows and Linux, the album grid centers its content in a column up to
1240 points wide, or uses the available width in full-width mode. The grid
insets the row 16 points at each side. The row has equal columns separated by
32 points. The grid adds 32 points to the row width, divides by 232, and
rounds down to get the column count, with a minimum of one. Each card insets
its cover and text 6 points.

On Windows and Linux, a scroll bar thumb shows over the grid's right edge while
the pointer is over the grid and the albums are taller than it, and the person
drags the thumb to scroll. Grouped by artist, the strip of the artist whose
heading has scrolled past stays at the top of the grid until the next artist's
heading pushes it off. The grid keeps a slot on top as the Mac grid does (*How
the album grid moves*) through a change of columns, a new order, grouping turned
on or off, and albums coming or going above it. It keeps drawing the old order
until core has placed that album in the new one and the rows on screen at that
place have loaded, and until the new order's reads have also placed the open
album's card.
The list's rows say which of them is the open album's card, and the grid draws
the detail under that row. They say the same of the card of the album on top,
which is how the grid knows where that card stands. While the rows, their count and core's place for the
card come from different states of the library and can't yet place the card,
the grid keeps drawing the old rows, so that the detail moves together with its
rows. An album that the person opens in that time shows its detail with the new
rows. While a read of the list has failed and hasn't answered since, the grid
doesn't wait for the reads to agree on the open album's card, and shows no detail
until they do. It still waits for the rows at the new place of the slot on top,
so with the detail on top it keeps the old rows until the list's read has those
rows. When core's read of a place fails, the grid shows the failure, keeps its
place in the list when the place is that album's, and shows no detail for an
open album whose card it couldn't place. Grouped by artist, one card of the open
album shows as open, the card of the entry that the grid keeps the album's
detail with (below), and a press of that card closes the album. A place whose
album the grid hasn't read shows a still square where the cover goes. A card's
right-click menu and the ⋯ button over its cover offer *Play*, *Add to queue*
and *Add next* on
the picked albums when the card is one of them and on its album otherwise, and
*Delete album…* when they act on one album. Acting on more than one album, the
first three read *Play N albums*, *Add N albums to queue* and *Add N albums
next*, with N the number of albums. *Play* plays the albums' primary releases in
the order the grid shows them, and a second *Play* chosen before core has named
the first one's releases replaces it. While the pointer isn't over a card, the ⋯
button has no keyboard focus and its menu is closed, the button draws nothing
and keeps its corner, so a press on the rest of the cover opens the album. A
drag of a card starts once the pointer has moved 2 points with the button down.
Tab reaches each card in view, and Space presses it as a click does. A screen
reader reads the pinned strip before the cards, and each card's title, artist
line and year in that order.

**How the album grid moves.** On macOS the album grid's rows change when a
detail opens, grows, closes or switches, when the list regroups or resorts, when
the columns change with the side pane or the window's width, when albums come or
go above the album on top, and when a reveal scrolls to an album.

Whatever changes the album grid's rows (a detail opening, growing, closing or
switching, a regroup, a resort, a column change, the side pane or a reveal),
every frame shows the rows and the scroll offset of one layout, and the album or
detail that the new rows still hold on top stays where it stands on screen, or
moves only on the change's spring. A regroup, a resort and albums coming or going
keep none on a grid at its top, which stays there (below).

Every change of the album grid's rows is one motion. When the change begins, the
grid works out where every card and detail ends, and how far the heading above
the grid collapses there. The scroll offset keeps the card or detail that the
change holds still where it stands on screen, as far as the content's start and
end allow. The grid moves whatever the offset cannot absorb, and the heading, on
the change's own spring, in the same motion. Nothing moves after that spring
comes to rest: the grid never corrects a card's place, the scroll offset or the
heading once a change has settled.

When a detail opens, grows, closes or switches, or the window's width changes
the column count, the grid sets the scroll offset to the place the new rows give
it as the change begins, and moves every card and detail on screen from where it
stood to where the new rows put it, on the change's spring. A change begins its
springs once the slots it moves have laid out, the side pane's toggle
included, so the first frame of a change shows each card and detail where the
change starts it. When the side pane opens or closes, the grid does the same on the pane's
spring, which begins with the pane's. A card that comes into view moves
from where the old rows put it, off screen too, and shows at full opacity
throughout. A card or detail that leaves the view moves out of it on the spring,
and a closing detail stays under its card's row as the row moves. When albums
come or go as a change begins, a card that the change moves far past the view
goes at once, and a closing detail closes where it stood.
A detail fades in as it grows open and fades out, with its shadow, as it shrinks
closed. The grid shows the new rows and scroll offset of a regroup, a resort,
albums coming or going above the album on top, and a reveal's scroll in one
frame. A card moves to another row only when the column count changes. A change
that comes while a motion still runs starts from where the cards stand, with no
card jumping. When the system reduces motion, the grid shows each new place at
once.

When a change of the columns' width leaves too little content to bring
the album on top to its place, the grid stops at the content's end. When the
width then changes again, the grid goes back to that album, where the list has
it now, unless the person has scrolled, opened or closed an album, picked
another order, turned grouping by artist on or off, or gone to another list
since. A new order or grouping ends the way back also when the width changed
while the grid still drew the old one. An open album that leaves the library,
also because the person deleted it or its last release, does not end the way
back.

On Windows and Linux a change of the column count moves every card, artist
heading and the open album's detail on screen from where it stood to where the
new rows put it, on the same spring as on the Mac, and the side pane's toggle
moves them on the pane's spring. A detail that opens, closes, switches or takes
another height moves them on the column change's spring. A detail that opens in
a slot of its own grows from nothing under its card's row and fades in, and one
that closes shrinks to nothing and fades out. A closing detail takes no pointer
and no keyboard focus, and a screen reader skips it. Focus that was in it goes
back to its album's card. A change that comes while they move starts from where
they stand, at the speed they have. When the system reduces motion, the grid
shows each new place at once.

On a Mac, the pinned artist strip is part of the grid's layout pass: the pass places
it from the scroll offset and the rows, in the same pass that places the cards and
the library's heading, and a scroll that runs no pass places it in the turn that
scrolls, so no frame shows the strip a frame behind the cards. A change of
the grid, including the side pane's toggle, moves the strip on the change's spring
with the cards.

The slot on top is the first card of the top row, or of the row below when more
than half of the top row is scrolled past, or the open detail while any of it
covers the top of the view. Once the person scrolls, the grid keeps the slot on
top where it stands through the next change, except that a grid at its top stays
there when its list changes (below). When the detail on top goes and the list
still has its album, the grid keeps that album's card where it stands instead. A
row of cards is as tall as its tallest card, and the grid takes that from its
count and the groups' read (*Browsing*), so a row stands as tall before its
albums load as after, and the rows on screen do not change height as the list
reads or drops the rows around them.

The grid's work for a frame, a change or a scroll reads only the rows near the
view, at any number of albums. The grid goes over the whole list only when the
list's count or groups or the column count change, to find where each artist's
group starts and which rows show an artist line.

When the person opens or closes an album's detail, the grid keeps that album's
card where it stands on screen, and the rows below the card move with the
detail. The grid starts the album page's live queries when the person asks to
open the detail. Once the queries answer, the grid measures the detail at its
row's width and uses that height to place the rows on the detail's spring.
The detail follows the same live queries while it is open and shows as much
of itself as its row has opened. Every way of opening or closing a detail,
such as a click on the card, the detail's close button, a menu
command, the side pane, or the open album leaving the list, runs on the same
spring. When the open album leaves the list, for any reason (deleted on this
Mac or another device, merged, or filtered out), the detail closes on that
spring and nothing stays selected: the grid reacts to the album leaving its
rows, not to what removed it. When no album is left in the list, the view's
*No albums* takes the grid's place at once, and no detail is left to close.

On a Mac, a closing detail's buttons are turned off while it closes, so they
take no click and no keyboard focus, and they look as they did.

When the person opens another album while a detail is open, the old detail
closes and the new detail opens under the clicked card, both on the same spring,
and the clicked card stays where it stands on screen. When the new album's card
is in the old detail's row, the detail's slot stays and shows the new album, and
its height moves on the spring. When the card is in another row, the old slot
shrinks while the new one grows, and the rows between them move by the
difference. When the old detail is above the view, it closes there, and only the
new detail's opening shows. No detail moves between rows. The old detail keeps
drawing its album until it has closed, and the new one opens once it has read
what it shows.

When the open detail lays out at another height after it has opened, its row
moves to the new height on the detail's spring.

A desktop album grid at its top stays at its top when the person picks another
order or turns grouping by artist on or off, and when albums come or go, and
shows the new rows from their first, also after the person has scrolled away and
back. An open album stays open under its card, wherever the card goes.

On a grid scrolled away from its top, when the person picks another order, or
turns grouping by artist on or off, the grid keeps the album on top where it
stands on screen. Grouped by artist, the grid keeps that album's card in the
same artist's group, or else its first card. When the open album's detail is on
top, the grid keeps the detail where it stands. The grid keeps drawing the old
order until it can draw the new one this way with the rows on screen read, and
then draws the new order in one frame. Until then, *Play*, *Add to queue*,
*Add next* and drags of picked albums go in the old order, which the grid
draws. Wherever the grid stands, when a read of
the new order fails, the grid keeps drawing the old order and the window's
alert shows the failure. The grid draws the new order once its reads answer.
When core refuses the new order's request, the grid keeps drawing the
old order until the person picks an order again.
When the new order doesn't hold the album on top, the grid stays at
the same scroll offset. When core can't place the album on top in the new order,
the grid shows the failure and keeps that album's place in the list. When albums
come or go above the album on top, the grid keeps that album's card where it
stands on screen. The grid keeps drawing the rows it had until it has read that
album's row at its new place, and then draws the new rows in one frame. While a
read of the list has failed and hasn't answered since, the grid doesn't wait for
that row, and draws the rows it has. When the album on top leaves the list, the
grid stays at the same scroll offset.

When the person resizes the window, the grid changes its columns as the width
crosses each column's threshold. Every card moves from where it stands to its
place in the new columns on the detail's spring, which cards crossing one
another on the way may show, and the card or detail the grid holds on top stays
where it stands on screen, as far as the content allows, so that a width that
crosses back puts the same card or detail in the same place again. Cards that enter or leave the
view slide in or out the same way. When the width crosses another threshold
while the cards still move, they move on from where they stand. The grid lays
its columns out in the width its scroll bar leaves: when macOS shows scroll bars
beside the content, the bar's width is kept from the columns, also while the
albums fit the view and the bar hides, so the columns stay the same as the list
grows past the view; when macOS shows scroll bars over the content, the columns
take the whole width.

When the person opens or closes the side pane, the album grid lays its columns
out for the width it has once the pane stops, as soon as the pane starts to
move. Every card moves and resizes to its final place on the pane's own
animation, and the album the grid keeps on top keeps its place on screen: the
album the person last opened or closed, or, once they have scrolled since, the
album they scrolled to the top. After the pane opens and closes, the grid shows
the same albums in the same places as before. As the pane starts to move, the
grid scrolls to the place of the album it keeps on top in the new columns. When
the grid finds no place for that album, it logs a warning that names its slot
and leaves the scroll where it is. When a change to the library has already moved
that album in the list and the grid has yet to learn its new place, the grid
also leaves the scroll where it is, and logs no warning. While the pane moves,
the library's heading above the grid keeps its left edge in line with the cards
of the first column on every frame. In Arabic and Hebrew, the edge that stays in
line is the right edge.

**The side pane's slide.** When the person opens or closes the side pane, the
window lays itself out once, for where the pane ends, and the pane's motion is a
spring that begins when the window commits that layout, at one time for the pane
and for every part of the content area that moves with it on the compositor, so
that however long the layout takes, the screen shows the whole slide. The album
grid's cards, heading and
scroll view are such parts, and no frame of the slide lays the window out while
the grid is the section. Every other screen in the content area (Import, the
artists and composers lists, a person's page, the other sections) follows the
slide with no jump. The rounded fill of the card that the artists and
composers lists, a person's page and a work's page show their detail in is a
plain layer that the window draws behind the section: it moves and resizes on
the pane's spring, from where it stands to where the section puts it once the
pane has stopped, which the window reads from one layout of the section at that
width before the slide. The rest of such a screen is SwiftUI, which cannot be a
plain layer: the window gives the section its width on each frame of the
slide, from where the pane stands, and SwiftUI lays the section out on the main
thread on each of those frames, with the text, the lists and the panes beside
them, such as Import's pane for the selected folder. Import's divider stands
where the list's width puts it and moves only with that width.
The page's background shows in the space the pane has still to cover while it
opens. A pane that opens from closed builds its content once the window has
sent the slide's first frame to the screen, so that the first frame waits for no
part of the pane: until then the pane slides in as its plain surface. In Arabic
and Hebrew the pane is at the window's left and slides in from there, and the
content area keeps its right edge at the window's right edge. With reduced
motion the pane does not slide: the window puts the pane, the cards and the
section at their places in the toggle's one layout, and a pane that opens from
closed builds its content in that layout.

On Windows and Linux the main window lays the title bar across the top, the
section and the side pane side by side under it, and the playback bar under
both, and screen readers read them in that order. The pane is at the right,
and in Arabic and Hebrew at the left, where it slides in from the window's
left edge. The pane is 420 points wide and moves on a spring of 0.24 s with a
bounce of 0.12. The album grid works out its new places once for a toggle, and
its cards, its open album and the library's heading move from the time the
pane does, on the pane's spring, the heading's left edge, or in Arabic and
Hebrew its right edge, in line with the cards of the first column on every
frame. A card on its way out of view shows until it arrives. Any other section takes the width the pane leaves it on each
frame, so Import's divider keeps its distance to its list. A second toggle
turns the pane and the cards from where they stand, with the speed they have.
A pane that opens from closed shows its plain surface in the first frame and
its content after it. A closed pane leaves the window, and its controls take no
pointer while it moves out. A change of section fades the section that leaves
over 200 ms, and that section takes no pointer. With reduced motion the pane,
the cards and the section stand at their places at once.

The album grid keeps an open album's detail associated with the entry the person
opened. When the grid groups by artist, the association uses that artist's
group. The grid uses the album's first entry if there is no grouping or the
group no longer holds the album. Each window of the grid's rows also says which
of those rows is the card of that entry, and on macOS the grid draws the detail
under that row. The window says the same of the card of the album on top, which
is how the grid knows where that card stands. Grouped by artist, the window also
says which artists' groups its rows are in and where each group starts. While the
rows, their count, the artists' groups and core's place for the card come from
different states of the library, the Mac grid keeps drawing the rows it has, so
that the detail moves together with its rows, and an album that the person opens
in that time shows its detail with the new rows. Whether or not an album is open,
the desktop grids keep drawing the rows they have while the rows and the artists'
groups come from different states of the library, so that each card stays under
its own artist. With no album open, a change of the library in the order the
flat grid draws doesn't wait for the grid's count, which moves no card there.
While a read of the drawn order's list has failed and hasn't answered since, a
change in that order doesn't wait: the grid draws the window's new rows under
the groups it has, and shows no detail that it would otherwise wait to place.
Each card then still belongs to the artist whose group the window says its row is
in, and an open detail stays with its card, so an album that two artists share
keeps both of its cards. Before the Mac grid draws another order, it waits for
that order's rows, count and artists' groups, also after one of those reads
failed. When core's read of the open album's place fails, the
Mac grid shows the failure, and shows no detail for that album until the read
answers. A write that moves the entry, such as a new title under a title sort,
keeps the detail with it. Revealing an album opens it
and scrolls to the associated entry. A write that moves the entry while the
reveal waits sends the reveal to its new place. Revealing a track from search,
Go to album or Go to Now Playing also scrolls that track into view within the
album and calls attention to it. The album's detail builds the track rows as
they come near the view and keeps each row it built while it stays open, and it
builds the row of the track that the last navigation to the album named wherever
that row stands: the detail's read names the track, and core answers with the
row's group, the group's column and its row in that column. A release the person
picks drops the named track. When the reveal names a track and the album's
detail is open already among the rows the grid has built around the view, the
grid keeps the scroll. Otherwise the grid sets the scroll in one frame so that
the album's card is at the top of the view, as far as the content's end allows.
When the content's end stops the card short of the top, the album's detail opens
under the card and brings the card to the top, as far as the content with the
open detail allows, on the opening's spring, so that the spring rests with the
card there and the detail's first track rows in view. For a track, the grid then
sets the scroll in one frame so that the track's row is in the middle of the
view, unless the whole row shows already. The person's own scroll, a plain click
on a card, or another album opening ends a reveal that has not finished.

The library's heading above the grid collapses as the grid scrolls through its
first 64 points, and the grid grows by the height the heading gives up. Once
the person's scroll comes to rest, the heading and the cards stay where they
stand. When a change moves the scroll offset into or out of those 64 points,
such as an album closing on a list shorter than the window, the heading moves to
its new collapse on the change's spring, in the same frames as the cards.

When the person leaves the library for another section and comes back, the
library's first frame shows the album grid as the person left it: the same
scroll offset, the same open detail and the same collapse of the heading above
the grid.

Each of the library's views, albums, artists and composers, keeps its own
scroll when the person switches views and comes back: the artists and composers
lists return at the offset they were left at, and a view opened for the first
time starts at its top. The heading over a view always matches that view's
scroll, and is expanded over a view at its top. From the first frame of a view
that appears, the heading shows that view's collapse, and a switch of views
changes the heading at once, with no animation: the heading moves on a spring
only when the content's own scroll moves it. An albums, artists or composers
view that shows its empty state, its error or no rows yet is at its top, so the
heading over it is expanded.

A click during a motion starts the next change from where every card and detail
stands, at the speed the motion gives them, and the clicked card stays where it
stands on screen. During a motion, a click goes to what the screen draws under
the pointer: a card takes it where the card is drawn, one the side pane has yet
to cover included. A click on the part of a closing side pane still on screen
does nothing, and no card under the pane takes it. On a Mac, hover and a card's
⋯ button follow the places the cards end at. A click on the ⋯ button of a card
still on its way opens the card's menu where the drawn button overlaps its final
place, and does nothing elsewhere on the button. Clicks on one card that come
faster than the spring leave the grid as the same clicks a second apart leave
it: the same scroll offset, the same detail and every card in the same place. A
toggle of the side pane while the pane moves turns the pane from where it
stands, at the speed it has.

An animated change of the grid, including the side pane's toggle, begins its
springs once its one layout has built and placed the views the motion moves, so
a slow first layout skips no part of the spring. The change then runs with no
layout of the grid on any frame, and every frame draws each card in view at the
size and place the motion gives it, never blank. A card whose size changes keeps
showing its cover, scaled to the card, until bae has decoded the cover at the new
size. Every frame draws the open detail only inside its row.
On every frame of a detail's opening and closing, the panel shows as the board
draws it, a rounded rectangle with its border and shadow, at the height the
motion gives it. Cards and artist headings draw over each other as they slide,
the pinned artist strip draws over all of them, and the strip, the cards
and the headings draw under the open detail's panel and its shadow. A detail's panel and its
shadow appear in the same frame.

**The person's menu.** Screen readers name the control *Your menu*. The
control identifies the person by their picture or initials (§5.4), or
shows no picture or initials when the person has no profile. The app
shows no menu until it has read the library's sync state on a Mac, Windows or
Linux, or whether the person is an admin on Android and iOS. The menu offers *Add device…*,
then *Invite someone…* for an admin, *Playlists*, *History* and
*Settings…*. Android and iOS omit the ellipses from these labels.
Add device opens the pairing of a new device, as *Add device…* on Your devices
does; Invite someone opens the invite, as People's *Invite…* does; on a Mac,
Windows or Linux computer whose library has no cloud home yet, *Set up a cloud home…* comes first and
opens the cloud home setup, as the Sync page's *Set up a cloud home…* does, and
Add device and Invite someone each open a sheet, titled *Add a device* or
*Invite someone*, that says the cloud home comes first: "To add a device, set
up a cloud home first. Your library and music stay on this Mac until you do."
(an invite says "To invite someone, …"), with
*Cancel* and *Set up a cloud home…*. On Windows and Linux, these sheets say
*this computer* in place of *this Mac*. While a setup of a cloud home runs, the
library counts as having one, so the menu offers no *Set up a cloud home…*, and
*Invite someone…* is disabled until the setup records where the library is
stored, as it ends. On macOS, Windows and Linux, Playlists
and History open in the pane that switches between *Queue*, *Playlists* and
*History*.
On Android and iOS each opens its own screen with a back control.

A release has tracks, a cover, and the files its tracks play from. Its pressing
facts are typed values in bae's own vocabulary (Appendix H), read from what the
catalogs state, so a surface shows one shape whichever catalog stated them.

### 2.2 Tracks, files and segments

A track plays from *segments* of files, so one disc image plays as many tracks.

Carol's first disc is one FLAC image with a CUE sheet listing eleven tracks.
bae stores the image once, as one file of the release, and gives each track a
segment of it: a start and end sample. Ana's per-track FLAC files are the
simple case: each track has one segment covering its whole file.

A track may have two segments: its *pregap*, then its main body. A pregap is the
audio before a track's index 01 on a CD, such as a count-in or applause. It can
be stored audio in the same file or the file before, or silence a CUE `PREGAP`
line asks bae to generate. §7.4 says how playback uses it.
A track's length runs from its index 01 to where the next track's stream starts
(that track's index 00 when it has a pregap in this file), or to the end of its
file, so it leaves out the pregap of the track after it.

A release holds its *mediums*: the discs, records or tapes its audio was read
from, in order, each with its carrier where the source states one and its
number of sides (a CD is one side, a record as many as its tracks' positions
name). They are the ones its source states for what the person has, not every
medium the pressing is made of: Carol's CD rip of a box of records and CDs
holds the CDs alone, while the pressing's media still say what the box is. A
medium no track sits on stays among them (§3.6).

Each track records:

- its playing order in the release, counted from zero across every side;
- its place: the medium it sits on, the side of that medium, and its number
  on that side. Every track has one, written when a source is applied and
  never edited (§3.6). Its label is a display of the place: a track on a
  record or cassette reads by its side's letter, the letters counting the
  sides of the release's records and cassettes in order (A … Z, then AA, AB,
  …), so a 2×Vinyl rip reads A1 … D5; a track on any other medium reads by its
  number, under its disc when the release holds more than one medium (disc =
  the medium's position among the release's), so the box's CD rip reads
  "Disc 2 · 3". Playback pauses between sides and discs by it (§7.3);
- its length, measured from its audio at import (§3.7). Every track has one,
  so every surface that lists tracks (the album page, a playlist's page, the
  queue, History, search, a work's recordings, a composer's track credits, the
  release editor, a Subsonic song) shows each track's length, and none has a
  case for a track without one;
- its audio format: content type, sample rate, bits per sample, channels;
- its loudness, measured at import (§3.7).

A track's sample rate and channel count are above zero, and its bit depth is
absent (lossy audio) or 1 to 32; the database refuses any other value. Import
refuses audio that states a deeper one: the scan lists its folder as one bae
can't import, naming the file and its bit depth (§3.1). A stored value that
breaks these rules fails reading the track with an error naming it.

Each file records what the scan read of it: the role it plays (audio, track
sheet, artwork, damaged image, document, other), for a document which kind it
is (a CUE sheet read as text, a rip log, an AccurateRip report, a playlist,
or other text), its content type, and for audio, and only audio, the
container its bytes are in (read from the bytes, never the file's name),
duration, sample rate, bit depth or bitrate, channels, and whether it held one
track or a CUE-described disc. Lossless codecs state a bit depth; lossy ones a
bitrate. The role and the kind are kept because the content type can't say
them: a damaged image is stored as plain bytes, and a CUE sheet, a rip log and
a playlist all as text. The scan reads a document's kind from its name: `.log`
a rip log, `.accurip` an AccurateRip report, `.m3u` and `.m3u8` a playlist,
`.txt` other text.
Re-identifying a library release reads its files as the role and kind each
recorded, not from their names: its audio, by the facts its import stored, its
track sheets (parsed again from the file), its rip logs and its AccurateRip
reports. It reads each sheet, log, report and image from wherever this device
can get it: the original on this device, the device's cache or storage. When
none of those can give a file, such as an original that moved or changed,
re-identifying leaves that file out and reads the others (§3.3). A reading of
the release's Disc ID leaves it out the same way, and a save of a track
sheet's binding fails with the reason.

The files of a release include everything in its folder, not only the audio:
the CUE sheet, the rip log, scans of the booklet. The one exception is audio
the import left out because it lands on none of the release's discs (§3.6),
which the release has no file of. A release's files come back whole on export
(§4.6).

Only the release editor lists the files no track plays from, in its *Files*
list (§3.8): a folder's import pane and the *Edit release* sheet show it, in
the release's file order. Details and the album page list none of them on any
platform. An image bae can show is in the release's images, never in that list.

### 2.3 Artists and credits

Artists credit albums, releases, tracks and works:

| Credit | Table | What it says |
|---|---|---|
| An album's artists | `album_people` | who the album is by, in credit order |
| A track's artists | `track_people` | who the track is by, in credit order; a track with none is by the album's artists |
| A release's roles | `release_person_roles` | who did what on the release: one of bae's roles (Appendix H) or the catalog's own words, with their qualifiers |
| A track's roles | `track_person_roles` | who did what on the track, in the same terms |
| A work's artists | `work_people` | who is credited on the work, and in what role: one of bae's roles (Appendix H) or the catalog's own words, with their qualifiers |

An artist row holds a name, a sort name, and the artist's MusicBrainz and
Discogs ids where known. It carries the person's kept pictures, one of them the main picture (§4.1), and a bio and links for each library language (§5.3).

**A person's data.** For a person who links a MusicBrainz or Discogs record,
bae downloads in the background a picture, a bio and links for each library
language, their other names, what MusicBrainz says of them in short fields and
their band memberships. An import, a release editor's save, the automation
tool's release update and a link write without waiting for that data and
without failing for it: the person joins the library with their name, credits
and catalog ids.

The write that credits a person who links a record queues them in the same
transaction (`person_download_queue`, Appendix A), unless bae has downloaded
their data (`person_data_downloaded`). Opening the page of a person who links a
record queues them the same way (*A person's page*, below). So bae queues a
band's member whom the library knows by name alone when a release credits them
or when someone opens their page. A write that gives a person a record queues
them again, since bae has not asked that record's sources: a link (below, **Link <catalog>…**); an import, a release editor's
save, the automation tool's release update or its metadata update whose credit
names an existing person by one id and carries a MusicBrainz or Discogs id they
lacked; and a merge that gives the survivor an id of the person merged into
them, whether the person asked for the merge, a link made it or one of those
writes did. bae does not queue a person who links no record, such as one
entered by hand. The queue is this device's own and outlasts a restart, so the
device that wrote the credit, or on which someone opened the page, downloads the
data, which then syncs.

While the library is open, bae downloads one person at a time, in the queue's
order, and asks about nobody while coven says the device has no usable network.
A person whose page someone has open goes first, the page opened last before the
others, and then the people credited on a release whose Details someone has
open. A download that nobody waits for gives way to either, and the download of
a release's person gives way to a person whose page is open. A download's calls
go in the Background line, and in the Awaited line while its person's page, or
the Details of a release that credits them, is open (§3.4, *Which lookups go
first*). The languages asked for are the library's (§5.3).

A download stores what the sources give in one transaction. bae stores what
MusicBrainz says of the person in its short fields (their disambiguation, type,
country and life span), which the artist field's dropdown shows under their
name, unless something is stored already. bae adds the record's other names to
the person's: MusicBrainz' aliases, except those of the type *Search hint*,
which list misspellings rather than names, and Discogs' name variations, the
spaces around each aside. A name that folds to the person's own name, or to one
of their other names, adds nothing, and of two names one download gives that
fold to one key the first stays. bae fills each library language. The bio is
the Wikipedia article in that language, which bae finds through the Wikidata
item the MusicBrainz or Discogs record names, else Discogs' profile, and the
stored bio names its source. The links are the answering sources' links for
that language. A band's members and a member's bands come from MusicBrainz'
member-of-band relationships, with what each member plays, else from Discogs'
members and groups, and replace the ones the person had at that end. Each
catalog names a member by their record, so a member the library holds is that
person, and storing the same members again adds nobody. A member or band the
library lacks joins it with a name and a catalog id alone, and bae downloads
nothing about them until a release credits them or someone opens their page, so
a download goes one level deep. For a person who keeps no picture, bae fetches
Discogs' picture of them, else the one Wikimedia Commons has for their Wikidata item, which it asks for
at 960 pixels wide. The picture becomes their main picture and names the
address it was copied from, so the person's Pictures sheet shows it as kept.
bae takes Commons' only once Discogs has answered that it has none, or when it
holds no key to ask Discogs, since a person keeps the first picture stored.
What the person at bae typed or picked meanwhile stays: a field that has text
keeps it, and a person who keeps a picture gets none. A Discogs record bae
holds no key to ask about gives nothing.

A source bae can't reach fails nothing. The download stores what the others
gave, except a field that the missing source could have given a preferred value
or added to, since a field that has text keeps it: the bio waits for Wikipedia,
the links wait for MusicBrainz, Discogs and Wikipedia, and the members and
bands wait for MusicBrainz. When bae could not reach a source or fetch a
picture, and asking again may succeed, bae moves the person to the queue's end.
bae asks about them again after a minute, twice as long after each further
failure, up to an hour, and at once when the library next opens or someone
opens their page. The queue keeps when that is, and whether MusicBrainz keeps
the person bae asks about waiting, which the Activity panel's line reads (§6.4).
A later download stores no picture, bio, links or other name that an earlier one
gave
(`person_download_parts`), so what the person at bae removed in between stays
removed. bae does not ask again after an answer that asking again cannot
change, such as a request the source refuses, and it leaves out a picture that
is no image. When Discogs asks for a key, because this device holds none or
Discogs refused the one it holds, bae stores what the other sources gave and
takes the person off the queue without marking them downloaded, so a later
write that credits them, or opening their page, queues them again. Once each source has answered, bae
marks the person downloaded and takes them off the queue, and asks about them
again when a write gives them a record.

**An album's and a track's artists are each one ordered list.** No credit is
the album's "own" artist with the others added: the first credit is position
0 of the same list. Each place in a list is its own row, so a list that names
one artist twice keeps both credits. Every reader takes the whole list:

- An album's line names every credit in order (see "Credit lines" below).
- Library search finds an album by its title or by any of its credits' names
  (an artist's own name or the other name the credit prints), and an artist
  or a composer by its name, its sort name or any of its other names. An editor's artist search finds artists the same way, and by their
  library, MusicBrainz or Discogs id. A query matches
  anywhere inside a title or a name, ignoring case by Unicode's lowercase
  (accents still count: `ecrin` doesn't find `Écrin`), and each kind of result
  comes in title or name order, ties going by id. A search that finds nothing
  of any kind shows its no-results state, and a search screen leaves out each
  section that found nothing.
- A track shows its own credits, else its album's, wherever bae names a
  track's artists: its search row, its row in an album's detail, what plays,
  the tags of a saved copy, and Subsonic's songs.
- Sorting albums by artist compares every credit's sort name (else its name)
  in list order, so an album by A comes before one by A and B, which comes
  before one by A and C. The storage table's artist column sorts the same way.
- The artist list and an artist's page count an album for every artist its
  list names, once per artist.

**Credit lines.** A credit names an artist and, when another credit follows
it, what the source prints between them: MusicBrainz's join phrase (" feat. ",
" & "), Discogs's `join` (a comma as ", ", any other word or sign with a space
either side). The last credit's join is never printed, and is not kept. bae
keeps a line as names with typed joins, never as one string. bae recognizes
" feat. ", " & ", " and ", " with " and " vs. " (any spacing and case; a comma
or nothing is the plain join) and keeps any other join as the source wrote it.
The apps show a recognized join in the viewer's language (a language that writes
"feat." in Latin letters, as Chinese does, says "feat."), show an
unrecognized join as written, and join each run of plain names with their
list formatter in the viewer's language ("A feat. B, C, and D"): the album
page and its track rows, the grid, the queue and now playing, search results,
the import list and catalog picker rows. A line that leaves bae with no
language (what AirPlay and DLNA devices are sent, Subsonic's `artist`, the
identification title search, the folder name of Save as) joins plain names with
", " and writes a recognized join in English. Save as's tags hold each credit
as its own value, ARTIST repeated for the track's credits and ALBUMARTIST
repeated for the album's, and join nothing. A track's line is its own credits,
else its album's. Each credit still names its artist, so the artist's page
lists the album and Subsonic lists every credited artist in `people` (its
one `artistId` is the first credit's).

**An artist's other names.** `people.name` is the name an artist goes by.
The artist's other names are one list, `person_names`, keyed by the artist
and the folded name: one name of an artist is one row. A row comes from
either source: a name a credit prints for the artist that is not the
artist's own, a MusicBrainz credit name or a Discogs name variation (`anv`)
(the spaces around either aside), on an album or track credit, a role credit
(a release's or a track's) or a work's artist; or an alias of a catalog
record the artist's data comes from (§2.3, *A person's data*). A credit links one of them,
or none to print the artist's own name; it is never text. Importing decides
it once the artist is: a printed name that folds to the artist's own links
none, any other links that name, added if new. A merged artist's credit
prints the stored name it links, else the survivor's name. A merge makes the
dropped artist's own name one of the survivor's other names, unless it folds to
the name the survivor keeps, and its credits that linked none link it. Credits with no
catalog id name no library artist: a name never matches an artist, its own or
another, and the credit makes a new artist (§2.3, *Which artist a credit
names*). Edit lists the names, and
renames or removes each in one write with every credit linking it: renamed,
they print the new name; removed, the artist's own. The page shows the names
under the person's name ("Also known as") but does not edit them. Adding or
renaming a name of an artist deleted or merged away meanwhile is refused. The
artist field of an editor opens a dropdown that hangs from the middle of the
bottom of the field. Top to bottom it shows the field's credits as person
rows, each ending in ✕, which removes the credit; a credit that adds a new
person carries a *New* chip after its name. For a *New* credit whose name
library people share, a *Suggested* label follows, over those people. A
*Search* label follows, over the search field (placeholder "Find a person, or
type a new name"). While the person searches, the library people it finds
come next, then the people MusicBrainz and Discogs list under the typed name
whose record no library person links (the first five of each catalog the
device asks, Discogs only with a stored Discogs key), and last comes an
*Add “…” as a new person* row for the typed name. Return in the search field
adds the typed name, as that row does. The library is searched 200 ms after
the last key and the catalogs 500 ms after it. The people the search and the catalogs
found scroll once they are taller than 280 points, between the search field and
the rows under them, and a new search's people show from the first one. The
dropdown opens on macOS, Windows and Linux. On
Windows and Linux the search field takes the keyboard when the dropdown opens,
the dropdown is no taller than a popover shows, and the rows
over the *Search* label scroll when they do not fit. The
dropdown has no heading for the field's kind.
Every person is a library row: the person's picture, their name and a second
line that describes them. A library person's says
"Also known as …" when the search matched one of the person's other
names, else what MusicBrainz says of them (its disambiguation, country and
years, stored with the person's data), and is empty when it says nothing. A
catalog's person is drawn as the same row, with no mark of which catalog found
them: MusicBrainz's with no picture and its disambiguation, country and years,
Discogs' with its thumbnail and an empty second line, since Discogs' search
says nothing in words. When Discogs found one of the people listed,
Discogs' data notice (§2.5, *Discogs' data notice*) is the last line of the
catalogs' people. The notice names Discogs once for the list, is a link and no
person to pick, and opens Discogs' search page for the typed name, which has
those people together. The library people show at once; until the catalogs
answer, a loading row stands where their people will be, or, while MusicBrainz
turns everyone away and keeps their search waiting (§3.4), "MusicBrainz is
busy. Waiting…". A catalog bae cannot reach, because the device is offline or the catalog fails, is named in one
line in their place ("bae cannot reach MusicBrainz or Discogs."), and the rest
of the dropdown works as before. When a read of the library's people or of the
catalogs' answer fails, a line in their place says why, with *Details* for the
cause, until the read answers again. A found, suggested or catalog person ends in
›, and a click anywhere on the row picks the person, prints their own name and
closes the dropdown. Picking a catalog's person credits a new person by the
catalog's name for them and their record, shown with *New*; the save creates
them linked to that record and fills their data as for any person a save
creates (§2.3, "A person's data"). Other names are not offered for picking: they only explain why a
search found a person. The dropdown never opens a person's page. A credit that
adds a person shows *New*, and the library people whose name matches a *New*
credit's name show under *Suggested*; picking one credits that person instead. While the field is open,
its list shows each artist as it is now, so an artist added, renamed or given
another name meanwhile shows as it is. Picking an artist for a tag credit that
spelled it differently prints the artist's own name.

**A person's page.** One page shows an artist, a composer or any other
credited person, whatever they did. The page shows at once what the library has
of them. While the page is open and the device is online, bae downloads what the
library lacks of the person's data (*A person's data*), such as for a band's
member whom the library knows by name and catalog id alone, and the page shows
each part as bae saves it: the picture, bio, links and other names, and the
person's own bands and members, whose pages do the same. What bae downloads
stays in the library. Offline, the page shows what bae has saved, and bae
downloads the rest once the device is online again. The page's header shows the person's main picture
and name and, under the name, the person's other names when they
have some ("Also known as"). Under it come the bio, in secondary text, cut at four lines with *More* under it only when the text is cut, and its source ("From Wikipedia"), in the device's language when that is a library language and else
in the library's first language. When the bio or
the main picture is from
Discogs, Discogs' data notice (§2.5, *Discogs' data notice*) ends the header,
after the bio, opens the person's Discogs record, and takes the place of the
source line of a bio from Discogs. The page then has the links of the bio's
language and the sections that apply, in this order:
*Albums* when they made albums, *Works* when they wrote any, *Members* for a
band or *Member of* for a person in bands, then one section for each other role
(*Piano*, *Producer*, *Guitar*), which lists the albums they hold the role on, on a
release's credit or on a track's. A writing role (Appendix H) is no section: it
is what the Works section lists. The role sections go in the order of Details'
parts: musicians (performers, instruments, voices), then production roles, then
any other role, each part by its roles' keys, and an album holding a role on
several credits is listed once.
*Albums*, *Works* and the role sections start with the albums and works that the
library credits the person on. The ones that MusicBrainz or Discogs give the
person and the library lacks follow, dimmed, by year, one of unknown year after
every year, and those of one year by title, then by id. bae saves the lists of
both catalogs with the person's data, so the page shows them offline. A work that
the library lacks shows the empty cover, and a screen reader says *Not in your
library* after the words of a row or tile for an album or work that the library
lacks. A section ends with Discogs' data notice (§2.5, *Discogs' data notice*)
when Discogs named an album or work that the library lacks among the rows the
section shows, and the notice opens the Discogs record of the person whose page
it is.
Each section heading shows how many tiles or rows the section lists (*Works*
counts works, not the parts beneath them) and, when the library lacks some of
them, how many the library holds (*9, 2 in your library*). Nothing else shows a
count but the merge preview (below). A section shows two rows of tiles; *Works* shows its
first five works with the parts beneath them, and *Members* and *Member of*
their first five rows. While the page reads a section's rows, the section keeps
a place for each row or tile it is to show, as tall as that row or tile, so that
the sections under it stay where they are.
When a row arrives in or leaves a section, the page
shows the change and the section's new last row in one step. On Windows and
Linux, resizing the page changes how many tiles fill its two rows. Changing the device language refreshes the bio
and links independently of the tiles. On a computer, a click on a tile of an *Albums* or role
section opens that album in the Library's album grid, with its detail open, when
the library holds the album. A click or tap on an album or work that the library
lacks opens a page with what the catalogs say about it.
When a section lists more, **See all** in its heading
opens the whole list: on a phone a screen
pushed over the page, on a computer the card, in the page's place, titled with the section's name and
the person's name and listing the section's rows. Its Back returns to the person's page, and on
macOS, Windows and Linux it is named *Back to* and the person's name. On Android and
macOS, the back button of a person's page opened from the artists or composers
list is named *Back to artists* or *Back to composers*, and on a Mac it clears the selected artist or composer; on iOS it shows the
list's title. On a Mac, a screen reader reads the artist or composer whose page
is open as selected in the list. A page opened from an album, a credit, search or another page
goes back there. On a Mac such a page opens in the Library in place of what it
showed, and its Back is named *Back to* and the album's title, the page's title
or the view's name (§2.1, *Browsing*). A person
or band in *Members* or *Member of* is a row with the picture, the name and what
the person plays there, listed by name; a person bae has no picture of gets an
empty picture. Each section counts and lists the people at the other end of the
page's person's memberships. A
section heading stays pinned under the bar while its rows scroll, on a computer at
the top of the card. On Android, TalkBack reads the pinned heading before the
rows under it. On a computer the links run down a sidebar at the top right of
the page, with the sections beside it, and on a phone they come last, as rows.
Each link shows its site's mark and no web address. Each link is a row with the
mark, then the site's name in the accent, and on a Mac the links have no label
over them. On iOS and Android a tap anywhere on the row opens the link. On
Windows and Linux a link's name underlines under the pointer, and screen
readers read it as a link. bae tells the site by the link's host: Wikipedia, Wikidata, Discogs, MusicBrainz,
AllMusic, Bandcamp,
YouTube, Instagram, SoundCloud or Facebook, and any other address is a website.
Bandcamp and Instagram use their own marks at the same visual size.
MusicBrainz, unknown sites, and sites whose owner's terms do not allow the logo
as bae draws it use the globe: Wikipedia, Wikidata, Discogs, AllMusic, Apple
Music, Genius, Spotify, YouTube, SoundCloud and Facebook. On desktops, release
catalog links use the marks for Bandcamp, Deezer, Musik-Sammler and Rate Your
Music. Phones use the catalog's mark for Bandcamp and use the globe for the
other catalogs.
Wikipedia, Wikidata, Discogs and MusicBrainz links open at once; a link to any other site first asks "Open
link?" and says "The link goes to" the address, with **Open**, the default, and **Cancel**. On
Android, when no app on the device opens a link, a notice under the link's row
says so, and so does one on Windows or Linux that the browser does not open. There,
a link that fails while its row is off screen says so in the window's alert, as when
the person left the page or opened a section's whole list or a work; a person who
comes back from the list or the work finds the notice under the row too. On
Android and iOS, a page whose person leaves the library says *This person is not
in your library anymore.* and stays open until the person using bae goes back.
The whole list of a section says the same, and an open *Edit* or *Merge* closes.
The page's menu (⋯ on a computer and on iOS, ⋮ on Android) offers **Edit…** and
**Merge…**. On Android and iOS the bar shows the person's small round picture and
name as the header scrolls under it (§2.1, *Browsing*).

**Band membership.** A band's members and a person's bands are rows between
two artists, each with what the member plays in the band (`person_members`).
They sync and show offline like the rest of the page. A catalog states them for
the person linked to it: MusicBrainz' member-of-band relationships with their
instruments, else Discogs' members and groups, which name no instrument. Each row
also keeps the catalog that named it, the one of the lookup that wrote the row
last. *Members* and *Member of* end with Discogs'
data notice (§2.5, *Discogs' data notice*) when Discogs named a membership among the rows they show: the first
five on the person's page, and each of them in the whole list that *See all*
opens. The notice arrives with the rows and opens the Discogs record of the
person whose page it is. Storing
one catalog's account of a person replaces the memberships of that person on
that side, as a band's members or as a member's bands. The artist at the other
end is found as a credit is found: the artist holding the credit's catalog id,
else a new artist. An artist that no credit and no other membership
names is deleted with the last membership that names it, and kept until then
however few credits it has. A merge shows the memberships of both artists as the
survivor's, with both their instruments, and an artist is never its own member.

**A person's pictures.** Each person has their own kept pictures, which sync
and show offline, and one of them is the main picture their page shows.
On Android, the person editor marks the round main picture with an accent ring
and a *Main* chip.
**Browse sources…** in Edit opens *Pictures*: the kept pictures first, then each
linked source's pictures (Wikimedia Commons, Discogs), which bae fetches as the
sheet opens and never stores. Each section's heading counts its pictures. On a
Mac, Windows and Linux each picture is a button that picks it, which a screen
reader reads by its section (a kept picture as "Kept in your library", a
source's by the source) with the picture's chip as its value: Main, Kept, or on
the picture added from a file *From this Mac*, which on Windows and Linux says
*From this computer*. A screen reader reads the picked picture as selected.
Only Discogs and Wikimedia Commons
give pictures, so the sections are theirs, and a source that gave none has no
section; a Discogs section without a stored key says it needs the key. While
sources still answer, one line with a spinner under the sections names them
("Fetching pictures from Wikimedia Commons and Discogs…"), and while
MusicBrainz turns everyone away and keeps them waiting (§3.4), that line says
"MusicBrainz is busy. Waiting…" instead. Offline,
only the kept pictures show, and one line under them names every source bae
can't reach ("bae cannot reach Wikimedia Commons or Discogs offline, so only
kept pictures show."). bae fetches the bytes of each source picture on every
platform, a phone included. **Keep** copies a source's picture into
the library, and shows *Kept*, off, once the library holds a copy; the copy
is the kept picture that names the source picture's address, and a Keep from
another source's address, or a picture added from a file, leaves a source
picture unkept. The Discogs section ends with
Discogs' data notice (§2.5, *Discogs' data notice*), and the picture the person
picks or opens shows the notice too when it is from Discogs: a source's picture
shows it in place of the line that says where the picture is from, and a kept
picture that bae copied from Discogs shows it under *Kept in your library*. A
kept picture's thumbnail shows none, since picking or opening the picture shows
the notice. Each of these notices opens the person's Discogs record. A person's first kept picture is their main picture. A kept picture offers **Use as main** and **Remove**; removing the main picture makes the earliest picture left the main one.
On Android, the person can scroll the picture viewer when the picture and
its controls need more room.
**Add picture…** opens the system's file or photo picker. In the Windows and
Linux editor, the inline control says **+ Add**. The picked file joins the kept
pictures. On iOS, each photo the person picks joins them, one picked while an
earlier one still loads included, and leaving the screen drops neither.
On a Mac, a picture write that the person started in *Pictures* goes on after
**Done**, and shows its error if it fails.
If bae can't read the image, bae shows "Could not read that picture."
A release's pictures never change.

Two artists are merged into one by any write that finds one catalog id on
two artists, since one id is one artist (below), and by a person who says two
artists are one. The person picks the other artist and the name the merged
artist keeps. Their merge is the one a write makes: the artist with the
smaller id survives and takes the other's catalog ids, and the
kept pictures of both. The survivor's main picture stays its main picture, and a
survivor with none takes the other's, as a survivor of whom MusicBrainz says
nothing takes what it says of the other. In each language the survivor keeps
its own bio and links, and takes the other artist's bio where it has no bio in
that language and the other artist's links where it has no link in that
language. The dropped artist's own name becomes one of the survivor's other names,
unless it folds to the kept name, and every credit of the dropped artist
that linked no other name links it, so the credit goes on printing it. The survivor then goes by the kept name, with the sort name of
the artist that had that name. A merge of an artist with itself, or of an
artist deleted or merged away meanwhile, is refused.

**Editing a person.** **Edit…** opens a dialog on a Mac, Windows and Linux, a
sheet on iOS and a screen on Android. A person's name, bio, links and other names change in one
write. Each field shows its value as text the person can't type into, with a
menu beside it that names the source the value came from: the source the
person picked it from, which the library stores with the bio, with the links
of each language and with the name. A name or links that change with no source
picked, as a rename changes a name, have none, and the menu names none; a value
left as it is keeps its source, and picking a source's value that equals the
field's stores that source. A merge gives the survivor the other artist's links
with their source where the survivor has none, and the survivor takes the
kept name with that name's source, the survivor's own or the other artist's. Opening the menu asks
every linked source (Wikipedia, Discogs, MusicBrainz) for its value as it is
now, and each source shows a spinner until it answers. On a Mac the menu opens
under the field, and on Windows and Linux under the pop-up button, with its
right edge on the pop-up's, and in Arabic and Hebrew with its left edge on the
pop-up's. A
source that is still asking shows its name in full but can't be picked yet, and the menu checks the
field's source only once that source has answered. The menu has a row
for each linked source that can give the field, Wikimedia Commons, which gives
pictures only, never among them. A row shows the source's value for the
field in the library language the editor shows: the name; the bio in that
language; the links the source gives for that language, with those it gives
for no language counting for every language. A source with nothing for the
field shows dimmed, as none. Picking a row fills the field with its value and
stores the row's source with it. A linked Discogs record asks nothing without
a stored Discogs key, and the menu shows Discogs as needing the key; a phone
stores no key, so on a phone Discogs always needs it. A source bae can't reach
has no row: the menu says in one line which sources, naming every one of them
("bae cannot reach Wikipedia or Discogs offline, so the bio stays as it is."),
and the field stays as it is. The menu of a person who links no record says
"No linked record" in one line that can't be picked, in place of the sources'
rows. While MusicBrainz turns everyone away and keeps the sources waiting
(§3.4), an open menu also says "MusicBrainz is busy. Waiting…" under its rows. Switching the language asks the sources
again. The editor has no *Edited* choice and no note that a source has changed.
While the name, or the bio or the links of the
language shown, have a value from Discogs, one Discogs data notice (§2.5,
*Discogs' data notice*) follows those fields, and an open menu that shows a
value from Discogs ends with the notice too. Each opens the person's Discogs
record.
The write holds only what the person changed, so a field they left alone stays
as the library holds it. On Windows and Linux, the editor keeps pending changes
while the library updates its fields. If saving fails, the editor shows the
failure and keeps those changes. On iOS, Windows and Linux, **Save** is off
while a name is blank. A bio keeps its source unless the person picks another
source's, so every bio has the source it came from, and bae refuses a new bio
from no source. On the Mac, Windows and Linux, closing the editor leaves a save
running, and one that fails after the editor closed shows why in an alert.
The editor first shows the person's kept pictures with **Browse sources…** and
the button that opens the picture picker. On a Mac, Windows and Linux, a screen
reader reads each of those pictures as *Kept in your library*, and reads the
main one as selected. The editor then shows the name and,
for each library language the bio and the links (§5.3); a control that lists
the library's languages, each by its name in its own language ("Svenska"),
switches the per-language fields, and shows only
while the library has more than one language. After the fields come the person's other names, then **Linked to**: the catalog records the
person links to. The other names section lists each name in a field with
**Remove**, and a field that adds one. On Windows and Linux, the editor shows
**Remove** in red with no border. A name the artist and an artist merged into
it both have is listed once, and renaming or removing it changes every
credit that prints it. Adding a name the person already goes by adds nothing.
A linked record opens its catalog page and can't be removed here: a line says a
wrong link comes from a release's credit, to be fixed on Discogs or
MusicBrainz. On Android, when no app on the device opens a record's page, the
editor says so under the records, and on Windows and Linux the window's alert
says that the browser did not open it. A person links at most one record in
each catalog, so the editor offers **Link <catalog>…** only for a catalog with
none yet (core says which, with the person's head); it searches that catalog
for the person's name and lists each match with what the catalog says about it,
and picking one links it, after which bae downloads the person's data (above,
*A person's data*). On
a Mac, Windows and Linux the Link sheet opens over the editor, which stays open
beneath it with what the person typed. There the sheet's name field starts with
the person's name selected, so typing another name replaces it, pressing Return
in it searches for the name the field then has, and a link that fails keeps the
sheet open and shows why in an alert. The
sheet selects the best match when the matches load, so Link links it unless the
person picks another, and a link that succeeds closes the sheet. On Windows and
Linux, closing the sheet leaves a link running, and one that fails after the
sheet closed shows why in an alert. While a link runs, Return in the name
field starts no search. On iOS and Android, picking a match
closes the screen while the link runs on. While it searches, the list shows that it is loading, or,
while MusicBrainz turns everyone away and keeps the search waiting,
"MusicBrainz is busy. Waiting…"; Discogs without a stored key shows that it
needs the key, and a catalog bae can't reach shows that bae can't reach it,
each in the list's place. Under Discogs' matches, Discogs' data notice (§2.5, *Discogs' data
notice*) opens Discogs' search page for the name searched, since each match has
a page of its own. Another person who already links that record merges with this one,
because one id is one artist; the page keeps the name of the person with the
smaller id. A page lists the records its person links, each opening its catalog
page. The new name is the artist's own, so every credit that prints the
artist's own name prints the new one.
A new name that folds to the old one keeps the artist's sort name; any other
new name drops it, because a sort name sorts the name it was made for.
Editing an artist deleted or merged away meanwhile is refused, and so is an
edit that renames or removes another name that is no longer there.
On Android, the editor centers a read failure in place of its fields and
offers **Details** and **Retry** when available.
**Merge…** opens a sheet on a Mac, Windows, Linux and iOS and a screen on
Android, whose field finds the other person among everyone bae knows, not only
the artists on the list, but not the page's own person. On iOS the field has the
focus as the sheet opens, and the sheet opens above the keyboard, as tall as what
it shows. On a Mac, Windows and Linux the list of found people is as tall as its
rows, up to a height past which it scrolls. Each found person shows the sections
their page has in place of a count. While the field finds anew, the screen
keeps showing the people it found last until the new ones arrive. On a Mac,
Windows and Linux a new text in the field drops the picked person, the sheet's
title follows the person's name, and a failed search says why in the list's
place, with **Details** and, when another read can help, **Retry**, until the
read answers again. On iOS a failed search says why in a message. On a Mac a
screen reader reads the picked person as selected. Picking one shows, before anything merges, both people, each with
the sections their page has and how many of the library's albums, works or people
each lists, the one page
they become with its main picture (the survivor's, else the other's) and the
sections of both, each counted once for what both list, and asks which of the
two names the page keeps: on a Mac,
Windows and Linux a sheet, on iOS a sheet (not an alert) and on Android a dialog,
each with the page's own name chosen first and **Merge**. On a Mac, Windows and
Linux, a screen reader reads the two names as radio buttons and reads the chosen
one as selected, and the sheet closes when one of the two people leaves the
library. On a Mac, Windows and Linux a failed read of what the merge gives shows
why and keeps the field and its list, whose **Merge…** reads again. On Android the merge
dialog offers **Retry** when reading the preview fails and another read can help.
A merge that fails on a Mac, Windows or Linux keeps the sheet and the chosen name
and shows why. After the merge, the page shows the merged person and lists every
credit of both. When an edit or a merge gives an artist a
name that one of its other names, or another name of an artist merged into it,
folds to, that name is no other name any more, and its credits print the
artist's own name.

Merging records that one artist was absorbed into the other; both rows stay, so
a credit naming the absorbed artist still resolves. Every read shows the
survivor: the page of an artist merged away, open or opened later, shows the
artist it merged into. A chain of merges shows its last artist. The artist each artist
shows as is kept on the device (`person_shown_as`), written in the same write
as the artist or the merge that decides it. No write deletes a merge; an
artist a merge names stays while the merge does, and any other artist is
deleted by the write that leaves nothing crediting it (§2.1), with its other
names and its picture.

**Which artist a credit names.** A credit names a library artist only by a
catalog id. One rule decides, inside the transaction that
writes the credit, so nothing landing in between can make it wrong:

1. A credit carrying a MusicBrainz or Discogs id is the library artist holding
   that id, followed through any merge, or the new artist an earlier credit
   of the same write makes holding it. One id is one artist: where several
   library artists hold it, the write merges them into the one with the
   smallest id, which takes the ids and sort name it lacks from the others,
   and the credit names it. Where the credit's two ids disagree, naming two
   artists or an artist that holds a different id of the other catalog, the
   MusicBrainz id decides: the credit's Discogs id is dropped, and the credit
   goes by its MusicBrainz id alone. MusicBrainz' and Discogs' Various
   Artists entries are one artist: a credit naming one by its id alone, which
   no artist holds, goes by both.
2. Otherwise it is a new artist, even when library artists go by the
   credit's name. Credits of one write that print the same folded name and
   carry no ids that contradict each other are one new artist, so a release's
   tracks don't make one artist each. The folding ignores case, accents and
   spacing, and takes a word-final sigma (ς) as σ. Two writes make two new
   artists: the person merges them later from the artist's page.

A credit that names an artist by its id fills in that artist's missing ids and
sort name.

For each credit of a draft, the import pane and release editor show what
these rules decide. A closed artist field names its artists as one line and
shows one status at most for all its credits, in the accent: *New* when
the field's one credit adds a person, or the number of credits that add one
(*1 new*) when it has several. The
field shows no status when all its artists are in the library. A picked
artist counts as in the library. The status reflects what importing or
saving the draft would name.
A new credit carries the library artists whose own name or one of whose other names
folds to its name, which the artist field lists under *Suggested*. The rules
never name them: picking one credits that artist instead of a new one, and
leaving them makes the new artist. The list reads the library as it is now, so
an artist added, renamed or merged meanwhile shows as it is.
bae stores the answer of these rules for each credit of a candidate's
draft. The write that adds or changes a credit, or changes an artist the
rules can name for it, stores the new answer in the same transaction,
whether this device made the write or applied another device's, and the
pane reads the stored answers. bae stores no release editor's form,
because what the person types stays in the editor, so the editor's read
of its draft is the one place that applies these rules to credits no
write has stored: it applies them to each credit of the form, and reads
again when a write changes an artist the rules can name.
The editor's read and the import pane's read compute the standing of an artist
field with one fragment, so a credit shows the same status in both.

**Edge cases.**

- **Two ids, two artists.** A credit names MusicBrainz artist X and Discogs
  artist Y, and the library holds X and Y as separate artists. The credit
  names X, and Y keeps its own ids; nobody is asked (rule 1).
- **One id, two artists.** The library holds a credit's id on two artists,
  each under a different name. One id is one artist, so the next write naming
  that id merges them into the smaller id (rule 1) and goes on; nobody is
  asked.
- **A contradicting id.** A credit whose Discogs id names an artist holding
  a different MusicBrainz id goes by its MusicBrainz id alone: the artist
  holding that id, or a new one. A credit whose MusicBrainz id names an
  artist holding a different Discogs id is that artist, which keeps its own
  Discogs id.
- **A name no id places.** A credit whose id no artist holds, or that has no
  id, is a new artist even when a library artist has its name, and no library
  artist takes the credit's ids (rule 2).
- **Credits that disagree with each other.** A write's credits meet the new
  artists its earlier credits make by rule 1, as they meet library artists,
  and no write is refused for its ids. Two credits sharing a MusicBrainz id
  and carrying different Discogs ids are one artist, holding the first's
  Discogs id; two sharing a Discogs id and carrying different MusicBrainz
  ids are two, the second going by its MusicBrainz id alone. A credit whose
  ids name a new artist of the write's and another artist makes them one
  where neither holds an id contradicting the credit or the other, and
  otherwise goes by its MusicBrainz id. A catalog's credit carries one
  catalog's id and a typed credit none, so only MCP's
  `release_metadata_update`, whose credits carry the ids its caller wrote,
  brings these about.
- **Various Artists holding another id.** A credit naming Discogs' Various
  Artists entry alone, which no artist holds, is the artist holding
  MusicBrainz' Various Artists id, even one an edit gave another Discogs id,
  which it keeps. A credit naming MusicBrainz' entry alone, which no artist
  holds, where the artist holding Discogs' entry holds another MusicBrainz
  id, is not that artist: it goes by its MusicBrainz id (rule 1).

**Record labels.** A label row holds a name, its name key, and the label's
MusicBrainz and Discogs ids where known. A release's label row names one, or
none when it states only a catalog number. A catalog's entry for "no label" is
no label: MusicBrainz's "[no label]" (157afde4-4bf5-4039-8ad2-5a15acc85176)
and Discogs' "Not On Label" (1818) with its "Not On Label (… Self-released)"
forms are read as a release with no label, keeping the catalog number given with
them, and a release whose only label is one states no label. Which label it names is decided by
one rule, inside the transaction that writes the release's labels, an
import's or an edit's save:

1. A label carrying a MusicBrainz or Discogs id is the library label holding
   that id, followed through any merge, or the new label an earlier label of
   the same write makes holding it. One id is one label: where several
   library labels hold it, the write merges them into the one with the
   smallest id, which takes the ids it lacks from the others. Where the
   label's two ids disagree, naming two labels or a label that holds a
   different id of the other catalog, the MusicBrainz id decides: the
   label's Discogs id is dropped, and it goes by its MusicBrainz id alone.
   This is the step a credit's ids take, one rule for both.
2. On an edit, a label carrying no id whose name is the name of a label the
   release names now is that label, so saving a release keeps its labels.
3. Otherwise it is the one library label whose name key matches and whose
   ids don't contradict the label's. The key is the name's words run
   together without the trade words it ends on ("Records", "Recordings",
   "Music", "Ltd" and the like), so *Label Name Records* and *Label Name* are one
   label; a name of trade words alone matches none. Initials are their own
   key: *DFC* is not *Dance Floor Corporation*.
4. Several such labels, or none, make a new label.

A label that matches fills in its missing ids. Two labels merge in any
write that finds one id on both (rule 1); bae has no action that merges
labels a person names. Both rows stay, and every read shows the survivor, following a
chain as artists do. The label each label shows as is kept on the device
(`label_shown_as`), written in the same write as the label or the merge that
decides it. The artist edge cases hold for labels: two ids
naming two labels name the MusicBrainz one, and a label whose name alone
matches a label holding a different id of the same catalog is not that
label. Two labels of one write sharing a MusicBrainz id and carrying
different Discogs ids are one label, holding the first's Discogs id; two
sharing a Discogs id and carrying different MusicBrainz ids are two, the
second going by its MusicBrainz id alone. A label whose ids name a new label
of the write's and another label makes them one where neither holds an id
contradicting the label or the other, and otherwise goes by its MusicBrainz
id. A catalog states one catalog's id for a label, but a label both records
of an identified pressing state carries both their ids, so an import, not
only an edit, can bring these about. A label of a write named as a library
label the write merges away is not that label.

### 2.4 Works

Works are compositions. Tracks link to them, in the order a track performs
them, and they nest: a movement is part of a symphony, in the symphony's order.
Works come from MusicBrainz, which names them; a work's artists come with it,
every one the work's relations state, each with its role (§3.4).
A work no track performs any more is deleted by the write that leaves it so,
with its credits and parts (§2.1); a work whose part a track performs is
performed through it. A release names the works each of its
tracks performs, in the track's order, each with its composers.

**A release's tracks.** The album page lists a release's tracks in playing order,
in a group for each run of tracks on one side or disc. A track on a record or a
cassette is on a lettered side, the letters counting the sides of the release's
sided mediums in order, across mediums: the page labels the groups of a CD,
then a record of two sides and a record of one, Disc 1, Side A, Side B, Side C.
A track on any other medium is on a numbered disc when the release holds more
than one medium, and the release with one such medium shows its tracks in one
group with no heading. Each group carries its tracks' playing time. When the
release has more than one group, the page shows the groups' times and the
release's total. Each track carries its own credits (or the album's) and the stars
the person gave it. A release also holds the images bae
can show, which its gallery shows, and the files no track plays from.

On macOS, Windows and Linux the album page reserves two equal-width columns for
each track group.
A group of up to eight tracks uses the left column. For a longer group, the
left column shows the first half rounded up, and the right shows the rest.

**A release's credits.** A release's detail lists who did what on it, every
role. Its credits are the release's own, each track's own, and for each track
the credits in a role other than a writing one of the works it performs, as
that track's (a work's writing credits are the work's composers, named with the
work). They group by role, with its qualifiers, and artist, each with the
tracks it covers; artists who share a role and the same tracks are one row,
and one artist in two roles is two rows. A row covering every track names no
tracks. Rows go in the order of their first credit: the release's credits in
the catalog's order, then each track's by track, then by the credit's order. A
release with no credit has no row.

**The album page** starts with what a person needs to pick and play: the cover,
the title, the artist and the year (*Artist · 1979*), then Play, then the
tracks. On a desktop Details and the album's menu follow Play, and the page shows
no audio line, no credits, no works and no files. A desktop's page shows the
release's edition line and copy line only when Appearance's Detail is More,
under *Artist · year*, as Details shows them. When the shown release shows
values or a cover that came from Discogs, a desktop's page has Discogs' data
notice under the last track, on the track numbers' left edge (§2.5, *Discogs'
data notice*).
On a desktop each artist the page names is a link in the accent, which opens the
person's page in the Library in place of the album, with Back returning to it
(§2.1, *Browsing*). A desktop app draws the words between artists' names in
primary text on the album page and in Details. A line of artists too long for a
desktop page's head ends with an ellipsis wherever the cut falls, and a name cut
in its middle still opens its page.

On Android and iOS the page's head is stacked and centred, so its buttons never
move with the title's length: a 240-point cover, the title, then the artist and
the year on one line with the rating after them. On iOS, the header truncates
the artist with an ellipsis when space runs short and keeps the year and rating
visible. When the album has more than one release, its release button opens a
menu on iOS and a sheet on Android. The button follows the byline and moves to a
centred line below it when space runs short. Play alone spans the page under the head, and the album's menu is in
the top bar, which never scrolls away. While a pin of the shown release waits,
runs or has failed, its status shows under Play. A phone has no Details button
and no Details screen: under the last track the page shows the release's
details (*Details* below). A track's row has no work line.

The album page runs four live queries, each its own: the head, the release
choices, the shown release and the track list. The head returns the album's
title, year, credits, cover and rating as the page shows them, and its own
query reruns when the person rates the album. The release choices return each of
the album's releases by id and name in the album's order, the place of the
shown release among them, whether the shown release can become the primary
release and whether the album has more than one release. The shown release is
the release that holds the track the page opened at, else the release the
person chose, else the primary release, and the choices query reruns when the
person picks another release. The shown release's own query, named by the
same album, chosen release and opening track, returns the release's name,
cover, edition and copy lines, whether this device can play it, how many
pictures its gallery has and the page its Discogs data notice opens, with none of its tracks, files, credits, records or
storage. On Android the release choices, shown release and track list name
the request they answer, even when the library has no matching album. The
page uses only answers to the current request when it assembles a new page
and keeps showing the previous release while those reads wait.
The desktop apps' Storage sheet and a phone's album page read a release's
storage with a query of their own, named by the release: where its files are,
the storage actions it offers, where its pin or its move to the device stands,
its failed move to the cloud with the file that changed, and which change is on
its way, which is its upload while files of it wait in
the upload queue and else its pin or move while that waits or downloads. A
phone's page shows its upload line while that change is an upload, shows its
transfer lines from that query and offers Pin or Unpin once the query answers,
and a query that fails shows why, with Retry. The track list returns the shown
release's tracks by side, in playing order, with the stars this person gave
each track and the headings and playing times the list shows. When the shown
release holds the track the page opened at, the query gives its place in the
list, counting the headings and playing times. The page opens at that track,
and on macOS, Windows and Linux its row flashes with the accent, which fades
over three seconds. When the person turned animations off on Windows or Linux,
the row does not flash.
A person's rating of a track reruns only the track list.

**Details** shows the release's facts and credits: on a desktop in a sheet that
opens from the Details button, and on Android and iOS at the end of the album
page, under its last track. On a phone the release lines come first, then the
sections in this order, one under another, then the catalogs. Every block
starts on the page's left edge, where the track numbers start, a row's tracks
end on its right edge, where the track lengths end, and a work's parts start
where the track titles start. On a desktop the sheet has two columns.
The left column, 300 points wide, shows the cover and under it the *Catalogs*. A
screen reader reads the cover as a picture named *Cover*, and reads no picture
where the release has no cover. The right column shows the album page's head
without its buttons (the title, *Artist · year* and the *Release* as three
lines: the edition, the copy and the audio) and under it the credits. Details
lists none of the files no track plays from. The sheet follows its release: it
closes when the library no longer has the release, and a failed read shows its
error in the sheet.

- *Release*: the edition line (each label followed by its catalog numbers,
  then country), the copy line (medium and length) and the audio line, each
  left out when the release states none of its values. A phone shows them in
  the detail style with no heading. A desktop sheet's year is the release's own
  year, else the album's. The audio line lists the codec, sample rate, bit
  depth and channels, as in `FLAC · 44.1 kHz · 16-bit · Stereo`.
- *Catalogs*: one link for each catalog that describes the release, in the
  order surfaces list catalogs (MusicBrainz, Discogs, then the rest by name). A
  link opens the catalog's page. A link is a row with the catalog's mark and
  its name in the accent, with no label over the rows, as a person page's
  links are on a phone. On Android, when no app on the device opens a
  link, a notice under its row says so.
- *Discogs' notice*: when the release shows values or a cover that came from
  Discogs, Details has Discogs' data notice (§2.5, *Discogs' data notice*), and
  none otherwise. On a desktop the notice is the last line of the sheet's left
  column, under the *Catalogs*. On a phone it is the last line of Details, under
  the catalog links, and takes a press as tall as the platform asks of a control
  while its words keep their place. On Android, when no app on the device opens
  the page, a notice under it says so, as under a catalog's link.
- *Musicians*: performer credits, whether of an instrument, a voice or
  neither.
- *Works*: each work the tracks perform, with its composers, and a work's parts
  indented under it, in the work's order. A work performed by fewer than every
  track names those tracks as a credit row does. The works go in the playing
  order of the first track that performs one of them, a work under every work
  it is part of. A work opens its work page.
- *Production*: producer, engineer, mixer, arranger and mastering.
- *Other*: roles the catalog names in its own words, such as liner notes,
  photography and design, and a writing role that the release or one of its
  tracks states (a work's writing credits are its composers, shown with the
  work).

A section with nothing in it is left out. On a desktop the musicians are tiles
(a round picture, the name, the instrument and the tracks), and the works,
production and other credits are rows on one grid: the role, the name, the
tracks. A work's row reads the work, *by* and its writers, then its track.
A credit row shows the name, the role, and the tracks it covers only when it covers fewer than every track
(*Tracks 1, 3, and 7*, *Tracks 1 to 6*, *Track 10*): core gives the covered
tracks as runs of consecutive tracks, and the apps word them. On a phone the
tracks are at the row's end: a musician's row is a library row, with the
round picture and the name over the instrument; a work reads its title over
*by* and its writers; a Production or Other row reads the role over the
name. The rows of each
section keep the order and grouping of the rules above. Every person and every
work in Details is a link: a name or a writer opens the person's page, and a
work opens its work page. The names of a credit and a work's *by* and its writers each read as one sentence, joined as the viewer's language joins a list, with each name a link inside the text. On a desktop the album's artist in the sheet's head is a
link too, and a link closes the sheet and opens the page in the Library in
place of what it showed, with Back returning to the album (§2.1, *Browsing*).
In Details every name, work and writer draws in the accent, and roles,
instruments, tracks and the words between a work's writers are grey. In a track's credits on a phone a link draws
in its row's own text colour. A link underlines under the pointer.
A desktop's screen reader reads the sheet's cover and links, then its head, then each
credits section by its heading, and Done last. It reads the words between linked
names, such as a work's *by*, in the sheet and in the album page's header.
On Android a credit line that names several people, such as a work's *by* and its writers, is one text with each name a link inside it, so TalkBack reads it as one sentence.
On Android, TalkBack finds each credits section and the catalog links as a region named by its heading (*Links* for the
catalog links) and reads each row's names before the tracks it covers.
On iOS, VoiceOver finds each credits section, in the album's Details and in a track's Credits, and the catalog links as a
region named by its heading (*Links* for the catalog links), and reads a credit's name, a link, and its role as two elements.
VoiceOver reads a work's *by* line as one text and reaches each writer's name in it as a link.

**A track's credits.** Each track's menu offers *Credits*: a popover on macOS,
Windows and Linux, a sheet on Android and iOS, titled with the track's title and its number
(*Track 4*). The read of a track's credits gives that number, as the
album's track list shows it ("A1" on a record's side, else the track's
number), so any list that shows the track opens its Credits from the track
alone. It lists the works the track performs, in the track's order, each with its
composers (the section is headed *Work* for one work and *Works* for
several), then the Musicians and Production credits that cover the track:
the release's, the track's own and those of the works it performs, grouped as
in Details. It has no Other section
and no tracks column. On a computer a name opens its person's page and a work
its page, which closes the popover, and the popover also closes when the track
leaves the library. On Windows and Linux credits taller than the popover
scroll inside it, and a screen reader reads the popover's words in the order the
popover shows them: the title, the number, then each section by its heading,
and in each row the name or the work, then the role or the composers, with the
words between linked names.
On Android the album's menu offers *Set as primary release* above *Delete
album…* when the album holds more than one release and the release in view is
not the primary one.

**The composer list** shows every artist credited on a work in a writing role
(Appendix H), and every artist holding a catalog role credit in a writing role
that none of the works they wrote links: a release's credit is linked when a
track of the release performs a work they wrote, a track's when the track
performs one. An artist who produced, engineered or performed and wrote
nothing is not on the list. A merged artist's works and credits count under
the artist it shows as. For each artist on the list, bae stores how many works
it wrote, how many releases have a track that performs one of them, and how
many unlinked writing credits it has; the list sorts by name, works or
releases, ties going by name, then id. A
composer's row on a Mac, and a composer's search result on a Mac, show no count; the Works heading of the
composer's page carries it. On Android and iOS a composer's row and search result show the
work count (*1 work*).

**A composer's page** is the person's page (§2.3). Its Works section lists
the works the person wrote, and each other role they hold, such as arranger or
orchestrator, is a section of the albums they hold it on. A credited work is
listed under every work the library holds that it is part of, each of those
heading its group whether the person is credited on it or not, with its parts
indented below it; a credited work part of none heads a group of its own, and a
work is listed once in a group however many of its parts are credited. Groups
sort by their heading work's title, its parts after it by title. Titles compare
without case, as the album grid's do. The works that the library lacks follow the
last group in the order that §2.3 gives, and one that is part of a work the
library holds is listed there too, not in that work's group. A work that an album
of the library performs shows the cover of its first
album by title, compared the same way, then by id, among the albums with a
release that performs it: that album's primary release's cover when the release
performs the work, otherwise that of the album's first release, in its order,
that does.

**A work's page** lists its parts, in the work's order, then the releases
that perform it, then their tracks that do. Releases go in the order the
work's cover is picked by: by album title, compared without case, two albums
sharing a title by id, each album's releases together in its order. Tracks go
by their release in that order, then by place. The page leaves out a section
with no rows. On a computer and on iOS, a release row lists its media before its
given name when it has both. Core gives each recording its track as it does
for every track list (§9.7), so a recording has a length, and a composer's
track credit has one too. On the phones each recording and track credit is the
track row with the track menu (§5.3), and a tap opens its album at the track. On a
computer a recording offers the track menu (§5.3), and a double click on it opens
its album in the grid at the track; on a Mac a composer's track credit offers that
menu too. A click on a release row opens the release's album in the grid, in place
of the work's page. On a computer a work's page opens as a person's page does:
from Details, a person's page, search or another page, in the Library in place of
what it showed, at full width, with Back (§2.1, *Browsing*). A part listed in
Details or on a person's page opens the page of the work it is part of; on its
work's page, a part opens its own page. Back on a work's page shows the page the
work was opened from. On Android and iOS, a page whose work leaves the library
says *This work is not in your library anymore.* and stays open until the person
goes back. On Windows and Linux, selecting another work clears the
previous page. The page shows the selected work once its heading, parts,
releases, recordings and section counts have arrived. On a computer, if a read
fails before the page shows the work, the page says *Could not load this work*,
with **Details** and **Retry**, which reads the work again. A later failure keeps
the work shown, and the window's alert shows the error. A read of the page's
parts, releases, recordings or section counts that answers no value for a work
that the library holds is a bug: bae reports it, logs it at error level and
shows it as a failed read whose reason is *Something went wrong*, with no
**Retry**.

### 2.5 Catalog records

A release keeps one *record* per catalog that describes it. A record names
either the pressing itself or only its album:

- MusicBrainz and Discogs records usually name the pressing, with the album
  they file it under: a MusicBrainz release group, a Discogs master.
- Other catalogs, such as Wikidata or a streaming service, are reached by
  links. Their records name the album's page.

A release's list of records names the applied one first: the record its
draft was read from, or the pressing its import linked. Nothing reads a
record's catalog again after the import: the library holds every value, and
editing a release changes those values (§3.8).

**The Discogs page a release's values came from.** A Discogs record on a
release does not show that any value came from Discogs: MusicBrainz' own
documents name Discogs records, also on a device with no Discogs key. So each
release also stores the address of the Discogs page that gave it values: a
Discogs release's own page, or for a MusicBrainz release, the page of the
Discogs release or master that gave the album a title, artists, a year or a
first year. It is empty where Discogs gave nothing. It syncs with the release.
An import writes it from the catalog release its draft was read from, and none
for a draft read from the files' tags or typed by hand. A save of the release
editor that applied a catalog release writes that release's page, or none where
Discogs gave nothing, and a save that applied the files' tags or *Clear* writes
none. A save of typed values alone, a save that links other records and keeps
the values, and *Unlink* leave it, since the values still came from that page.

**Discogs' data notice.** Discogs' API terms require the words "Data provided
by Discogs." next to data taken from the API, as a link to the Discogs page that
has the data. bae shows them as one link, in the detail style and the secondary
colour, wrapping where the width is short, in English in each language: they are
text that the spec says stays in English (*Strings are translated*, §11.2). The
link opens at once, as a Discogs link does, and a screen reader reads it as a
link. bae shows the notice once in each part of a page that shows Discogs data,
beside that part and not beside each value, and the *Discogs* link stays among
the page's catalog links. A release shows values or a cover that came from
Discogs when it stores a Discogs page, or when its cover is a Discogs picture
and it has a Discogs record. The notice opens the stored page, else the
record's page, and there is no notice for a Discogs record alone. Library grids
and lists, the library's search, the queue, history and Now Playing show none, since no one
Discogs page has their data and each row opens a page that has the notice.

A cover picture from Discogs is Discogs data too. On a desktop, the *Change
cover* sheet's Discogs section ends with the notice, after its last picture, and
so does its *Cover* section when the saved cover is a Discogs image; a section
with no picture shows none. The sheet's preview shows the notice for a Discogs
picture in the place where it names another picture's source. The lightbox shows
the notice under its caption while the shown picture is from Discogs, in the
secondary colour of its dark ground, and a gallery with a Discogs picture keeps
that line's height for each of its pictures, so that the picture keeps its size
and place as the person moves between them. A click or tap on the notice opens
the page and leaves the lightbox open. A phone downloads no catalog's picture, so
on Android and iOS the lightbox shows the notice for one picture: a saved cover
that is a Discogs image, in the *Cover* group. A release's picture notices open
the page of its Discogs record, which is the release whose pictures Discogs
offered, else the page its values came from. A Discogs picture of a release with
neither has no page to open and shows no notice. In the import's picker, each
Discogs picture's notice opens the page of the Discogs release or master whose
document lists the picture, and the Discogs section's notice opens its first
picture's page.

A record's page address is its catalog's address with the record's key
appended. Every catalog but Bandcamp fixes the host of its address, so any key
makes a valid address there. A Bandcamp key starts with the artist's host. bae
checks that a key makes a valid address before it keeps the key, and reads a
link whose key makes no valid address as no catalog page. A key that bae reads
back from the library passed that check before any device stored it, so bae
does not check it again. Core gives the apps each catalog page
address, and each album page a search card names, as a parsed URL, so no app
parses an address or handles one that does not parse.

### 2.6 The same fact gets the same id

Ana imports two releases by *Artist Name*, known to MusicBrainz, one after the
other. The library must hold one artist, not two: one MusicBrainz artist id is
one row.

So the same fact gets the same id. Artists, works and albums
take their ids from their catalog ids: each is a name-based UUID over a text
key that spells the fact.

| Row | Id from |
|---|---|
| artist | its MusicBrainz artist id, or failing that its Discogs artist id |
| label | its MusicBrainz label id, or failing that its Discogs label id |
| work | its MusicBrainz work id |
| album | its MusicBrainz release group, or failing that its Discogs master |
| work credit | the work, the artist and the position |
| work part | the parent and child works |
| release record | the release and the catalog |
| cover | the release |
| artist image | the artist |

Every other row gets a fresh id, a place in a list (an album's or track's
credits, a release's labels, barcodes, media, Discogs details and mediums)
included: a UUIDv7,
whose first 48 bits are when it was made by the device's clock, so one write's
new rows sit together in the store's indexes. Anyone who can read the row can
read when it was made, as its `created_at` already says.

A row's id is its table's key
([coven §9.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#92-keys-and-unique-values)),
so one fact is one row.

**Edge cases.**

- **An artist or a label known only by name** has no catalog id to take an id
  from, so it gets a fresh id. If the person later links it to a catalog
  record, it keeps the id it has; row ids are never rewritten.
- **A new artist or label given another id within its write.** A new artist
  or label takes its id from the catalog ids it holds once the write that
  makes it has decided every credit or label. A label
  first named by its Discogs id alone, which a later label of the same
  release gives a MusicBrainz id, takes the MusicBrainz id's; an artist
  first credited by name alone, which a later credit of the write names with
  a catalog id, takes that id's.
- **An album with no group.** A release whose metadata came from its tags names
  no group, so its album gets a fresh id.
- **A second catalog's group.** A Discogs import whose record pairs with the
  MusicBrainz group of an album already in the library joins that album
  (§3.7); where the two records name two library albums, the one the draft
  was read from decides.
- **A list saved whole.** A save of an album's or a track's credits, or of a
  release's labels, barcodes, media, Discogs details or mediums, replaces the
  list: the rows it
  held go and the rows it names are written, numbered from the start of the
  list, so positions have no gaps.
- **A credit name removed.** Removing an artist's other name unlinks every
  credit linking it in the same write, so no credit prints a name its artist no
  longer holds.

### 2.7 A release's identity

Every import is its own release. It gets a fresh random id, its own tracks and
its own files: rows of its own and, once uploaded, copies of its own in
storage. Two releases never share a track or a file row.

Ana imports her 1979 CD rip. Her backup drive holds a copy of the same rip,
whose modification times the copy changed, and she imports that too. The album
now shows two releases, 1979 CD and 1979 CD, and each behaves as a separate
copy everywhere, local or uploaded. Ben's MP3s, different contents of the same
album, are a third release under it. Ratings, history and playlist entries
point at one copy's tracks and stay on that copy.

A release is never keyed by its contents: one keyed so would make a second
import replace the first, and with it the tracks that ratings, history and
playlists point at. What another device imported refuses nothing here.

**The folder's hash.** A hash of a folder's contents covers every file of the
release: each one's path relative to the release folder, as the release names
it (§3.1), its size and its modification time, sorted, so moving or renaming
the folder doesn't change its hash. Each device records, for itself alone, the
hash of the folder's files each of its imports was made from
(`local_release_origin`); the record
never syncs, and the release carries no hash. It does one job: a folder whose
hash it holds is on Imported in this device's import list (§3.2), wherever the folder
sits now.

One hash is one release on a device. An import of files this device already
imported is refused when it is asked for, and nothing runs; the person is told
this device already imported those files. An automatic import refused this way
records no failed import: the folder is on Imported. Two imports of the same files asked
for before either lands both run, and the one that comes second finds the hash
taken, as it reads what to import or as it writes: it fails with the same
words and writes nothing. The release imported
first stands. Deleting the release deletes the
record with it, and the folder is back in Found as a folder whose tags bae
never read: an imported folder holds no draft (§3.7), so the write that
deletes the release stores the folder's blank draft and its own cover, and its
row shows its folder's name (for a release read from several folders, the grouping's name) until the person or an identification writes its draft. bae identifies the folder like any folder in Found, and Reset to
file metadata reads its tags again.

The hash reads no bytes, so it tells files apart by name, size and time alone.
A copy to another disk usually changes the modification times, so the same rip
copied elsewhere usually hashes differently and is a folder of its own to
import, as Ana's backup is. A copy that keeps them hashes alike and is on Imported
beside the folder it was copied from.

A scan tells a file it has read by the same facts, with its path on disk in
place of the relative one: a file whose path, size and modification time are
the ones the last scan stored is the file that scan read (§3.1).

Tags edited after an import are not read again: the library holds the values
the import wrote, and the release editor changes them (§3.8). The one
exception is the release editor's command that applies the files' tags,
which reads them again from the release's files on this device when the
person runs it.

The hash covers files, never decisions. Carol tells bae which disc each CUE
sheet is on; that is stored under the candidate's hash, and a hash that moved with
it would lose the very decision it keys. No decision removes a file from a
release.

---
## 3. Import

Importing turns a folder on disk into a release in the library. The hard parts
are knowing where one release ends and the next begins, working out which
pressing the folder is, and never losing the person's decisions along the way.
This section follows Ana's CD rip from her music folder to her library: the
scan (§3.1), the import list (§3.2), the clues in the files (§3.3), the lookups
(§3.4), picking a pressing (§3.5), the draft (§3.6), and the import itself
(§3.7). Import runs on desktops only.

### 3.1 Watched folders and the scan

The person watches folders; bae scans them and finds releases, a folder each,
or folders read as one.

A desktop takes in a folder the person chose, dropped on the window or opened
bae with in one way: the window goes to Import at once and bae watches the
folder. It refuses a file and says to choose a folder. It takes in each item of
a drop on its own, so it watches each folder dropped and refuses each file. When core refuses the
folder, as for a folder inside a watched one, bae says that it could not add
the folder and why. bae also says that it could not add a folder that it cannot
read, such as one that is gone, and why. When a dropped item does not load, bae
says *Could not read dropped item*, with why in the details, and adds nothing
for it.

Ana watches `~/Music`. bae reads several of the folders directly in it at
once, each a directory at a time, and reports candidates as it finds them: a
folder's releases arrive as that folder is read, not in the order the folders'
names sort in. It takes those folders newest first, every scan alike, so a
folder Ana just added, or one whose own contents just changed (an album added
inside an artist's folder), shows up before the rest of `~/Music` is read: by
the latest of the dates the system keeps for the folder — when it was added to
`~/Music` (macOS only, and not on a network share), created, or modified.
Folders with no date go last, and folders with the same date go in name order.
Copies keep their old dates on some systems, so the order is a guess; it
changes which candidates show first, never what the scan finds. A *candidate*
is a release the scan found, not yet imported:

- **A folder with audio directly in it** is one release. Ana's
  `Artist Name - Album Title (1979)/` with its eleven FLAC files, CUE sheet and
  log is one candidate.
- **A folder whose children hold the audio** is read one of two ways: as one
  release, or as separate releases. Carol's `Box Set Title/` holds `CD1/` and
  `CD2/`. Every part's name carries a number, the numbers are exactly 1 and 2,
  and each part holds one folder of audio — its own tracks, or one folder of
  tracks below it such as `CD1/FLAC/` — so the scan reads the folder as one
  release with two discs. The discs play in the order their numbers give, not
  the order their names sort in: `CD2/` before `CD10/`, and
  `1936 - CD 1/` before `1935 - CD 2/`.
- **Anything else** stays separate: a part with no number, a gap in the
  numbers, numbers that don't start at one, a part holding several folders of
  audio, or audio sitting in the folder beside its parts. Dave's
  `Artist Collection/` holds `01 Originals/`, with three albums in it, and
  `02 Remasters/`, with one: they number themselves 1 and 2, but the first is
  three releases, not a disc, so the collection is four releases.
- **A part holds audio.** A folder with none is not a part, whatever its name.
  A `Scans/` folder beside `CD1/` and `CD2/` travels with the release. A
  numbered `CD3/` with nothing in it is no third disc; with only `CD1/` holding
  audio the folder yields one release and has nothing to read one way or the
  other.

The scan's reading is a guess, stored as the folder's *grouping*, marked as the
scan's. The person can flip it: read a folder as one release, or keep its parts
apart. Their answer is marked as theirs, and no later scan overrides it. The
person can also combine releases from anywhere into one, in an order they
choose; such a grouping reads exactly those folders. Combining selects the
release it makes. When a release's files come from several folders, its
pane lists those folders. A combined release's pane offers Keep as Separate
Releases, which separates it at once, with no confirmation, and selects the
releases it returns.

When the person changes how a folder reads, bae reads the folder again from what
the last scan stored, by the rules a scan follows. bae lists no folder on disk
and opens no file whose reading a scan stored. For each release it stores, bae
reads the date of the release's folder. The work depends on the files in that
folder, and on the files of the folders above it that hold no other release and
no download, and does not grow with the other releases in the watched folder.
While a file in that folder is still downloading, bae refuses the change and
says which folder the download is in.

Files under a folder that no release there owns, such as a cover beside two
discs kept as separate releases, are a *sidecar*. At most one release reads a
folder's sidecar. While a download into a folder runs, bae stores that the
folder is downloading and none of its files. bae stores it as well for a folder
whose own tracks are still downloading, which is no release until the download
ends. Combining other releases in such a folder doesn't wait for those tracks,
because no other release reads them.

**Watching.** Each watched folder has its own filesystem watch. A change reads
again only the folder directly under the watched root that it reached, and
only after that folder has been quiet for a second, so a download writing into
one album for an hour holds back only that album. If watching panics, bae
reports a bug and stops every watch; scans, refreshes and the network check go
on. A change that arrives while bae can't read its list of watched folders
matches no folder, so bae reports a bug and reads nothing for it; the next
change under the folder, a refresh, or the next launch reads it. A directory
that cannot be watched
(inotify's watch limit on a large tree, or the watches not starting) is not
hidden: the tree is read and stored as usual, and the folder's status is *not
watched*, with the first directory that failed, whether the system's limit on
watched directories stopped it or the system refused it another way, and what
the system said. The import list marks the folder as it marks a failed scan,
and the hover text of the folder's mark in the list's menu says where watching
stopped and when bae reads new changes there. At the system's limit it says "bae reached the system’s limit on watched folders at {directory}. bae
read every folder in {folder}, and will read new changes at the next refresh or
launch." After another refusal it says "bae could not watch {directory}. bae
read every folder in {folder}, and will read new changes at the next refresh or
launch. The system said: {message}". {directory} is written from the watched
folder's name down, such as Downloads/Albums/2024. A folder read again after a
change reports it the same way. If a watch failure names a directory outside the watched folder,
bae reports a scan failure that names the inconsistent path.

On Windows the watch also reports a folder as modified when bae first reads it
after something in it changed. bae ignores each report that a folder was
modified, because Windows sends a separate report for each file or folder that
someone adds, removes, renames or writes. When someone changes only a folder's
permissions or attributes, and nothing inside the folder changes, bae reads the
folder at the next refresh or launch.

A watched folder on a network volume is watched like any other, but on macOS
and Linux a network mount reports only the changes this machine makes (Windows
does report a server's changes on an SMB share). bae also checks such a folder
every 15 minutes, on every platform, which is what notices a change made on the
server or from another machine, and the import list says so. bae checks each
folder whose last scan found it on a network volume, the volume the list shows.
A check that panics is reported as a bug and reads the whole folder.

**What a scan stores.** Everything a scan reads is device-local: the
candidates, their files and the role each plays (audio, track sheet, artwork,
damaged image, document, other) with a document's kind, the parsed CUE
sheets, what each audio file's tags say of its title, artists, album, album
artists, compilation flag,
years and disc and track numbers, or, for tags that don't parse, why, and when
each folder was first seen. A file
is stored by its name in the release and by its path, as the system's own
bytes for it, which is what opens it again. A scan stores what it finds as it
goes, a few entries in each write, so an interrupted scan keeps what it stored
and the next scan finds the rest. Completing removes what it didn't see, in the
same transaction that marks it complete. A failed or interrupted scan keeps
both old and new entries. A scan that panics fails as an error does, with the
panic's message, and bae reports a bug. A panic while removing a watched folder
fails the removal the same way, and the folder is read again. bae refuses,
whole, an add or a removal of a watched folder that would leave a watched
folder it can't list. Storing a candidate takes the same time however much else
the watched folder holds.

**How a scan's state shows.** A folder shows how its current scan ended:
complete, failed with the error, or not watched with the reason. While a scan
of all of the folder runs or waits to run, or a removal holds the folder, the
folder shows as scanning, and it never shows as scanning with nothing scanning
it, even after bae quits during a scan. A watched folder that no scan has
started shows Not scanned. bae keeps which folders a scan is reading, and each
failure it could not store with the scan, in the device-local table
`folder_scan_held`, which the library empties each time it opens.

When bae can't store that a scan or a removal is starting, it starts nothing
and tells the person why. A scan whose failure bae can't store with the scan, a
whole scan's or a changed folder's reading's, still shows as failed with its
error until the folder's next scan starts, with the volume the scan found the
folder on, so a folder whose first scan could not even store its start shows
too. A refusal that is a bug is reported as one; a full, failing or damaged
disk, a store that failed as a whole (on an earlier bug too, which was reported
as it happened), or the library closing is not. A scan that ended with nothing
stored, as one that panicked while storing its failure does, shows as failed,
saying it stopped before bae stored its result.

The folder scans list every watched folder that has a status, with that status
and, once a scan has found its volume, whether that volume is on the network,
and say whether any folder's last scan failed or left it not watched and
whether bae is scanning any folder. A scan stores its start, with the folder's
volume, as it begins. Until the list has loaded, the menu's Folders section
says *Reading…* and lists no folder. On a Mac, Windows or Linux, the menu's
Filter section says *Reading…* until the filter's entries have loaded. The scan
indicator lists each folder bae is scanning, with how many folders the scan has
stored so far. Each folder's line in the menu offers *Refresh*, *Reveal in
Finder* (*Show in file manager* on Windows and Linux) and *Remove folder*. On a
Mac, Windows or Linux an open menu shows the folders, their scan states and the
filter's counts as they change, and an open folder's submenu stays open while
the folder is in the menu.

On a Mac, Windows or Linux, when a folder's scan failed or bae is not watching
it, the import list's menu button shows a red mark, and so does the folder's
line in the menu. For a failed scan, the hover text of the mark on the folder's
line, which a screen reader reads too, is the line of the error's category
(§9.6), with the error's causes on a line of their own where the line
doesn't say them, so a scan that a full disk stopped says there is no space
left. For a folder bae is not watching, the hover text is the words above for
the directory bae could not watch. On a network folder, the line saying how bae
checks it follows either. bae raises no alert for either.

**What a scan reads.** A scan reads each file once. For each track it checks
whether bae can play it and reads its tags, which place it in play order, name
a broken folder, and start a new release's draft, picture included. A folder
this device imported gets no draft: its release is the library's. A folder read again within the same scan, such as disc
folders read as one release after each was read on its own, reads none of its
files again. A track that can't be read at all — the file won't open, or a
read of it fails partway, as when a network share goes away, whether the probe
or the tag read meets it, and whether the tags are read to place the track or to seed its folder's draft — fails the pass with the file's name and the
system's error; that says nothing about the file, so the pass keeps nothing
about it (it is not damaged audio, and its folder gets no blank draft) and the next one reads it again. Only bytes
that read fine and are no audio bae plays make a track damaged.

A rescan, such as the one every desktop launch makes of each watched folder,
takes what the last scan of the folder stored for each file whose path, size
and modification time are unchanged (§2.7): a track's stream and tags, or why
its tags don't parse, whether an image is damaged, what a CUE sheet parses to,
and what a broken folder's tags call it. Tags that don't parse, such as a
comment block cut short, are a fact of the file as it is, so a track whose tags
don't parse is not read again until it changes. It opens only the files that are new or changed, so a rescan of a
folder nothing in has changed opens none. A release's draft takes each
unchanged track's tags, and the picture they embed, from the reading stored
for the release, and reads only its new or changed tracks; the stored picture
is read back only when the track it came from is unchanged. For a file
decision (the person binds, places or ignores a CUE sheet) and for Reset to
file metadata, bae reads each audio file's size and modification time from
disk. bae takes an unchanged track's tags from the stored reading and reads
again the tags of a track whose modification time changed. When a track's size
changed, bae refuses the decision or the reset until a rescan. A rescan leaves a
release whose files are all unchanged exactly as it was. A store that says two
different things about one file fails the scan.

A scan of a watched folder, and a pass that reads one folder below it again
after a change on disk, begin with one composed statement that reads what the
store knows of the watched folder: the file decisions made for any files, how
the folders below it read, and the releases, sidecar files and tags the scans
stored under it. When the person changes how a folder reads, bae instead runs
one statement that finds which folder to read again, and reads how that folder
and the folders below it read, and their releases, sidecar files and tags. The
folder to read again is the highest one above the changed folder that holds no
other release and no download, or the changed folder itself when the one above
it holds one. bae then reads the file decisions made for the releases
that the folder yields. Before the pass writes a batch of releases, one statement
reads what the store has for each of them. The statement takes the audio files
the pass found, and reads a stored picture only when the track it came from is
among them unchanged. For a release with an entry stored at its key, the
statement reads that entry and no tags; when an entry turns out to differ from
the release the pass found, the same statement runs once more, in the same
snapshot, and reads the tags that release's draft starts from. After the pass
takes the lock to write a batch, one statement reads the batch's file decisions
again. A file decision reads every release that reads its files with one
statement.

**Edge cases.**

- **A broken folder.** A folder with corrupt or zero-byte audio, audio of more
  than 32 bits per sample, such as a 64-bit WAV, whether or not a CUE sheet
  splits it into tracks, or no valid audio at all, is listed as skipped with
  its reason. It can't be imported, and the scan goes on with the rest of the
  watched folder. The reason for audio too deep names the first such file and
  its bit depth, where no audio in the folder is damaged. The scan reads every
  file before judging it, so it stores each file of the folder with what it
  made of it — each damaged track with why: it is empty, or holds no audio bae
  can read; each too deep one with its bit depth — and the album title and
  artist the tags of the tracks bae can import agree on, read as a draft's
  are. The scan also
  stores with them why bae can't import the folder and the folder's cover
  image, which its row and pane show.
- **A file whose name isn't valid UTF-8**, which Linux allows (a Latin-1
  `Café.flac` from an old rip), is read and imported like any other. Its name
  in the release, which the library syncs and every surface shows, is its
  text with each byte that isn't UTF-8 written as `\x` and two hex digits:
  `Caf\xE9.flac`. Its path is kept as the system's bytes wherever bae opens
  the file again: the scan's rows, and the original a local release plays
  from (§4.2). Windows allows a name with an unpaired UTF-16
  surrogate, which escapes the same way and imports there too: a name in the
  release is a label, never read back as a path, so the backslash that
  separates folders on Windows is one of its characters (§4.4).
- **A folder whose name isn't valid UTF-8** is read like any other. It is
  known by its path as the system's bytes everywhere bae keys a folder: the
  release it holds, the watched folder, its place below the watched folder,
  the groups and nesting of the import list, and every decision about it
  (skipped, read as one release, kept apart). Its name, and its place below
  the watched folder, show escaped the same way: `Caf\xE9`, `Artist/Caf\xE9`.
  Identification reads its name as it shows, so a catalog number in its
  brackets still counts.
- **Two files that show one name**, such as a Latin-1 `Café.flac` and one
  spelled `Caf\xE9.flac`, can't both be in a release, which names each file
  once. A release that would hold both, including the files of a folder it
  takes in, is listed as skipped, its reason naming the name. So is a release
  read from several folders two of whose names show the same, such as a
  Latin-1 `Café` and a folder spelled `Caf\xE9`, each holding `01.flac`.
- **A damaged image** — zero bytes, or a file whose first bytes are not those
  of the format its extension names (JPEG, PNG, WebP, GIF or BMP; an image
  with any other extension passes) — doesn't skip the folder: the release is its audio. The image
  is never artwork, so it is never the cover, and it imports as plain bytes the
  library never shows as a picture. It is still carried, so it comes back on
  export.
- **A CUE sheet that disagrees with the disk** — naming absent audio, failing
  to parse, or naming a codec bae can't play from one file — is left unbound,
  and the folder stays importable.
- **A watched folder inside another.** When the person watches a folder that
  contains watched folders, bae stops watching those folders and watches the
  new folder in their place, in one write. bae stores what it knows about a
  folder under the folder's path on disk, so the person's groupings stay.
  Unwatching the folder that covers a grouping deletes it. bae refuses to
  watch a folder inside a watched one, stores nothing, and names both folders
  in the error. No two watched folders ever overlap.
- **A dismissed candidate** is skipped by path, so a later scan doesn't offer it
  again.

### 3.2 The import list

With no watched folder, the Import screen shows *Add a folder to import music
from*, *Import folder…* and, while bae can't ask Discogs, *Add Discogs key…*.
The screen shows no empty state until bae reads the watched folders.

The import list shows every candidate in one of three tabs:

| Tab | Holds |
|---|---|
| Found | this device imported no release from the folder's files, and not skipped; including a failed import |
| Imported | this device imported a release from the folder's files (§2.7); what is still uploading first |
| Skipped | dismissed by the person, or broken |

A tab reads *Nothing here yet* only once its list has been read and holds no
rows (*No matches* when the filter narrows it to none).

On macOS the Import screen keeps the list available while the selected
candidate is open. A list row grows to fit all three lines when it shows a
title, artist and status. The Mac list's rows appear, change and leave with no
animation: it draws a row that arrives, changes height or goes at its final
place and size at once.

While identifications wait or run on a Mac, Windows or Linux, the list's filter
row shows a ring named *Identifying*, which fills with the share of the batch
identified. Clicking it opens a popover with an *Identifying* bar and *N of M*,
the candidates identified out of the batch. Clicking the bar goes to the first
candidate still being identified, and *Cancel all* stops every identification
still waiting or running.

While imports wait or run on a Mac, Windows or Linux, whoever started them,
the list's filter row shows *Importing…*. Clicking it opens a popover that
counts them and offers *Cancel all*, which cancels every import that has not
begun writing its release (§3.7).

Imported lists first the releases that still have files in coven's upload queue,
the first queued first, and then the rest in the list's order. Only a
release's own files count, as the Storage manager counts them (§4.2).

Identifying another folder writes none of the rows the pane reads, so coven
reruns none of the pane's statements for it, unless both folders hold the same
files.

On desktops the list asks for the cover of each release's row near its view
before that row comes into view, so that the cover is usually there when the
person scrolls to it. bae reads and decodes those covers after the pictures on
screen (§3.7).

Each tab sorts newest first, oldest first, or by path either way. A date order
sorts by each row's date — its folder's for Found and Skipped, its release's
import for Imported — with undated rows last; a path order sorts by watched folder
and then by path, in natural order ("Disc 2" before "Disc 10", case aside). A
release combined from folders in several watched folders sorts by its first
part: that part's watched folder and path.
On Windows and Linux, bae remembers the sort order on the device and starts
with newest first when the device has no saved order. The open library keeps
the tab and filters for the session.
On Found, the list shows a release nested below a folder in that folder's group,
and it also shows there a release at that folder while another release sits
below it: the group sorts by its newest member's date and its folder, its header
leads its members, and folding the group shut keeps the header and leaves the
members out of the list. The screen keeps which
groups it folds, and each read of the list takes them: a group that leaves the
list and comes back under the same folder comes back folded. Folding or opening
every group is one change, and it holds for the groups Found gains later: once
the person folds every group, Found shows each new group folded too, until the
person opens that group. Another sort order, and folding or opening groups,
keep the release on top where it is; when a fold hides that release, the list
keeps its position. A header offers to read its
folder as one release (§3.1) when a stored reading of the folder keeps its
releases apart, or, with nothing stored, when the folder is the nearest one
above some release that holds two releases or more, counting the releases of
every tab. While a person scrolls through a group, the list keeps showing
that group's header until its last row leaves view. The list shows no
persisting header while the first visible release belongs to no group. On
Windows and Linux a press on that header folds its group, and a screen reader
hears each header once: at the header's own row, or at the pinned header once
that row has left view.

Each Found row is in exactly one state. The first that applies wins:

1. **Importing**: an import is queued or running.
2. **Identifying**: a lookup is queued, running, or writing an answer that
   picks nothing unattended. A lookup that picked its pressing unattended
   (§3.5) puts the row in **Identified** while bae drafts from it and
   fetches its cover; the row offers Import then too (§3.7). A row shows a
   lookup at work, waiting for its run or running, only while it is
   Identifying, so one whose pick is being drafted shows none, as Identified
   counts it.
3. **Error**: bae could not store a lookup's answer, or could not read what a
   lookup starts from or whether an answer is stored already.
4. **Import error**: the last import failed, or the release can't be worked on
   as it stands.
5. **Identified**: linked to a catalog pressing, or to an album whose pressing
   is unknown (§3.5).
6. **Not looked up**: no lookup is stored for the folder's files.
7. **Unmatched**: the person kept their own draft over what the lookup offered.
8. **Error**: bae broke on its own side and the stored lookup ended there,
   such as when it could not keep the albums the run read.
9. **Lookup error**: a catalog could not answer, or could not hand over the
   cover of the release the lookup picked.
10. **Unmatched**: the lookup took its release for the folder and the person
    set it aside.
11. **Needs you**: the lookup left the answer to the person.

A Found row's title line reads from its draft. A row with no draft, from the
tags or anywhere else, names its folder. A row with a draft shows the
draft's album title and credits. While the draft links to a catalog's
pressing or album, the row also indicates that its facts come from a
catalog record. A row in an Error state because bae broke on its own side
reads *Something went wrong.* under its title; the folder's pane shows the
cause, with *Retry*.

Under its title and credits, a row shows at most one line. The first that
applies wins: a running import's step beside its bar, *MusicBrainz is busy.
Waiting…* while its identification waits on a MusicBrainz that turns everyone
away (§3.5), its release's upload (below), or *Something went wrong.*
A row ends with its badge while it waits on the person. Otherwise a lookup that
runs shows a spinner (*Identifying…*), and a lookup or an import that waits its
turn shows a clock (*Queued to identify*, *Queued to import*). A row's menu
lists what the row offers, and an Imported row's menu starts with *Show in
library*. A folder group's header shows a chevron and its folder's name, with
no count, and a click folds or opens the group. A header that can read its
folder as one release offers *Combine as one release* in its menu.

A filter narrows Found to one group of these states: needs you, in progress,
identified, unmatched, or not looked up. Each entry counts the Found rows it
holds, whatever the list shows. The desktop apps' menu enables an entry when
Found is open and the entry counts at least one row. Text typed into the search keeps
the rows whose shown title or artists contain it, case folded as library search folds
it (§2.3), and a group's header while any of its members is kept; the list
says how many of the tab's rows it keeps of how many it has.

**Imported.** A folder is on Imported when this device imported a release from its files.
This device's record of the import is keyed by the folder's hash (§2.7), not
its path, so a folder moved or renamed after its import stays on Imported. An Imported row
shows the library release imported from the folder's files as the library
holds it now. The row shows the album's title and credits as the library
prints them, the cover, and whether a catalog record describes the release.
Retitling the album, editing its credits or merging an artist they name
changes the row at once. The tab indicates that the import is complete.
The only status the row reports is the release's upload status.
The folder has no draft once imported. Its pane shows the release editor
(§3.8) with *Cancel*, *Save* and the folder's images as the scan read them.
While any of the release's files are moving, the row says *Uploading* and
indicates what share of the release's total bytes bae has stored or sent.
While its files only wait, the row says *Queued to upload* without progress. The row
updates as files start or finish uploading and as bae sends bytes. The row
names the one release imported from those
files, which Show in library and a double-click on the row open.

A folder this device didn't import is in Found like any other, whatever another
device imported and whichever library releases came from the same files. Ben
copies Ana's rip folder to his laptop, keeping the modification times. Ana's
release syncs to him, but his scan finds the folder in Found, his to import or
skip.

Imported offers no re-import. A second copy comes from importing another folder,
such as a copy whose modification times changed.

**Skipped.** A broken folder's row shows the folder's cover when it has
an undamaged image, the album title and artist its tags state or else the
folder's name, and why bae cannot import it, such as
"2 audio files are damaged" or "More than one file is named Caf\xE9.flac".
Selecting it opens it the way a Found release opens, read-only: its images,
then every other file with each damaged one marked and why. On the Mac, VoiceOver reads a
damaged file's reason and skips the warning icon before it. Where a release's
Import would be, the pane states the reason. On macOS, Windows and Linux,
the notice says *Folder skipped*, states the reason and gives one sentence
of advice for that reason.
The *Skipped* link in a broken folder's pane reveals the folder:
the list shows the Skipped tab with its filters cleared, selects that folder
alone and scrolls to it.

- Files with the same name. “Rename the files that share a name so each has a different name.”
- Damaged audio. “Replace the damaged files with playable copies.”
- Audio deeper than 32 bits. “Convert the audio files that exceed 32 bits per sample to 32 bits per sample or less.”
- No playable audio. “Add playable audio files to this folder.”

The person can still audition tracks that play.

The person can select any number of rows. A change the person makes to the view takes out of the selection the rows it stops showing:
another tab, filter or search takes out each selected row the new view doesn't
show, a fold takes out the selected rows it hides, and a row they hid comes
back unselected when it is shown again. A row that leaves the list through a
change to the row itself stays selected: a row that starts importing under
Identified, a Found row whose import finishes, or a folder the scan no longer
finds. If the row returns, it shows as selected. Actions apply only to
rows the list shows. A selected
Found row whose import finishes moves to Imported, but the list stays on Found,
the row stays selected and its pane stays open, showing the release as
imported (Imported's pane, above) with its way to open the release in the
library, until the person selects another row or changes the tab, filter or
search. An edit in a row's pane or a pick changes the row in place, and no
step of it shows the row as something it isn't, such as unlinked on the way to
linked again: typing into the selected row's pane keeps the row selected and
the pane open, under any view that still shows it. A release the scan reads
again with changed files is the same row: it stays selected, under a group as
folded as it was. With nothing selected, the pane shows nothing selected: it
says *Select a folder* and *Choose a scanned folder to search for metadata.* With
one row selected, the pane shows that folder: read-only while its import waits or
runs, the release its import made in the release editor (§3.8) under the folder's
line and *View in library*, and otherwise the folder as found or, for a folder
that failed the scan's checks, what is wrong with it. A
bulk action, combining, keeping separate and showing the folders run over the
selected rows the list shows that offer them, in the order the list shows
them, and a bulk action names the rows it failed on. An action that did not run
because core refused changes to several of its folders selects those folders in
place of naming them. While a bulk action runs,
bae reports how many rows it has processed and what share that represents, and
it starts no second action over the selection. The card's rows and its
destination menu take no press while it runs, from the pointer, the keys or a
screen reader, and look and read as they did. Until bae knows the total, it
reports progress without a count. A selection offers no action for a broken
folder, so a broken folder selected among others counts toward the selection
but holds back combining it. A broken folder's row has a menu of its own, which
shows the folder in the file manager (in Finder on macOS) and, for folders bae
reads as one, offers *Keep as separate releases*.
Combining selects the release it makes, and keeping a release as separate
releases selects the releases it returns. A combine that ends after the person
left Import leaves them where they are. Shift-click
selects every release the list shows from one release to another in its order,
and Select All every release it shows, including releases not yet on screen.
Command-click on macOS and Ctrl-click on Windows and Linux toggle a row.
These gestures, Shift-click and Shift with an arrow key change selection
among the rows the list shows and keep selected rows that left the list.
On macOS a Shift gesture adds the range from the release the person picked
last without Shift to the selection, and Shift with an arrow key back toward
that release takes out the release it leaves. A Shift-click that only shortens
the selected range takes out the releases it drops.
A plain click, an arrow key and Select All replace the selection. On Windows and
Linux a Shift gesture selects from the release the person picked last without
Shift, or selects only its own release when they picked none. Its range takes
the place of the one the Shift gesture before it selected from there, the
releases of that range that left the list included.
On macOS typing a row's first letters selects, in place of the selection, the
first release the list shows whose row starts with the typed text, ignoring
case, wherever the list is scrolled, and the list scrolls to show it. The search
runs down from the row below the topmost selected one, or from the top when
nothing is selected, and goes back to the top after the last row. A further
letter keeps the release found while its row still starts with the text. A row
starts with its release's title, or with its folder's name where it shows that.
Typed text that matches no release leaves the selection as it was. Typed letters
wait for the list's answer and replace one another as a held arrow key's presses
do (below). A Shift held for a capital letter changes nothing of this. In Storage
Manager, typing leaves the selection as it was.
An arrow key picks the next row from the selected one and passes over a group's
header. On macOS, Windows and Linux an arrow key moves from the release the
person picked last, wherever the list is scrolled, and the list scrolls to show
the release the key picks. When the person picked none, as after Select All, the
Down key moves from the last selected release in the list's order and the Up
key from the first. With no release past the one it moves from, the key picks
that one. When the list doesn't show the release the key would move from, or
the person picked none and no release is selected, the key picks the first
release in view. On macOS, Windows and Linux a held arrow key moves the
selection as fast as the list answers: a press that arrives while the list
still finds the release for the press before it waits, in place of any press
that waited already. A click, Select All or a scroll by the person drops the presses that
have not moved the selection yet, and on Windows and Linux so does another tab,
filter or order, or a group folded or opened. On Windows and Linux a Shift-click moves
the release picked last at once and selects its range once the list has read
it. A Shift-click made while the list still reads a range does not stop that
read: the list selects that range, then reads the range to the release picked
last. There Shift with an arrow key reads the release it picks and the range to
it together, then moves the release picked last and selects the range at once,
in place of a range the list still reads for a Shift-click. On Windows and
Linux Tab reaches the list's releases as one stop, ahead of
the group headers' buttons: the release the person picked last while its row is
on screen, and otherwise the list as a whole. Tab and Shift-Tab move on from
any release as they do from that stop.

With more than one row selected on macOS, Windows or Linux, the pane shows one
card in its middle, which scrolls when the pane is shorter than the card. The
card says how many are selected and that each action applies only to eligible
selected folders, then lists what the selection offers in groups: *Import*
(*Import*, *Cancel import of selected*, *Combine as one release*, *Keep as
separate releases*), *Metadata* (*Identify selected*, *Stop identifying
selected*, *Retry failed identification*, *Reset to file metadata*, *Clear
metadata*), then *Skip selected* and *Restore to pending*, then the action that
shows the folders (*Reveal in Finder* on macOS, *Show in file manager* on
Windows and Linux). A group with no offer shows no heading. While the library
syncs, *Import*'s row also shows where the import goes, as its own control, so
choosing a destination starts no import. A screen reader hears each row as its
name and count in one phrase, with the destination between them on *Import*'s.
While an action runs, the rows take no press, and the action's progress, when
core reports it, and *Cancel*, which stops it, show under the card. Showing the
folders is not such an action: while bae finds them the rows take presses, no
*Cancel* shows, and another press of that row replaces the showing that still
waits.

Each offer shows the number of rows it runs on and whether it can run. A row's
own offers act on that row alone and leave out Combine; each but showing the
folder first selects that row alone. *Reset to file metadata* and *Clear
metadata*, from a row or a selection, replace what the person may have chosen,
so bae asks first and does nothing until the person says yes. Leaving Import
drops a showing of folders that has not happened yet, and lets the other
commands run on. A selection offers
Combine for every selected row while every one can join one release, and not
at all otherwise. The tab bar shows every tab's count, whatever the person
narrows the list by. A folder on a slow or unreachable volume does not hold up
the list. A search shows its rows as they arrive, and its "N of M" and the
list's length once it has counted them, with a placeholder in their place
until then, except on a Mac, where the filter field shows no placeholder for
its "N of M".

The import list handles up to 100,000 folders. bae stores the tab bar's counts,
the filter's counts and how many of each group's members each filter entry
holds, and changes them in the same write that places, moves or removes a
row, so no write makes bae count the whole list again.

Another tab, filter, search or order is a view the list has not read yet:
until its first rows arrive, the list keeps drawing the rows it has, and
shows neither *Nothing here yet* nor *No matches* for the new view (§9.2).

A list narrowed anew (another tab, filter or search) shows on top the row its
view opened at: its first selected row as it sat when the person asked for the
view, or its top while no selected row is shown. Changing the order keeps the
release on top where it is and every selected row, and the list draws the rows
in the old order until the rows in the new order arrive. Selecting rows moves
the list nowhere. As rows come and go, the list keeps the release on top where
it is, its filters and folds included, unless the person scrolls first. A header
or a broken folder on top keeps its position. A release on top that a scan then
finds broken leaves the tab or becomes a broken folder's row, and either way the
list keeps its position. A list that comes back into view, as when the person
returns to Import, shows the same release on top.

On the desktops the list stands beside the folder's pane, 420 points wide at
first, and the person drags the divider after it between 410 and 460, never
leaving the pane less than the pane's least width. A wider or narrower window
keeps the list's width, down to the 410 it needs once the pane is at its least.
In Arabic and Hebrew the list is at the right of the divider, and a drag to the
left widens it.

Revealing a candidate (the first one still being identified, or one the person
asks for) shows it on the tab its placement puts it on, with the filters
cleared and its group opened, the list's other folds kept. The list then
scrolls it to the middle of the view; a candidate the view no longer shows is
scrolled to nowhere. The person's own scroll ends a reveal that has not
finished.

The folder button in the import pane says *Reveal in Finder* on macOS
and *Show in file manager* on Windows and Linux.

The pane reads its one candidate's rows by the candidate's
key, and every read of one candidate's state, draft or preparation finds the
candidate by its key or its content hash, so how long one takes does not grow
with how many candidates the queue contains.
The pane reads its candidate with eight live queries, each its own and each set
to the selected key: the head, which reads where the candidate stands, and seven
reads of what an import files under, one for each thing the pane draws of the
draft. A write reruns only the reads whose rows it changes. The pane draws a
newly selected candidate once every read has returned a value for its key, and
keeps drawing the previous candidate until then. After that each part redraws
on its own read's values. A press of *Keep as separate releases* separates the
folder the pane shows, and does nothing once that folder has left the
selection.

On macOS, Windows and Linux, until the newly selected candidate's reads have
answered, the previous candidate's draft takes no change, while its folder's
line, picture tiles and catalog links still work. *Keep as separate releases*
above the pane turns off with the draft. An imported folder's release editor
turns off as a whole, with its catalog search, while the folder's line and
*View in library* still work. A picture dropped on the earlier folder's cover
meanwhile does nothing, and the cover shows no highlight for it.

On Windows and Linux, the pane keeps those reads open when the person moves
between candidates. A read that answers with no row still counts toward the
new pane's first answer. If the head answers with no row, the pane shows no
folder for that key. Clearing the selection or leaving Import ends the pane's
reads.

The head's statement returns one row for the key, or none when the import list
lists no candidate there. The statement returns each of these values, and
computes the folder check and where the pane opens, and the app draws them as
they come:

- how many folders the candidate's files come from; the files themselves, the
  track count and the audio summary are the draft's reads', not the head's;
- whether the person skipped the candidate, and whether anything can act on it;
- where the import list places the candidate, and, for a Pending candidate,
  the check against the folder that its found release failed, with the rate of
  a not-CD audio;
- the commands the candidate offers, what runs for it and its standing in
  Pending;
- where its import stands: running at a step, complete, blocked, or failed
  with the failure its last attempt left;
- the release this device imported from the candidate, with its album, or else
  the failure of the pane's last command and where the pane opens (Find online
  while identification runs for the candidate or its answer waits on the
  person, the draft otherwise).

Each of the draft's seven reads returns nothing for a key the import list lists
no candidate at, and, except the images read, nothing for a candidate this
device imported a release from. Each returns either one row or one row for each
entry of a list, in the order the pane draws them, and the app draws the rows
as they come:

- Summary: one row with the draft's album values and pressing, whether the
  draft is blank, where it was read from, the candidate's link to a pressing or
  to an album without a pressing, the picked release's
  status in the library, the cover choice, whether the folder has an image or
  its audio an embedded picture that the cover picker offers, the audio line
  over the folder's audio files, how many tracks the draft holds, how many of
  them nobody has named, and how long they play together, and, while the
  candidate can be acted
  on and is linked, the catalogs that describe the linked release. The
  statement for the records and the covers returns none unless the candidate's
  state is current for the scan. The core words the pressing's offers and the
  release lines from this row.
- Album artists: one row, the draft's album artists, each with what the library
  contains for its credits; none when the draft names no album artist.
- Track table: one row for each track of the draft, in the draft's order, with
  the track's own artists, whether the album names an artist, and whether the
  second player plays its audio. The core groups consecutive rows into sides and
  runs, and the first track of each run that a CUE sheet carves has the sheet's
  caption.
- Files: one row for each file of the folder that no track plays from, in the
  folder's order, each CUE sheet that carves no track of the draft with its
  caption.
- Images: one row for each image of the folder, in the folder's order, for the
  Found pane and for the gallery of a candidate this device imported.
- Filed album: one row, the album an import of the draft files under.
- Left-out audio: one row per file, in folder order, for each audio file that no
  track of the draft reads.

A CUE sheet's caption in the track table or the files read names each of the
sheet's `FILE` lines and the audio file the line plays from. The caption does
not list the files a line could play from. The *Audio file* menu reads those
with a live query of its own, set to the candidate's key, the sheet and the
line, from when the menu lists the line until the menu closes. The query
returns one row for each audio file of the folder that bae offers or refuses
for the line, in the folder's order, with the reason for each refusal.

A broken folder's pane reads three live queries, each its own and each set to
the selected key: its head, its images and its other files. Each returns
nothing for a key that names no folder the scan stored as broken. The head
returns one row, the folder's row under Skipped. The images read returns one
row for each image file of the folder, in the folder's order. The files read
returns one row for each file that is no image, in the folder's order, each
with what the file is, whether it is damaged and why, and, as a column of its
own, whether the second player holds the whole of it. The pane draws a newly
selected broken folder by the same rule as a Found candidate: once all three
reads have returned a value for its key, keeping the previous folder until
then, and after that each part redraws on its own read's values. Once the head
read returns nothing, the pane draws no broken folder.

Each statement binds only the selected key and finds the candidate's scan row,
and the content hash the scan stored, by that key, never by a value another
statement returned. Each statement is a fragment over a relation of candidate
keys, which the pane reads at its one key. Automation's candidate answers read
the candidates with a statement of their own over every candidate they answer,
which spreads only the fragments whose values they return. Its rows are one for
each pressing row of the cards of the candidate's stored verdict and of the run
in flight for it (one row, with no card, for a candidate with neither), ordered
by candidate key, then verdict, card, section and row, each repeating the
candidate's values; Rust groups the consecutive rows of a candidate into its two
sets of cards. Each domain writes
the fragment that reads its own rows, and no read names a table another domain
owns.
Every other read of a candidate's current state, its verdict's cards and its
matches spreads the same fragments, each handed the owners whose rows it reads,
a candidate's content hash or an identify run: the candidate's identify state is
one statement that chooses whose verdict the pane shows (the queue's, the run
the candidate's standing names while it runs, the stored verdict, or none) and
reads that verdict's state from the fragments, and the candidate's match cards
are a statement of their own at the same key that returns one row per pressing
row, ordered by card, section and row, which Rust groups into cards and
sections. The candidate's typed search is three statements of their own at the
same key: its head, which is one row for every key and holds the query, where
the search stands as a whole and the clues the search form suggests (the
signals the run reading the folder last read, else the signals stored for the
candidate), and holds no query while the candidate has no typed search; one row
for each source still searching or failed, in the catalogs' order; and one row
per pressing row of its cards, which Rust groups as it does the match cards. The pane draws the key once all five of these
reads have answered or failed for it, and keeps drawing the previous key, its
controls off, until then. The import pane keeps no previous key from before a
pane that was not on Find online. The candidate's preparation reads its state
from the same fragments.
The candidate's preparation is one composed statement, given the candidate's
content hash: its state, the release this device imported from its files, its
draft from the same draft fragment, its cover with the bytes fetched for it and
the album picked for it. The start of an identify run and the import worker
read it, and a save of the preparation runs the same statement inside its
transaction. The command that links a candidate to the album its offered
pressings are of reads the preparation and one statement of the shared album
(each offered row's lead release as identification ranked them, and the album
each catalog files them under) at the candidate's content hash, in one snapshot. Reading the blank draft of a folder is one statement, and so is
reading which of a set of found folders already contain a verdict for their
files, and whether showing identification's results owes a run, which reads the
candidate's entry with it. A change to what a candidate's identification asks
about reads the stored choices and the candidate's entry inside its own write.
Before a pane control, the import worker, identification or automation acts on
a scanned candidate, bae reads the candidate's entry (what the scan stored and,
for a grouping, whether it can be worked on) and where it stands (set aside,
imported, claimed by an import) with one composed statement, and a read of the
folder's file tags takes the entry in the same statement. A write that the
entry or standing can refuse reads them inside its own transaction.
A scan that stores other folders writes none of the rows the pane reads, so
coven reruns none of the pane's statements for it.

### 3.3 Clues in the files

Identification reads clues from the files, then looks them up. A clue is one
of:

- **Disc IDs**, one per disc the folder's rips describe: each rip log whose
  table of contents reads, and each CUE sheet with no such log beside it, in
  the same folder. A sheet beside a log describes the disc the log already
  hashed, so it isn't hashed again; a disc two files hash alike counts once.
  bae reads the table of contents of an Exact Audio Copy or XLD log in whatever
  language the ripper wrote it, going by no word of the log. The table starts
  at the first line whose first cell, before a `|`, is a number, and runs to
  the next blank line. bae skips the lines before it, such as the column
  headings. Every line of the table is a track row: a line there that doesn't
  read as one makes the table not read.
  bae hashes the track offsets the way MusicBrainz does; it never reads a
  drive. Carol's box, a CUE sheet per disc, yields two Disc IDs.
- **Barcodes**, decoded from the bars on the artwork, read from the digits
  printed under them, or taken from a CUE sheet's `CATALOG` line.
- **Catalog numbers**, read from the folder's text: the CUE sheet, the
  artwork, the folder and file names, text files, and the tags.
- **ISRCs**, the recording codes in the audio's tags.
- **The tags**: album title, artists and label become lines of the folder's
  text; each file's title, or its file name without the number, is the track's
  title. A file whose tags don't parse states none of these, and the other
  files' tags still count.

**An input bae can't read.** One input of a folder, or of a library release,
that bae can't read never stops identification: bae leaves it out and
identifies the release from every other input, as it would a folder without
it. The inputs are each rip log, AccurateRip report, text file, image and
audio file's tags, the Disc ID of a CUE sheet, and, for a library release,
each file bae reads and its cover. bae leaves an input out when it can't read
it, such as a file on a drive that fails or a rip log over the size bae reads
whole; when reading it panics; and when it describes no disc bae can hash: a
rip log whose table of contents has a line that doesn't read as a track row,
or track numbers that don't run 1, 2, 3 in order, or a CUE sheet that bae
can't lay out as a disc, such as one naming an audio file with no measured length.
bae never uses part of an input it leaves out, since the Disc ID of only the
rows that read would name another disc: such a rip log gives no Disc ID and
proves no rip, and such a CUE sheet gives no Disc ID, while its tracks still
lay out the folder. An audio file whose tags bae can't read states none, and
its name places and titles its track. bae logs each input it leaves out with
its path and the error, and reports it to the crash reporter (§11.2). bae
doesn't keep a folder's reading that left an input out for later runs, so the
next run reads that input again. A rip log with no table of contents at all
states no disc, which is no error. A failed lookup at a catalog is no input of
the folder: the run shows it and offers Retry. An error of the library
database, or of the run itself, is no input's, and fails the run: Find online
then shows a notice with no background, *Could not identify this folder.*, with *Details*,
which opens the error's words, and *Retry*. A folder
holding audio of more than 32 bits per sample is one bae can't import (§3.1),
so identification never reads it.

Until bae quits, a later run uses what an earlier one read of a folder again
while the folder's files, and the person's decisions about its CUE sheets, are
the same. A run after such a decision reads the folder again, because the
decision can change its Disc IDs.

Identification reads the audio's tags from the files itself, so the scan's
stored reading keeps none of the ISRCs, labels, copyright lines or store
markers: nothing else uses them.

Text in the files is often in a code page older than Unicode. A CUE sheet, a
rip log or a text file is decoded from its bytes: a byte order mark names its
encoding, else text that is valid UTF-8 is read as UTF-8, else bae detects the
code page, such as Windows-1252 or Shift_JIS. bae reads a text document whole
(a CUE sheet, a rip log, an AccurateRip report, or a document it shows) only up
to 5 MB: a larger one fails its read with an error that names the file and its
size. Tag text that declares Latin-1
is decoded from its bytes the same way, since taggers wrote other code pages
under that mark: an ID3v1 tag's title, artist and album, and the ID3v2 title,
artist, album artist, album, publisher and copyright frames marked Latin-1.
Tag text declared UTF-8 or UTF-16 is taken as it is.

On macOS, Linux and Windows, bae reads barcodes and text from artwork on the
device. For a candidate, bae reads the image bytes from the person's folder.
For a library release, bae reads them through coven. bae keeps no copy of the
image for recognition and sends no image to a recognition service.
On macOS, bae prepares Vision's text reading in the background each time it
starts, because macOS compiles Vision's models on an app's first read of text,
which can take more than a minute.
Vision's accurate text reading fails in a virtual machine on Apple silicon, which
has no Neural Engine, so bae reads text there with Vision's fast one.
bae reads each picture upright, as its EXIF orientation says, and enlarges a
picture whose long side is under 800 pixels to 800 before it reads the picture.
From each picture bae keeps each barcode once, with all its digits, a leading
zero included. bae removes the spaces at the ends of each line of text and keeps
the lines that then have 3 to 80 characters, in reading order. A character is
what a reader counts as one, such as a letter with its accent.
When bae cannot decode or read an image, it records the cause, leaves the
image out, and reads the other images. The next run tries the image again.
When bae reads an image and finds no barcode or text, the image adds no clues.

Ana's folder yields a Disc ID from her CUE sheet, the barcode from her scan of
the case, LBL-1001 from the folder's text, and eleven ISRCs. The fast clues
come first, so the disc-ID lookup need not wait for the artwork to be read.

**Where the audio came from.** The files can prove a medium:

- **A CD rip**: a rip log with a table of contents bae can parse (the layout
  Exact Audio Copy and XLD write; a log without that table proves nothing), an
  AccurateRip report with an `[AccurateRip ID: ...] found.` line, or a CUE
  sheet with Exact Audio Copy's `REM COMMENT "ExactAudioCopy ..."` line. No
  other ripper's CUE sheet proves a CD rip.
- **A download**: what a store writes into the files it sells, or the set of
  tags a label delivers with every track (an ISRC, a copyright line and the
  label), where nothing says a disc was read.
- **Not a CD**: lossless audio at a sample rate no CD plays.

Ben's vinyl rip is at 96 kHz, so it is not a CD. A CUE sheet alone proves
nothing, since vinyl rips have them too, and a folder at 44.1 kHz could come
from anything.

A proven medium sets aside any pressing whose stated media could not have
produced the audio (§3.5). A folder proven not to be a CD has its CUE sheet
left unhashed: a Disc ID of a vinyl rip names no disc.

### 3.4 Looking up

bae looks the clues up on MusicBrainz and Discogs. Each clue is asked once of
every catalog that answers its kind, and each catalog answers for itself: one
that fails leaves the matches of the other, and the run pools the answers once
everything it asked has answered.

| Clue | Asked of |
|---|---|
| each Disc ID | MusicBrainz |
| ISRCs | MusicBrainz |
| barcodes | both |
| catalog numbers | both: a number the person picked as it stands; one a found release carries as it stands on MusicBrainz, under the offered releases' artists on Discogs |
| album and artist title | both, only when no Disc ID, barcode or catalog number returned anything and the draft has a title; ISRC matches don't count, since a recording is on every compilation that reissued it |

Discogs needs an API key; without one it is not asked. Its switch moves
without a key: switched on with none, Discogs waits for one, and switched off,
its key is cleared (Settings asks first when one is saved). bae keeps the key in
the system keyring. On macOS, Windows and Linux, Import settings dims and
disables the key field while Search Discogs is off, the field takes the keyboard
as it shows and as Search Discogs is switched on, and the field starts with the
stored key. On Windows and Linux, a stored key that bae cannot read shows why,
with *Retry*. Saving a key, or checking a stored one again, asks Discogs whether
it works, and the key's setting says so while it asks, with Save off until
Discogs answers. On macOS, Windows and Linux, a save goes on when the person
leaves the pane, and a key Discogs rejects or a save that fails after they left
shows in an alert; leaving the pane ends a check of the stored key. When a
check cannot reach Discogs, bae keeps the key and marks it unvalidated. On
macOS, Windows and Linux, Import settings shows *Key not checked*, says
“Your key is saved.” and offers *Check now* to ask Discogs again. On these
platforms bae also asks again each time it opens the library, and shows no
alert when that check fails. While Discogs has no key that works, Find online
says so in a notice above its two sections, whose *Open settings* opens
Settings on Import; the person can put the notice away until the library
closes.
When Discogs rejects a key, Import settings shows *Invalid key* beside the key
field. bae rejects a key that no request can carry, such as one with a line
break in it, the same way, without asking Discogs. If Discogs answers with no verdict on the key (an error status or an
unreadable reply), bae stores no verdict and reports the error. A call
with the stored key that Discogs answers 401 marks it rejected, and one it
answers confirms a key not yet checked. What a check or a call says of
a key is recorded only while that key is still the one stored: an answer
about a key replaced since leaves the new key as its own save recorded it. A
Discogs label or artist name
loses the " (2)" Discogs adds to tell two of one name apart: the
id tells them apart, and the name is what a release prints. Either catalog can be
switched off, but not the last one asked. A library left asking none, its
last asked catalog having lost its key, has nothing to search, and Find online
says so. On macOS, Windows and Linux, the ⓘ after each catalog's search setting
in Import settings opens a popover that says what the catalog is, with its name a
link to its site. MusicBrainz's also says that it needs no account or key, and
Discogs's links to the page that gives a free API key and says where bae keeps
the key. A screen reader reads each of these links as a link, and a link
underlines under the pointer.
A catalog switched off is asked nothing: a read
of a release asks its own catalog, and of the documents its pages link, only
those on a catalog switched on; the rest it names as not asked, and a later
read asks them once their catalog is switched on. MusicBrainz is asked no more than once every 1.2 seconds, under
the rate it allows.

When a catalog answers 404 for a page that a release's pages link, bae takes
that as the catalog's answer and does not read the release again for that
page. When the catalog answers 404 for the release's own page, the read
fails.

While bae runs, it keeps for each catalog the 512 answers it used most
recently, pages and 404s but no errors; searches and lookups take places among
them too. bae answers a later request for a page whose answer it still keeps
without asking the catalog. Reads of one run that ask for a page at once, such
as the reads of two pressings for the release group they share, send one
request between them. bae stores a release's facts and not its pages, so a
read asks the catalog again for a page whose answer bae dropped, and after bae
starts again for each page the release links.

MusicBrainz turns a request away either for this address's own rate or because
its servers are too busy for all of their clients. When MusicBrainz turns a
request away, bae sends that request again until MusicBrainz answers, so
neither kind of refusal fails a lookup. For its own rate bae waits as long as
the refusal asks. While the servers turn everyone away, bae doubles its wait
after each further refusal until MusicBrainz answers, from at least a second to
at most a minute.

A run of identification, a typed search and the release reads of *Not sure*
wait on these refusals like any other caller, and the screen says so. While
MusicBrainz turns everyone away and one of the run's lookups, the typed search
or one of those reads waits on it, Find online says "MusicBrainz is busy.
Waiting…" once, above the automatic lookups and the typed search. For the run's
wait, the candidate's Found row says it on its line too (§3.3). Each of these
lines goes away once MusicBrainz answers. No run, search or *Not sure* fails for
this, however long the wait lasts. Whatever ends the run ends the run's wait, a
new search or switching MusicBrainz off ends the search's wait, and the reads'
wait ends with them.

**Which lookups go first.** Each catalog's calls wait in three lines, and the
next call allowed goes to the first line holding one, oldest first within it:

1. **Awaited**: a person is looking at the screen the call fills. A typed
   search, the covers of the picker, a pick and the reads that apply it,
   linking an album, saving a Discogs key, a library release identified
   again from its sheet, every lookup of the run of the candidate a pane has
   open, and the data of a person whose page is open and of the people
   credited on a release whose Details are open (§2.3, *A person's data*).
2. **Requested**: a person asked for it and isn't watching it, such as the
   run of a release they asked to identify, and checking a stored Discogs key
   again.
3. **Background**: what nobody asked for, the runs of releases a scan found
   on its own and the downloads of people's data.

Opening a candidate in the pane moves its identification up: if its run is
still waiting its turn (runs go four at a time, below), it starts next, ahead
of every other waiting run, and every lookup of its runs, those already waiting
included, goes in the Awaited line. When the pane shows another candidate or
closes, its lookups go back to their own line, behind the calls that were
there before them. The spacing and any wait the catalog asks for hold every
line together.

**Rounds.** One lookup is not enough. Ana's Disc ID returns three CD
pressings; one of them carries LBL-1001, which the folder also states, so that
number is now worth asking Discogs about. A run therefore goes in rounds:

1. Pool every answer so far and rank it (below).
2. Read each offered release's document, the releases side by side, each
   catalog's rate spacing the requests, and list them in the order they were
   ranked. A search result states less than
   its document: Discogs names only the first label, and no search lists the
   tracklist. A run reads only what ranking the release and joining its album
   read: the release's own page and its album's (the release group or
   master), and for a MusicBrainz release the Wikidata items and Discogs
   releases those two pages link, which its album statements (below) read. A
   Discogs release's run read asks MusicBrainz nothing. A release a Disc ID
   lookup returned is read from that answer, which lists its tracks, its
   mediums and their Disc IDs, its labels, barcode, links and release group,
   but not its annotation: until a pick reads it, its notes are its
   disambiguation alone. The release is read naming every other document
   its pages link as one the read stopped short of, and its own page too
   where the read took it from a Disc ID answer. There is one exception: a run
   reads a release already stored from a complete read completely again, where
   asking a catalog again could add a page (below), so that the new reading
   can replace the stored one. A person's pick reads the
   rest, that page included, before it applies anything. An unattended pick
   reads nothing more: its draft is read from what its run read, and the
   import reads every release the candidate is linked to in full before it
   writes anything, so an import whose read fails fails. The import then
   stores the releases it read and commits the records stored for what its
   link claims (§3.5). The Disc ID lookup
   asks for the release's artist relations, so the release read from its
   answer states the artists it credits as roles. Runs go four at a time.
   That complete read of a Discogs release asks MusicBrainz in one request
   which of its releases links the release's page and which of its release
   groups links the master's, since the release's page names its master; a
   page MusicBrainz knows nothing of is linked from none. A complete read of
   a MusicBrainz release asks nothing by a Discogs address, not even of the
   Discogs release it links: its own pages state its links.
3. Ask what came into effect: a catalog number a found release carries that the
   folder states, searched on MusicBrainz as it stands and on Discogs under
   the artist of each release the run offers, whichever release carries the
   number; an offered release's pressing on the catalog that has no record
   of it, by the release its page names there, or where it names none, by
   every barcode it prints and every catalog number it prints under a label,
   each asked on its own, and a catalog number on Discogs under the artist it
   credits. bae treats a code that two records write differently as one
   barcode and looks it up once. bae looks up no value that names no product:
   one with characters other than digits, spaces and hyphens, one with fewer
   than eight digits, one that repeats a single digit, or a number that a shop
   assigns itself. Discogs lists every code on a sleeve as a barcode, mastering
   codes and matrix numbers included, and bae keeps those codes in what it
   stores of the Discogs release. A short
   number is printed by hundreds of unrelated releases, which Discogs serves
   a page at a time, and the artist leaves the ones that share it;
   MusicBrainz answers a number in one page, so naming the artist there
   saves nothing. The artist is the album's, not each carrier's: a number's
   search turns up other artists' releases that reuse it, and searching
   under each of theirs would ask Discogs again for every one. An offered
   release credited to no one, or to various artists, names no artist, and
   the number is searched alone. While no release is offered, nothing names
   the album's artist: a number Discogs has not been asked about is searched
   alone, and one it has is not asked again. A confirmed number is never
   searched under its label: the other catalog may spell the label
   differently. A pressing whose number a search in effect already asked
   that catalog, as it stands or under the same artist, is not looked up by
   it again.
4. Stop when a round asks nothing new and every offered release is read.

**Pressings and albums.** The two catalogs describe the same object in their
own words. A record from each becomes one *pressing* when what they state
about the physical object agrees: the barcode with or without spaces, the
catalog number with or without a dash, the year, the country, the media. A
record that states nothing about one of them doesn't disagree; one stating a
different year does. Two records of one catalog stay two pressings, because
that catalog's editors separated them.

A pressing's records keep their own statements: neither fills in what the
other leaves out. Its row shows what a pick applies, its lead record's facts,
and carries each record's own. Picking it applies the picked record alone: the
draft's pressing facts and year are that record's, or the year the folder
names where it states none, and the other catalog's record is linked as a
record of the release and fills nothing of the pressing. The album a pressing
belongs to is the two records', so either's album documents speak for its
title, artists and year. Within one record, its album's year and the year the
album first came out are its own album page's (its release group or master);
the other catalog's release it links as itself gives them only where that page
states none. A year identification guesses from text (a folder's name, a title) is four digits from 1900 to 2099; a year a source states outright (a tag's date, a catalog's release year) takes any value. The folder's years are read against every record of a row: a
year any of them says the album first came out confirms the album, and the
folder names the pressing only by a year after all of them.

Pressings group under albums. A MusicBrainz release group and a Discogs master
are one album only when a statement says so, never because their titles look
alike. Five statements count:

1. The release group's page, or the release's own, links the master.
2. That page links a Wikidata item, and the item states the master.
3. The release links a Discogs release, whose own document files it under the
   master.
4. A release of each, on the list, prints the same barcode, and their titles
   share a word.
5. They print the same catalog number under the same label, and their titles
   share a word.

Wherever two labels are compared (a pressing's records listing their labels
each once, statement 5, the releases a catalog-number search keeps), two
names are one label when they read alike once the trade words they end on are
dropped, or one is written as the other's initials; two names of trade words
alone are one only when written alike.

A stored catalog release, and each match a run keeps, holds the albums the
statements about it named, in the order they were read, strongest first;
which statement named each is not kept, since nothing past the reading
decides by it.
bae refuses to store a MusicBrainz release whose fetch skipped reading its
album links. A fetch that tried and could not read them records that result.

**A release's mediums.** A MusicBrainz release lists its media, each with its
format, its own tracks, and the Disc IDs registered against it. Discogs lists one flat tracklist and states the
media as format entries with quantities, so bae splits the tracklist by its
positions:

- `2-5` is the fifth track of disc 2.
- `CD2-5`, `CD-5` and `BD-1` sit on a disc of the carrier the prefix names
  (CD, DVD, BD for Blu-ray, SACD, VHS, LD for LaserDisc): disc 2 of the CDs,
  or that carrier's only disc.
- `A`, `A3` and a sub-track's `A3a` are on side A of a record or cassette.
  A record holds two sides, the
  second the letter after the first, so a third side, or a letter that doesn't
  follow, starts the next record: a box whose every record restarts at A
  splits per record.
- A heading, or an index row printing no position, goes with the next row
  that names a medium (an index with its first sub-track's). A tracklist whose
  positions name no medium is one medium.

Each Discogs medium takes its carrier from the format entries, one unit of a
format per medium. A prefix names its own carrier. Lettered records take the
sided formats (vinyl, cassette, shellac) in format order, and the other discs
the remaining units in order. Where a group's mediums and units don't count
alike, the group takes the one carrier its units name, else none.

**A release's credits.** A Discogs release credit that states `tracks` is a
credit of each track it names, not of the release. The text is a comma list
of items, each a position (`3`, `A1`, `50-1`) or `X to Y`, the rows from X
through Y in tracklist order, across sides and discs; positions compare as
written with case aside, spaces and empty items are ignored, and a row's
sub-tracks are part of it. An item that names no row is skipped, and a credit
none of whose items names a row is dropped, each with a warning naming the
release. A collapsed index takes the credit once however many of its
sub-tracks the credit names, and a credit on tracks of a medium the folder
doesn't hold reaches no track. Every artist relation MusicBrainz states is
read, in the relation's order: a work's is the work's credit, a recording's
the track's, a release's the release's. Each is a credit in the role its type
and attributes state (Appendix H), printing the name the relation credits as
one of the artist's other names (§2.3); a relation naming several instruments
is one credit per instrument. One artist in two roles is two credits, and an
artist stated twice in the same role on a work, a track or a release is one.
A Discogs credit's role string is read role by role: it splits at the commas
outside brackets, each part is a credit, and a bracket qualifies its role.
Every role is kept.

**Which of its mediums the folder holds.** The run, a pick, the draft it
writes, the shared album and a library re-identify all agree on which of a
release's mediums the folder holds; a person's pick also applies a release
that covers less than the folder (below). The mediums
it reads are a set whose tracks, laid out against the folder's audio — a
Discogs index or heading read as one track or as its sub-tracks — number
exactly as many as the folder's; a medium listing no tracks is in none. For a
release of more than 20 mediums, bae tries only runs of consecutive mediums,
since every set of them would be too many to lay out.
Between such sets, in order:

1. the folder's Disc IDs: the set more of whose mediums MusicBrainz registers
   one of them against wins;
2. the carrier: audio proven a CD rip rules out a medium that plays no CD
   audio (a record, a Blu-ray), and audio at a rate no CD plays rules out a
   CD;
3. the lengths: fewer tracks whose stated length is more than three seconds
   off, then fewer tracks with no stated length, then the smaller total
   difference.

A CD rip of a box of records and CDs reads the CDs, and a record stating no
lengths never beats a CD whose lengths agree. Sets still tied that read the
same tracks, such as a hybrid SACD's two layers, are one answer. Sets that
read different tracks are not chosen between, and never by which comes first:
the release can't be applied, the error naming every side and disc of those
sets by its heading, counted across all the release's mediums ("Disc 2 and
Disc 4", "Side C, Side D, Side G and Side H"), and the person picks another
release or uses the file metadata. A release no set
of whose mediums holds the folder's tracks is no match for identification, and
the shared album and a library re-identify refuse it, naming the folder's
count and every track the release lists; one whose chosen tracks can't be read
(a track with no title, an album credited to no one) is no match.

**A pick that covers less.** When the person picks a release no set of whose
mediums holds the folder's tracks, and a set of them lists fewer tracks than
the folder holds, bae reads it onto part of the audio. It takes the sets that
list the most tracks. Each set's tracks go, in play order, onto the audio their
lengths match: the fewest more than three seconds off, then the smallest total
difference, and the earlier audio where two fit alike, so tracks stating no
length take the first audio. The three points above then choose between the
sets, and tied sets that read different tracks are refused as above. The draft
has no track for the rest of the audio, which the import leaves out, and the
pane warns of it (§3.8). A release every set of whose mediums lists more
tracks than the folder holds is refused, naming both counts.

**Ranking.** Each pressing is scored by what it states against what the folder
states. For each fact, a pressing agrees, says nothing, or disagrees; one that
says nothing never loses to one that disagrees. Which lookup found a pressing
adds no weight, with one exception: a Disc ID's lookup returns only releases
holding that disc, so a release returned for more of the folder's Disc IDs
holds more of its discs and ranks above one returned for fewer. The pressings
tied at the top are offered; the rest are set aside under "N more releases".

Two kinds of pressing never stand:

- **One whose tracklist doesn't fit.** A pressing whose read tracklists all
  list another number of tracks than the folder holds, or tracks that can't be
  read, is not a match. Lengths only choose which mediums are read; they never
  rule a pressing out: catalogs round them and count pregaps differently.
- **Look-alikes.** Pressings that would show exactly the same on screen are
  kept once; nobody could choose between them in bae. Whether one is already
  in the library plays no part, so what a run keeps doesn't depend on what the
  library held when it ran; a row shows whether its pressing is in the library
  now.

The last point of the ranking reads the catalogs' free-text notes. Discogs
writes links and formatting into a note as markup; bae reads the note as the
text it shows (`[l=Label Name]` is Label Name), and a link that names only an
id stays as written. A word that sets one pressing's notes apart, which the
folder's text also states, ranks that pressing first among otherwise equal
ones.

A run's answers are kept with its verdict, so they re-rank without being
fetched again, and a release whose document it read is stored on the device
(`source_release` and its tables, Appendix A) for as long as something names
it. A catalog release is stored only while a row names it: a match of a
verdict, of a run in flight or of a typed search, a draft read from it, a link
to it, or a linked pressing it partners. A fetch whose release no row names,
such as a library release's re-identify applying a release, stores nothing.
The write that drops the last row naming a release —
a verdict replaced or cleared, a run ending, a search replaced, a pick of
another release, an unlink, an import, a folder leaving the queue — deletes
it. Of two readings of one release, bae keeps the fuller: one that stopped
short of no page over one that did, else the one with fewer pages that failed,
else the one with fewer pages on catalogs it did not ask, and on a tie the
stored one. So a write that names a release already stored never puts a
shallower reading over a full one. A read of a stored release that asks a
catalog again reads at least as deep as the stored reading, and answers with
the stored one unless the new one is fuller.

bae keeps the run as the pane lays it out too: how each
clue stood, its rows, and each catalog's answer to each row — the releases it
found, nothing, a failure, or why nobody was asked. Every release a lookup
found is kept, also one no list shows because its tracklist doesn't fit or it
looks like an offered one; only its lookup shows and counts it. A release is
kept once, as the run last read it, and every lookup that found it shows it
that way, while the run is going and after it ends, so a candidate opened
later shows what its run showed. Its track titles and notes are not kept. A
run with no clue to lay out keeps none.

A stored release keeps no album year or media count of its own: its album
year is the year the album first came out, else the pressing's year, and its
media are counted from its mediums or format entries.

### 3.5 Picking a pressing

One matching pressing is picked automatically; otherwise the person picks,
searches, or edits.

A run *picks unattended* only when all of these hold:

- the folder's own files rule out none of the pressings found;
- it found exactly one pressing, two catalogs' records of it counting once;
- the run read every record of that pressing;
- its tracklist lists as many tracks as the folder holds.

The release a run picks is the lead: the offered release with the lowest
position. The import list's reason, the import pane's check and
the release the run applies always agree on that pick, or on why the run picks
none.

Ana's run finds one pressing, on both catalogs, read in full, eleven tracks.
bae picks it, and her row reads Identified at once. bae writes the metadata
of the releases her run read into her draft, with the cover it fetches. Until
that write ends, her pane shows the pressing selected and being drafted; an
answer that picks nothing drafts no pressing, and the pane shows none. A
Disc ID often returns several pressings of one album: an exact clue is not a
unique answer, and choosing between them is the person's.

While the run is out, the pane names in words each thing it still waits on:
a Disc ID or ISRC still being read from the folder, a catalog still being
asked about a clue, the title search waiting on the clues, and the artwork
still being read, which can add barcodes and catalog numbers. The search
form reports that bae is still reading the artwork. The search form says nothing
when reading the folder's text fails: the run ends as bae's own error, which the
automatic section states.

The pane shows each identifier the folder states as a chip: its name and its
value, with no catalog and no count. A chip has one of three looks. An off
chip, an outline, is an identifier the run leaves out. An on chip, a fill, is
one the run asks about. A found chip, in the accent's tint, is one that found
releases. A chip whose lookup is still out says *Searching…* after its value,
and one whose lookup failed shows a warning and a *Retry* button there.
Hovering over the warning shows the reason: bae could not reach the metadata
provider, the provider did not answer in time, or it returned an error. The
reason for a returned error states the HTTP status where the provider gave one:
"The metadata provider returned an error (503)".

Where the pane offers no releases, it lists each failure that no chip shows as
a line with a warning, and one *Retry* follows the lines. A line names the
catalog and says what happened, and not which identifier bae asked it about:
"Discogs did not answer in time.", "Could not reach Discogs." or "Discogs
returned an error.". A catalog that failed several lookups the same way has one
line. Where the pane offers releases, these lines name only the failed fetches
of the picked release. For each other failed lookup that no chip shows, the pane
adds a line under the releases that names the catalog and the lookup, such as
"Discogs barcode results are missing from this list.". The line calls the lookup
"Disc ID", "barcode", "catalog number", "ISRC", "title search" or "pressing
lookup".

The ISRC chip shows the first ISRC from the files' tags and, when the tags
carry more, a "+N" button with the count of the rest. Pressing it opens a
popover that lists every ISRC, one a line, and no code in it is a button.
Screen readers read every ISRC. The pane folds the catalog numbers the
folder's text offers that no release confirms behind one "+N more" button,
where N is how many there are. Pressing it lists each number as its own
off Catalog # chip, a button that puts the number into the run, and the
button then reads "Show fewer". The pane lists each number once. These are no catalog number: a copyright
line such as `P 2007`; an ISRC; a checksum from a rip report (8, 32, 40 or 64
hex digits holding a letter and a digit); a number followed by `%`
(`CDDA 100%`) or a version of one or two digits, a dot and one or two digits
(`0.11`); a composer's work number (`BWV 810`); and a store's image size
between underscores (`_SS500_`). A number made with a year, such as
`MR 2002`, is a catalog number.
Each Disc ID a catalog can answer and each barcode is a button that leaves
it out of the run, or asks about it again once left out. Each catalog number
in the run is a button that leaves it out of the run, which turns it into an
off chip, or puts it back.
On the Mac, VoiceOver reads each of these buttons by its parts: the identifier's
name and its value. On Windows and Linux, a screen reader reads each of these
buttons as one name: the identifier's name, its value and, while a lookup is out,
*Searching…*, with commas between them.
The pane shows the title search only for a run that searches by title, or that
waits on its identifiers to decide; it shows none for a run whose identifiers
answered or whose draft has no title.
The title search is one chip that reads Artist, the artist's field, Title
and the title's field, each field holding the words the run searches by until
the person types in it. A field keeps what the person typed until the run's
words change. Leaving a changed field searches again by the new words. Spaces
at a field's ends count for nothing, and a title left blank searches by the
draft's own title again. The fields take no typing while the run has not reached
the search, or while the pane is off, and then show their words in the secondary
text colour.

A pressing's row lists every record's value where its records state a fact
differently: the year, a catalog number, the country, the format.
Each value is followed by the catalogs that state it, `1992 MusicBrainz / 1993
Discogs`; a fact the records agree on, or only one record states, is listed as
stated with no catalog. Two spellings of one catalog number are one value. The
row lists the notes of its records the folder's text names it by, each
followed by its catalog where they differ. The row shows no barcode.
bae compares look-alike rows by what each row lists and by the barcodes its
records state, two spellings of one barcode counting as one. So two pressings
that differ only in a barcode, or only in what a second record states, are two
rows. Picking the row still applies its lead record alone. An album's header
lists every title and every artist its records state, each once, `Low Tide
Hours / Low Tide Hours (Remastered)`: titles and artists that differ only in case, accents or
punctuation are one.

The pane lists the found albums as one table. Each album has a header with its
cover, its title and its artist, and its pressings below it. Every pressing row
shares one grid: the year, the label, the catalog number, the country, the
format, the details, one column for each identifier kind the band found, and
the chevron. The identifier columns carry their names once, above the first
album, and the other columns have no headings. A pressing that an identifier
kind names shows a dot in that column, and the cell is empty otherwise. A run
that found its releases by the title search has no identifier columns, and
neither has a typed search. The label column is as wide as its widest label,
and 200pt where the pane has room, with 8pt more space after it, and the
details column takes the spare width, at least 100pt. Columns are 16pt apart, and the chevron is 40pt from the last
column. The year is strong, the label secondary, and the catalog number,
country, format and details tertiary. The details cell shows each detail in the
catalog's own words and casing, such as `Club edition` or `LP`, as separate
words 8pt apart, with no separator between one detail and the next. On the
Mac, VoiceOver reads each cell of a pressing's row as its text, and a dot by
its identifier kind's name, and pressing any of them picks the row. VoiceOver
skips an empty cell. The Windows and Linux app lists the pressings in the same
table. There a screen reader hears each row as one button named by what its
cells show, a dot by its identifier kind's name, and pressing anywhere on the
cells picks the row. When a row's lead record names a pressing the library already
holds, every list that shows that row says *In library*. The label follows
the library as it gains and loses the release.

When a pick fails, its row says why, with *Retry* where making the same pick
again can get past the failure (§9.6), and with *Details* where the failure has
causes its line doesn't state, which open with *Copy details*. On macOS,
Windows and Linux, when the person has left Find online by the time the pick
fails, an alert says why too, as the changes that waited on the pick do nothing.
The other rows stay pickable. A row whose record a run couldn't read says
"Failed to load release details:" and the reason, and its *Retry* identifies the
folder again.

When the run doesn't pick, the pane says why: nothing found, several
pressings, a record that couldn't be read, or a tracklist that couldn't be
checked. A folder whose files rule out every release found (§3.3) counts as
not found: its row waits on the person as Not found, and the pane still lists
the ruled-out releases among the excluded ones, where they can be expanded and
picked. The person then:

- **picks** one of the offered pressings;
- **searches** by artist and album, catalog number or barcode, with each
  catalog's results landing as they come, and a line naming each catalog
  still being searched; *Retry* asks again only the
  catalogs that failed, keeping what the others returned. When the library
  has no catalog to ask, bae refuses the search, stores nothing and directs
  the person to Import settings. An answer bae cannot
  save counts as that catalog's failure, so Retry covers it. bae reads
  nothing more about a result until the person picks it, so a search's cards
  show two catalogs' albums as one only once a pick has read a MusicBrainz
  release's documents. *Search*
  is disabled while what it searches by is empty: both Artist and Album, the
  catalog number, or the barcode, and Return in a field searches as *Search*
  does. A search of only spaces finds nothing, and bae asks no catalog for it.
  The form keeps what the person typed when they leave a field, change
  what they search by, or search, so a search that fails loses none of it.
  Artist and Album complete what the person types from the text bae read in
  the folder, and the catalog number from the catalog numbers among it: the
  rest of the first match appears selected, and a suggestion that arrives
  while they type leaves their text as it is. Deleting part of the text, an
  undo or redo, or a value that a screen reader or voice control sets
  completes nothing until the person types again. *Search
  manually* puts the cursor in the form's first field, and when Artist and
  Album are both empty, Artist starts with the folder's first text;
- **links the album** when several pressings of one album are offered and they
  can't tell which is theirs. The link names the album, not a pressing, and the
  fields every offered pressing agrees on fill the draft. bae reads the
  pressings as identification stored them, with the Disc IDs and the origin of
  the audio that it stored, so bae opens no file and asks no catalog. bae asks
  for a pressing again when identification could not store it or a page of it,
  or when the person has since switched on a catalog that it left out. The
  album year fills the draft when each pressing's pages say when the album
  first came out: the pressings' own year never stands in for it. An album
  artist gets the ids that the stored pages state;
- **keeps their own draft**, from the folder's tags or typed by hand.

A pick applies its release to the draft at once (§3.6), one that covers less
than the folder's audio included (§3.4), and an unattended one as
soon as its draft is read from what its run read. Nothing previews the
release's tracklist first: the draft the pick writes is what the pane shows. While a person's pick waits
on the network, the row it was made on names what it waits on: reading the
release, and then each other catalog's release of the pressing, from its
catalog, or fetching the cover from the catalog that offers it. A release the
library already holds whole is read without a line, and the rest of the
pick, which is local, shows none; the row takes no second pick meanwhile.
While MusicBrainz turns everyone away and keeps one of a release read's lookups
waiting (§3.4), the line says "MusicBrainz is busy. Waiting…" in place of the
read's name, and names the read again once MusicBrainz answers. It says so for
another catalog's release too, when its read follows a link to MusicBrainz.
What ends the pick ends the wait.
The pane shows selected the row of its cards that holds the release bae
linked the candidate to. While bae reads the release a run picked unattended,
the row that holds it says bae is reading the release, and shows selected too
until bae links the candidate to a pressing.
The cards list each album's pressings under it. On desktops, where a row the album
shows has a record from Discogs, a row merged with another catalog's included,
the album's rows end with one Discogs data notice (§2.5, *Discogs' data
notice*), starting where the rows' text starts. It opens the page of the Discogs
master that files those records, else the page of the first release from
Discogs. The rows set aside count while they show. A Discogs page that a
MusicBrainz record links is no Discogs data, so an album that only such a link
names on Discogs has no notice.
A pick claims its release and, where the pick pairs another catalog's, that
catalog's release. The link holds the claimed releases' records: each claimed
release's own record outranks what another says about its catalog, the
applied catalog comes first, and the albums kept for the releases' albums join
them. The link's records follow each later store of a claimed release, or
change to the albums kept for its album, and an import commits them.

The person also decides which clues a run asks about. Ben unchecks a barcode
that belongs to a box set rather than his disc; Carol picks the one catalog
number of thirty that names her pressing. Those choices are stored with the
candidate, and changing them starts the next run.

### 3.6 The draft

A *draft* is the metadata an import will write, as plain values: the album
fields, the pressing facts, the album's artists, its source's mediums, and a
track for each audio unit that lands on one of them, with its title, artists,
place (medium, side and number), and the length its source lists for it. It also holds what the source credits beyond the editable fields: each
track's credits in every role, the works it performs and the works those
nest among, and the credits the source states on the release as a whole. An *audio unit* is
what one track plays: a whole file, or one slice a bound CUE sheet carves out of
an image. Units add up: a disc image with two loose bonus tracks offers
thirteen. The draft's labels and barcodes are kept as the form holds them,
one row each as typed (a label's name and catalog number each as typed), a
row added and not filled yet included. A label row applied from a catalog
keeps that catalog's label ids while its name stays the one the catalog
gave. A row renamed to, or added with, the name of another row of the list
takes that row's ids. With any other name the row carries none, and the import
decides the label by name (§2.3).

**Track order.** The units play in the order the files' own numbers give
them. A file's disc and track numbers come from its tags (`DISCNUMBER` and
`TRACKNUMBER`, ID3 `TPOS` and `TRCK`, MP4 `disk` and `trkn`); a number its tags
don't state comes from its name, read as `07 Title` (track 7) or `2-07 Title`
(disc 2, track 7). Files go by disc, then track; a file stating no number goes
after those that do, and files the numbers don't tell apart go in name order.
A release read from several folders keeps each folder's files together, the
folders in name order. Name order is natural order: "Disc 2" before "Disc 10",
case aside, then by bytes, so the import lists a folder's files in the order
the library lists the release's files in. Ben's download names its files by title alone, but tags
`Track Title.mp3` as track 7, so it is the seventh unit: a draft read from the
tags numbers it 7, and a catalog's tracklist lays its seventh track on it.

**Mediums and places.** Applying a source writes the draft's mediums and each
track's place. A release's mediums are its source's alone: the catalog
release's, the files' tags', the folder's layout where there is no source, or
the mediums the library stores for a library release. Nothing else adds or
drops one, and a medium no track sits on stays, in the editor's table and
after *Save*. The release editor (§3.8) shows a track's place and edits only
its title and artists; what changes places afterwards is applying another
source in it, its CUE sheets' place pop-up, which moves a sheet's tracks to
another side or disc of the release, and, before an import, the pane's file
decisions below.

- A MusicBrainz release gives each medium it reads its format; a record or
  cassette has as many sides as its positions name letters, read as a Discogs
  position's side letter (§3.4), counted from its lowest, and one naming none
  is one side. A track's number is its position's
  digits (`A3` and `3` are 3). A track's title is the one the MusicBrainz
  release gives it, and its recording's title where the release gives none.
- A Discogs release gives the mediums its tracklist splits into, each with its
  carrier (§3.4); a track's number is the digits after its side letter or
  after its last `-`, and a collapsed index takes its first row's.
- The files' tags, and nothing, give one medium per disc the folder states —
  a CUE sheet's disc, a folder of a release read from several, a file's disc
  number — each of unstated carrier and one side, the files stating no disc
  first; a track's number is its tag's or its name's, a CUE track's its
  sheet's.
- A track whose source states no number is one more than the tracks before it
  on its own side.

A file decision keeps every track it doesn't delete where that track is. It
places a CUE sheet's track it gains on the side or disc the sheet's other
tracks are on, and any other audio it gains as the folder lays it out. Audio
that lands on a side or disc the draft's mediums lack is left out of the
import: the draft has no track for it, the pane lists it neither among the
tracks nor under *Files*, and the release has no file of it. A CUE sheet all
of whose tracks are left out takes its place in *Files* as its caption. A
later decision brings the audio back only by putting its sheet on a side or
disc, and applying a source lays the source over all of the folder's audio
again. A CUE sheet's place pop-up, in the pane and in the release editor
(§3.8), offers the sides and discs of the release's own mediums and no other,
and moves the sheet's tracks onto one: they go after the tracks already on
that side, each numbered one more than the highest number on that side, so no
two tracks of a side share a number. The pop-up names the side or disc the
sheet's first track is on. A disc the move empties stays, and putting the
sheet back on it restores the release. Ignoring a sheet in the pane leaves its
disc in place the same way.

A file decision is kept under the files' hash, so it settles every folder
holding the same files in one write, each found by that hash. bae keeps the
tags that it read from a folder's audio files until one of those files changes,
so the person can import the folder right after a file decision, or after a scan
that found another file in it.

**What the files' tags say.** The tags are read whole: a tag stating a value
more than once (two `ARTIST` comments, an ID3v2.4 frame of two values) states
each, so a file naming two artists gives its track two credits. An album
field is the value every file stating it gives; files that state it
differently leave the field empty, never the majority's or one file's value.
A folder whose units are CUE sheets reads its album from the sheets' `TITLE`,
`PERFORMER` and `REM DATE` the same way, and with no title stated anywhere the
folder's name is the title.

- The album title is the one every file states. Titles are compared without
  the disc marker each ends with and the separator before it, so a set whose
  discs tag `Album Title (cd 1)`, `Album Title [disc 2]`, `Album Title CD3` or
  `Album Title - Disc 4` agrees, and gives `Album Title`. A marker is `disc`,
  `disk`, `cd` or `d` and a number, in brackets or not; `Album Title Volume 1`
  names no disc and is a title of its own. Files whose titles still differ
  leave the title empty, and the draft shows its placeholder.
- The album artist is the `ALBUMARTIST` the files agree on; where no file
  names one, the `ARTIST` they agree on. Files that state either differently
  leave the album artist empty, so a compilation whose files neither flag it
  nor name an album artist has none and each track keeps its own artist. With
  no album artist the draft asks for one before it imports.
- A track whose `ARTIST` names the album's artists is credited to the album;
  one naming others is credited to them.
- A folder every file of which says it is a compilation, by its compilation
  flag (`COMPILATION`, ID3 `TCMP`, MP4 `cpil`) or by naming "Various Artists"
  or "Various" as its album artist, is credited to Various Artists, and each
  track keeps the artists it names.
- Each file's dates (`DATE`, `YEAR`, `RELEASEDATE`, `ORIGINALRELEASEDATE`)
  name its years by the rule identification reads a folder's name by: two or
  more years make the earliest the album's year and the latest the pressing's;
  one year is the album's, the pressing's left unknown. With the year the
  album first came out known (a record states it), that year is the album's
  and the latest later one the pressing's. The album's year and the
  pressing's are each the one the files agree on, else empty.
- A file whose tags don't parse states nothing: the album fields are what the
  folder's other files state, and its name places and titles its track, as
  for a file with no tags. The scan's seeding, Reset to file metadata and a
  file decision read it alike, and the stored reading keeps why its tags
  don't parse.

Applying a source — a catalog's release, the folder's tags, or nothing —
writes everything it says into the draft once. The draft points back at
nothing in the source: the import, the pane, and every later edit read the
draft alone, so a release its catalog's editors change after it was applied,
and fetched again, changes nothing the draft imports. A release that lists no
tracks fills the album fields and leaves each track as it was. A file decision
(§3.1) keeps each retained track, with every value it holds; a track the folder
gains takes its title from its tags and has no roles, works or listed length,
since no source said anything about it, and the draft keeps only the works its
tracks still perform.

Every draft records who wrote it: nobody yet, the folder's tags, an
identification, or the person. Every state of a folder this device did not
import holds a draft row: the scan writes the blank draft and records nobody as
its writer, with the cover the folder came with, and the write that deletes this
device's release of the folder (§2.7) writes it again. bae stores each pane
control's value the moment the person uses it, under the candidate's hash, so
the person can leave a candidate half done and come back to it, even after a
restart. The pane keeps which part it shows and the text typed in its search
fields while it is open; a search is stored when the person runs it (§3.5).
The pane opens on Find online while identification runs for the candidate or
its answer waits on the person: nothing drafted the candidate from anywhere,
or the release its run picked failed a check against the folder. Otherwise
the pane opens on the draft. A folder this device imported holds no draft and
no pane state: a control or pane command that reaches it after the import
finished, such as one clicked on a pane still drawing the draft, writes nothing and is answered that this device already
imported those files, naming the release they became, as a second Import is
(§2.7). A command that replaces or moves what a field edits first stores the
text of the field with the focus: *Reset to file metadata*, *Clear metadata*,
*Unlink*, picking a pressing, *Keep my info*, *Not sure*, a CUE sheet's place
or audio, combining, keeping as separate releases and the actions over a
selection. *Identify automatically*, *Import* and a library release's *Save* and
*Cancel* do too. When bae cannot store that text, bae says why and the command
does nothing. The field keeps that text, also after the person leaves it, and
the next of these commands stores it again first. When a label's, a barcode's or
a track's row is gone before core takes the text typed in it, bae stores nothing
of that text, says that the row no longer exists, and the command that waits for
it does nothing. A track's row that now plays other audio counts as gone.
Removing a label or barcode row sends the text typed in that row's field with
the focus before the removal, which goes on even when bae cannot store that
text. While *Import* or *Retry import* waits for the field to be stored, or for
a write of the folder that core has not answered, another press starts no second
import, and leaving the folder starts none, while an import already sent goes
on. Since each edit is written as it is made, the pane has no reset and no undo:
to start over, the person applies a source again (a catalog release, or the
files' tags) or clears the metadata, and the file decisions stay as they are.
The release editor offers the same two commands in both places (§3.8).

The import pane shows the draft in the release editor (§3.8), with Import as
its action row.

### 3.7 Importing

Importing measures loudness and adds the release to the library. Audio stays
where it is; bae never copies, moves or rewrites it.

bae limits how many of the person's files it holds open at once, across the
scan, imports, saves, exports, playback and previews, so it never runs out of
open files.

Ana clicks Import. bae:

1. **Checks the files** are the ones the scan saw: same paths, sizes and
   modification times. A folder that changed since is refused, to be read
   again. bae then takes the releases the draft links, each read in full. It
   starts reading the ones it has not read that far at the click on Import, so
   that while imports run one at a time, the read of a queued folder's releases
   waits for no import ahead of it. While MusicBrainz turns everyone away
   (§3.5) and the import waits for that read, the progress says "MusicBrainz
   is busy. Waiting…" instead of the step's words. Once MusicBrainz answers,
   the progress says the step's words again. The import doesn't fail for this,
   however long it lasts, since a refusal says nothing about what bae asked;
   Cancel ends it.
2. **Reads each file** whole where it sits, for a local import as for an
   import to storage, one file at a time: bae records its path, size and
   modification time and hashes its content and each chunk of it, and the
   import's progress counts
   the bytes read. The upload of an import to storage checks what it sends against
   those hashes, and so does a local release's later move to storage (§4.2),
   which reads nothing again. A file whose size or modification time is no
   longer what the scan recorded fails the import before any row is
   written.
3. **Measures loudness** by decoding every track: its EBU R128 integrated
   loudness and true peak, and the album's over all its tracks. bae measures
   several tracks at once. A track whose audio is in more files than bae may
   hold open at once fails the import, saying so. A near-silent
   track stores no loudness and plays unchanged, whatever the Loudness setting
   says (§7.5). The same decode records
   *scrub points* for a FLAC whose seektable would leave a seek more than 10
   seconds of audio short of its target: none, one of only
   placeholder points, or one whose points lie more than 10 seconds apart,
   or start or stop more than 10 seconds from the file's start or end. For
   each segment of a track, the frame it starts in, then the first frame
   each 10 seconds of audio on, or sooner where the bytes from the last point would outgrow the window a
   scrub fetches (§7.6). A segment's last frame is never a point, since a
   decode that jumps there can't tell which sample it holds; the frame before
   it stands in. Each point is a
   frame's first sample and the byte it starts at, read from a decode that
   began on a frame. Every MP3 gets scrub points too: its frames state no
   position, and each depends on the frames before it. For the first frame
   each 10 seconds of audio past the file's first, its point is the latest
   earlier frame a decode can start at and still play it exactly, with the
   first sample such a decode plays exactly; the decode read the whole file
   from its first frame. Any other file gets none. A measurement that panics,
   or a read of a track's file that panics, fails the import, as a track that
   can't be read does, and is reported as a bug: nothing it measured is
   stored.
4. **Checks the audio decodes**, in the same pass. A track that fails, or
   decodes short, fails the import rather than failing later at play time.
5. **Finds the album.** The album the person picked on the pane, if any,
   else the album the release's records name: the record the draft was read
   from decides, then the other catalog's record — the first naming a
   library album by a copy of its pressing (the import is another copy, §2.7)
   or by its album (release group, master). Library albums are the
   curator's: two albums the records name stay two, and no question is
   asked. Where one record names several, its group's own album wins if the
   library holds it, else the oldest. With neither, the album is new and
   takes its id from its group (§2.6). The release editor's album picker
   (§3.8) shows which, and the person can pick another there; a picked album
   deleted meanwhile (§2.1) is no longer picked, and the import files under
   the album the records name or a new one. Re-identifying a library
   release files it the same way. The "already in your library" banner
   names every album holding the release, or another release of its album:
   those holding the release first, then oldest first. Its *View in library*
   opens the album, or, where the banner names several, a menu of their titles.
   The banner that names the release is a warning and the one that names
   another release of its album is a note. The banner and the
   *In library* labels change as the library gains and loses releases. bae
   stores no library status with an identify verdict or a search result, in flight or
   stored. A folder's pane also says why its last import failed, with *Retry*,
   which is off while the person cannot edit, and, where the failure has
   causes, *Details*. The pane shows that stored failure before one of the import
   that runs, and shows an error of its own beside it. That error has
   *Details* too where it has causes. While Find online stands in the editor's
   place, Find online alone states it, with the same *Details*, in a notice
   above its two sections and below the Discogs notice. The pane states that
   error until its next command starts, and offers no *Retry* for it. On
   macOS, Windows and Linux, a failed read of Find online says why in a notice
   where what it reads would show, with *Details* where it has causes and no
   *Retry*. The notice for the run's state replaces the Automatic section's
   content, the notice for the matches shows under the run's identifiers in
   place of the list and of what follows it, and the notice for the typed search
   shows under its form. Each notice stays until its read answers again.
6. **Writes everything in one transaction**, from the draft as it stands, read
   from no source again: the album; the release, with a fresh random id, and
   this device's record of the folder's hash it read (§2.7); its tracks, files, segments, scrub points, credits, roles, works, records
   and cover, and the queue of the credited people whose data is to download
   (§2.3, *A person's data*). Each track row is made once its audio is bound, with the
   length that audio measures, so no track is ever stored without one, and
   with the length the draft's source lists for it, where it lists one. A track
   left untitled takes its file's name. The same write stores what the draft
   worked out and the pane showed about the folder's CUE sheets: the sheet
   that carves each track out of an image. The release editor (§3.8) reads
   these rows and never reads a `.cue` file again to show them. An existing album is checked in that
   same write: one deleted since the import was prepared, because a later
   write took its last release (§2.1), fails the import, which writes nothing
   and tells the person to pick another album or New album.
   The same write decides a new album's id: the album takes its group's id
   (§2.6), except that a New album the person picked keeps its own id when
   the library holds the group's album, even one that another import of the
   group wrote after this import was prepared. The same write decides which
   library artist each credit, role and composer names (§2.3), so two credits
   naming one artist write one, and which library label each label names
   (§2.3).
   The same transaction deletes what the folder's state holds that nothing
   reads once the release is in: the identify verdict with the releases it
   found, what the person let the lookups use, the pane's last failure, the
   artist and label decisions it just resolved its credits and labels by,
   the album picked for it, and the draft with its source, its link and its
   cover, since the Imported row and the imported folder's pane read the
   library release (§3.2). The clues stay, since the automation interface
   lists them for the folder with the file each was read off (no screen shows
   which file a clue came from), and so do the file decisions, which lay its
   files out. Every later command that would change the draft of a folder this
   device imported is refused with the words an import of its files is. An
   import that fails deletes none of it, so a retry reads what the person
   and the run settled.

Nothing durable is written before the last step, so a cancel before it leaves
the library as it was. Once the write begins, a cancel is refused and the
import completes. An import whose work panics fails as one that errs: its
failure is recorded on its candidate, it is reported as a bug, and the next
import runs.

**The cover.** The cover comes from the folder's own image files, an image
embedded in a tag, or a catalog's image (the Cover Art Archive for
MusicBrainz, or Discogs).

A draft read from a folder's tracks starts with the first of these that
exists: an image in the folder whose name begins with the word cover, folder
or front (a leading number or punctuation is ignored, and a name that also
says back, rear, disc, cd, booklet, inlay or inside does not count); the
picture embedded in the tags of its tracks, from the first track that has
one; any other image in the folder. A track's embedded picture is the one
marked front cover, else its first picture of any kind, among those in a
format bae can store (JPEG, PNG, GIF or WebP). Embedded art is the fallback,
so having a picture comes before which picture it is.

**Embedded pictures.** The scan reads every picture of the primary tag of each
of a candidate's audio files, keeping those in a format bae can store, and
names each by the SHA-256 of its bytes: identical bytes in several files are one
picture. A picture's type is what the first tag that holds it says it shows:
front cover, back cover, leaflet (booklet) or media (medium); any other type is
*Other*. The pictures are in the order each first appears, through the files in
play order and then each tag's order. A release keeps all of them. A draft's
cover names an embedded picture by its hash, and the import stores the
pictures it names, whichever audio holds them.

While the draft is the one read from the pressing
the candidate is linked to, the picker offers that pressing's covers: every
claimed release's own images, then their albums'. When bae later stores more
of a claimed release, or of its album, the picker offers it. A MusicBrainz
release group a kept statement joins to a claimed
release offers its front image after that release's own album images. The first is the
draft's cover when the release is applied, until the person picks another. The
apps name each image in the viewer's language, from its parts: what it shows
(front, back, booklet and the archive's other types, or *Other* when the archive
gives none), the archive's comment when it gives no type, and for the album's
own front image, *(album)*. Every picker and gallery names only what a picture shows, because
their section or group names the source: no service, no number and no separator (below). A release's gallery, which desktops show as a lightbox, holds every picture of the release, in the *Change cover* sheet's groups and order: *Your files*; *Embedded*, only when the release has embedded pictures; then, on a desktop, one group for each catalog that offered pictures: a phone downloads no catalog's pictures, so its gallery has the release's files and embedded pictures and no catalog group. It names each picture as that sheet's tiles do, and each group has its source's name above it, in secondary text. Its Discogs pictures have Discogs' data notice beside them (§2.5, *Discogs' data notice*). The album's cover opens it on the cover's own entry, shown at once from bae's own copy of the cover: a cover made from a release file opens on that file under *Your files*, a cover made from embedded art on that picture under *Embedded*, and a catalog cover, on a desktop, on that picture in its catalog's group. On desktops, clicking the cover in the expanded album panel opens the lightbox, never the *Change cover* sheet, and a failure to read the release's gallery or to look up its pictures shows on the app's alert. On Windows and Linux a failed read of the gallery also closes the lightbox, and a release with no picture to show opens to *No cover art available* with *Done* until the lookup finds one; only the cover in *Edit release* opens that sheet, where the saved cover's own tile carries a *Cover* chip after its name (below). On Android and iOS the album page's cover opens the gallery only when the release has a picture to show. On Android, TalkBack names a cover that opens the gallery by the album's title, whether or not the cover's image shows. Saving the cover picked, in the import's picker or a library
release's, can download it from its catalog or read it from the release's
storage, so the picker says it is saving the cover while it does. The person
can go on editing a found folder's details while its cover downloads: bae
stores the edits and the cover, also when the edit is *Clear metadata*, which
keeps the draft's cover. bae refuses the cover when meanwhile the folder got
another cover, or its draft was read from another source, a release or its
tags. On the Mac, Windows and Linux, the sheet's picker saves one picture at a
time: its *Done* and Esc wait for the save, a save that goes through closes it,
and one that fails leaves the picture in the preview with the reason under it.
Closing the window or the screen under the picker leaves that save running, and
one that fails after the picker closed shows why in an alert. The app saves one
release's covers one at a time in the order the person picked them, so a later
pick is the cover even when an earlier one takes longer to download. The app
saves one candidate's covers in the same way. On the Mac, the release
editor's cover opens the *Change cover* sheet. While the sheet waits for the gallery, it shows *Fetching pictures…*.
On Windows and Linux, a sheet whose first read of the gallery fails says why in
the gallery's place, with *Details* and, where reading again can help, *Retry*.
A later read that fails says why under the preview, with its own *Details* and
*Retry*, beside the reason of a save that failed, and an arrow or a press on a
tile reads again. The sheet shows the preview once the gallery arrives. An empty
gallery shows *No cover art available*. A caller can ask the sheet to open with
the lightbox. The Mac opens the lightbox once the gallery arrives, and an empty
gallery's lightbox shows *No cover art available*. Windows and Linux open it once
the gallery has a picture, also after an empty gallery arrived.

On Windows and Linux, a square or round picture clips the image to its
shape. The selection ring and shadow extend beyond the picture. A selected
cover leaves a 4.5-point gap inside its three-point ring. A cover keeps the
same click area while it loads and when the request succeeds or fails. A
cover with no image uses that area too. The containing button receives an
ordinary click. The failed cover's retry control starts one new request
without activating the containing button. A downloading tile pulses between
full opacity and 45 percent, taking 650 milliseconds each way. Reduced motion
and a fixed clock hold the tile still.

On a desktop, a picture on screen stays there while bae decodes it again at
another size or display scale, as when the person drags the window to a screen of
another scale. A decode at the new size that fails shows the failure in the
picture's place, as a first decode does.

The sheet lists each source's pictures in a section of its own, under a
heading that shows the section's count and stays at the top of the list, on the
sheet's background with a hairline rule under it, while the section's pictures
scroll under it. The sections come in this order: *Your files*; *Embedded*,
only when the release has embedded pictures; then one section for each catalog
that offered pictures, named as the app names the catalog (*Cover Art Archive*,
*Discogs*). Each tile shows its picture in the picture's own shape at a fixed
height, with its name under it. The name says only what the picture shows: a
catalog's picture by what it shows (*Front*, *Back*, *Booklet* and the archive's
other types), a release file by its filename, and an embedded picture by its
picture type, with the number of audio files that hold it as a second line
(*8 files*, *1 file*). The saved cover of a release, or of a folder being
imported, has a *Cover* chip after its name on its own tile, wherever the tile
comes from. A release's saved cover that no listed picture matches, such as a
catalog image the catalog no longer offers, is a tile of its own, first, in a
section named *Cover*. The sheet's header has *Change cover* and *Done* only,
with no source choice. The preview shows the focused
picture large, in its own shape, with its name and its source under it (for a
Discogs picture, Discogs' data notice takes the source's place, §2.5): *Library*
for the saved cover that no listed picture matches, otherwise its section's name.
Under the preview, *Use as cover* saves the picture and is off while the preview
shows the saved cover or no picture, and while a save runs. A picture that bae
cannot read as an image leaves the cover as it was. For a picture of the release,
the error is `UnreadablePicture`, and its detail names the file or says that the
picture is embedded in the release's audio files. For a catalog's picture, the
error is the catalog's failure. On the Mac, Windows
and Linux, Return saves the picture as *Use as cover* does, the left and right
arrows show the pictures before and after the one in the preview (in Arabic and
Hebrew the left arrow shows the picture after it and the right arrow the one
before it), and browsing saves no cover. The arrows do nothing while a save
runs. The preview's *Previous image* and *Next image* buttons are off when the
gallery has one picture. On Windows and Linux a
press on a tile gives it the keyboard, which follows the arrows from tile to
tile, each tile coming into view below the heading, and stays with the tile as it
scrolls out of view, as the rows are regrouped and through a save that fails.
A press beside the tiles leaves the keyboard where it is. When the control that
has the keyboard goes, such as the *Retry* of a failed read or a tile of a
release that left the library, the gallery takes the keyboard, so that the
arrows, Return and Esc go on working. *Use as cover* keeps the keyboard while it
is off. A section that waits for its catalog's list shows *Fetching pictures…* in its place. A failed lookup of the catalogs'
pictures shows its reason and *Retry* there, also where the lookup before it
found no linked release. When a service did not answer, the reason names it and
says what happened in the words Find online uses (§3.5): "Failed to load covers:
Could not reach Discogs.". An answer bae cannot read names the service too:
"Failed to load covers: Cover Art Archive sent an answer bae cannot read.". The
Cover Art Archive goes by its own name there, not by MusicBrainz's. On a device with no Discogs key the lookup does not ask
Discogs, and offers the other catalogs' pictures. When they offer none, the
reason says that Discogs needs a key in Import settings. A scrolled list keeps the picture at its top in place
when the window's width or a picture's arrival regroups the rows. On a desktop
the sheet asks for the pictures in view and in the row above and below, and for
the others as the person scrolls to them.
Clicking an entry shows it in the preview; double-clicking opens the lightbox at that picture.
On the Mac the preview's picture is one stop for Tab. The picture wears the
focus ring while it has the keyboard and macOS's Keyboard navigation setting is
on.
On Windows and Linux, clicking the preview's picture, or pressing Space while the
sheet's keys are on the gallery or on that picture, opens the lightbox too. The
lightbox covers the whole window. Closing it puts the keys on the preview's
picture. While the picker shows no cover, a click or a key opens no lightbox. When the gallery is left
with no picture while the lightbox is open, the lightbox shows
*No cover art available* with *Done*, which closes it. When a read of the
pictures fails while the lightbox is open, the lightbox closes, and the sheet
under it says why. On Windows and Linux, an error alert open over the lightbox
stays and keeps the keyboard, and once the person answers it the keyboard goes
to the preview's picture.
The lightbox shows Close at the top. The Mac draws a thin X, and Windows and Linux draw the Material Symbols close glyph. On Windows and Linux its backdrop follows the window's rounded corners. The lightbox has no *Browse all images* button. Its strip shows a thumbnail of every picture under its group's name, the groups `space-section` apart and the thumbnails `space-compact`. Each thumbnail keeps its picture's shape (a booklet spread is twice as wide as tall) and is `size-thumbnail` tall on desktops. The shown thumbnail has the accent ring, not white, so that it shows on a white scan, and the strip scrolls to put it at its centre and keeps it there while a source's pictures arrive before it. On desktops the strip glides to a newly shown thumbnail in 200 ms. On Windows and Linux it jumps there instead while the system reduces motion. On Android and iOS the strip scrolls there with an animation. The person scrolls the strip without changing the shown picture, and the strip puts the shown thumbnail back at its centre, with no motion, when the window, the sources or a thumbnail's width change. On Windows and Linux a mouse wheel that turns only up and down scrolls the strip too. The caption is one line, the shown picture's name; the strip's group label says where the picture came from. In a gallery with a Discogs picture, a line under the name is for Discogs' data notice (§2.5, *Discogs' data notice*). VoiceOver on the Mac and on iOS, and TalkBack on Android, read each group of the strip as one container, its label before its thumbnails. On Android, TalkBack also reads the shown picture's name before Close. On desktops the arrows, and the Left and Right keys, move to the pictures before and after the shown one. In Arabic and Hebrew the arrows and the Left and Right keys are mirrored together: the Left key moves to the picture after the shown one and the Right key to the one before it, as the arrow on each side does. Windows and Linux name the arrows *Previous* and *Next*, and a screen reader there reads the shown picture by its name. On Android and iOS the person swipes between pictures or taps a thumbnail, and no page counter shows, since the strip shows the place. Clicking or tapping anywhere that is not the picture, a thumbnail, an arrow, the Discogs data notice or Close closes the lightbox: the empty stage around the picture, the space around the caption and the strip, and the gaps between groups. Swiping down closes it on Android and iOS, and Esc closes it on desktops. On the Mac, the catalogs' picture lists stored on this device give each catalog's count and order before any picture downloads, and a picture that is downloading is a grey tile that pulses in its thumbnail's place. When this device has no stored list for the release, each catalog shows its name with the spinner in place of its thumbnails until its answer arrives, and the cover's own catalog shows the cover first, then the spinner. A thumbnail whose picture fails to load offers a retry: on the Mac the whole thumbnail is the retry, and on Windows and Linux the retry control is smaller than the thumbnail, so a click beside the control shows the picture. A phone's strip has no catalog group and no spinner. While the lightbox is open, the keyboard and the screen reader reach only the lightbox, not the window or sheet under it. Until the
picker fetches the catalogs' covers (below), a draft read from the tags, typed
in or cleared, or a candidate linked to an album or to nothing, has no
catalog's covers to offer. The fetch finds the covers of the candidate's link:
its claimed releases' covers for a pressing, the covers each catalog shows for
the album for an album, and none for a candidate linked to nothing. bae reads
the link once for the request and stores the answer against that same link.
A catalog's cover is fetched with the draft, before the
import runs, so the import never asks a catalog for it. A cover is a catalog's image, or
one of the folder's images in a format bae can store, or an
embedded picture its tags hold, as the scan read them. When the person saves a draft naming a
file the scan did not store as an image, an image in another format, or
a picture the tags do not hold, bae refuses the draft, and the cover stays as
it was. Dropping one of the folder's images on the pane's cover makes it the
cover, or bae refuses it by the same rule. On Windows and Linux the cover
takes no other drop: a picture dragged from another folder, or a file dragged
from another program, changes nothing. When the cover is missing, the
pane shows no text or invitation to add an image.
The artists' pictures
are not part of the draft: nothing before the import shows them, and many
drafts are never imported, so a pick or an edit fetches none, and bae downloads
them after the write (§2.3, *A person's data*). An artist image or an avatar that syncs through coven
is stored as a JPEG of at most 600 pixels on a side (below). A cover is
no one size: it keeps two copies of its picture, and the picture itself (§4.1).

The Mac shows a candidate's folder images and the pictures embedded in its tags as
copies that core makes, and its app never reads those files. A screen asks core
for a picture at a pixel size, and core rounds the size up to the next step: 192,
384, 768 or 1536 pixels on the longer side. When the slot crops the picture to
fill itself and that copy's shorter side does not cover the slot, core makes
another copy, at the step whose shorter side covers it, or at 1536 when none
does. It reads the original once for each copy, in
chunks (a JPEG no larger than the step's limit on a copy's bytes is first read
whole, to see whether it is its own copy), turns it upright by its orientation
flag, converts its colours to sRGB and shrinks it, as a JPEG, or as a PNG when the picture has transparency. A
JPEG that already fits the step, is upright, is in greyscale or RGB and takes at
most the step's limit on a copy's bytes is its own copy, without its EXIF, XMP
and comment segments.
Requests for one picture and size share one read, and the read stops between two
chunks when no request wants the picture any more. A disk is read a few pictures
at a time, a network share fewer. The candidate keeps each copy on this device
until it is imported or set aside, so showing the picture again reads the copy,
and nothing syncs a copy. The lightbox's zoom reads the original through the same
reader (below), as the picture the person looks at (next paragraph). Core
refuses a file that is not an image of a candidate in the import list.

Where a screen shows several pictures, the one the person looks at goes first:
the cover at the top of a candidate's pane or of the *Edit release* sheet, before
the thumbnails under it; the cover in the picker's preview, with its ringed
tile; and the picture a lightbox shows, with its thumbnail in the strip. The
other pictures a screen shows come next, and the ones it only expects to show
come last. Core reads a candidate's pictures in that order, and a read that
requests share waits in the first of the turns they ask. Besides the places its
reads of any picture take, each disk, and each network share too, has one more
that only a picture the person looks at takes, so that its read does not wait
for the other pictures' reads under way to end. The Mac and Android apps decode the pictures they have the bytes of in
the same order. When the person moves to another picture, the new one goes first
and the one before takes its turn among the others again. A read under way goes
on.

A library release's picker and a candidate's each show, in sections, one for each
source. A library release's sections come in this order: its saved cover, unless
the cover is made from one of the release's image files or embedded pictures,
which then shows once, as that file or picture, or from a catalog image that the
last fetch stored on this device, which then shows once, as that catalog's
entry (the picker focuses that entry, and shows the saved cover when the fetch
stored no such entry); the release's files in a format bae can store; the
embedded pictures, which show only while there are any; and the covers its
catalogs offered when this device last fetched them. A candidate's sections come
in this order: the covers its catalogs offered when this device last fetched
them; the folder's images in a format bae can store; and the embedded pictures,
which show only while there are any. The lightbox's strip and the arrows follow the order of the sections. Each section shows its
count, and the picker its total. The picker's preview and its lightbox focus
the cover the person last moved to; otherwise the release's saved cover or the
candidate's chosen cover; otherwise its first cover. The preview shows where the focused cover
sits among them all as "N of M", and the arrows of the preview and the
lightbox move to the covers before and after it, wrapping around the ends; a
picker that shows no cover focuses none. Opening the picker fetches
the catalogs' covers and stores them, replacing what the last fetch
stored on this device (§A.5, §A.8). The open picker shows that fetch, a change to
the release's files or saved cover, or the candidate's folder, draft or link,
from this or another device, and the person's choice of another cover as each
happens. A failed fetch shows a notice with *Retry*, in the catalog sections'
place, and the picker has no *Refresh*. The picker's read hands the app each
section with its count, the catalogs whose list is still to arrive and that have
no picture (only the lightbox's strip names them), whether a catalog's list is
still to arrive, and the picture shown with the section it is in, its place among
all the pictures and the pictures before and after it, all counted and grouped by
the read's statement; the focused picture and whether the device downloads catalog pictures (phones
do not, and then the read has no catalog section) are part of the read's request,
and the read also hands over the saved cover's key, whether the lightbox shows its
strip (more than one picture, or a catalog's list still to arrive), and a catalog's
lead image carries the type it shows, so the app counts and searches nothing. A picker whose release has left the library shows
"This release is no longer in the library." A scan of other folders, and the drafts and
links bae stores for them, write none of the rows a candidate's picker reads,
so coven reruns the picker's read for none of them. bae stores a candidate's
fetch with the link it fetched for, and its picker shows the fetch only while the candidate
keeps that link; otherwise it offers what the pressing that bae read the
draft from offers (above). A fetch that fails stores nothing, so the covers stored
stay on screen, and for a release or candidate that names no catalog release,
the fetch stores that it has no catalog covers. A device keeps the stored
list of at most the 100 library releases whose picker or lightbox opened most
recently: each opening counts as the release's latest, whether or not its fetch
succeeds, and a fetch that stores a list deletes the lists of the releases
opened longest ago when more than 100 releases have one, in the same write. A
release whose list was deleted opens as one this device never fetched: each
catalog shows its name with the platform's spinner until its answer arrives.

**Where it goes.** Each import lands on this device or goes to storage, as
the person last chose (§4.2). The picker labels the local destination *This Mac*
on macOS and *This computer* on Windows and Linux. Both use *Cloud* for cloud
storage. Either import records where its files go in the same transaction as
its rows. A cloud import queues the upload in that transaction, so the choice
is saved without a connection.

**Automatic identification and import.** By default, each release a scan finds
for the first time is identified on its own, in the background, behind
anything a person asks for. With "Import automatically when identified" on,
any run that picks unattended imports straight away: one bae started on its
own, or one the person started with Identify, a retry, or a changed clue. A
pressing the person picks themselves, from a run's list or their own search,
waits for their Import. Both are settings (Appendix C), and each works without
the other: with automatic identification off, the runs a person starts still
import. Turning import on imports nothing already identified. An automatic
import that cannot start has nobody to tell, so the refusal is recorded as
the release's failed import, where its row and pane show it (the setting that
decides it failing to read included), and one that is
a bug (a store that fails, a row that is damaged) is also reported as a bug.
A failed import, automatic or asked for, whose candidate changed meanwhile has
no failure to record: that is logged, not reported as a bug.
It records nothing when another import already holds the release, when this
device already imported its files, or when the library is closing.

Import asked for while bae drafts a run's unattended pick, from the row, the
pane or a selection, leaves the draft going and doesn't import the draft as it
stands: it waits for the pick to be stored and then imports, as automatic
import does, with the setting on or off. The row then no longer offers Import.
A draft that stores no pick, because it failed or was cancelled, imports
nothing.

A run whose step or lookup panics ends as bae's own error (§3.2),
and is reported as a bug; the queue's place it held goes to the next run. A
reading of the folder's signals that panics fails every signal, so its run
ends the same way. Writing a run's answer that panics fails as an answer that
could not be stored (§3.2), reported as a bug. A queue that panics is
reported and stops for the session, as it does when the library closes.

**Edge cases.**

- **Two ids, two artists.** Carol imports a release crediting *Artist Name*
  with a Discogs id and a MusicBrainz id. The library already holds two
  artists of that name: A, from a Discogs import, holds the Discogs id; B,
  from a MusicBrainz import, holds the MusicBrainz id. The import credits B
  and drops the credit's Discogs id (§2.3); A keeps its own. Nobody is asked,
  and nothing on the import page offers to merge them. A label carrying two
  ids that two library labels hold imports the same way, as the MusicBrainz
  id's label.
- **Identifying a library release again.** A release already in the library
  can be identified again from its own files; its Disc IDs come from the rip
  logs and CUE sheets this device holds of it, each sheet bound to its audio
  and given its disc by the rules a folder's scan applies, so it hashes the
  discs its folder did. Importing stores with the release what the person
  decided in the import pane about a sheet (`release_sheet_bindings` and
  `release_sheet_places`, A.5): the audio they bound a `FILE` line to, or that
  they cleared it, and the side or disc they said the sheet is on, or that bae
  should ignore it. A save in the release's editor (§3.8) that changes a
  sheet's side or audio file rewrites those rows in the save's own transaction. Identifying the release again binds a sheet they bound to the file
  they chose, leaves one they cleared unbound, and puts a sheet they placed on
  the disc of the side they gave it or skips one they ignored; it reads a sheet they decided
  nothing about by the scan's rules. Its track lengths come from its stored
  tracks. The person searches from the release editor (§3.8) and picks its
  pressing, which the editor applies to its form at once, with no confirm
  step, and the editor shows what it gave. A pressing whose tracks don't
  lay out on the stored ones is refused with both counts, and one several of
  whose disc sets fit them alike is refused naming those discs. The editor on
  every app states that refusal in its own line (G.1), as the import does, never
  as a generic import failure, and MCP's re-identify returns the refusal's own
  text.
- **One import at a time.** bae runs imports one after another.

### 3.8 The release editor

One editor edits a release, in three places. A Found folder's import pane edits
the folder's draft (§3.6), and an imported folder's pane and the album detail's
*Edit release* sheet, which the release menu's one *Edit…* item opens, edit a
library release. The editor's parts, and what each does, are the same in all
three places. Only the actions differ:

- In a Found folder's pane, the row shows how many tracks nobody has named yet,
  where the import goes and *Import* (§3.7), or *Retry import* after an import
  failed. A folder with nothing to import offers no Import. The pane shows
  the folder's check (§3.5) as a warning. Where the draft has no track for
  some of the folder's audio files (§3.6), a warning, *Audio left out*, names
  each of those files and offers *Pick another release…*, which opens
  *Search*. A CUE sheet's image that some track still plays from is not left
  out.
- In an imported folder's pane and the *Edit release* sheet, the editor shows
  *Cancel* and *Save*. The editor enables *Cancel* when the person changes the
  form. The editor
  reports each catalog apply's current step and explains why it cannot save the
  form or why the last save failed. In an imported
  folder's pane, playing a track's row starts the release at that track.

**Parts.** The editor offers *Identify* with *Automatic*, *Search* and a
Metadata menu, then its actions. The release summary shows the cover, the
album's title, artists and year, the audio line and the album picker, then
the pressing's fields, and ends with the
release's catalog records and *Unlink*, on desktops with Discogs' data notice
under them where the release shows data from Discogs (*Records and Unlink*); the
release's images; the track table;
and the *Files* list. A part with nothing to show is left out: no audio line
where nothing read the files, no album picker while a Found folder's draft is
blank, no records line without records, no images, no table without tracks
and no Files list without files.

**Typing in a field.** On macOS, Windows and Linux, a field takes what the
person typed when they press Return, leave it or stop typing for 400
milliseconds. An undo or a redo changes what the form has, as typing does.
Changes reach the form in the order the person made them. In a library
release's editor, a field that the person has left keeps the text they typed
until the editor's parts show it. Adding, replacing or
removing a credit, typing a track's title and adding, changing or removing a
label or a barcode each reach core as that one change, which core makes to the
draft or the form as core has it then. So a second change to an artist field, a
track, the labels or the barcodes keeps the first, also when the person makes it
before the screen shows the first, and a label added while a pick from Find
online loads joins the labels that the pick read. A save, an import and applying metadata first
take the text of the field that has the focus. They also wait for the changes
that core has not answered (on the Mac, those to the labels and barcodes, and in
the Import window also those to the fields, the pressing's facts, the album, the
credits and the tracks; on Windows and Linux, those to the labels and barcodes,
the fields, the pressing's facts, the album, the credits, the tracks and the
sheets' placements and bindings, the covers the person drops on the shown
folder's cover or picks in its *Change cover* sheet, *Unlink*, *Clear
metadata* and *Reset to file metadata*, those two also when the person runs
them from the import list, and the picks from *Find online*: a pressing,
*Keep my info* and *Not sure*), and stop when core refuses one. On Windows and
Linux, a save and an import also wait for such a change that the person makes while they wait, and stop when core
refuses it. A newer pick takes the place of the pick before it, so core's
refusal of the older pick does not stop them. A change of the folder's audio
cancels the pick that core has not answered. The cancel is no refusal, so it
stops no save, import or later change, and none of them waits for that pick or
for the picks it replaced. A change to a CUE sheet's
place or
to a sheet's audio, *Unlink*, *Clear metadata*, *Reset to file metadata* and a
pick from Find online (a pressing, *Keep my info* or *Not sure*) reach core
after the folder's changes made before them, and do nothing when core refuses
one of those. A cover also reaches core after the folder's changes made before
it, and core gets it also when it refused one of those. The import
list's *Clear metadata* and *Reset to file metadata*, from a row or a selection,
are such a change to each folder they run on: the folder's later changes reach
core after them, and core failing one on a folder counts for that folder as a
refused change does. One that does not run, because core refused a change before
it or the text of the focused field, counts the same way for each of its
folders. When one over several folders does not run because core refused a
change made before it to one of them, an alert says that bae changed the
metadata of none of them. The pane's
*Import* and a selection's wait until core has answered each change to what
they commit, a change to the cover included and those the person makes while
*Import* waits, and start nothing when core refuses one, saying why. A command
over a selection, *Import*, combining and keeping as separate releases
included, acts on the rows selected when the person pressed it. When core has
refused a change to one of those folders that the command waited for, the
command selects that folder alone, whose pane says why. When core has
refused such changes to several of those folders, the command selects those
folders, and an alert says that each has a change bae could not save. A command that the
person cancelled while it waited leaves the selection as it is, and does not
count as refused. The pane's *Import* selects no folder: when a command over a
selection that it waited for has selected the folder core refused, that folder
stays selected. A pick that a newer pick replaced stops neither a command nor
an import.

**Finding a credit.** To find the credit that a removal or a replacement names,
core compares whom each credit credits and ignores the artist's other values.
Two credits of a library artist match when they name the same artist, even after
a rename, and two plain credits match when they have the same name. When the
library no longer holds a picked artist, the field shows a plain credit, and
core matches that credit to the picked credit at the same place.

**Finding a label or a barcode.** Each label row and barcode row has an id, and
a change or a removal names its row by that id. A change to a label's name
keeps its catalog number and sets the row's catalog ids as §3.6 says. A change
to its catalog number keeps its name and ids. A list can lose a row because the
person removed it, or because a pick, a reset or another write replaced the
list. When one replaces a list of a Found folder's draft, a new row with the
same values as an old row keeps the old row's id, and each other new row gets a
new id. A removal of a row that the list no longer has changes nothing, and
core refuses a change of such a row.

**The pressing's fields.** On macOS, Windows and Linux, the editor lists the
year, the media with each one's count, the labels with their catalog numbers,
the country, the barcodes, the status, the packaging and the Discogs details.
*Add medium*, *Add detail*, *Add label* and *Add barcode* each add one, and each
medium, label, barcode and detail has a Remove button. A screen reader reads
the label's name with Remove. When the row has only a catalog number, the
screen reader reads the number with Remove. The *Country* menu offers no
country first, then the countries and then the regions, each list sorted by
name in the person's language.

**The audio line.** The release's audio line lists the codec, sample rate,
bit depth (the bitrate for a lossy codec) and channels, in the order a track's audio format
lists them (§2.2), as in `FLAC · 44.1 kHz · 16-bit · Stereo`. When the files
are in more than one format, the line names only the facts they disagree on,
each with every value the files hold, as in `FLAC and MP3 · 44.1 kHz and 48 kHz`,
and leaves out the facts every file shares. The line gives no
count of files or tracks: the table lists the tracks. A Found folder's pane
reads the line from the scan's rows, and a library release's editor from the
release's stored audio.

**The cover.** The editor shows no text or invitation when the cover is
missing. Clicking the cover or its placeholder opens the *Change cover*
sheet (§3.7). A Found folder's pane opens the picker only when there is
artwork to pick from, and bae writes a pick there at once. There is artwork to
pick from when the candidate is linked to a pressing or an album, whose catalog
covers the picker offers, or its folder has an image or its audio an embedded
picture that the picker offers. Dropping one of a Found folder's images on its pane's
cover makes it the cover, or bae refuses it (§3.7).

**The album.** The album picker shows *Album* and a
pop-up of the album the release files under: an album's line is its title and
its artists, or its title alone for an album that credits no one. The picker
shows *Untitled album* when the selected album has no title and includes any
artist credit. Its items are
that album first, then *New album* while that album is one the library holds
(a new album even where the records name one the library holds), the release's
own album again after a pick, and last *Choose another album…*, which searches
the library's albums 200 ms after the last key. When that read fails, a line in
place of the albums says why, with *Details* for the cause, until the read
answers again. Until the person picks one, the album is the one a
library release is in while the person applied nothing to it, else the
library album the release's records name (§3.7, step 5), else a new album. A pick holds over
a catalog applied after it. A library album the person picked stops being the
pick once someone deletes it.

**Records and Unlink.** The card ends with the release's catalog records, the
applied catalog's first while the release holds one, beside *Pressing unknown*
when the link names an album and no pressing of it, then *Unlink*: Unlink drops
the link and its records and keeps every value. In a Found folder's pane, the
candidate is then linked to nothing (§3.5). In a library release's editor, a
save then writes the release with no records and leaves it in its album unless
the person picked another. A catalog applied after Unlink links the release to
that catalog's records. On Windows and Linux the card's catalog links wrap
whole, with 12 points between two links on a line and 4 points between lines.
On desktops, Discogs' data notice (§2.5, *Discogs' data notice*) is under the
records, under the card's rule, also where the card has no records after
*Unlink*. In a Found folder's pane it shows where the draft's values were read
from a Discogs release or one that took values from Discogs, and opens that
page, else where the chosen cover is a Discogs picture and the release the
draft is linked to has a Discogs record, and opens the record's page; editing
the draft's fields keeps it. In a library release's editor it shows the page
of the values a catalog applied, else the release's own stored page, else by
the cover rule of §2.5 with the release's stored records; applying the files'
tags or clearing the metadata leaves only the cover rule.

**Identify.** *Automatic* identifies the release from its files, and *Search*
opens the typed search (§3.5). Their results replace the release summary
until a pick applies one or *Back* returns to the summary. A pick
applies its release at once, with no confirm step, and the editor shows what it
gave (§3.6). While a library release's editor reads a release from its catalog,
it names the catalog it reads from, as an import's pick does, and says in the
same way while MusicBrainz is busy (§3.5).

**Starting over.** The Metadata menu holds two commands for starting over:
applying the files' tags and clearing the metadata. Each asks before it runs,
and each keeps the CUE sheets' places and files. On macOS, Windows and Linux
the Found folder's pane marks both confirmations as destructive. The library release
editor uses regular confirmations, and *Cancel* can discard the changes
before *Save*. Clearing keeps the release's records. In a library release's
editor, applying the files' tags keeps them too. Both commands keep the
album pick. Applying the files' tags writes
what the release's audio files and CUE sheets say about it, read as §3.6
reads a folder's: a Found folder's pane reads
the folder's files, and a library release's editor reads the release's audio
files on this device and its CUE sheets and lays what they say onto the
release's tracks, and bae refuses it, naming the file, when this device holds
no original of an audio file. Clearing the metadata empties the album's artists
and year, the pressing, and each track's title, artists, listed length, roles
and works. A Found folder's pane puts back the blank draft the scan wrote
(§3.6). A library release's editor also empties the album's title and keeps
the mediums and the tracks' places as the library holds them, and a save then
stays refused until the album has a title and an artist.

**The track table.** The table pairs each track with the audio it plays. Where
the release has several discs or record sides, the table heads each once with
its heading (*Side A*, *Side B* on a record or cassette, *Disc 1* elsewhere, §2.4),
however many runs of rows it holds: the loose files on it, and under the
sheet's caption each CUE sheet's tracks on it, however few (a sheet the
release splits across sides names itself again on the next side). A row shows
the track's place, which the table never edits, its title and artists, which
edit in place as every artist field does (§2.3), and the length its audio
measures. On macOS, Windows and Linux, the track's artist field shows
*Artist* when it has no artists to show.
A track that takes its album's artists shows *Album artist*
when the album names at least one artist. A track whose own artist field loses
its last credit takes its album's artists again.
Where the release's source lists a length more than three seconds
apart, the row follows the measured length with the listed length and flags
that they differ. In a library release's editor, the listed length
is the one the library stores for the track, or the one the catalog applied in
the session lists. A row's source cell names the file the track plays, or, for
a track a CUE sheet carves out of an image, where the track starts in the image
(10:22), since the sheet's caption names the image once; a track's title is in
the title column only. A row names one file: a pregap stored at the tail of the
file before (§2.2) is not named, and every other track names the file its body,
from its INDEX 01 on, plays from. A row's Play button plays the track: in a
Found folder's pane through a second player, which pauses the library's
playback and resumes it when it ends, and in a library release's editor by
playing the release from that track. A double-click on a Found folder's source
cell plays the track too. While the second player holds the audio a
Found row plays, playing or paused, the row is highlighted and its button
stops that player. On macOS, Windows and Linux a sheet over the window then
shows the file's name, *Close*, *Play* or *Pause* and a seek bar. *Close*,
Escape and a click beside the sheet stop that player. An audio file that a broken folder's pane lists shows the
same on its own button. The track table's read reads which audio the second
player holds from `playback_now` (§9.4) and marks that row in a column of its
own, so the app compares nothing, and starting or stopping a preview reruns
only that read. A broken folder's files read marks the file the player holds
in the same way, and a preview reruns that read and neither the folder's head
nor its images. In a Found folder's pane, the table also
counts the tracks nobody has named yet, and the action row states that count
beside Import without blocking it: importing titles each of them after its
file.

**The track table's columns.** On macOS, Windows and Linux, the columns are
*Source*, *Track*, *Title*, *Artist* and *Length*. *Track* and *Length* keep
their widths, and *Source*, *Title* and *Artist* share what is left in the ratio
1.2 : 1 : 1. A column whose share is narrower than its floor (160, 120 and 100
points) keeps the floor, and the others share the rest. A table narrower than
its columns at their floors scrolls sideways.

A CUE sheet's caption holds the place pop-up of which of the release's sides
and discs the sheet is on, each named by its heading, even on a release of one
disc; the sheet's name, which opens it in the viewer; and the *Audio file*
pop-up of which audio file each of the sheet's `FILE` lines plays from, a
submenu for each line where the sheet has several. On a desktop, a screen
reader reads what the place pop-up sets as its description, and reads no
description for the *Audio file* pop-up, whose value names the file. A pop-up
lists, for each line, the file it plays from and each other audio file of the
release it can play from, with the reason beside one it refuses: a codec bae can't carve
tracks out of, or a file a track of the line ends, or its last track starts,
past the end of. The rows show a pick at once, before an import or a save
writes it: a sheet moved onto a side goes after the tracks already there
(§3.6), and after a file pick the caption names the new file, the line's last
track plays to its end, the listed lengths' warnings follow those lengths, and
the *Files* list shows the file the line no longer plays from in the new file's
place. In a Found folder's pane, the place pop-up also offers *Ignored*, and
the Audio file pop-up offers no audio for a line, since the import decides
which tracks the folder holds; a line that plays no audio shows *Choose
audio…* in its place. That pop-up reads a line's files as it opens, or as the
line's submenu opens, and says *Reading…* until they arrive. If the read fails,
the pop-up says *Could not read your library*, with *Details…* for the causes.
A library release's editor also offers *Ignored*, and no audio for a line. For
each line the editor lists the file the line plays from, the one it played from
when the editor opened, and each other audio file of the release that bae can
read on this device, stored or on this device only, that no track plays from.
The editor does not offer a file that is on another device only. In a library
release's editor, a catalog applied after a side pick lays the tracks out at its
own places and clears the picks, so the pop-up then shows the catalog's side or
disc; a pick made after it moves the sheet again, and a file pick stays.
When a save changes a sheet's audio and a track names a sheet the release
lacks, bae fails the save with the missing sheet's identity.

A library release's editor, its table and the place pop-ups of its sheets show
the release's mediums, or an applied catalog's. A disc that moving or ignoring
a sheet leaves with no track keeps its heading with no tracks under it, and the
discs after it keep their numbers, so picking the heading a sheet had puts the
sheet back. A save keeps the disc with no track, which the editor heads the same
way when it opens again.

A library release's save that ignores a sheet, or leaves a line playing no
audio, deletes the tracks the sheet carved there, and bae matches none of them
to a track the save adds. The save adds one track for each audio file that
then has no track, which plays the whole file, is titled after the file's name
without its extension, takes the album's artists, and sits where the sheet's
first track sat, ahead of that track, with the tracks of its side numbered
again from one. A sheet with several `FILE` lines adds a track for each file
that loses all its audio, and none for a file a track that stays still plays.
Before the save, the table shows each track the save adds, which plays
nothing, with a title the person can edit. The person cannot change such a
track's artists before the save makes the track. *Save* sends the form without the
person having accepted losing track data. When a track the save deletes has a
rating, a play in the history or a playlist entry, the save refuses with an
error the app recognizes (`TrackDataWouldBeLost`), writes nothing and reads no
audio, and the editor then shows an alert, *Delete track data?*: "Saving changes the release's track layout, which deletes the current
tracks' ratings, play history and playlist entries." (on Windows and Linux,
"If you save the new track layout, bae will delete the current tracks'
ratings, play history and playlist entries."), with *Cancel* and a
destructive *Save*, which saves again, accepting the loss. A save that deletes
only tracks with none of these shows no alert.

**Images.** Before the tracks, a folder's *Images* section lists the JPEG,
PNG, GIF and WebP images the scan could read. A library release's *Images*
section lists the images bae can show among the release's files, in the
release's file order. A folder or release with no such image has no *Images*
section. On desktops, clicking an image in a Found or imported
folder's pane opens the folder's lightbox at that image, and selecting another
row closes it. The lightbox shows the image the person last
moved to while the folder holds it, otherwise the folder's first image, and its
arrows move to the images before and after it, wrapping around the ends; a lone
image has none. On desktops, the lightbox's strip shows a thumbnail of each image
when it holds more than one, as one group named *Images*, as the folder pane's section is, and VoiceOver reads each thumbnail button by its
image's name, the caption the lightbox shows for it. A desktop's screen
reader reads the lightbox's top row first, then the back arrow, the image or the
message in its place, the forward arrow, the caption and the strip. The folder's lightbox covers
the whole main window, and its caption is the image's file name alone. Clicking an image in the
*Edit release* sheet opens the lightbox at that image,
with the lightbox's arrows (§3.7).

**Files.** A release's *Files* list is one list, the same in all three places:
the files no track plays from, such as a rip log, a track sheet that carves no
tracks, or an audio file no track plays from, in the release's file order.
Audio an import leaves out (§3.6) is no file of the release, so a Found
folder's pane doesn't list it. A
CUE sheet that carves tracks plays, so the list leaves it out. A CUE sheet the
person set to *Ignored* carves none, so it takes its place in the list as its
caption, its place pop-up reading *Ignored*, and the person can place it back
before importing or saving. A CUE sheet all of whose `FILE` lines play no audio
carves none either: it takes its place in the list as its caption, on the side
it was on, and each line offers *Choose audio…*. The list holds
no image bae can show: a JPEG, PNG, GIF or WebP image that bae can read appears
only among the release's images. An image in another format (a BMP or an SVG,
for example), and an image in one of those four formats that bae finds damaged,
stays in the list like any other file no track plays from. *Files* follows
the tracks and shows each file's name and size. The list names the reason
for each damaged file: *Empty file* for a file that holds no bytes, *No audio bae can
read* for one that holds no audio bae can play, and in a library release's
editor, an image the scan found damaged. Every size bae shows, here and
elsewhere, is in decimal units with at most one decimal and none when whole
("3.9 GB", "420 MB", "1 GB", an empty file's "0 B"), the number and the unit in
the person's language. bae rounds half up to tenths of the unit. When the
rounded value reaches 1,000, bae rounds the original byte count in the next
unit, up to TB. For example, 999,949 bytes shows as 999.9 KB and 999,950
bytes shows as 1 MB. A library release's editor shows each file as the role
its import's scan gave it (§2.2) says, and a track sheet reads as the text it
is. A document or a track sheet opens in the viewer when clicked, over whatever
else is open, read from wherever this device can get the file and decoded as a
folder's document is (§3.3). The viewer shows the file's name, *Done* and the
text in a monospace font, which the person can select and copy. *Done* and
Escape close it. The viewer is 750 by 600 points; on Windows and Linux a
smaller window shows it smaller. When the person opens a second document while
bae still reads the first, only the second shows. A document bae can't read
shows no viewer, and bae says "Could not read <file name>: <reason>".

**While it writes.** Cancelling, picking an album and saving are local. Each
disables its controls until it ends. They show no progress except when a save
reads audio files. A save that binds a CUE sheet to
another of the release's audio files first reads that file and every other
file the sheet's lines then play from. During the read, the editor shows
*Reading <file name>…* with progress and disables *Cancel* and *Save*.
The cover, Unlink, the Metadata menu and the album
pop-up stay disabled too, as they do while the editor writes anything.
The album's title, artists and year, the pressing's fields, the track table
and the *Files* list stay disabled during the read as well. On the Mac, the
editor dims the medium count stepper during the read. On the Mac, a field that
turns off while the person types in it puts what they typed into the form, as
a field they leave does, and a save waits for it.

A save goes on after the editor closes.

**A library release's form.** A library release's editor opens with a *form*
that holds the release's values as the library holds them, and the editor
holds its form: bae stores none of the form's changes until a save. Each change
the person makes (a field, a label or barcode row, a choice of what the
pressing is, the album's artists, a track's title or artists) changes the form
as it is made, in the order made, and the editor shows, for the form as it
stands, how each credit in it stands to the library, whether anything changed,
and why the form can't be saved, when it can't. *Save* writes the form;
*Cancel* discards its changes. The draft follows the library while the editor
is open: how each credit stands to the library, the album's title and credits,
and the cover show what the library holds after any write that changes them,
including a write that merges an artist or renames the album, with no edit.
Each part the editor shows is a live query of its own, which the editor sets to
its form, so a write reruns only the reads of what it changes:

- The head returns one row, none once the library holds no such release (the
  editor closes): the cover's version, the summary of the release's audio files
  as the form lays them out (the audio line), the catalogs' records the form
  shows (the form's own once it relinked the release, else the release's, which
  SQL chooses) and whether it shows any.
- The album artists return one row, the form's album artist field: its credits
  in the form's order, each with how it stands to the library; no row when the
  form names no album artist.
- The tracks return the form's tracks in place order, each beside the form row
  that edits it, with its own artists' standing and whether the form's album
  names an artist; no row when the release has no track. The read lays the
  tracks out on the table's sides and runs.
- The files return one row for each file no track plays from, and for each CUE
  sheet none of whose tracks stay, in the release's file order.
- The images return one row for each image bae can show among the release's
  files, in the release's file order. The release's files list and this list
  share one rule with the album page's release detail for which file is an
  image and which file is in the Files list.
- The filed album returns the album a save files the release under.
- The files a save reads first return one row for each audio file the form
  moves a CUE sheet's `FILE` line onto, in name order, which the editor names
  in its *Reading …* line while a save runs.

Whether anything changed, why the form can't be saved, and the media and
Discogs details the pressing's Add menus offer are values of the form alone,
which the form's own methods answer with no read.
Applying a catalog release to the form reads it once, against the release's
stored track lengths and its files, and replaces every value the release holds:
the album fields, the pressing, each track's title, artists, medium, side and
number, the roles and works the catalog credits, the release's records (the
applied one first) and the album those name. None of them is written yet, and
the cover stays the release's own. Saving writes the whole form in one
transaction: the edited fields, and where the person applied values, every one
of them too, each track's listed length among them, so nothing a previous
source credited survives. On the Mac, Windows and Linux, closing the editor
leaves a save running, and one that fails after the editor closed shows why in
an alert. Save writes the form's records and the place the
person picked for each CUE sheet, including *Ignored*. For each sheet the
person leaves on a side or disc, Save writes the picks for its `FILE` lines as
their bindings. For such a sheet, the save writes each track's
format, segments, length, loudness and scrub points from the files the sheet's
lines then play from, as the import reads them (§3.7), and keeps no row of the
file a line played from before. The save also measures the album's loudness
again over all the release's tracks, which coven reads from wherever it has
them. The release lands in the album the album picker names. A library album
the person picked keeps its own title and artists, and a new album the person
picked takes the release's edited title and year and the credits of the album
it left. When someone deletes a library artist the person picked for a credit,
the editor shows that credit by the artist's name as the form holds it, and how
it stands to the library as for a name the person typed, and a save writes that
credit as it writes a typed name. The cover is not part of the form: the editor
writes a cover the person picks at once, and the form keeps what the person
applied and picked. Cancelling discards the form's changes; bae reads no source
again. A release also keeps the address of the Discogs page its values came from
(§2.5), which its data notice opens and bae never fetches. Each command for
starting over changes the form and writes nothing until a save. A release with
nothing applied saves its edited fields alone, its mediums, roles and works as
stored. A save decides each label as an import does (§2.3), and a label the
person left as it was keeps the library label it named.

Every editor holds a form of its own, so the editor sheet and the import
pane open on the same release, or MCP's re-identify while either is open,
never share an edit, an apply or a pick. A save first reads everything it
starts from in one statement: the release as an editor opening then would
read it, the album a save files it under, its CUE sheets' tracks, its stored
audio, its files, whether a track the save deletes has a rating, a play in the
history or a playlist entry, and the person's earlier decisions about its
sheets. If a track names a CUE sheet missing from the release's files, bae
refuses the save and writes nothing. If the save deletes a track with a
rating, a play in the history or a playlist entry, and the person has not
accepted losing that data, bae refuses and writes nothing before reading any
audio. The editor shows its alert (above). A save that MCP's `release_reidentify` or
`release_album_set` makes accepts the loss, since no alert is there to show it.
If the
library no longer holds the release as the form opened on it (another editor
saved it, MCP wrote its fields, or someone renamed an artist it credits),
bae refuses the save and writes nothing, and the editor says the release
changed after it opened; *Cancel* opens it again as it is now. The save then
reads any audio its sheets move to, and its one write first runs the same
statement again and refuses the save the same way when anything it read has
changed, a rating added to a track the save deletes among it. Only the cover, which the editor writes at once, and an upload that
finishes never make a form out of date. That check and the rows are one
write, so nothing lands between them.
After a save, the editor works in a fresh form opened on what it saved. A save
closes the *Edit release* sheet, and when the save moved the release to another
album, bae shows that album. When the person closes the editor, a save or a
change of the cover goes on, and a save that fails afterwards shows why in an
alert, while a *Cancel*, a reset to file metadata, a clear or a catalog release
still being applied stops. On macOS, Windows and Linux, while one of those or a
save runs, the *Change cover* sheet's *Find release…* is off, and with a search
already open *Find release…* moves it to *Search*. When the person, another
device or MCP deletes a release while its editor is open, the editor closes: in
the album detail the release's sheet closes, and in the import pane the folder
returns to Found with its draft (A.5, `import_candidate_edit`).

---
## 4. Files

A library is metadata plus files. The metadata is small and syncs whole. The
files are large, belong partly to the person and partly to bae, and some
devices can't hold them all. This section says which files are whose (§4.1),
how a release reaches other devices (§4.2), how a device keeps them (§4.3), how
a release comes back to one device (§4.4), how files sit in storage (§4.5),
and how files go back out to disk (§4.6). coven stores and moves the files;
its [§17](https://github.com/bae-fm/coven/blob/main/spec/coven.md#17-files)
explains how.

### 4.1 Whose files

Two kinds of file, matching coven's
[two kinds](https://github.com/bae-fm/coven/blob/main/spec/coven.md#171-two-kinds-of-file):

- **Audio: the household's own files.** Every file of a release's folder,
  audio or not, is the person's file at its path. bae and coven record its
  path, size and modification time and never change, move or delete it.
- **Covers, artist images and avatars: bae's own.** bae makes them and hands
  the bytes to coven, which keeps them. An artist image and an avatar are each
  a JPEG of at most 600 pixels. A JPEG that fits, in greyscale or RGB, is
  stored as the source wrote it. Any other picture is decoded, downscaled and
  encoded once as a JPEG, and a CMYK JPEG becomes RGB. A stored JPEG has no
  EXIF, XMP or comment segments, so a phone photo's GPS position and camera
  details never reach another device. A picture keeps its colour profile,
  whatever its format, and a greyscale picture stays greyscale. A JPEG stored as it was written keeps the orientation, the one EXIF field it
  keeps, so it shows the right way up without a re-encode; a re-encoded JPEG
  is turned upright first. A file that does not decode, or whose JPEG headers
  do not parse, is refused. A cover is a choice of one picture
  and keeps two copies of it, below. bae makes them from an image up to 8,192
  pixels on its longer side, a 48-megapixel camera photo included; a 16-bit
  PNG, which takes twice the memory to decode, up to about 5,800 pixels square.

**A cover is a choice of a picture.** A release's cover names the picture it is
made from: one of the release's image files, one of the release's embedded
pictures, or the catalog image the person picked, which the cover
keeps as a picture of its own, with the catalog and the image's address there
that it came from; the address names the image, not its place in the catalog's
gallery, since a catalog can reorder its images. The cover keeps two copies of that picture, made when
the cover is set: a browse copy that fits 768 pixels, which grids and rows
draw, and a large copy that fits 1536, which the desktops' album panel, Android's
full player and Now Playing draw. Each fits its size and is never larger than
the picture. A picture with transparency makes two PNGs, any other two JPEGs,
and the cover's row names the format of both. A copy of a JPEG picture that
already fits the copy's size, is upright and is in greyscale or RGB, and whose
bytes stay under the copy's limit, is the picture's bytes as written, minus the
EXIF, XMP and comment segments, as an artist image is, whichever way the cover
is made: a small JPEG is both copies, and a JPEG that fits only the large copy is made once for the browse
copy. Any other copy is made once, upright and in sRGB. A slot asks core for a
picture at its size in pixels, and says whether it crops the picture to fill
itself or shows the whole picture. Core answers with the copy whose shorter side
covers a slot that crops, or whose longer side covers a slot that shows the whole
picture, and with the large copy when neither copy does. Core chooses among the
copies a catalog serves of an image the same way, up to the image itself. The
apps decode no more than the copy core answers with. The
viewer opens the picture itself, at full quality: the release's image file,
the embedded picture's original, or the cover's original. Every writer of a cover makes the
copies and names the picture: the import, and the *Change cover* sheet of a
library release. A catalog image that the cover keeps is stored once, in the
`cover_originals` namespace, and bae downloads it once, when it makes the
cover; another device fetches it only when its viewer opens the cover.
A cover made from an image file or from an embedded picture keeps no second
copy of the picture.

**A release keeps every picture its audio files embed.** Each distinct picture
in the tags of the audio files of the folder an import read (§3.6, §3.7) is a
row of `release_embedded_pictures`, named by the SHA-256 of its bytes, with the
audio files of the release whose tags hold it in `release_embedded_picture_files`;
audio the import left out has no release file, and no row there: a picture only
such audio holds is kept with no row there, and the picker counts no files for it. The original
is a coven file in the `embedded_pictures` namespace, which a device downloads
only for the viewer, for a picker tile larger than 384 pixels, and for the
*Change cover* save that makes a cover from the picture. The preview fits 384 pixels on its longer side, a JPEG or, for a picture
with transparency, a PNG, and is a coven file in `release_previews`; a picture
that already fits 384 pixels, and fits the preview's limit, has no second file:
its original is its preview. The import writes every picture in the write that
adds the release, from the bytes the scan read from the tags, so it never opens
a tag again, and no other write adds an embedded picture to a release.

**A release's image files have previews.** Every image file of a release (a
scan, a booklet page, artwork; never audio, a log or a CUE sheet) has a preview
that fits 384 pixels, a JPEG or, for a picture with transparency, a PNG. The
device that imports the release makes each preview from the original, from the
copy its candidate kept when a screen asked for one, and writes it in the same
write that adds the release's files. Every device then shows the release's
pictures from the previews, so the originals download only for the viewer: the
viewer's strip of thumbnails, the *Change cover* sheet's tiles for the
release's files, and any other small view of a release's image. 384 pixels
covers the largest of those, the sheet's preview, at most 352 pixels wide. A slot of at most 384
pixels that crops an image file or an embedded picture draws the preview,
although the preview of a wide scan can have a shorter side that does not cover
the slot. A request for an
image file at a larger size is the viewer's, and reads the file. A preview is
about 30 KB. No other write adds an image file to a release, so none has no preview,
and no later pass makes one.

A cover belongs to one release, a kept picture to one artist, an avatar to one
person. A row references its image by the id of a coven file, the record coven
keeps of the bytes
([coven §17.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#172-files-and-references)):
`browse_file`, `large_file` and `original_file` of `covers`, the `file` column
of `release_file_previews` and of `person_images`, `avatar_id` of `profiles`. A coven file never changes its
bytes, so changing a cover stages new files and points the release's cover row
at them in one write; the old files go with their last reference, and coven
deletes their stored bytes once nothing refers to them
([coven §17.10](https://github.com/bae-fm/coven/blob/main/spec/coven.md#1710-deleting-stored-files)).
When two artists merge (§2.3), the survivor keeps the pictures of both, and a
picture of the absorbed artist references the same file: nothing is uploaded
again.

The image references are bound
([coven §17.4](https://github.com/bae-fm/coven/blob/main/spec/coven.md#174-bound-and-trailing-references)),
except a cover's original, which trails the row, since an original can pass a
bound file's limit: the write that points a row at a new image goes out only
once coven has stored the image's file, and another device receives the row and
the stored file in one transaction. So no device but the one that made an image sees a
row naming an image it can't read, unless a schema change that needs every
device updated is made between the write and the end of its upload. The write
then goes out together with the change, and the stored file after them: a
device still on the old app shows neither until it updates, then has the row
while the file is still on the device that made it, and until the file
arrives bae shows the image as unavailable.
The device that made the image shows it at once, read from
coven's own copy. Until the file is stored, that device's later writes wait
behind it too, a rating made right after included, which is why a bound file
must be small: coven refuses a write naming a file over its limit. An artist
image and an avatar are JPEGs at most 600 pixels across, which stay under the
default 1.5 MiB. A cover's browse copy may be 4 MiB and its large copy 16 MiB,
because a PNG with transparency is larger than a JPEG; one over its limit
makes no cover.

When an image changes, every device and every Subsonic client shows the new
one, and an image a device couldn't read shows once its file is stored.

A cover that is not on this device shows once the library's storage connects,
from the first screen on, instead of failing as it does in a library with no
storage. A library opened offline still opens.

### 4.2 Local and uploaded releases

A release is *local*, or *uploaded* so other devices can play it.

Ana imports her CD rip to her laptop only. The release is local: its files are
her own, at their path on her laptop. Its rows sync like any release's, so
Ben's phone shows the album, its tracks and its cover, but can't play it. Ana
moves it to storage. coven uploads each file from where it sits; once every
file is in storage every device can play it. Ana's files stay where they are,
untouched.

**Every file is coven's.** A `release_files` row references its file by the
id of a coven file
([coven §17.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#172-files-and-references)),
from the write that imports it on. A local import stages each file on the
importing device only: coven records the original's path, size and
modification time, and the hashes of the bytes the import read
([coven §17.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#173-staging-a-file)).
Before that write, bae compares the size and modification time coven found
with the ones its scan recorded, and refuses the import if a file changed in
between: the release's rows describe the file the scan read. The paths of the
originals never leave the device. Every device reads every release file through
coven:

- the file is stored: from the cache or storage;
- the file is on this device only: from its original, which coven checks
  still has its recorded size and modification time;
- the file is on another device only: it isn't here. Another device has it,
  keeping it local or still moving it to storage.

A release with any audio file on another device only cannot play here. Every
device shows it, and bae has no setting that hides it. Its album and release
views show the words *Not on this device* in place of *Play*, and name that
device, "On Ana's Mac", in the help tag a desktop shows when the pointer rests on
the words, and in a sheet that the info button beside the words opens on
Android and iOS, which VoiceOver on iOS names *Show where it is*. The sheet is
titled *Not on this device* and says that line, and on iOS it closes with
*Done*. On Android and iOS the page shows no Play, Shuffle, Play next or Add
to queue for such a release, and no pin control; its upload line, when this device uploads some of its files, stays.
The album still opens when this device cannot play its primary release,
and its tile in the library grid shows dimmed, as does its tile on an
artist's page on a Mac, on Windows and on Linux.
VoiceOver on a Mac, TalkBack on Android and screen readers on Windows and
Linux say *Not on this device* for such an album. bae names the device
that alone holds the audio file with the lowest file id among the release's
audio files that another device alone holds. The views show *Play*
again once coven records the file in storage, and name the device's new state
when a member removes the device. A device removed
from the library, or whose person was, reads "On Ana's Mac, a removed device",
and one replaced when it was reset reads "On Ana's Mac, a replaced device":
its files stay on it, and no device can move them to storage any more. Such
a release still offers moving it to storage here, and coven refuses the move,
the app showing coven's reason that another device holds the file; it offers
no pinning, since not every file of it is in storage (§4.3). Playing it fails
with the same line, naming the device that holds the file with the name and
state the device has at that moment.

Whether this device can play a release comes from these records alone; bae
doesn't ask the disk whether
an original is still there. An original gone or changed since import fails
what reads it, when it reads it: playing a track says its original files are
missing or changed, moving the release to storage fails as it reads the
file (one already moving waits or fails as below), and an export fails.

A release is *uploaded* once every one of its files is in storage.
In the apps' words the library's place in storage is *the cloud*: a release
there reads In cloud (Cloud in the Storage manager's Storage column), the
move is Move to cloud, and no screen says "storage"
alone for it. Where sync is set up, the place itself, the folder or S3 storage on
the household's provider that coven's store lives in, is the person's *cloud
home*: the Sync settings section and the setup steps. The Storage manager and a
release's Storage sheet keep "Storage", since they cover the files on this
device too.
Until then it is local, on every device. The rows sync anyway, so every
device knows what the household owns, and a rating or playlist entry pointing
at a local release's track points at a row every device can read
([coven §15.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#153-references-stay-readable)).
Where a file is changes in coven's own record of it, with no change to a row
of bae's (Appendix B).

A release's cover copies are bound (§4.1), so they reach other devices with the
release, local or not: the write that imports the release, or sets its cover,
waits until coven has stored the copies, and other devices receive the
release's rows and its stored copies together. coven uploads covers apart from
the release files, never behind them, and pausing uploads doesn't hold the
copies. A cover's original trails its row, and uploads with the queue.
That upload is bae's own file, not the release's: until its audio moves, the
release reads as local everywhere, and nothing about it reads as uploading.
Waiting files draw no progress bar; a bar appears only while a file's bytes
are moving.

**Moving to storage.** On desktop, *Move to cloud* asks first, in an alert
titled *Move to cloud* with *Move to cloud* and *Cancel*. Moving a selection
of releases to storage records one move of all the files of each release,
each release in its own write, reading none of the files
([coven §17.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#173-staging-a-file)).
The app names each release that can't move by its album's title, with why it
can't, and the rest move. When coven refuses a release's move, the app shows
coven's reason. No row of bae's changes, so no release shows a transition on
the way. coven uploads each file, checking every chunk it
sends against the hashes the import's read recorded, and once the last is
stored one write of coven's switches them all to storage. So other devices
see the release local until its last file lands, and never half uploaded.
Until then coven reads each file from its original, so this device keeps
playing the release while it uploads, and the upload list shows it
uploading. An original that changed since the import fails the move, even
one that kept its size and modification time: the rows describe the file as
imported, and a changed file would give every device audio that doesn't
match them. coven refuses to move a release when one of its files is on
another device only, is in storage already, or is in another move. A move
holds its files until it finishes, and a failed move holds them until the
person cancels it. A release moved to this device again
(§4.4) moves like one imported here. A move never keeps a copy on this
device: once it finishes the files are in storage and unpinned, and the
release is pinned afterwards like any other (§4.3).

If an original goes missing before its upload, the move waits for it, the
release's row in Storage Manager naming the file. If one changed, its upload stops before a
changed byte is sent and the move fails: none of its files switches, and the
release's row and its Storage sheet name the file and offer *Cancel upload*.

**Cancelling an upload** while any of its files is still queued, or after its
move failed, cancels the release's move in one write. Nothing was switched, so
nothing is taken back and no row changes: every file stays on this device
only, and the release plays from its originals again. What already reached storage stays until nothing refers to
it; coven then deletes it
([coven §17.10](https://github.com/bae-fm/coven/blob/main/spec/coven.md#1710-deleting-stored-files)).
Other devices go on showing the release without playing it.

- **An import to storage** (§3.7) stages its files for storage in the same write as
  its rows, each read whole once and compared with the scan as a local
  import's are. Its
  files are one move, as a release moved to storage is: other devices see
  them on the importing device until all are stored, and cancelling its upload
  leaves it a local release on that device.
- **Deleting a release** deletes its files' coven records with its rows, and
  with them coven's records of their originals; the originals stay where they
  are. Deleting an album does this for each of its releases.
- **Uploads queue.** Files go up three at a time by default, a setting from
  one to eight. The queue can be paused, and stays paused across restarts; a
  paused upload keeps its place. The pause holds release files only: a cover,
  artist image or avatar is part of sending a write, and goes on uploading,
  up to the same number at a time, counted apart from the release files.
- **Moving files only on unmetered networks.** While the person has it on,
  coven holds uploads and downloads of release files on a metered network
  ([coven §17.9](https://github.com/bae-fm/coven/blob/main/spec/coven.md#179-uploads)),
  and they go on at the next unmetered one. It is off by default, lasts across
  restarts, and doesn't hold playing a track that isn't pinned, which still
  streams.
- **Transfers on the desktop apps.** Settings on the Mac, Windows and Linux
  lists Transfers after Playback in its sidebar, and its pane holds Pause
  uploads and Pause downloads, then Uploads at once and Downloads at once,
  pop-ups of how many files each moves at a time. Pause downloads has no switch
  before core has said whether downloads are paused; Pause uploads shows its
  switch from the start, since the library opens with that answer.
  Downloads are pins and moves-to-this-device, which share one
  queue so they contend for the same downloads; the pause and the limit cover
  both, and nothing else counts or names one as the other. Either
  pause lasts across restarts. While either holds, Settings says *Paused*
  for Transfers and indicates whether uploads, downloads or both are paused.
  A paused file keeps its place. Changes to the library still sync. Neither pause limits
  speed.
- **Transfers on the phones.** Settings on Android and iOS lists Appearance,
  Library, Playback, Transfers, Storage (§4.7) and About. Each opens its own
  page, in the order of the Mac's settings, and its row says where the page
  stands: the theme, tone and accent ("System · Midnight · Pink"), the
  library's name and sync state, what Playback has on (Appendix C), how many
  pins run at once ("3 pins at once"), how much this phone keeps ("2.1 GB on
  this iPhone") and the version. Transfers opens a page with Pin over Wi-Fi
  only, the setting above, and Pins at once, how many files are pinned at a
  time. When the phone can't read whether Pin over Wi-Fi only is on, its row
  says so in its place. A phone never uploads release files, so the phones
  have no pause.

**The Storage manager** lists every release with its album's title and
credits, its media, its files' count and total size, whether it is uploaded,
whether this device keeps all its files pinned (§4.3), and when it was
added. On desktop, the person chooses between the full library, local releases
and uploaded releases. Text typed in the filter field narrows the list to the
releases whose album library search finds
(§2.3), as each character is typed, and blank text narrows nothing. It shows
the shown list's count and total size, leaving out a total of zero, and says there are no matches when the
text narrows it to none. It sorts by album title (ignoring ASCII
case), artist (§2.3), media (a release stating none last), file count, size,
storage — a failed download first, then uploading, then pinning: files
coming to this device, waiting or downloading in the download queue (§4.3),
then local, pinned, and in cloud only — or when the release was added, either way, ties going by album
title, then when the release was added, then id. On desktop the list is a table
with a column for each of these. The media column shows a dash for a release
that states no media. The person can drag a column to resize or
reorder it, double-click its separator to fit its heading and visible rows,
and hide or show it from the header menu. On Windows and Linux Tab reaches each
column heading, and Space presses it as a click does.
The release column always shows, is at least 280 points wide and takes the
width the other columns leave. A double-click on its separator makes it wider
than that when its heading or visible rows need more, and gives it that width
when they need less. On desktop the release column keeps its width while the
person drags a separator, so that the separator follows the pointer, and takes
the width the others leave once they let go. A drag of its own separator past
that width keeps the width the person gives it.
bae keeps the visible columns, their order and their widths across launches.
The inspector leaves the column widths intact. The person can scroll to reach
columns that do not fit. The date added uses the platform's date format, such
as Oct 4, 2026. When bae on Windows or Linux can't read the device's time zone,
the date added, an upload queue's retry time and the Sync page's answer to
*Retry now* during a provider's cooldown show the internal error's words
instead. On desktop an empty list says *No releases*, and *No matches* while
the filter's text narrows it to none. When a read of
the list fails before it shows anything, the failure shows in its place, with
*Retry* when trying again can help; a later read that fails shows in the
window's error alert, and the rows stay. Until
the reads of a new sort, filter or search succeed, the rows on screen are the
earlier list's, and clicks, arrow keys, Select All and the inspector answer for
them, after one of those reads fails too. A
release reads as pinned, here and in the album and release details, once this
device keeps every one of its files whole, and the views change as each pin
finishes.

**On a phone** the Releases page, under Storage (§4.7), shows the library's
releases as a list the person only reads, with no control that changes where a release's files are: no upload,
move, make local or delete files. Each row shows the release's album title, its
credits and its files' total size, and its state: *Pinned* when this phone
keeps every file whole, *Pinning* while the pin runs, *In cloud* when its files
are in storage and not pinned here, and *On another device* when its files are
on one other device only (a phone never has a release's files as local). A
segmented control filters the list: *All*, *Pinned* (the releases this phone
keeps whole) or *Not pinned* (every other release). Under the control a line
gives the shown list's count and total size, such as "8 releases · 3.1 GB". The line shows for an empty list too, and an empty list says it has no releases under it. The
list sorts by album title and has no text filter and no other sort. Nothing else
of the Storage manager's columns shows. A
phone pins and unpins from the album page (§4.3), and its Pinning screen shows
the pin queue; neither is a control of this list.

At rest, the album page says where a release's files are: on one
device, or in storage, pinned here or not. Only a
file in storage is pinned, so no release reads as both on one device and
pinned.

A release with files waiting to upload shows *Uploading* with its byte
progress in its row and on its album page. Before the upload starts, the
row says *Queued* and the album page says *Queued to upload*. The import
list's Imported row uses the same phase (§3.2). The
Storage manager's inspector shows how many wait, are being sent and are
stored, and how many bytes of its whole size are stored or sent. While coven
sends none of the release's files, the row shows Queued. When a file's
original is missing, the row shows Waiting
instead, and the inspector says *Waiting for a file*, names the file and offers
*Restore source file…*, since only restoring it lets the move go on. Its sheet
says to put the file back where it was imported from, and its *Retry* asks coven
to retry the upload now. Cancel is off while it does. The sheet closing, as it
does once the file no longer waits, leaves the retry running, and a retry that
fails after it closed shows why in an alert. The album page says *Queued to upload* and warns
which file is missing. A pause, the network, a metered connection or a
retry time holds the whole queue. The reason appears once per queue, in
place of its rate in Storage Manager, on the Activity panel's Uploading
line, and on the phones' Pinning screen. bae counts a release's stored
file sizes and, for each file in flight, the share of its encrypted object
it has sent, whether the file goes in parts or as one request. The Storage
Manager shows progress for each file. bae shows how fast each release's
files go, and every file being sent together, a file sent in one request
included; no screen shows one file's rate. A file that only waits has no
rate, and a pause ends every measurement. While its files wait, or a download
holds it, the release offers no storage action but cancelling, which would
race it otherwise. A release offers each action its place allows (upload, pin,
unpin, move to this device), and when coven refuses one, the app shows coven's
reason. Upload alone also waits for storage to be connected, since coven
queues a move with no storage rather than refusing it, and a release whose
move to storage failed offers no Upload until the person cancels that move,
since coven refuses another until then. The Storage Manager's
selection offers an action when every selected release does, and only
cancelling when a selected release is moving or its move failed. The desktop menu waits for the current selection's actions before offering them. When
the selection holds exactly one release the list shows, the inspector shows it
and the Unpin alert names its album's title. The write that moves releases to
storage, unpins them or queues them to move to this device runs on each release
the person picked that still offers the action, and passes over the rest: a
release that someone deleted meanwhile, one that is moving, one whose place no
longer allows the action, and for a move to storage one whose earlier move
failed, and each release once no storage is connected. When the write runs on
no release,
the app says "Nothing changed. This action no longer applies to what you
chose." A release in a download is the download queue's
entry for it (§4.3, §4.4), a pin or a move-to-this-device, ended in the write
that changes its files, so the entry and coven's change commit together and the
release never shows a download its files have finished.

Each row's storage state is the place it sorts by. The Storage column
names the state: *Error*, first, for a failed pin or move to the cloud or
This Mac; *Waiting* for an upload held by a missing original; *Uploading*
while bae sends files, with byte progress; *Pinning* with download
progress; *Moving* with download progress for a move to This Mac (§4.4);
*Queued* for an upload, pin or move that waits its turn; *Local*, *Pinned*
or *Cloud* at rest.
On desktop, the help tag of *Error* shows the failure's line (§9.6), and for a
move to the cloud names the file whose original changed after import, and the
help tag of *Waiting* names the file the upload waits for.
The inspector says the rest for the selected
release: how many files are queued, moving or done, with Cancel; for a failed
pin, *Could not pin*, and for a failed move to This Mac, *Could not move to
This Mac* (*Could not move to This computer* on Windows and Linux), each with
*Details* (§9.6) and *Retry*; for a failed move to the cloud, *Could not move
to the cloud*, naming the file whose original changed since import, with
*Details* and *Cancel upload*; and it marks, in the release's file list, the
file whose original is missing or changed, or whose download failed. No rate
shows beside a row, nor how many entries wait ahead of it or what holds the
queue back: a row's storage is its state and at most the one change on its
way. A move fails when a file's original changed before its upload (coven
keeps the move failed, naming that original, until the person cancels the
move); the release stays on this device only, its row sorts first beside a
failed download, and its Cancel ends the move.

The Storage Manager shows each transfer queue while it holds files waiting
or on the move: uploads, pins
(§4.3), and exports and saves (§4.6), each with how fast it goes, or in its
place what holds the whole queue back (Paused, Waiting for network, Waiting for
Wi-Fi, Retrying at the earliest retry's time, the first that holds), an export
with how far its release has been written, and a control that pauses or
resumes the whole queue. A queue with no rate to show, such as pins while the
queue runs a move to this device, shows none. The upload queue shows Paused while the person paused
it and also while sync isn't running, and its control offers Resume only while
the person paused it. The upload queue shows Retrying at the earliest time
coven gives a file's retry or a provider's cooldown to end. A queue holding
only failed entries shows nothing.

Each of the three queues is its own live query, apart from the list, its count
and its selection, and each returns a row only while its queue holds work, so a
change to one queue reruns only its read. The upload queue read returns what
holds the queue back and whether the person paused it. The download queue read
(pins and moves to this device) and the export and save queue read each return
what holds their queue back, whether the person paused it and the release it
runs. The footer shows a queue exactly while its read returns a row.

On desktop, a release's Storage sheet says where its files are (*Local*,
*Pinned* or *In cloud*), with at most one chip for the change on its way: an
upload, a pin or a move to this computer, waiting or running. A notice names an
original that the upload waits for, and another says that a pin or a move to
this computer failed, with the reason behind *Details*. For a failed move to
the cloud the notice is the Storage Manager's: *Could not move to the cloud*,
naming the file whose original changed since import, with *Details* when coven
kept the error and *Cancel upload*, which ends the move. The sheet says why this computer can't
play the release, offers the storage actions that apply to it, and *Export…*
and *Save as…*, and hides them all while a change is under way, except that a
pin waiting its turn keeps them, with *Cancel pinning* in *Pin*'s place. Under
them a table lists the release's files with their audio, size and kind. The
person sorts the table by *Name*, *Size* or *Kind*, by *Name* at first, and a
second press on a heading reverses it. A release that the library no longer has
says so, and a failed read of the files shows why, with *Retry* when a retry
can help. Closing the sheet leaves a started action running, and its failure
shows in an alert.

### 4.3 Pinning and the cache

An uploaded release can be pinned to stay on a device; otherwise its files are
cached as they play.

Pin shows only for a release whose files are all in storage. coven refuses
to pin a file on one device only, on every device, the one it is on included
([coven §17.8](https://github.com/bae-fm/coven/blob/main/spec/coven.md#178-cache-and-pinning)),
so a local release offers no pin anywhere, and one moving to storage offers
it once its last file is stored.

Ben's phone holds little. When he plays Ana's album, the chunks he plays are
fetched and kept in the cache. Before a flight he pins it: the phone downloads
every file whole and keeps it regardless of the cache's size.

Each kind of file has its own cache budget on each device, so audio never
pushes the covers out:

| Kind | Budget |
|---|---|
| Audio and the folder's other files | 20 GB, as Keep up to sets it (§4.7) |
| Cover browse copies (768 pixels) | 1 GiB |
| Cover large copies (1536 pixels) | 1 GiB |
| Cover originals (catalog images) | 512 MiB |
| Embedded picture originals | 512 MiB |
| Release image previews (384 pixels) | 1 GiB |
| Artist images | 256 MiB |
| Avatars | 64 MiB |

The viewer's tiles and the catalog images found while importing, which this
device makes or downloads and never syncs, have a cache of their own, the
local cache, with a budget for each of the two kinds (§4.7):

| Kind | Budget |
|---|---|
| Picture tiles (the viewer's zoom) | 512 MiB |
| Catalog images (found while importing, on a desktop) | 128 MiB |

A browse copy is about 100 KB, so its 1 GiB holds the copies of 10,000 albums,
twice a library of 5,000. A device downloads a large copy (about 400 KB) only
for a cover it shows large, and an original (about 2 MB) only when its viewer
opens one, or, for an embedded picture, when a picker tile larger than 384
pixels or the *Change cover* save that makes a cover from it reads it. A preview is about 30 KB, so the 1 GiB holds about 35,000 of them,
the previews of 2,300 releases with 15 scans each.

Pinned files don't count toward a budget: a device that pins 20 GiB of audio
still caches the next album it plays from the cloud, up to the budget, and no
pinned file goes.

A file downloads when it is first read: a cover when it is first shown, a
track as it plays. Over budget, the least recently used go first. Covers are
never pinned; an evicted one is fetched again the next time it is shown.
The desktop lightboxes and the Android and iOS galleries name the image while
it loads.

**Zooming a picture.** The desktop lightboxes and the Android and iOS
galleries zoom a release’s cover, image files and embedded pictures using
tiles that core cuts. The desktop lightboxes also zoom catalog and import
pictures. The viewer first shows the picture fitted to the screen,
as a copy, and asks core for its tiles once the person zooms past it, so
opening a picture cuts nothing. Core cuts the picture once into tiles
of 512 pixels at each zoom level, from the picture's own size halving down to
the level that fits one tile, reading the original once, in chunks, never
memory-mapped, and writing each band of tiles as its rows arrive, so a few
rows of the picture are in memory and never all of it. It turns the tiles
upright by the picture's orientation flag and converts their colours to sRGB.
A cut stops between two chunks when no viewer wants the picture any more. The
viewer asks core for the tiles that come on screen, at the level whose pixels
match the screen's at its zoom, shows the coarser level's tile, or the copy,
until each arrives, and stops asking for the tiles that leave the screen. It
keeps each tile on screen in memory once it arrives, and up to 64 MiB of the
tiles that left the screen, which it lets go when the device runs short of
memory. When core cannot give the levels or a
tile, because the picture's file cannot be read or the network is down, the
viewer asks for no more
tiles of that picture and shows the failure as it shows a picture that did
not load, with Retry when core says trying again can help, which loads the
picture and its tiles again; a picture with no bytes shows the same failure
with Retry, and a picture file the device cannot decode shows it with no Retry; a bug in the viewer shows it with no Retry too,
and goes to the bug report.
A double-tap (a double-click on a computer) zooms the picture to 100%, one
picture pixel for each screen pixel, about the point tapped; when 100% is
less than twice the fitted size, it zooms to twice the fitted size. When
core has not yet given the picture's size, the Mac, iOS, Windows and Linux
zoom to twice the fitted size at once and grow the picture to 100% once core
gives it, and Android zooms once core gives it. A double-tap while zoomed
returns the picture to the fitted size. On desktops a double-click on text
in the picture zooms too, and selects no word. Pinching zooms in and out,
and on Windows and Linux so does turning the
wheel with Ctrl held, about the pointer. On the Mac, iOS, Windows and Linux the
zoom stops at twice 100%, or at twice the fitted size when that is more, and
before core gives the picture's size at 8 times the fitted size. Android's pinch
has no upper limit. The picture stays zoomed until the person zooms out or moves to another
picture: it never snaps back. While it is zoomed, the person drags or scrolls
across it.

On the Mac, Windows and Linux, the viewer reads the text of the fitted picture,
and once the picture is zoomed, it reads what is on screen after the last zoom or
pan has rested 300 ms and the tiles on screen have arrived. The person selects
the text by dragging from it and copies it with the copy command; a drag from
elsewhere moves a zoomed picture. The Mac reads with Live Text, and Windows and
Linux read on the device with bae's own recognizer. A picture whose read fails
shows with no text to select. The viewer shows no button for selecting text.

Core keeps the tiles in this device's local cache, for library and import
pictures alike, so reopening a recently zoomed picture shows its tiles at once.
Each picture's tiles are a folder in the library's cache folder, with a row of
kind `tiles` in the device-local table `cached_entry` that holds the folder's
size, the picture's size upright and its tiles' format, and when a viewer last
opened it (Appendix A.12). Every row names a folder that is there.
A folder that no row names, which a crash can leave, bae neither reads nor
counts, and Clear cache removes it. When the sizes of the `tiles` rows add up
to more than 512 MiB, bae deletes the rows of
the pictures opened longest ago, and their folders, until the rest fit; the
picture opened last stays, even when its tiles alone are over 512 MiB. The
tiles never sync.

The download queue holds pins and moves-to-this-device (§4.4) and downloads one release
at a time. Pins download from a queue that can be paused,
cancelled and retried. Pausing stops the download that is running at once
rather than after its file, and its release stays queued in its place; resuming
continues from the bytes the stopped download kept, which coven holds apart
from the cache, and nothing of it was pinned until every file is whole.
On the Mac, a storage action the person chooses runs to its end when the album
page closes and when they choose another action. A pin, a move or an unpin that
bae can't queue or carry out shows why in an alert, after the page has closed
too; a pin or a move that fails once queued stays in its queue with its error.
Cancelling a pin removes what it downloaded, in the write that takes its entry
out of the queue: the release's files leave this device, partial downloads
included. The queue takes no entry while the device has no
usable network, and goes on when it returns; a
platform that cannot tell holds nothing back. What holds the queue back,
Paused or Waiting for network, shows once where the queue shows: in place of
its rate in Storage Manager, on the Activity panel's Pinning
and Moving to This Mac lines and on the phones' Pinning screen, never on a release. A pin that fails stays in the queue with its category
and causes (§9.6), nothing of it pinned, and its row sorts first, reading Error, with Could not pin in the inspector; one that breaks on a bug fails the
same way, reported as one, and the queue goes on to the next. The queue's
Retry queues every failed pin again, each in its place; a release's own Retry
queues only that release's failed pin. The phones' Pinning screen offers Pause
while the queue holds an entry, and Retry while an entry has failed. The phones' Pinning screen offers Pins at once, each count from 1 up to the
limit with the chosen one raised, then a quiet heading that sums
up the queue and what holds it back ("1 pinning · 2 queued to pin · Paused"),
then each entry in the order queued. On iOS, Cancel on a row cancels its pin.
A failed row offers Details, which opens an alert, and Retry, which queues
that release again. An empty queue says "Nothing to pin". Each entry keeps
its release's file count and total size from the write that queued it. If
the library removes the release, its row on the Mac's transfer queues and
the phones' Pinning screen still says *Release no longer in library* and
"4 files · 120 MB". While a release's pin waits, its storage band offers Cancel pinning in Pin's place, which takes the entry out of
the queue and removes what it downloaded. A failed download shows on its
release in Storage Manager, whose *Retry* queues the release's pin again; nothing retries it on its own. A read that fails, as a
track plays, leaves no record: its failure goes to whatever read it. A release
becomes pinned only once every file lands. The
queue is kept on the device across restarts, entries and pause: a release that
wasn't fully pinned stays as it was, and the pin that was downloading
continues from the bytes it kept. coven downloads each file whole first and pins
nothing until then; one write pins every file of the release once the last is whole and takes it out of the queue
([coven §17.8](https://github.com/bae-fm/coven/blob/main/spec/coven.md#178-cache-and-pinning)),
so a failed or cancelled pin leaves no file of it pinned. The release
downloading shows as its bytes the sizes of its files kept whole, of its files
whose download for this pin finished, and, of each file in flight, the share
of the file's size its encrypted object has moved, so the bytes move as a file
arrives and never go back as a file lands; a download that failed, was held or
was dropped counts none of its file. Its rate is what it has moved since it
began over the time since. Unpinning removes the release's files from this device in the same write, with room in the cache or not: the pinned whole copy, any cached chunks and the partial download a pin left go once the write has committed, nothing else is evicted, and playing the release again reads from storage. It also ends any request coven still holds to
keep them here ([coven §17.8](https://github.com/bae-fm/coven/blob/main/spec/coven.md#178-cache-and-pinning)); unpinning a selection is one write for
the releases that still offer Unpin (§4.2).

Unpin asks first while the device's `ask_before_unpinning` setting is on, in
both apps and everywhere Unpin is offered: the desktop apps' Storage sheet
for a release, the desktop Storage Manager's row menu (one alert for the
selection, naming one release by its album title and counting several), the
Android album's ⋮ menu and the iOS album's More. The alert says the files
leave this device now and the release stays in the cloud and plays from there
while online. Unpin in the alert unpins; with "Do not show this again" ticked
it first turns the setting off, and if that write fails nothing unpins and the
error reaches the person. Cancel changes nothing, ticked or not. On iOS the
alert has no box: *Unpin, do not ask again* turns the setting off and then
unpins, as Unpin with the box ticked does. With the setting off, Unpin
unpins at once. The MCP tool's unpin never asks.

Asking to pin several releases queues, in the order asked and in one write,
each that can be: one already waiting or downloading, or pinned, needs
nothing, and the write queues again, in its place, one whose pin failed, as
retrying queues it. bae refuses a release that
someone deleted meanwhile and queues the rest, and the person sees the refusal.
A release whose files are not in the cloud queues too: coven refuses its pin
when the pin runs, and the entry fails with coven's reason. If the write
fails, it queues nothing; the person sees the error and bae reports the failure
as a bug.

### 4.4 Making a release local again

Making an uploaded release local again brings its files into a folder the
person picks, and leaves them on this device only. Only the desktop apps offer it.
The move names the local destination as the import picker does. The action
reads *Move to This Mac…* on macOS and *Move to This computer…* on Windows
and Linux.

Carol wants her box set out of storage. She picks one folder on her drive for
the selection. Cancel closes the folder picker and leaves the queue as it was.
Each release she selects goes in a folder of its own below it, named for the
release's source folder, so two releases that both hold `01.flac` do not
collide; a release with no source folder name fails its entry. One request
queues in the download queue (§4.3), in one write, the releases of the
selection that still offer the move (§4.2). A release whose pin or move is
downloading, or that already waits to move, offers none. A release whose pin
waits or failed keeps its place in the queue: its entry becomes this
move-to-this-device, and the pin ends as *Cancel pinning* ends it. When coven
refuses a release's move as it runs, the entry fails with coven's reason. The
queue makes them local one release at a time, in the order asked, and its
pause, cancel, retry and restarts are the pins': pausing stops the download
that is running at once and its entry stays queued; resuming starts it again
from its start; the queue is kept across restarts, its entries and pause, and
the entry that was running starts again. On macOS the inspector says
*Queued to move to This Mac* or *Could not move to This Mac*. On Windows and
Linux the inspector says *Queued to move to This computer* or *Could not move
to This computer*. The Storage column says *Queued* or *Error*. The queue keeps
a failed move until the person retries or cancels it. A cancel takes the entry out
and stops the download. coven downloads every file to its path below the
folder
([coven §17.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#173-staging-a-file)),
checking its content hash as every download does,
writes it under a temporary name in its final folder, and renames it once it
is whole and synced. While the release downloads, the album page shows
*Moving to This Mac…* on macOS or *Moving to This computer…* on Windows and
Linux, with download progress. The Storage column says *Moving* and shows
download progress. The inspector uses
*This computer* in Windows and Linux file counts for files moving or queued
to move. The inspector shows progress for the release and the file
downloading and updates a few times a second as bytes arrive. Then one
write switches every file to Carol's device only, coven recording each copy as
the file's original there, and takes the release out of the download queue
(§4.3); no synced row of the release changes. Other devices see the files on Carol's device,
drop their pins and cached bytes of them, and can't play the release. The
stored bytes go once nothing names them. A cancel or failure before that write
removes every copy and every folder the call made, a cancel's at the next
write, and leaves the release uploaded. The cover keeps its coven file: it is bae's own, and every device
shows it. If two devices make one release local at once, the later write wins
on both; coven deletes the losing device's copies it left as it wrote them,
with the folders it made for them once empty, and a copy the person changed
meanwhile stays as their own file.

The file names come from the release's rows, which another device may have
written. A name in the release is a label: it may hold any character, since
each device took it from whatever its own drive holds. A name that held bytes
that aren't UTF-8 is stored as its escaped text (§3.1), whose `\x` holds a
backslash, which separates folders on Windows, and Linux takes `:` and `?`,
which Windows and FAT drives refuse. So each copy's path is its names, split at
`/`, and coven writes each name through the rule it uses for its own local
copies, the same on every device
([coven §17.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#173-staging-a-file)):
`\ : ? * " < > |` and `/` within a name become their full-width lookalikes,
control characters their pictures, a last `.` or space its lookalike, a
Windows device name its letters in full width, and a name too long for a drive
is cut before its extension. Every name is then one name inside Carol's folder
on every device, so no row can make a device write outside the folder chosen:
`Caf\xE9.flac` is written as `Caf＼xE9.flac`, and `..` as `.．`. The tables
refuse a name that names no file, an empty one or one holding an empty name
(`a//b`, a leading or trailing `/`), by a CHECK on each column.
Before anything downloads, coven refuses the whole move when a copy's path
already holds something, passes through a symbolic link below the folder, or
is one path with another of the move's once written, or differs from one only
in case or Unicode form (`Why?.flac` and `Why？.flac`), so no copy ever
replaces another or a file already there. The folder's own path must be valid
Unicode.

### 4.5 How files sit in storage

Storage holds encrypted objects under random names. Ana's FLAC files are not a
folder anyone can browse in Dropbox: each is one object, encrypted with a key
of its own that travels only inside the encrypted writes of its coven file's
record, at a path coven fixes when the file is staged
([coven §17.5](https://github.com/bae-fm/coven/blob/main/spec/coven.md#175-how-a-file-is-stored)).
The provider sees no album, artist or file name.

The path is fixed when the file is staged and kept in its coven file's record,
so renaming an album never moves a file. A new cover is a new object with a new id. Two
devices replacing one cover then never write the same object, and a device
applying an older write still finds the bytes that write names.

### 4.6 Export and save

Two ways put a release back on disk, from desktop:

- **Export** copies a release's files byte for byte into a folder named after
  its source folder. The copy is staged and moved into place only once every
  file is written. The folder and each file take their names in the release,
  written as a copy-out writes them (§4.4): `Caf\xE9.flac` exports as
  `Caf＼xE9.flac` on every platform. Each file is created new, so two names
  written as one (`Track?.flac` and `Track？.flac`, or two that differ only in
  case on a drive that holds them as one) fail the export, which leaves
  nothing behind, rather than one file replacing the other.
- **Save** converts: one track, or a whole release, for a car or a phone
  (FLAC to MP3, say); an exact copy is an export. It writes new files in a
  *format* the person keeps in Settings → Save as: a name, a codec, and the
  codec's bit depth or bitrate. A lossless format writes the source's depth
  (16 bits for a lossy source, which has none of its own), or 16 bits for
  players that can't take more; a lossy one writes one of the bitrates its
  encoder writes: MP3's fourteen constant rates from 32 to 320 kbps, AAC's 96,
  128, 160, 192, 256 and 320, Opus's 64, 96, 128, 160, 192 and 256. The
  formats are offered FLAC, WAV and AIFF, then MP3, AAC and Opus. A new
  format is named after its codec, with the first free number
  when that name is taken ("FLAC", "FLAC (2)"), the number in the digits of the
  viewer's language ("FLAC (٢)" in Arabic); names are unique, and two
  formats may write the same thing. The settings add, change and delete one
  format at a time. Choosing the codec, bit depth or bitrate that a format
  already has writes nothing. On the desktops, the edit sheet's codec, bit
  depth and bitrate menus show the person's choice until its write returns, and
  the stored value chosen during that write is written again. On the desktops,
  the bit depth or bitrate menu shows the codec's own value when the codec that
  the sheet shows does not take the chosen one, which can happen after bae
  could not read a change of codec. Each choice changes its own value alone,
  and bae stores the choices in the order the person made them, so a name,
  codec, bit depth or bitrate chosen while another is being written keeps the
  other.
  bae names a new format as it adds it, so two adds in a row never ask for one
  name, and bae refuses a changed format whose name another has. A click on a
  format's row, or *Edit…* in its menu, opens its edit sheet, which closes
  when the format no longer exists, and *Delete…* asks first. While bae writes
  a format chosen there, the sheet's bit depth or bitrate row takes no choice,
  and looks as it does otherwise. A format's name is written on Return, when
  its field loses the focus, when the person chooses a codec and when its
  sheet closes. The change of codec keeps the typed name. bae does not write a
  blank name. On the desktops, the codec changes whatever becomes of the name,
  and a name that bae refuses or cannot store stays in its field. A name whose
  write fails stays in its field, and the next Return, loss of focus or choice
  of a codec sends it again; the alert that reports the failure takes the
  focus without sending it. The edit sheet associates a refused name with the
  name field. On the desktops, closing the sheet ends no write of a name,
  codec, bit depth or bitrate, those that wait for an earlier one included,
  and a refusal that arrives once the sheet has started to close, whether the
  person closed it or another window changed the Settings page, shows in an
  alert. On the desktops a format has one editor: when the person opens
  the sheet of a format whose changes bae is still writing, the sheet shows what
  the person chose, and bae writes their next changes after those. When bae
  refuses the name while the person has the format's sheet open again, its name
  field says so, and no alert shows.
  Save as… offers every format, for a track
  and for a release, starting with the one last used; its Format menu ends in
  Edit formats…, which opens Settings at Save as and keeps the panel open.
  A track's Save as runs to its end when the screen or window that
  offered it closes and when another Save as starts. A release's Save as or an
  export that bae can't queue, and a track's Save as that fails, show why in an
  alert, after that screen has closed too; a queued one that fails stays in its
  queue with its error.
  On Windows and Linux, bae shows the format menu in a *Save as* sheet.
  *Continue…* opens the system dialog to choose where to save. For a track,
  bae suggests a file name with the extension of the format you chose. The
  person names the file in that dialog, and a change of format changes only the
  extension, so the name they typed stays. The sheet stays open behind the
  dialog and while the person edits formats. When the dialog answers a name
  without the chosen format's extension, or the format changed while the dialog
  was open, bae opens the dialog again in the same folder with that name and the
  format's extension, in place of the extension of any format bae saves in, so
  the person confirms the path that bae writes. Cancelling the dialog returns to the sheet, and
  cancelling either one saves no file.
  On the Mac, VoiceOver reads the Format menu as *Format*, then the chosen format.
  The menu follows any change made there, and a format
  added there becomes the choice of every Save as… panel open at that time. A
  panel opened later starts with the format last used. Deleting the format last used makes the
  first format left the last used, in the same write; the only format left
  can't be deleted, and its Delete… is off. The file name field's preview
  ends in the extension of the format Save as… starts with.
  One file name pattern and one folder name pattern serve every format. A
  pattern combines typed text and values, which a field shows as chips among the
  text, on lines that wrap. The person can type between values
  (`Artist - Album`), delete a whole value with Delete after it or Forward
  Delete before it, click it to select it, and drag it to move it. A copied
  value pastes as that value in a field that knows it, and as its name
  elsewhere. A selection of values and text copies as plain text, with each
  value by its name. Other pasted text arrives as plain text on one line. A
  screen reader reads each value by name among the typed text. Each change is
  written as it is made, one write at a time, and the newest pattern waiting to
  be written replaces an older one. Text that an input method still composes is
  not a change until the person accepts it.
  The field shows what the person types while it has the focus, and the stored
  pattern once it has lost the focus and its writes have returned.
  The file name field offers Track №, Title, Artist, Album, Album year,
  Release year, Disc № and Track total in that order. The folder name field
  offers Artist, Album, Album year, Release year, Label and Catalog number
  in that order. Each field omits values its pattern already uses and hides
  Add when no choices remain. The app translates sample names for the track,
  artist, album and label in the preview. The preview shows typed text, numeric
  samples, the sample catalog number and the file extension as supplied.
  If the pattern is empty, starts with `.`, or contains a forbidden character
  (`\ : ? * " < > | /`), the field keeps the pattern as typed and shows the
  error in place of the preview. A value the track or release does not state
  comes out empty and the text around it stays.
  bae refuses a save and gives the reason until the person fixes the pattern. A file's name is its pattern's
  text as typed, spaces and all, with each value filled in and no leading
  `.`, written as a copy-out writes a name (§4.4), so a title
  `Some/Weird:Title` saves as `Some／Weird：Title.flac`; a single track's Save
  as suggests the same name, whatever format it starts in, and choosing
  another format changes only its extension. A release save writes its files into a folder
  named by the folder pattern, written the same way. The album year is the
  year the album first came out; the release year is the year this release
  came out, or the album's year when the release states none.
  A release with several labels or catalog numbers names its folder by every
  one, in the order the release lists them, a repeat (a label on two of its
  catalog-number rows) named once at its first place, joined with ", ": the label value
  of a pattern renders `Harbor Records, Tide Pool`, the catalog number value
  `HR-1042, TP-7`.
  A release save creates each track's file new, like export, so two names a
  drive holds as one (`Track Title` and `track title` on a drive that folds
  case) fail the save rather than one track replacing the other; a single
  track's Save as replaces a file only when the person confirms it.
  A release save converts several tracks at once, and an export copies one
  file at a time.
  Every save writes one file per track. A pregap, stored or generated, goes
  at the end of the track before, and the hidden audio before track 1 stays
  at the start of track 1; a release stored as one image with a CUE sheet is
  split at its track marks. A track that is all of one file, already in a
  lossless format's codec at the depth the format writes (WAV and AIFF count
  at 16 or 24 bits), is copied without re-encoding, its tags, cover and name
  written fresh; a lossy format always encodes.
  Each file's track number counts its medium's tracks in playing order across
  the medium's sides, so side B of a record goes on from side A, and its disc
  number is the track's medium's position, written only for a release of
  several mediums, and its YEAR the pressing's year, else the album's. Three
  settings serve every format, all on to start: embedding the cover in each
  file; a release save adding the cover as `cover.jpg` in its folder; and
  loudness tags, each file's ReplayGain track and album gain and peak from
  the loudness measured at import (§3.7). FLAC and MP3 formats come built in
  (Appendix C).

On desktop, copying selected text supplies plain text to the system
clipboard. In a one-line label, bae shortens a file or folder name in the
middle and a title, name or sentence at the end. Selection and screen
readers can use the full text.

On Windows and Linux, export and release save ask for a destination folder.
bae remembers the accepted folder on this computer for the next export or
release save; when it can't save the folder, it says why, and the output
still goes there. Each queue entry receives the chosen folder. Export names its
own subfolder from the source folder, and release save names its subfolder
from the folder pattern.
bae queues the selected releases one after another and stops at the first
release it can't queue.

Both run from a queue that can be paused and cancelled, kept and emptied as
the pin queue is (§4.3), but running again after a restart; pausing stops the
running export or save at once, leaving no output at the final path, and
resuming runs it again from the beginning; a failed one
stays in it, with its error, until it is cancelled. On macOS, Windows and
Linux, Storage Manager's inspector shows what a release's entry waits to do or
does, *Queued to export*, *Queued to save*, *Exporting* or *Saving* with its
percent, and a failed one says *Export failed* and *Cancel it, then try
again.*, with the category's line and the causes behind *Details* (§9.6) and a
*Cancel this export* button. One
that breaks on a bug fails the same way, reported as one, and the queue goes on
to the next. A save keeps the format and save settings it was
queued with, so editing them changes nothing already queued. Either reads files
from wherever they are: the person's own path, the cache, or storage.


### 4.7 What a device keeps

Settings → Storage shows what this device keeps for the open library, in bytes
on disk. Storage shows a total and a breakdown for that library. Each
category appears only while it holds bytes, except that Library always
appears. The categories appear in this order.

- **Pinned**: releases kept whole to play offline, and the pins on the way to
  being kept (the partial downloads a stopped pin keeps). Pinned releases don't
  count toward the cache (§4.3).
- **Cache**: tracks played from the cloud, covers' copies and originals,
  pictures, the tiles the viewer zoomed pictures from (§4.3), and on a
  desktop the catalog images found while importing. bae downloads them again
  when the person plays or opens them, and cuts the tiles again from the
  picture when the person zooms it.
- **Library**: the library's database, its settings and keys, and the copies
  of files coven keeps until they are stored.
- **From before the reset**: the installation a reset of this device kept
  (§6.4), while one is here. Nothing uses it.

Releases imported as local stay in their folders, and bae does not count them.

On a desktop, bae keeps each catalog image it downloads, or the answer that
an address serves no image, in the same local cache as the tiles (§4.3), as a
file in the library's cache folder, with a row of kind `image` in the
device-local table `cached_entry` that holds the file's size and
when bae last read or wrote it (Appendix A.12). If bae cannot read a cached
answer, it removes the entry before fetching the image again. When bae
replaces a cached answer, it removes the old row before replacing the file.
If bae cannot remove the old row, it keeps the previous cache entry and
uses the answer it downloaded for the current request.
If bae cannot record a downloaded answer, it removes the new file. A file
that no row names, which a crash can leave, bae neither reads nor
counts, and Clear cache removes it. When the sizes of the `image` rows add up
to more than 128 MiB, bae deletes the rows of the files it read
or wrote longest ago, and those files, until the rest fit. A catalog image and a
picture's tiles can have the same name, and each kind's budget evicts only its
own kind.

**Clear cache** removes every unpinned file and chunk in every kind of file the
library keeps, deletes every `cached_entry` row of kind `tiles` and then the
tiles' folder, and on a desktop deletes every row of kind `image` and then the
catalog images' folder. Pinned releases and pins on
the way stay. It asks nothing, and is off while the cache is empty. The
stores are cleared one after the other; a failure of one is reported, what
was cleared stays cleared since it was all cache, and clearing again finishes.

**Keep up to** is how much audio and other release files the cache holds before
the least recently played go: 1, 5, 10, 20 or 50 GB (decimal, as the byte
formatters print them), 20 GB until chosen. It is coven's budget for release
files on this device, in its own table; no choice is stored by bae. Choosing a
lower limit removes the least recently played files down to it in the same
write. A budget no choice names is an error, never shown as the default. A
reset or a restore in place starts it at 20 GB again.

**Delete this data** (on a Mac, Windows or Linux, the Old library row's
*Delete…*) deletes the
installations resets kept on this device, after asking; Storage shows it while
one is here. The library stays as it is.

Storage follows Transfers in Settings on every platform. After the total and breakdown, Cache offers *Clear cache* and *Keep up to*.
Pinned offers *Ask before unpinning* (Appendix C); on Android and iOS it also offers *Releases*, first, which opens the phones' Releases page (§4.2). While this device
holds a copy from before a reset, *From before the reset* offers
*Delete…* for *Old library* on a Mac, Windows or Linux or *Delete this data* on
Android and iOS; on iOS it asks in a confirmation dialog. The apps update the page as
measurements change. Before the first measurement the phones' page shows
nothing under its title, and the pane on a Mac, Windows or Linux shows *Pinned*
alone. A measurement failure shows in place of the
page's measured contents, with Retry when reading again can help: on a Mac,
Windows or Linux above Pinned, and on Android and iOS in place of the whole page, centred on
iOS.

**Edge cases.**

- **Deleting a release or an album** deletes their rows and coven's copies of
  their files. The person's own files are never deleted. A deletion is
  planned against the rows and files it deletes; when they change before its
  write (a release moves, comes or goes, or its files or cover change), the
  deletion is refused and writes nothing, and asking again deletes what now
  stands.
- **A device with no storage** has only local releases; moving to storage
  needs it set up.

---

## 5. People

A household is several people sharing one library. Each wants to rate albums,
keep a history, make playlists, and see who did what, without a server to ask
who is who. This section describes how bae maps people onto coven's members
and circles. coven's
[Part III](https://github.com/bae-fm/coven/blob/main/spec/coven.md#part-iii-people)
explains members, devices, admins, circles and owner tables themselves.

### 5.1 One library, one household

A household shares one library, its files and its metadata. Ana's CD rip,
once uploaded, is everyone's to play.

Each person is a coven member with their own devices. Admins add and remove
people. Each person adds their own devices, and removes their own; an admin can
remove any person's device too (§5.6).

**The library's name.** A library has one name, its coven store's name, and an
admin can rename it. Ana renames Household to Home; every device shows Home
once it syncs the rename. Renaming is an admin entry in coven, so only admins
can do it: the name is the household's, not one person's.

The name lives in the store. A restore code carries no name: it is kept for
years, written down, and a name inside it would go stale with the first
rename. An invite carries the current name, since it expires within 30 days.
The entry coven keeps a restore code in, in iCloud Keychain on Apple devices
and in the phone's Block Store on Android, also saves the name, as one of the
person's devices last saw it, so a new device's list can say which library
each code is for (§5.6). It is only a label there: a rename made
while none of the person's devices had the library open leaves the old name
until one opens it, and the restore finds the library by its id, never its
name. Once a device has loaded the library, it shows the store's name.

On macOS, Windows and Linux, when a later read of the name fails, the screen
keeps the name it shows and shows the failure.

### 5.2 Everyone edits the library

Every member can change the library. There is no play-only role, since coven
checks no permission on library writes, and a rule only the UI enforced would
not hold: any member's device could write around it. The one exception is the
library's rating systems (§5.3), an admin-only table: coven refuses a write to
it by anyone but an admin on every device.

Which edits a platform's UI offers is a separate choice. The mobile apps don't
gain library editing because their devices can write.

### 5.3 Each person's own data

Each person has a circle with only themselves in it, made when their profile is
(§5.4). Private rows live there, household rows in the store. bae makes no
other circles.

Each person's own data:

| Table | One row per | Where |
|---|---|---|
| `ratings` | person and album, or person and track | always household |
| `history` | play | private or household: one setting per person, which can also be off |
| `playlists` | playlist | each one private or household |
| `playlist_entries` | place in a playlist | where its playlist is |

**Ratings.** A rating is one to five stars, given by one person to an album or
to a track. Ana gives *Album Title* four stars; Ben gives it two. They are two
rows, one per person, keyed by the person and the album, so Ana rating it again
from her phone changes her one row. Clearing a rating deletes the row. A
track's rating belongs to one release's track, so the tracks of two copies of a
pressing (§2.7) are rated apart. An album's menu offers *Rate*, whose submenu
(macOS) or sheet (Android) shows the person's own stars for it and a line naming
who rated it: *You* when they did, then each other person who did, with their
stars, by name. A track's stars on the page are the person's own.

**Rating systems.** A library rates albums one way and tracks one way: each
with *Stars*, *Heart* or *None*. The choice belongs to the library, not to a
person or a device: one row of the `rating_systems` table in the store, which
every device reads to draw ratings, and which only an admin can change. coven
refuses a member's write to it on every device (an admin-only table). bae
writes the row as it creates the library, with *Stars* for albums and for
tracks (§5.4), so every device that has the library has the row. Each
person's rating stays one to five stars or none, whatever the system. With
*Heart*, an album or track the person rated three stars or more shows a heart;
turning the heart on stores five stars, and turning it off clears the rating.
Ana rated *Album Title* one star; with *Heart* it shows no heart, and her one
star stays. From its menu she hearts it, which stores five stars, then unhearts
it, which clears it: with *Stars* again it is unrated. Changing the system writes no
rating, so a rating nobody touched shows as it was when the system changes
back. *None* hides ratings and keeps them. Sorting by rating under *Heart*
puts the hearted first and orders nothing by the stars it hides.
A read's SQL applies the system: the library's rating system for tracks is an
input to the SQL of each row that shows a track, and the row outputs the rating
it shows (its stars or none under *Stars*, whether it has a heart under
*Heart*, nothing under *None*), so no Rust or app code works the shown rating
out from the stars. A view that needs the system itself, such as to draw an
empty rating control the person can set, reads what that control shows.

**Library languages.** A library has several languages, set by an admin and
visible to everyone, as the rating systems are. A new library has English. An
admin's change replaces the whole list in the order they give, never leaves
it empty, and names no language twice. bae keeps every text field of a
person, their bio and links, in each of them, so a page reads offline in each
language. A language an admin removes keeps its text, which shows again when
an admin adds the language back. A person's page shows the bio and links of the
device's language when it is a library language: the library language with the
same tag, else the first one with the same primary subtag (`en` for a device
set to `en-US`). A device set to another language shows the bio and links of the library's
first language, and bae fetches nothing when the page opens. bae fills each
library language of a person when they join the library (§2.3, "A person's
data"); to read another language, an admin adds it to the library, and bae
fills it for every person.
The editor shows one library language at a time, the first when it opens, and
shows the first again if an admin removes the language it shows. A person with no text in the language
the page shows has no bio and no links.

On a desktop an album's options menu, beside Play, offers *Shuffle*, *Play next*
and *Add to queue*, then *Rate*, then the release's own items, and last
*Delete release* and *Delete album…*. When anybody rated the album, the
*Rate* submenu starts with a disabled item that names who did. The submenu
offers five stars down to one with the person's own marked as selected,
then *Clear rating*.
A click rates the album with that many stars. A rated album shows its
read-only rating as a number and one star, "4 ★". An unrated album shows
no rating.

On Windows and Linux, screen readers announce the five-star view as one
rating and say *Not rated* for an empty scale. They announce the number and
star as one rating and a filled heart as *Hearted*.

On macOS, Windows and Linux a track's row shows the person's stars for it. Its
*Rate* submenu
offers five stars down to one, marks the person's own as selected, and ends
with *Clear rating*.

On Android the album's options menu offers *Rate*, which opens a sheet titled
*Rate*. When anybody rated the album, it lists who did (*You*, then each
other person who did, with their stars). The sheet offers five stars down to
one, with the person's own marked as selected, then *Clear rating*. A tap rates the album with that many stars.
For a rated album, the page shows a read-only rating as its number and one
star. An unrated album shows no rating.

Under *Heart*, the album's menu offers *Add heart* or *Remove heart* in place
of *Rate*, with no submenu or sheet. A disabled item before that command
names who hearted the album, *You* first, then each other person by name,
with no stars: "You · Ana hearted it". A hearted album shows a read-only
heart. A desktop's album page shows the heart a person just chose until its
write returns. On macOS a track shows a heart in place of its stars when the
person rated it three stars or more, and nothing otherwise. On the Mac,
VoiceOver reads a shown heart as an image named *Hearted*. Its menu
offers *Add heart* or *Remove heart* in place of *Rate*.

Under *None*, the album and track menus omit *Rate*, and the pages show no
album or track ratings.

Ben keeps his history private. Carol's devices never see what he played. He
makes a playlist for a party and shares it: it moves from his circle to the
store, with its entries, and everyone sees it. A move between the store and a
circle is an ordinary write in coven
([§15.4](https://github.com/bae-fm/coven/blob/main/spec/coven.md#154-moving-rows)).

**History.** Ben plays track 3 of Ana's album for two minutes: one `history`
row records Ben, the track, when the play started, and how much of it he
heard; the track names its release. He skips track 4 after ten seconds:
nothing is recorded. A play counts once 30 seconds of the track, or half of
it, whichever comes first, has played; a 40-second interlude counts after 20. A skip isn't a listen.

How much he heard counts only audio that played: not pauses, not waiting for
the network, not what a seek jumped over. The row is written when the play
counts and updated as he keeps listening. Its start time is the playing
device's clock when the play began, stored as UTC. The row also stores the
day the play was played on: the date the playing device's calendar showed
where it was when the play began, in the time zone the device's app told core
when it opened the library. A play that begins before the app told core a zone,
or after it gave one that is no offset, is a bug that bae reports, and it
records no row. History groups plays by that stored day,
so a play stays under the day it was played on wherever it is read.
GPUI and the Android app show each play's time in the viewer's time zone, and an
open History in the Android app shows its times in the new zone when the viewer's
time zone changes. Each app labels the recorded day *Today* or *Yesterday* when
the date matches the viewer's calendar day or the preceding day. Older headings
show the weekday and date. In each app an open History words its headings again
as the viewer's calendar day changes, and after the device wakes on a later day.
GPUI reads the device's time zone before opening its playback reads and
refreshes the zone when the app becomes active or the device wakes. Playback
continues if the device's time zone lookup fails, and History then shows no
times and words each day heading as its date.
When a person changes the History filter, the Mac app and GPUI keep showing the
previous plays and filter menu until the new rows and count arrive, and a second
choice made before then replaces the first, whose plays never show. Both read
the plays near the ones on screen. A play that arrives while the person has
scrolled past the newest day's heading leaves the plays on screen in their place;
with that heading on screen, the new play shows under it. History opens at the
newest play each time. The iPhone's History also leaves the plays on screen in
their place as a play arrives above them, and shows another choice of whose
plays from its newest one. When the read fails before any plays show, or the read for a newly
chosen filter fails, the Mac app and GPUI say *Could not read your library* in
their place, with *Details* for the causes and *Retry* when the same read can
get past the failure.

bae records plays and syncs them by their audience. Plays show in *History* and
nowhere else: no page in Settings lists them. *History*, from the person's
menu, lists the plays this device holds together, newest first, each with when
it was played and whose it is, under the day they were played, and shows
everyone's plays or one person's. On macOS, Windows and Linux, History is a
tab in the pane that also shows Queue and Playlists; on Android and iOS it is a
screen of its own, with Back. Every app shows the selected filter,
*Everyone* or the person's name. On iOS, a long filter name ends in an ellipsis
when it would take space from the back button. The menu lists *Everyone* first,
then this device's person and the other people by name. Each play shows its time,
cover, track title, credit line, album, length and listener, as the track row
of §5.3 draws it. Core gives each play its track as every list that shows
tracks does (§9.7), beside the play's id, start, day, whether it opens its day,
and whose it is. With no plays to show, History
says *No plays yet*, or *No plays from* and the person's name if the filter
names one person. The filter remains available when there are no plays. On macOS, Windows and Linux, the first day's heading ends with the selected filter, and a click on it opens the choice; with no plays, the choice stands under the line that says so. Choosing a person's name shows only that person's plays.

If the selected person leaves the household, the menu still lists them, marked,
while History shows their plays.

Each play is its own row, with a fresh id, so a play count is the number of
rows, never a cell holding a number.

**Changing the history setting** applies to new plays only. The setting is *Off*,
*Only me* (private) or *Everyone* (household). A play takes its audience from
the setting when it begins, and keeps it. With *Off*, a play that begins records
nothing, here or on any device; plays recorded before keep who could see them. Ben switches his history
to household on Friday; what he played before Friday stays in his circle.
Moving old plays would publish what he played in private, and switching back
couldn't take from the household what its devices have already read. A new
profile starts private. A play is recorded only as the person it began as:
once this device is a different person, saving it is refused.

**Writes on a removed device.** A device's person has their profile from the
moment the device registers (§5.4), and before that the device holds none of
the library's rows, so it has nothing to play or rate. A device removed from
the library keeps its copy and keeps writing to it, plays and ratings
included: each is a row under its person's profile, as on any device, and the
album's Rate menu there still shows the person's own ratings as *You*. The rows
stay on that device, which no longer syncs. When an admin removes the person,
each of their own devices keeps their circle and every row in it, and keeps
recording their plays the same way, the private ones under *Only me* included
([coven §14.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#141-the-cut-off)).

**Playlists.** A playlist belongs to the person who made it, and is private or
household, each playlist on its own. Its entries are rows keyed by the playlist
and a *position id*, a fresh id per entry, so the same track can sit in a
playlist twice. Each entry also has a position key that orders it: a short
text that sorts byte by byte, with another key between any two that differ
(David Greenspan's fractional indexing). A move or an insert gives each entry
that it moves or adds a key between its new neighbours' keys, and writes no
other entry, however long the playlist is. Entries with equal keys order by
position id, and putting an entry between two of them also gives new keys to
the ones after it that have that key.
Playlists list by name, and profiles list by name too. A name a person gives
a library, a profile, a playlist or another name of an artist is kept
without its leading and trailing spaces, and a blank one is refused; the
button that makes or saves the name, *Create*, or *Done* on an iOS sheet,
stays off while the typed name is blank. A playlist made from a track holds that track from its first write, and
one made with a track the library lacks is not made. A playlist plays as a list
of its tracks in its order (§7.1), from the entry picked, from the first, or
shuffled; one with no entries plays nothing, and a picked entry the playlist
no longer holds plays nothing, shuffled or not. On macOS, Windows and Linux a
playlist's page has Play, and Shuffle in its ⋯ menu.
On Android and iOS the playlist page's head is stacked and centred as the album
page's is: the picture, then the name, the owner and the facts, with Play across
the page under them.

The Playlists list shows every playlist the person can see, by name: their
own and the household ones others made, never another person's private ones
(those are not on this device). Each shows its picture, name, track count
and who sees it. The picture uses the covers of the first four different
releases its entries are on. A playlist on fewer than four releases uses
its first entry's cover. A playlist with no entries has no cover. The Windows
and Linux apps draw four covers in two rows of two, with each cell exactly
half the picture's side. A missing cover uses the plain tile in its place. A
playlist's page shows its owner, count, length and who sees it (on macOS,
Windows and Linux, only on the person's own playlist), then its tracks in order,
each with its credit line (§2.3), release cover and album. Core gives each
entry its track as every list that shows tracks does (§9.7), beside the entry's position id, number and whether it moves up or down.
On Android and iOS one track row draws every track list: an album's
tracks, a playlist's, the queue's, History's, search's and a work's recordings.
Each row but the album page's shows the release cover, the title, the credit
line and the album, and the length. The rows have no More button: a long press
opens the track's menu, and on Android TalkBack offers the menu's actions on the row. Android and iOS join
the credit line and the album with a comma. The
album page shows the track number in place of the cover and the album. History's
row leads with the time it played and shows who played it before the length.
History's rows and the queue's upcoming rows mark no current track; every other
list draws the current track's title in the accent (§9.7). A tap plays from the
track on the album page, a playlist and the queue, and opens the track's album
at the track in search, History, a work's recordings and a composer's track
credits: the album page shows the release that
holds the track and scrolls to the track's row, or opens at its top when the
album no longer holds the track. The menu offers
*Play*, *Play next*, *Add to queue*, *Add to playlist…* and *Credits*, then
*Go to album* on every list but the album page. A playlist the person owns adds
*Remove from playlist* and the queue adds *Remove from queue* (not on the
playing track), each under a line, which iOS draws in red. While the menu is
open, the pressed row shows a highlight behind it, and on iOS the rest of the
screen dims; the row's contents don't move. On Android the menu opens below
the row, or above it when there's room above and the menu won't fit below.
In the queue and on the owner's playlist, moving the finger while it still
holds the row closes the menu and moves the row. Queue rows have no drag
handle, and a swipe removes nothing:
*Remove from queue* removes a track. The full player's More offers
the same menu without *Play* and *Remove*, and is absent while the playing track
is removed from the library. On iOS the full player shows More beside its title
and artist.
On macOS, Windows and Linux one track row draws every track list too: an
album's tracks, a playlist's, the queue's, History's, search's, a work's recordings and a composer's
track credits. Each row
but the album page's shows the release cover, the title, the credit line and the
album joined by a comma, the length and the person's rating of the track under
the library's system. The album page shows the track number in place of the
cover and the album. A playlist's row shows its number, and History's row the
time the play started, left of the cover. History's row also shows who played
the track, before the length. Every list but History and the queue's upcoming
rows shows the current track's title in the accent (§9.7). On macOS the row's
context menu offers *Play*, *Play next* and *Add to queue*; then *Rate* (or *Add
heart* or *Remove heart*), *Add to playlist*, *Credits* and *Save as…*; then *Go to album* on every list but the album page. A
playlist the person owns adds *Remove from playlist* and the queue adds *Remove
from queue*, each under a line. The now-playing bar and the queue's now-playing
card offer the same menu as a context menu without *Play* and *Remove*. That
menu acts on the playing track alone, whatever rows are picked, and neither
offers it while the playing track is removed from the library. A double-click
plays within its list: the release from the track on the album page, the
playlist from the entry, a skip to the entry in the queue. In History, a work's
recordings and a composer's track credits a double-click opens the track's album
at the track, as a click on a search result does. In History, search, a work's
recordings and a composer's track credits the menu's *Play* plays the track's
release from the track.
Track lists on Windows and Linux offer the same menu as on macOS, on a right
click, the Menu key and Shift+F10, with the same double-click. The playing
track's menu there is also without *Play* and *Remove*, and acts on that track
alone.
On macOS, Windows and Linux each track also shows its playlist number,
starting at 1. The numbers stay hidden while a move's write runs. The Add to playlist menu
offers only the person's own playlists. A person can make a playlist
once they have a profile.

The playlist screens read one live query for each thing they show, and no
query returns what another shows. The Playlists list's query returns every
playlist this device holds, by name in the device's language then id, each
with its picture, name, track count and who sees it, and whether the person
made it, which decides on macOS, Windows and Linux whether they can drop tracks
on it. The Add to playlist menu's query returns only the person's own playlists,
in the same order. Both lists run again when the device's language changes. For
each list, a separate query returns whether the list is empty, and core sends
its answer again only when that changes. The can-create query returns whether
the person has a profile, and each screen
with a *New playlist…* control reads it. A playlist page's head query returns
the playlist's picture, name, owner, track count, length, whether it is empty
and, on the person's own playlist, who sees it, or nothing once the library
holds no such playlist; macOS, Windows, Linux and iOS show the length. The
page's entries query returns one row for each entry in the playlist's order, with the track rating the person sees under the library's
rating setting. It returns nothing once the library holds no such playlist,
and an empty list for a playlist with no entries. Renaming a playlist reruns only the head query. Rating a
track reruns only the entries query.

A playlist is made with a name and who sees it, *Only me* or *Everyone*,
starting on *Only me*; a blank name cannot be made, by the rule that refuses a
blank library or profile name. On macOS, Windows and Linux the Playlists pane
shows each playlist's picture, name, track count and who sees it. Its *New playlist…*
control opens the sheet for a new one, and is off while the person has no
profile. The sheet asks for *Name* and *Who sees
it*, and VoiceOver reads each control by its label. A screen reader reads each
playlist in the pane as one button, by its name, track count and who sees it.
Choosing or creating a playlist opens
its page inside the pane and leaves the library view open. While a playlist
is open, *Back to Playlists* replaces *New playlist…* and returns to the list.
The page shows the playlist's picture and name, its owner, its count and
length, Play, the options menu, then its tracks. The menu offers *Shuffle* to
everyone, then *Edit playlist…* and *Delete playlist…* to the owner. *Delete
playlist…* asks first, and says that bae deletes the playlist from every device
and keeps its tracks in the library. On macOS, Windows and Linux a pane with no
playlist shows *No playlists*, or *Playlists appear once you have a profile.* to
a person without a profile. A failed read of the list or of a page's
tracks shows *Could not read your library*, with its causes, where the rows
would be. A failed read of the page's head shows the same in the head's place,
and the page shows no track. On macOS, Windows and Linux the rows read before
the failure go, and they come back when the failed read answers again. On
Windows and Linux the message offers *Retry*, which reads again, where reading
again can help. On the person's own playlist the page shows who sees it,
*Only me* or *Everyone*, and screen readers read that choice. A playlist
someone else shared says nothing about sharing. The pane's tabs stay
switchable while a playlist is open. The Playlists tab shows the open
playlist again after the person changes tabs or closes and reopens the pane.
The person can also return by choosing *Playlists* from their menu.
Deleting the open playlist returns the pane to the list.
Dragging tracks or an album onto one of the person's own playlists in the pane
adds them to its end; another person's playlist takes no drop. Dragging
tracks or an album from the window onto the tracks of the person's own open
playlist adds them just before or after the track where the person drops them,
or at the start of an empty playlist. bae indicates the destination during the
drag and keeps it visible until the write returns. When the open playlist stops
being the person's own during the drag, bae stops indicating a destination and
adds nothing. bae adds the tracks in one write in the order the source list
shows them. A release supplies its track order, and the album grid supplies its
album and release order (§2.1). If the library lacks any track or the playlist
no longer holds the track that defines the destination, bae adds none and says
why.
A drag, or an add from the album grid, that names no track the library holds,
such as albums deleted since the drag began, adds nothing to Up Next or a
playlist and says why.
On a Mac, when the text of a drag does not load, after a drop on a playlist, its
tracks, the empty queue, the Queue button or an import folder's cover, bae says
*Could not read dropped item*, with why in the details, and writes nothing.
On Android and iOS the Playlists screen, opened from the person's menu, lists
the playlists and then *New playlist*, or shows *No playlists yet* and then
*New playlist* when there are none. The button opens a dialog, on iOS a sheet,
for the name and who sees it. Creating a playlist opens it. On iOS, the app
closes the sheet before it opens the new playlist's page. A person without a
profile sees *Playlists appear once you have a profile.* and no button. The playlist page
shows its picture, owner, count and, for the person's own playlists, who
sees it, then Play. Its menu, *Playlist options* to screen readers, offers
*Shuffle* to everyone, then *Edit playlist…* and *Delete playlist…* to the
owner. The page shows its tracks in order with their credit lines and albums.
Tapping a track plays from it. If the playlist is deleted elsewhere while it
is open, the page says it is no longer in the library. The iOS playlist page
does the same, with its back button named *Playlists* when Playlists opened
it. On an Android or iOS album or playlist page, the screen reader offers each
track menu's actions on the track's row, since the row has no More button.
bae opens the New playlist and Edit playlist dialogs with the keyboard closed.
The person taps *Name* to open the keyboard. On iOS they are sheets with
*Cancel* and *Done*, as iOS sheets name their action, and both stay off while
the write runs; a failure keeps the sheet open with its error. Closing the sheet
another way leaves the write running, and one that fails after the sheet closed
shows why in an alert.
On iOS, *Done* closes the keyboard when saving begins.
If saving fails, the sheet returns focus to *Name* if it had focus before.
The app disables the New playlist form and keeps its sheet open while it saves.

On macOS, Windows and Linux, *New playlist…* and *Edit playlist…* open a sheet
over the window with *Name*, *Who sees it*, *Cancel* and *Create* or *Save*.
*New playlist* starts with no name and *Only me*, and *Edit playlist* with what
the playlist has, its name selected. *Create* and *Save* stay off while the name
is blank.
Creating a playlist opens its page in the side pane, and a failed create or
save keeps the sheet open with its error. *Cancel* and Escape close the sheet,
and a playlist that the running write then makes does not open. On Windows and Linux,
*Create* and *Save* also stay off while the write runs, and a write that fails
after the sheet closed shows why in an alert.

On macOS, Windows and Linux a track's menu offers *Add to playlist* when the
person can make playlists: a submenu of their own playlists by name, which adds the track to the
end of the one chosen, then *New playlist…*, which opens the sheet holding the
track. When a read of the playlists, or of whether the person can make one, fails
before it has answered, the submenu shows *Could not read your library* and
*Details…*, which shows the causes in the window's alert, unless the person is
known to make no playlists. A read that fails after it answered keeps its last
answer in the menu.

A playlist's owner changes it from its page; no one else sees these controls.
The page's options menu offers the owner *Edit playlist…*, which changes
its name and who sees it, and
*Delete playlist…*, which asks first ("bae will delete this playlist from every
device. Its tracks stay in the library.") and then deletes it on every device.
A delete that succeeds closes the playlist's page, and on iOS also the screens
that the person opened over it meanwhile. On desktops the page keeps showing
the playlist until the delete ends. On desktops, a playlist deleted on another
device returns the pane to the list. It does so without first showing the page
empty. On desktops its editor and its *Delete playlist…* question close too,
and an edit that fails after that shows in an alert. On iOS, a delete that fails
leaves the page open with the error and Retry under the bar, where they stay in
view however far the list has scrolled.
On Android and iOS the page keeps showing what it showed while the delete runs,
and a delete that fails leaves the page showing what the library has then.
Saving an edit writes the name and who sees it in one write, so a failure changes
neither and leaves the dialog open with its error. A track's menu on a playlist's page is the track menu
(§9.7), with *Remove from playlist* added for the owner; *Play* plays the playlist
from the entry. The
owner reorders entries by dragging a row. The app indicates where the
entry will go. Letting go moves it to the chosen place before or after
another entry. On Android and iOS a screen reader also offers *Move up* and *Move down* on each of the
owner's rows, each a move of one place, except *Move up* on the first entry and
*Move down* on the last. The row stays where the person let it go until the write returns; then the
page draws the entries as stored, so a write that fails
puts the row back. On macOS, Windows and Linux an entry dropped on its own row,
just after the entry before it or just before the entry after it marks no place
and writes nothing. On macOS, Windows and Linux, when the playlist stops being
the person's own while they drag an entry, the drag ends at once: bae takes
away the dragged copy and the destination it indicated, shows the row in its
place again and writes nothing. When another device deletes the playlist during
that drag, or a read of its head or of its entries fails, the drag also ends at
once: bae takes away the dragged copy and writes nothing. On Windows and Linux, until the write
of a move or of dropped tracks returns, the page takes no other drop, drag of an
entry or removal. On iOS, bae accepts another move after the current move finishes.

On iOS, an album's page or a work's page whose read fails after it showed the
page shows the failure in the page's place, with **Retry** when another read
can help. An album's page comes back when the failed read answers again.

On Android and iOS a track's menu, on an album's page and on a playlist's,
offers *Add to playlist…* unless the can-create query says the person can make no
playlists: a sheet of their own playlists under *New playlist…*, which adds the
track to the end of the one chosen or makes a new one holding it. The sheet
shows a spinner while the Add to playlist menu's query reads the playlists, and
why with Retry when the read fails, so the menu offers the item while the
can-create query reads and after it fails.

Ben adds a track to his party playlist, which holds seven entries: the new
entry takes a key after the seventh's, and the page numbers it 8. He drags it
to the top: the move names the entry and the entry it now sits just before,
and bae gives it a key before that entry's in one write, which changes no other
entry. A move up from the first entry or down from the last leaves the order as
it was, and a move that names an entry the playlist no longer holds fails, and
the app says that a track the change needs is no longer in the playlist. A
change to a playlist that was deleted fails too, and the app says that the
playlist no longer exists (G.1).

### 5.4 Profiles

coven owns identity: members, roles and devices. bae keeps a synced `profiles`
table, in the store, holding each person's name, avatar, private circle and
history setting.

- **A person is keyed by their coven `MemberId`**, which is stable: replacing
  keys, or re-inviting someone who lost every device, keeps the same id
  ([coven §13.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#133-losing-everything)).
- **Ratings, history and playlists point at the person**, not the member.
- **The joining person has a `profiles` row from the moment they join**, under
  the name they typed, which their join request carries with the private
  circle it asks for (named `bae-person:` and the member's id, which the
  invite fixes). Coven admits the person, their device and their circle in
  one step, and bae registers a joining write with coven: as a local write, in
  the transaction that first applies a device's registration, it inserts the
  person's row (that name, private history, that circle as `private_circle`)
  when the member has none
  ([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)).
  The registration of any of the person's devices runs it (a join, a
  restore, a pairing, a reset, or a snapshot that covers it) on every device
  of theirs, once each, and a failing write fails the registration. So a join
  that finishes in one go, one whose first load failed and one bae quit
  during all give the person their profile as their device registers, with
  no later step to wait for. They can rename themselves later. Someone
  re-invited after losing every device, or restoring, keeps their row, since
  their `MemberId` is the same: that admission carries no name, and the write
  only points the row's `private_circle` at the circle the admission made
  when it names another, the old circle's key being lost with the old keys.
- **The person who made the library** is its first member and admin from the
  moment it exists, with this device registered, though it has no cloud home
  yet. **Create new library…** on a Mac asks their name first. coven records
  that name and their private circle, which bae names `bae-person:` and the
  member id coven makes for them, as their join facts in the library's first
  slot, as an admission records a joiner's, and makes the circle with them as
  its only member
  ([coven §10.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#103-creating-a-store)).
  The joining write above runs as that slot applies on this device and
  inserts their `profiles` row (that name, private history, that circle), so a
  library never exists without its creator's profile, offline and before any
  storage. Each later device of theirs runs the same write at its own
  registration and finds the row, so a device restored before this one ever
  uploaded still gets the profile. Then, before the library is visible, bae's
  first write in it inserts the library's `rating_systems` row and its first
  `library_languages` row, English (§5.3), with the creator as its author: an admin, as coven's admin-only table needs.
- **A removed person invited again is a new member.** coven gives them a fresh
  `MemberId`, and they start with an empty new profile. Their old `profiles`
  row, ratings and household playlists stay under the old identity, read-only:
  they are owner rows (§5.5), and the old identity has no device left to
  change them.
- **An avatar is a file on the `profiles` row**, bae's own: the app hands bae
  the image the person picked, and bae stores it the way it stores a cover
  or an artist image (§4.1). Other devices download it when it is first
  shown.
- **The people list shows everyone in the library**, each with their profile
  once it reaches this device, sorted by the profile's name in the device's
  language. The people with no profile yet come after them, in the order their
  member ids were made: when the founder created the library, or when an
  inviter created the invite. A removed person's row stays, read-only, and the
  list does not show them. Each person's row shows their picture or initials,
  their role and how many devices they have, as in *Member · 1 device*. For
  a person with no profile yet, the row says they have no name yet. Invites
  have their own rows (**Open invites**, §5.6).

### 5.5 "Ana rated this"

Rows credited to a person are in owner tables: `ratings`, `history`,
`playlists`, `playlist_entries`, and the person's `profiles` row. Only their
author's devices
can change them
([coven §9.6](https://github.com/bae-fm/coven/blob/main/spec/coven.md#96-owner-tables)),
so "Ana rated this" is authentic.

This is authenticity, not a threat-model guarantee. The library itself stays
editable by every member.

### 5.6 Adding and removing

| Operation | Who | What bae does |
|---|---|---|
| Add a person | an admin, by invite ([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)) | the new person's device writes their `profiles` row as it joins |
| Add a device | the person, by pairing: one of their devices shows a pairing code, the new device sends a request with it, and the person approves it after checking a number both show ([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)) | nothing beyond coven |
| Remove a device | the person, for their own; an admin, for anyone's | nothing beyond coven; the person tells this device when they have cut a lost device off at the provider (below) |
| Remove a person | an admin | their circle goes, with its rows, on every device but their own (below) |
| Rename the library | an admin | every device shows the new name (§5.1) |
| Rename yourself | the person | every device shows the new name on their profile (§5.4) |

**People and devices.** Settings keeps the library's people on a page of their
own, with two sections. *You* shows the person's picture first, or their
initials while they have none. On a Mac, Windows and Linux, *Choose…* opens the
system's image picker and *Remove* clears a picture, and a picked file that the
app cannot read shows why above the lists. On Android and iOS, tapping
*Picture* opens the
system's photo picker and *Remove picture* clears a picture. The removal
control appears only while the person has a picture. When the phone cannot
read a picked image, it shows "Could not read that picture." in a snackbar on
Android and in an alert with OK on iOS. On the Mac, Windows, Linux and iOS,
leaving the page leaves a change of the picture running. A newer pick does not
cancel an earlier
picture's write: the app writes the person's picture changes one at a time, in
the order they made them.
Next, *Change…* lets the person
rename themselves. The sheet says everyone in the library sees the name.
When a rename fails, the sheet keeps the name as typed and offers *Details*
for the cause. On macOS, Windows and Linux, the notice says *Save failed*
and “Try saving again.” On Android and iOS, it says “Could not save the name.”
The person can try again with *Save*. On the Mac, Windows and Linux, Cancel is
off while the name saves, and a rename that fails after the sheet closed shows
in an alert titled
*Save failed*. On iOS, closing the sheet leaves a
submitted rename of the person or library running. If the write fails as the sheet closes or after
it closes, iOS shows an alert that says “Could not save your name” or “Could not rename the
library”, then why. The page also shows their role,
which only an admin can change from another person's page. The listening
history setting offers
*Off*, *Only me* or *Everyone* (§5.3). On a Mac the note says "Who sees what
you play, or Off to keep no record. Applies to new plays; earlier plays keep
who could see them." On Windows and Linux the note says "Choose who sees new
plays or turn recording off without changing who sees earlier plays." On
Android the dialog and on iOS the screen say "A change
applies to plays from now on; …". *Devices* opens *Your devices*. The list identifies the
current device as *This device*, on Windows and Linux *This computer*, and lists
it first. Every other device offers *Remove…* in
its menu. The current device has no menu because removing its library
takes it out of the library. Your devices offers *Add device…* on
a Mac, Windows and Linux and offers *Add…* last on Android and *Add device* last on iOS. *People* shows each other person's
picture or initials, role and device count, then the open invites. An admin
can choose *Invite…* on a Mac, Windows and Linux or *Invite* on Android and
iOS, where it comes last. On a Mac, Windows and Linux, when a synced
library's storage cannot be read from its settings, *Invite…* opens no sheet
and the page says *Something went wrong.*
Choosing a person opens their page for an admin. The page shows their role
and devices, offers *Make admin* or *Make member* and *Remove from library…*,
and offers *Remove…* in each device's menu. If the viewer loses their admin
role while the page is open, the app disables the role button. A member's person
rows open nothing: a member has nothing to do there. On Android
the Name row opens the rename dialog and on iOS the Your name sheet, whose
**Save** is off while the name is blank, and listening history is chosen from
radio rows in a dialog on Android and from a screen of checked rows on iOS.
A failed change shows its notice above the lists. A failed read of the people
shows its notice in place of the lists, with *Retry*, which reads them again.
On a Mac, Windows and Linux, a read that fails once the people have been read
shows the same notice above the lists, and Your devices shows a failed read as
this page does. Removing a person or a device still asks first. A person's
page closes, and the people page shows, once that person has left the
library. Rename Library starts from the name as it stands when it opens, and
the macOS menu bar always shows Rename Library, enabled for an admin. On the
Mac, its Cancel is off while the name saves, and a rename that fails after the
sheet closed, as it does when the library closes, shows in an alert titled
*Save failed*. Windows and Linux keep Cancel off and show that alert too.
There the field and *Rename* are also off while the name saves, *Rename* is
off while the name is blank, bae trims the name, and a rename that fails while
the sheet is open keeps the typed name and shows why in the sheet. The sheet closes as soon as its library starts to close, or
another library opens in its place. On the Mac, Windows and Linux, the Settings
and Storage Manager windows show that no library is open as soon as a library
starts to close, so a change that fails during the close shows in the app's
alert. When another library opens, both windows show that library. On the Mac,
Windows and Linux, a change
on the *People and devices* page that fails after the person left the page shows
in an alert titled for the change: *Role change failed*, *Removal failed* (a
person, a device or a refused invite), *Confirmation failed* (that a removed
device was cut off), *Approval failed*, *Decline failed* or,
for their picture or their listening history, *Save failed*.

Removing a person or a device, changing a role, renaming the library and
approving a request are admin changes. Each is one write on the device that asks: coven checks it
against the library as that device has it, except an approval, which only sync
checks, and records it, with or without a connection. The call returns once the
change is recorded and the app has the rows of each screen read that shows it
(§11.1). A person, device or circle that device hasn't read yet
isn't refused there, since it may have joined elsewhere: the change is
recorded, and sync refuses it as gone if it finds none once it has read on. Sync then catches up,
checks it again and publishes it; until then the library is unchanged, on that
device too
([coven §11.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#111-the-steps)).

The same write records what the change changes in the device-local
`admin_operations`, keyed by its coven operation: the new name, the person and
the role, the person, the device, or for an approval the person it lets in
and the name the invite gave them. coven records what kind of change it is and
how it ended, so the row holds neither. Each change shows, in a box titled
**Changes from this Mac** on a Mac, **Changes from this computer** on Windows
and Linux and **Changes from this device** on Android and iOS,
where the change is: a rename under the library's name on the Library page, a
role change on that person's page above their role, and removing a person or a
device and approving a request on People and devices. Each place shows only its
own changes, and its box shows only while it has one. Each shows as what it
asks ("Remove Ben",
"Rename the library to Home", "Let Dan in"), named from the person's profile or the
device's name as they stand ("Remove a device" for one this device hasn't
read yet): waiting to sync, then done, refused or
stopped. Refused says why the library refused it (Ben is no longer in the
library, it would leave the library without an admin, this device isn't
allowed to make it, such as an approval after another admin demoted Ana, or,
for an approval, the library has changed its keys too many times to send them
all to a new device at once).
Stopped says why this device stopped syncing for good before the change was
made: another device removed it, a restore replaced its copy of the library,
another copy of its library syncs as this device, or another of the person's
devices replaced their keys. Nothing refused a stopped change, and another
device may still make it. Done covers a change sync found already made. Ana's laptop is offline when she removes Ben's old phone; the
row says it waits to sync, Ben's phone stays in the list, and once the
laptop syncs the phone moves to his removed devices and the row says done.
A finished change stays until the person dismisses it: one write
acknowledges its outcome to coven and deletes its row. On the Mac, Windows and
Linux, a Dismiss that fails keeps the change and says why in its box. A change
still waiting can't be dismissed. Removing a device says at once what is left to
do at the provider, titled as a removal still to happen
([coven §14.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#142-provider-access)
names the step for Dropbox, OneDrive and iCloud, and on S3 there is none).
On the Mac, iOS, Windows and Linux, the app shows this message and any retry of
it over whatever screen the person is on, so a removal that ends after they left
the page that asked for it still tells them. On Windows and Linux a removal or a
confirmation that fails while the person is on Your devices says why on that
page, and one that fails after they left it says why in an alert titled
*Removal failed* or *Confirmation failed*.

**Cutting off a lost device.** When the step is for one of the person's own
devices and their account holds the library's storage, the same message offers
**I cut off this device** and **Not yet**: the person does the step at the
provider and presses it, which tells coven that nothing more of that device
can land, so this device takes back every account the lost device's shares
named that no member or open invite uses
([coven §14.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#142-provider-access),
[§20.9](https://github.com/bae-fm/coven/blob/main/spec/coven.md#209-sharing-with-accounts)).
Only the member whose account holds the store has devices that change
sharing, so for anyone else, and on S3, the button would only be refused and
isn't offered. When bae can't find out whether the person's account holds the
store, the removal fails to the person, changing nothing, and they retry it. Coven refuses a device the
history doesn't have removed yet, which the removal on this device may not have
reached; the app then says the removal hasn't reached this device yet and asks
to **Retry** after the next sync, or **Not yet**. While a request to one of
the accounts runs, coven changes nothing and the app says this device is still
syncing with the cloud and to wait for it to end, with **Retry** and
**Cancel**. Another person's device
removed by an admin gets only **Close**: its person does the step.

A new phone's first screen shows bae's name and "Your music, everywhere".
The screen offers **Scan code** and **Enter code**. An invite
joins someone's library, and the person's own restore code adds this device to
theirs. A phone that holds libraries lists them under **Your libraries**,
ending in **Add library**, which opens a sheet with **Scan code** and **Enter
code** in place of the buttons, each library opening on a tap, with a More menu (⋮ on Android, ⋯ on iOS) holding
**Details…** for a library that opens, and **Remove…** (§6.4); a library whose name the phone cannot read has a **Remove…** button on its row in place of the menu. On iOS, VoiceOver names each row's More button by the row's library, such as *Options for Home music*. **Details…** shows, in a sheet, the library's sync
status as this phone last knew it (as on a Mac, below), when it last synced, and
its provider, account and folder. The Sync page offers *Open in browser*.
If the phone holds saved restore codes, it lists them after the libraries. On iOS, VoiceOver names each code's More button by the code's row title in the same way.
On iOS, **Scan code** or **Enter code** on the Add library sheet closes the
sheet before the scanner or Enter code opens. On iOS and Android, the Enter
code field takes focus, with the keyboard up, when it opens from Add library or
from the first screen.
A Mac lists its libraries the same
way under **Your libraries**: a click on one opens it, and its ⋯ button, or a
right click, holds **Remove…**, or **Delete…** for one never synced. Before it
asks, bae counts what the removal would lose; choosing **Remove…** or
**Delete…** again, *Finish removing*, *Discard…*, or leaving the first screen,
stops that count, and no question shows for it. A question already showing closes when a step that adds
a library takes the first screen's place, as a join that resumes on its own
does. A library that can't be read, or whose reset, restore or removal stopped
partway, says so under its name, and its menu offers to finish it first. A
store whose name bae cannot read appears in the same list as *Library
that cannot be read*. The entry shows its store id and offers only **Remove…**, a button on its row in place of the ⋯ button (a right click still holds it). A join or restore that stopped before it finished and whose saved
settings can't be read can't resume, and coven fails listing the joins and
restores under way, naming its library, instead of listing none. The first
screen shows that failure as a row after the libraries, in the same list, even
when the device holds none: *Unfinished join that cannot be read* with the
library's id and **Discard…**, which asks "Discard the unfinished
join?" ("It did not finish, and this Mac cannot read what it saved. Discarding
removes it from this Mac. The library in the cloud is not touched." on a Mac, "phone" on
Android and "iPhone" on iOS; "bae cannot read the join details. Discarding them will remove them
from this computer. Your library in the cloud will not change." on Windows and Linux) with
**Discard** and **Cancel**. **Discard** deletes the unfinished
installation from this device and lists what is under way again, so another unreadable one shows its own row and a join
that can resume goes on; a discard that fails says why where the listing's
failures show, and the row stays. A join whose request was sent stays pending in the
library's storage until its invite ends, and the person's saved restore code
stays. A
library that fails to open on a Mac, or a Windows or Linux computer, shows
**Could not open** and **Details**
in its row. When Reset from cloud
replaces what failed (bae can't use the library's data on this Mac, such as a
damaged database file or a schema that doesn't match the app's, and the library
has storage to load it from; the failure's **Details** name the object that
differs), it says "Something is wrong with this library’s
data." and offers **Reset from cloud…**, the reset below, in place of *Retry*.
A library kept on this Mac only has
none, so its failure shows **Details** alone, and its row's menu still offers
**Delete…**. A phone
that fails to open a library the same way says "The library did not open",
shows the same sentence, and offers **Details** and **Reset from cloud…**.
The latter asks as a device reset does (§6.4). A library row otherwise shows
only its name on both platforms. While a removal runs, the row reports the
current step and offers no menu. The person cannot open another library or
add a library until the removal ends. **Details…** opens a popover titled
with the library's name, with its sync status as this Mac last knew it
(**Synced**, or **Unsent changes** while it holds some it
never uploaded to its storage; a library kept on this Mac only uploads nothing,
so it never shows **Unsent changes**), when it last synced, and its provider, account and folder, without *Open in
browser*, which the Sync page keeps. A
library that is open shows its live sync status; any other is read as it last
stood, without opening it, and one that is closing once its close has ended.
A library stops counting as open as its close begins, even while the app
still holds it. A Mac's first screen shows bae's name and "Your music,
everywhere". It offers **Create new library…**, then the two actions for a
code. Creating a library first asks for the person's name on its own step,
**Start a new library** (**Your name**, **Cancel** and **Create**, off while
the name is blank). Once the person presses **Create**, **Cancel** is off and
Escape does nothing until the creation ends, because bae cannot take a creation
back. A creation that fails shows why on the step and turns **Cancel** on
again. The File menu offers **Scan Code…** and **Enter Code…** too. The code
decides what happens in either case. On a Mac, the File menu's **New
Library…**, **Scan Code…** and **Enter Code…** are off while a step that adds
a library shows, so that choosing one does not discard the step. On a Mac,
choosing one of the three while the main window is closed also opens the
window, which shows the step.
Once the app lists libraries, **Add library…** follows the list and offers
the three actions. On a Mac and an iPhone, the list of libraries and the saved
codes below it stay in place when the person comes back to the first screen from
a code step, or after an open or a reset that failed or that they cancelled. bae
reads both again each time and then shows what changed. On Windows and Linux
the list stays in place as well. bae reads it again when the first screen opens,
when the window comes to the front and after each removal. A code step that the
person cancels adds no library to the list, so bae does not read the list again
as that step closes. The Mac centers the welcome content when it fits and lets
the person scroll when it exceeds the window's height.
On a Mac, **Enter Code…** opens a sheet over the first screen, titled
**Enter code**, with one field for a restore code or an invite, **Cancel**, and
**Continue**, off until the field holds something; **Scan Code…** opens the
scanner. The code field shows a typed or pasted code in groups of four
characters, with a space between groups, as Settings shows a restore code.
On Android and the desktops the cursor keeps its place among the characters as
the groups shift. On the desktops, one Undo takes back a paste into the field
with its grouping. Windows and Linux group accepted input and pasted text,
keep the grouped text editable, and leave marked text ungrouped until the
input method accepts it, with spaces in place of its line breaks. bae reads the
code without the spaces. A scanned code starts at once, as an invite does, with
no sheet to confirm it, and a typed code starts when the person chooses
**Continue**: the
person scanned or entered it to add this device, or to join. Only an S3 code
without the key stops first, to ask for it on a second sheet, **S3 key**, in a
few words ("Enter your credentials for your S3 storage.") over the access key's
two fields, with **Cancel**, which goes back to the code, and **Add**. On iOS
the sheet opens with the keyboard up, on the first field left to fill. The
running restore takes the
window in place of the sheet, with its step, a bar and **Cancel**, and a running
join takes it with its wait for approval. A code that doesn't read, and a
restore or join that fails, says so on the sheet, to try again; a join
under way, whose code bae kept, offers **Join** there to resume it. When a code
names a storage provider that this build of bae cannot use, each app says so
with the translated line of that failure (§9.6). On Android the
code screen calls a restore code's action adding this device: the button is
**Add**, and a typed restore code waits for it. On iOS, as on a Mac, **Enter
code** opens a sheet over the first screen with one field, which VoiceOver on
iOS names *Restore code or invite*, and **Continue**, and a typed code starts
when the person chooses it. The button says **Restore** for a code that bae
saved in iCloud Keychain on a Mac or iPhone or in Block Store on Android, and
for a restore over this device's copy (§6.4), whose field VoiceOver on iOS names
*Restore code*.
On a Mac the restore over this device's copy reads its code
when the person chooses **Restore**, not as it is typed, so a half-typed code
shows no error; **Restore** is off until the field holds something. A scanned code on Android starts at once, as an invite does, and
only an S3 code without the key stops first, to ask for it over the access
key's two fields, with **Cancel**, which goes back to the code, and **Add**. A code that doesn't read says so on the code screen, and a
restore that fails shows its error and offers **Add** again. The code screens on both platforms do not show where the library is stored.
On Android, text fields remain visible while the keyboard is open, including
when the person enters a name for a join or the S3 key for a saved code.

**A restore that stops partway.** Just before coven adds the new device to the
library, the restore records itself on the device: the code, the device's name,
and on Dropbox and OneDrive the person's sign-in. From then on it only goes
forward
([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).
When bae quits or the restore fails after that, the first screen opens on the
running restore the next time it shows, as at a start with no library to open,
and finishes it from what coven kept, with no code. Only when coven has no
sign-in it can use, because the provider refused the kept one or it is gone,
does bae show the sign-in again. A join under way goes on first, and the restore
the next time the first screen shows after it. A finishing that fails shows its
error on the Enter code sheet, where the person's restore code finishes the restore
too. A restore whose person's keys another of their devices replaced since ends,
and says that the current restore code restores the library. Cancelling while it
signs in gives up only the sign-in, and the restore stays to finish. Cancel
stops it as it stops any restore: until the device was added, coven takes the restore back
and nothing of it stays; after, it can't be taken back, and bae says that only
finishing the restore goes on from there.

A device holds one join or restore of a library at a time: a restore of a
library whose join waits on the device, or a join of one whose restore
recorded itself there, is refused before anything changes ([coven
§13.4](https://github.com/bae-fm/coven/blob/main/spec/coven.md#134-edge-cases-installing-on-the-device)),
and the code screen goes on with that library's call under way instead. Core
picks which unfinished setup goes on, a join first, both at launch among every
library's and here for the one library. When a cancel came as a join's request
was sent, the join stays under way, and the code screen goes on with it: bae
looks for a join of that library alone, never a restore. When the device then
has no unfinished call of the kind that bae looks for, the screen says that
something went wrong, and bae reports the bug. When bae cannot read the joins
and restores then, the screen says why.

Dan joins. In People, Ana taps **Invite** and enters his Dropbox email, with a
line saying the library is shared with that Dropbox account so he can join, and
taps **Create invite**. The form asks for no name (Dan types his own when he
joins), but for his role, Member or Admin, and how long the invite lasts, 7 days
or 30 days; it starts on Member and 7 days. Her laptop records the
invite in one write, offline too, and shows it at once, marked as sharing
access: sync then checks it again and shares the store's folder with his
account, and the invite's code shows once it has. On S3 the form asks for an
access key Ana made for Dan. The note under the secret key says Dan uses his
own key to the S3 storage to join. With **Use my key instead**, Dan uses the key
this device connects with, and the form says that to remove him later Ana makes a new
key for herself and enters it on each of her devices; **Use their own key
instead** goes back. A library on iCloud or OneDrive asks for his Apple Account
or Microsoft account email in the same way. On the Mac, Windows, Linux and iOS,
Cancel is off while the invite is created. On a Mac, Windows and Linux, Return
in the email field makes the invite, and a creation that fails while the sheet
is open says why in the form, which keeps what Ana typed. Closing the sheet
another way leaves the creation running: the invite then waits in People with no sheet opened for it, and a
creation that fails shows why in an alert. When sync can't share it, or
the library refuses the invite (Ana is no longer an admin, say), the invite
says why in its row and where its code would be, and **Cancel invite** ends
it. Where its code would be, **Details** opens the error behind the reason. A
grant the provider refuses for good, for a reason only a person can
fix (Dropbox has no account for the address, the inviter's email is
unverified, their team doesn't share outside the team, their plan has no
sharing, or the folder holds as many people as the plan allows), ends the
invite at once instead of being retried, and the invite is a notice until Ana
dismisses it (**Open invites**, below). Either way the invite carries the
library's current name and Ana's, the name on her profile (§5.4); a person with
no profile can't be an inviter, which is a bug of bae's, not a state to show
([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)):

Dan taps **Scan code** and scans Ana's screen, or Ana sends him the code and
he taps **Enter code** and pastes it. After the code reads, his phone asks his
name on a step of its own, "You are invited to Household", with **Your name**
empty (its placeholder says it appears on his profile, ratings and playlists),
and **Join**, off while the field is blank; **Cancel** (a Mac) or Back (Android
and iOS) returns to the first screen. A code whose library already has a join under way
on his phone goes on with that join instead, with no name step, since coven
refuses a second, different name. He then joins under that name, which coven
refuses only by its rule for names, and the step says so. His waiting screen
says "Tell Ana this code", displays the confirmation number, and says
"Waiting for Ana to let you in…". The text uses the inviter's name from the
invite. Android titles the screen "Join library". The screen has no
countdown, **Check now** or date: while it shows, the join checks every 5 seconds
from the end of its last check, and when it doesn't, on coven's doubling waits
(a provider's cooldown holds either). In other states of a running join
(opening, connecting, loading, registering, committing or an error), the
screen shows the library's name and the state. It offers **Cancel**
while the person can cancel. When
his request arrives, Ana's laptop shows a dialog titled "Dan wants to join", with the name Dan typed, says "Approve them if their screen shows this code:", and shows
the same number and offers **Approve** and **Decline**. On Windows and Linux
the dialog says "Approve if the codes match.", and it is the invite's own sheet,
which shows the request in place of the code. On a Mac, Windows and Linux the
sheet also has **Close**, and on Android back or a tap outside does the same: it puts the
request away undecided, and the invite's row opens it again. On iOS the
request is an alert with **Decline** and **Approve** and no other way to close
it, so it stays until Ana decides. Ana compares it with
Dan's screen, or asks him for his number, and approves if it matches. Every
invite waits for her approval: someone who saw the code could use it before Dan,
and only the number shows whose request it is.

Once his phone has opened the library and loaded his admission, his
`profiles` row exists, written as his phone registered, with the name he typed
(§5.4). Everyone's devices show Dan by name.

**Once Ana approves.** As soon as Dan's phone finds her approval, the library
is on his phone and the join is over: coven keeps his keys and publishes the
library, then loads it, and a cancel changes nothing from then on
([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)).
When the load fails, because his phone lost its access to the storage first
(Ana removed him, or the provider took the share back), the library opens all
the same, under the name he typed, and the app says what failed.
It is no failed join, and the first screen lists no join under way for it: it
is a library that can't reach its storage, which its sync state shows, which
sync retries, and which Dan removes as he removes any library. A load that
bae quitting stops leaves the same library, whose sync loads the rest once it
opens. A load that stopped before it applied Dan's admission leaves him with no
profile on his phone yet; the load that applies it writes the profile, at that
open or a later one (§5.4).

**Open invites.** Until it ends, each invite Ana's laptop made is a row in
People: the address it shares with (the key's id on S3) and its invited
status. Choosing the row opens a screen titled **Invite**. While coven's sync
state says this device is offline, with or without unsent changes, sync has not
yet shared the library with the address and no hold stops it, the row says
"Shares access once online". Once Dan's request is approved, his row is
his name, address and joining status. The row opens nothing. The rows follow
coven's list of this device's open invites
([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)),
which coven ends when the invite is approved, declined, cancelled or expires, so
an expired invite leaves People when its lifetime ends. Only the device that
made it shows the row, since only that device can act on it. Opening
the row shows the invite again. While the library is being shared with the
address, the screen says "Sharing the library with dan@example.com…" and
indicates progress without a count. While the row says "Shares access once
online", the screen says instead that the code shows there once this device is
online and the provider has shared the library with the address; once the
library is shared it shows the code to scan or enter on Dan's device, with
**Copy code** and, except on Linux, **Share**.
The sheet offers **Cancel invite** beside
**Done** (on iOS, the sheet is titled **Invite** with **Done**, and **Cancel
invite** comes under the code). When bae can't read the invite, the sheet says
why in place of the code, with **Done** and no **Cancel invite**. On a Mac, iOS
and Android, the code shows again once bae can read the invite. On a Mac,
Windows, Linux and Android, the sheet also says why a cancel failed, and it
closes when its invite ends, an expired one included.
On the Mac, Windows and Linux, closing the sheet
leaves a cancel of the invite running, and one that fails after the sheet closed
shows why in an alert. On a Mac, Escape closes the sheet as **Done** does, and
the sheet keeps its code until it is gone. On Windows and Linux, bae removes
the sheet and its code from the window at once. On a Mac, Windows and Linux, the
sheet in each window follows its invite on its own, so closing one leaves a
sheet in another window following it. On Windows and Linux, an approval or
a decline runs on the same way, its failure in an alert titled *Approval failed*
or *Decline failed*, and the sheet closes by itself once the invite ends or Dan
starts joining. While the screen shows, this device syncs every 5 seconds instead
of every 30, as Add device's sheet does. A row shows coven's
pending record for its invite when it is a hold: a refused check, a failed
grant, or a failure to read Dan's request. The invite's own waiting is not
shown: the request it hasn't found yet, and a request that awaits Ana's
decision. Closing the request dialog keeps the request, and the row opens it
again. Approving is one write on Ana's laptop that records the approval, offline
too; sync then lets Dan in. From that write until the invite ends, Dan's row is
marked joining and offers no Approve or Decline. Once Ana's laptop has begun
letting Dan in, cancelling fails and says Dan is already joining, rather than
leaving him half joined.

An invite a sharing refusal ended leaves coven's open invites, and coven keeps
the operation's outcome until Ana's laptop acknowledges it. People shows a
notice in the invite's place with the address, its initials and **Dismiss**.
After "Could not invite:" the notice says what went wrong and what to fix,
such as "Dropbox has no account for it" or "your Dropbox email is not verified.
Verify it, then invite them again". People lists open invites and notices in
the order Ana made the invites. Each notice stays until Ana dismisses it.
**Dismiss** is one local write that
acknowledges the outcome to coven, so the notice leaves the list in that
write.

On S3 the invite's screen also shows the id of the key it carries, and says to
delete that key in the provider's console if nobody uses the invite: bae keeps
no record of it once the invite ends. Cancelling an invite asks first ("Cancel this invite?", "dan@example.com
will not be able to use this invite.", **Keep** and **Cancel invite**), and on S3
the question also names the key, as removing a person does.

**Dan's waiting.** Dan can close bae while he waits. When bae next starts, it
opens on his waiting screen and keeps checking, with no sign-in: coven keeps
his Dropbox or OneDrive sign-in on his phone beside the join
([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)).
Only when coven has no sign-in it can use, because Dropbox refused the kept one
or it is gone, does bae show the sign-in it showed when he first joined, then
go on checking. Cancelling that sign-in leaves the join under way for the next
start. The waiting screen has no Cancel once his request is sent, since coven
can't take a sent request back: the join ends when Ana approves, declines or
cancels, the invite expires, or Ana's laptop is gone for good (removed,
replaced by a restore, or its person's keys replaced elsewhere), whose
requests the library's other admins end. Before then, while Dan signs in to
his provider, Cancel works, and the invite stays open for him to scan again;
on Dropbox, cancelling also takes the library's folder back out of his
Dropbox if his phone had added it.
Dan's phone sends no request once the invite has expired by its clock, and a
request that arrives after the invite ended is turned away rather than left
waiting. A code he enters after it expired, with no join of that library under
way on his phone, says the invite ended before asking him to sign in to his
provider. When the invite ends without letting him in, Dan's phone shows one
screen, "This invite has ended" with "Ask Ana for a new one.", and **OK**: it
was declined or cancelled, it expired, or the device that made it is no longer
in the library. Each ends his request the same way, so his phone can't tell
which, and a join that was under way at launch ends on the same screen. **OK**
returns to Enter code on a Mac, Windows, Linux and Android, and to the first
screen on iOS. On a Mac, Windows and Linux it returns to the first screen after
a join that was under way at launch, which has no code to return to.

Removing a person deletes their circle and its rows, their private history and
private playlists, on every other device. Their own devices keep the circle
and its rows, and keep recording their private plays into it, which never leave
those devices (§5.3). Their household ratings, history and playlists stay,
credited to them.

On S3 each person's page in People and devices shows the id of their access key. Removing
a person asks first; on S3 the question also says that bae will forget their
key and that Ana deletes it in her provider's console. bae keeps no record or
reminder of the key afterwards
([coven §14.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#143-s3-access-keys)).

People lists each person's active devices. Their removed and replaced
devices, whose records coven keeps, sit under them in a **Removed devices**
list that starts closed, each marked removed or replaced, with no actions.

**Adding a device.** Carol's new tablet joins with her restore code alone; no
other device approves it. The code holds Carol's keys, so it already proves the
tablet is hers
([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)),
and an approval would strand a person whose other devices are all lost. The
tablet gets the code one of these ways:

- **scanning** the QR code another of her devices shows, drawn large enough
  for a phone's camera to read from a Mac's screen at 25 to 45 cm, and for a
  Mac's camera to read from a phone's at 20 to 25 cm, even when it carries
  her S3 key;
- **iCloud Keychain**, on Apple devices: the first screen lists the restore
  codes coven saved there for libraries not already on this device, and Carol
  picks one; a library the device already holds is opened, not restored. A
  code there is Carol's, not one device's: it stays while she is a member, so
  removing the library from one of her devices leaves it offered there (§6.4),
  and it goes when she leaves the library or deletes it from the list;
- **saved on an Android phone**, in the bae edition: coven keeps each phone's
  codes in Google's Block Store, which doesn't sync. The phone's first screen
  lists the codes saved on it for libraries it doesn't hold: those it saved
  itself, and those a new phone received when Carol set it up from her old one,
  directly or from the old phone's cloud backup. Tapping one restores it
  ([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code));
- **typing** it in, or pasting it, as it shows: in groups of four with spaces
  between them, or the same characters run together. The spaces drop before
  the code decodes.

On a Mac or iPhone, the first screen lists saved codes after Your libraries
under *Saved in iCloud Keychain*. Android lists them under *Saved on this device*.
On Windows and Linux, bae keeps no list of saved restore codes.
The list explains what the codes are. Each row offers a menu. The list shows
each library's name as Carol's devices last saw it (§5.1), then its provider
and account. Dropbox and OneDrive show the account's email; S3 shows the S3 storage's name and
endpoint. On a Mac or iPhone, an iCloud library shows *iCloud*.
Two libraries can share a name, and a rename
none of her devices has seen yet leaves the old one, so the location is what
tells them apart. On a Mac a row has a **Restore** button, and the restore screen for a saved code shows both. On
a phone a tap restores at once, as a scanned code does; only an S3
code with no key saved beside it stops first, on a screen that shows both and
asks for the key, and a failed restore returns to that screen, to try again. A
code deleted since the list was read returns to the first screen, saying it is
no longer saved on this device. A typed or
scanned code carries no name, so its screens show only where the library is
stored until the tablet has loaded it, then the library's current name.

**Deleting a saved code.** Carol once tried a library on S3, then deleted its
S3 storage, and her new tablet still offers it. Each code in the saved-code list
has **Delete…** in its menu. It asks first, saying that it removes the saved code from
iCloud Keychain on all her Apple devices, or on Android from this device only,
and doesn't delete the library, or anything on this device or in her storage;
then the list is read again, without the code. Her other Android phones keep
their own. The S3 key saved beside it goes with it. A delete that fails says so, keeps the
code listed, and deleting again finishes it. A later join, restore or reset on
one of her devices saves the code again
([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).

**A saved code bae can't read.** A saved entry can be one bae can't restore
from: saved in an older format or damaged, holding a different library's code
than the one it's saved under, or, in iCloud Keychain, saved more than once. The list
still shows it, as a row saying the code can't be used and why, with the
library's id and the reason, since the entry has no name to show. Its menu
holds **Delete…** only, which asks and deletes as for any saved code; there is nothing to
restore from. One such entry never hides the codes beside it. When one of
Carol's devices opens the library, or applies a rename to it, it replaces the
entry with the library's current name and its own current code, so the row
becomes an ordinary one; a device whose keys another device replaced has no
current code to save, and leaves the entry for her to delete
([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).

The list is read from coven each time the first screen shows, and bae writes
no copy of it to the device. A list that can't be read says so in place of the
list, rather than looking like a device with no saved codes. An Android phone
without Google Play services has no Block Store and keeps no saved codes, so its
first screen lists none. baeium keeps no saved codes on any Android phone, since
it needs nothing proprietary (§1.2), and its first screen lists none either.

**The S3 key.** On S3 a restore code doesn't reach the S3 storage alone: the device
also needs Carol's S3 access key. No restore code holds it, whether typed or
scanned: the new device asks for the key
([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).

**Adding a device by pairing.** Carol adds a device from **Add device…** (on Android, **Add…**) on Your devices, under People and devices,
shown only for a library with storage, or from Add device in her menu, which
on an iPhone opens Your devices with the sheet open over it. Pressing it starts a pairing, coven's *pairing code*, which lasts 30
minutes on her device's clock. The sheet tells her to scan or enter the code
on the new device. The sheet shows the QR code and offers **Copy code** for
the code to type. Windows and macOS also offer **Share…** and phones offer
**Share**. The sheet does not show the typed code. On S3 the QR code
carries the key her device
connects with and the code to type does not, so the new device asks for the key
only when she types the code. A phone camera can read each QR code that bae
shows or prints. Where no QR code can hold what a sheet would show, bae says in
its place that it could not draw the QR code and that the person can still copy
the code. Where no QR code can hold what a printed page would show, the page
says in its place that the person can still type the code.
On Windows and Linux the scanner is a sheet titled **Scan a code**, with the
camera's picture and **Cancel**. The camera opens with the sheet, at its format
nearest 1920×1080, and bae reads the code from the newest picture off the UI
thread. A spinner says the camera is starting until its first picture shows.
The first code that reads starts at once, as on a Mac, and an S3 code without
the key goes on to **S3 key**. A code that doesn't read says why under the
picture, and the camera reads on. A decoder that fails on a picture is a bug:
bae reports it, the sheet says *Something went wrong.* under the picture, and
the camera reads on. When the system keeps bae from the camera,
the sheet says in place of the picture that camera access is off, and when no
camera opens or the open one stops, it says that no camera is available. bae
opens on a Windows without Media Foundation, such as an N edition without the
Media Feature Pack. There the sheet says in place of the picture that the camera
needs Windows' Media Feature Pack, which the person adds in Windows Settings
under Optional features. In each of these cases the sheet adds **Enter code**,
which opens no camera. On the welcome screen **Enter code** opens the sheet for
a typed or pasted code. Over a screen that has a code field, it closes the
scanner and puts the keyboard in that field. An accepted code, **Cancel**,
Escape, **Enter code** and closing the window stop the camera. bae writes no
picture to disk or to a log.

On a Mac the scanner is a sheet titled **Scan a code** too, with the camera's
picture and **Cancel**. When camera access is off, the sheet says in place of
the picture *Camera access is off. Turn it on in System Settings.*, and when no
camera is available *No camera available.* In each of these two cases the sheet
adds **Enter code**. On the welcome screen **Enter code** opens the sheet for a
typed or pasted code. Over a screen that has a code field, it closes the scanner
and puts the keyboard in that field.

On the Mac, Windows and Linux, a screen reader reads the scanner's live camera
picture as an image named *Camera*.

The new device's welcome takes the pairing code like any other code, scanned or
typed, and sends a request that carries the name the device gave itself. The
screen tells the person to check that the other device shows the same
six-digit number, then add the new device there. The screen shows the
number, then "Waiting for your other device…". On Windows and Linux the
person can select the number and copy it. The app checks every 5
seconds while that screen shows. The screen offers no countdown or way
to check now, and no Cancel because the app may have sent the request. Leaving
the screen ends the pairing and removes the new device's copy. When the
pairing ends without adding the device, whether Carol declined, the 30 minutes
passed or her sheet closed, a step says "This code has ended" and to open Add
device on her other device for a new one, with **OK** back to Enter code on a
Mac, Windows, Linux and Android, and to the first screen on iOS; a code already
ended when it is entered ends the same way, before any sign-in.

While her sheet shows the code it follows the pairing. On a Mac, Windows or
Linux, a sheet that she opens in Settings and one that she opens from her menu
each start a pairing of their own, and each sheet shows and answers its own
pairing. A request replaces the code with a prompt. The prompt says "<name>
wants to join" and "Add it if its screen shows this code:" and shows the number
the new device shows. On an
iPhone the prompt is an alert over Your devices in place of the sheet, and
**Add** returns to the sheet. **Decline** and **Add** answer the request. Once she adds it, the sheet says
"Adding <name>…" until the device
is in, then says that device's name was added in place of the code, and **Done**
closes it. A pairing she declines closes the sheet. One that expires says "This code has
ended" and to choose Add device again for a new one, and one coven refuses
because the request failed a check says the request was refused and the device
was not added, each in the sheet with **Done**. Closing the sheet, however it
closes, ends the pairing, which coven then forgets. On a Mac, Escape closes the
sheet as **Done** does. The sheet keeps showing its last step until it closes; a
pairing coven has forgotten while the sheet follows it says "This code has
ended" as an expired one does. When bae can't read the pairing's status, the
sheet says why in place of the code, the prompt or "Adding <name>…", with
**Done**, until the status reads again; on an iPhone the sheet returns in the
alert's place. On Android, a pairing that can't start says why in place of the
code, with **Done**, and a failed *Add* or *Decline* says why under the prompt.
While the sheet follows it,
Carol's device syncs every 5 seconds instead of every 30, so the request reaches her
within seconds of being sent. A quiet sync is two requests to the storage,
about 24 a minute, only while the sheet is open
([coven §6.7](https://github.com/bae-fm/coven/blob/main/spec/coven.md#67-waiting-and-retrying)).

The restore code is shown on the Sync page alone: Settings keeps
the code there in **Restore code**, for the day she loses every device.
bae makes the code from her keys on this device when Settings opens on a
Mac and when the Sync page opens on Windows, Linux or a phone. A code names
the library's storage, so a page opened before the storage is recorded makes
the code once it is.
The pairing sheet says bae is making a code for the new device. The
Restore code section says bae is making her restore code. It shows masked: its first two groups and its last, the groups
between as dots, the same groups in every app. On iOS, VoiceOver reads the
masked code as a picture, *Restore code, partly hidden*, and reads the shown
code's groups. On Windows and Linux a screen reader reads the masked code as
one picture, *Restore code, partly hidden*, with none of its characters, and a
narrow window cuts the masked code before its last group, which stays whole.
There **Show** and **Hide** switch what the screen shows of the code bae
already made, without making it again. **Show** reveals it in
groups of four and **Hide** masks it again; **Copy** copies the whole code,
shown or not, and on a Mac, Windows and Linux its button then shows a check and
reads *Copied*; on a Mac, when macOS refuses the text, the button shows no check
and the window's alert says that bae could not copy it; **Print…** on a Mac,
Windows and Linux and **Print** on Android and iOS print one page: the
QR code, the code in groups of four, where the library is stored, the date, and
how to use and keep the code. The page names no library and holds no S3 key,
and its QR code holds the code to type. bae writes no copy of the page to
disk. Windows and Linux print the same page, in the person's language, and
without the device's time zone it shows no date.
Cancelling the dialog prints nothing, and closing the window drops a request
the dialog has not answered. Where a Linux desktop has no print service, bae
says so, and **Copy** still works. bae drops the code when the person
closes Settings on a Mac or leaves the Sync page on Windows, Linux or a phone.
The section says to print the code or keep it in a password manager.
The section says nothing about iCloud Keychain or a phone's backup because
bae cannot read the settings that decide whether they hold the code. On S3 the section also says she will need
her access key and secret.

**Removing a device.** Ben's old phone is lost. He removes it from his laptop.
Had he lost every device, Ana, an admin, could remove it for him: admins can
remove any person's device, and everyone else only their own. Removing a device
shows what is left to do at the provider, such as signing that device out of
the account
([coven §14.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#142-provider-access)).
On S3 it shows nothing: a person's devices share one access key, so removing
one device changes nothing at the provider.
Removing this library from a device is the device leaving on its own; §6.4
covers it.

---

## 6. Sync

Each device keeps its own copy of the library and works offline. Sync brings
the copies together. bae decides what syncs and in what shape; coven moves and
merges it. This section says what syncs (§6.1), where it goes (§6.2), how bae
declares it (§6.3), and what a person sees when sync stops (§6.4).

### 6.1 What syncs and what stays

| Stays on the device | Syncs |
|---|---|
| Playback state: the queue and position (§7) | The library: albums, releases, tracks, works, artists, and their files' metadata |
| Import and scan state (§3.1–§3.6) | People (§5.4) |
| Fetched catalog data (§3.4) | Ratings, history and playlists (§5.3) |
| Settings (Appendix C) | |
| The paths of a local release's originals, in coven's records (§4.2) | |
| A removed device's own writes, plays and ratings among them (§5.3) | |

Each reason is the same: the data is one device's, and another device would be
wrong to follow it. Ana's queue is what she is listening to, not Ben. A scan is
of one machine's disk. A fetched catalog release can be fetched by any device
that wants it. A transfer limit fits one machine's link.

A local release's rows sync like any release's, and so do coven's records of
its files, each naming the device it is on; only its audio, and the paths coven
records for its originals, stay on that device until the person moves it to
storage (§4.2).

### 6.2 Storage

A library's *storage* is where coven stores it: S3-compatible storage,
Dropbox, OneDrive, or iCloud on Apple devices. On macOS, Windows and Linux,
a library can stay on one computer without a cloud home. Phones join
existing libraries in the cloud. They do not create libraries, show
*Not synced* or offer cloud setup. The baeium edition offers S3 only.
On Windows and Linux, the cloud setup opens on Dropbox when the build
registers it, then OneDrive if the build registers that provider alone.
When the build registers neither, cloud setup opens on S3.

Every kind of storage holds the same thing: encrypted objects under random names
(§4.5). coven's
[Part VI](https://github.com/bae-fm/coven/blob/main/spec/coven.md#part-vi-storage)
says what each provider needs.

**S3 setup.** Dan, on the baeium edition, sets up a library in S3 storage on
Cloudflare R2. The form asks for the endpoint, region and bucket, then the access key
ID and secret access key, and nothing else: no profile, no key prefix, as the
library takes all of the S3 storage. **Set up** stays off until the region, the bucket
and both halves of the key are filled in. coven knows R2 by its endpoint's host and fills
in how to talk to it
([coven E.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#e3-s3-settings-and-profiles)).
When coven refuses a setup, bae says why in plain words, and the form stays as
typed. The form associates a region or endpoint mismatch with Region, and
missing S3 storage or storage that holds other files with Bucket. The form
shows other reasons as general errors. A
refused key reads "This key was not accepted. Check the access key ID and secret
access key.", and a key the S3 storage doesn't allow reads "This key cannot use this
S3 storage. Give it read and write access, or use another key."
On Windows and Linux, **Key rejected** says "Check the access key ID and secret
access key." **Access denied** says "Give this key read and write access to
this S3 storage, or use another key."

**Replacing the S3 key.** The Sync page of an S3 library shows the id of the
access key the library records for the person, which another of their devices may have replaced, in its Cloud home rows (the
secret never shows), with **Replace key…** (on Android and iOS, **Replace key**).
Replace key opens the S3 key sheet: *Enter a key that can use this library's S3
storage.* and offers Access key ID and Secret access key, with **Cancel** and
**Save**, which stays off until both fields hold text. The welcome's S3 key
sheet draws the same two fields. On macOS, Windows and Linux, the fields focus
the access key ID when they show with the ID empty, and otherwise the secret, as
after S3 storage refuses a key. On macOS's restore screens, which turn the two
fields off while a restore runs, the same field takes the focus again when the
fields turn back on. **Save** calls coven's one call for a new S3 key, which
checks the key with S3 storage and replaces the one the library uses;
while it checks, the sheet says *Checking the key…* in place of the fields, with
only **Cancel**; on iOS the fields stay, turned off and holding the typed key,
with the spinner and *Checking the key…* under them in place of the note, and
**Save** off. When S3 storage refuses the key, the sheet keeps the typed text
and says *Could not use this key* / *Check the access key ID and secret access
key.* For other failures, bae keeps the typed text and says
*Could not use this key* followed by the reason. **Cancel** while bae checks
closes the sheet and stops the
check, and nothing changes; when the check had already passed, bae finishes
using the key and the page shows the line below. After a save the sheet
closes, the page shows the new key's id, and a line the person can dismiss
says *Saved the new S3 key.* / *Delete the old key, AKIA4EXAMPLEOLD, in your S3
provider's console.*, naming the old key's id.
When the library already records the typed key, because another of the
person's devices replaced it, the line says only *Saved the new S3 key.* bae
never deletes the old key and keeps no record of its id once the person
dismisses the line or the page closes ([coven
§14.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#143-s3-access-keys)).
When using the key fails after the sheet closed, because the person cancelled
once the check had passed or saved another key meanwhile, the library may
still record the key. The page says *Could not use this key* and gives the
reason until the person dismisses the message.
The words for the place are always "S3 storage", never "bucket".

**Uploads after a new key.** Once the library uses the new key, coven sends
again each upload that S3 storage refused with the old one. When S3 storage
refuses an upload signed with the old key only after the person saved the new
one, coven sends that upload again at once: the upload waits neither for another
change nor for other uploads still on their way to end ([coven
§17.9](https://github.com/bae-fm/coven/blob/main/spec/coven.md#179-uploads)).

**Choosing where, on macOS, Windows and Linux.** *Set up a cloud home…* opens a
sheet that lists the providers this build offers, in the order iCloud (on a Mac
alone), Dropbox, OneDrive and S3-compatible, one row each with a line saying
what it is (iCloud uses the Apple Account the Mac is signed in to; Dropbox, a
shared folder in the person's Dropbox; OneDrive, a folder in their OneDrive; S3,
S3 storage they manage). The first provider starts chosen, and choosing a row
only selects it. *Continue* opens the selected provider's screen: the S3 form,
iCloud's one line, or, for Dropbox and OneDrive, the browser's sign-in, which
opens as that screen does and has no button of its own to press. Every screen
has *Cancel* and no Back: on the list it closes the sheet, and on a provider's
screen it goes back one screen, to the list. On Windows and Linux, Escape does
what the screen's *Cancel* does. A screen that waits says what it waits on, in
place of the form: signing in to the provider in the browser, with a line saying
to finish there and come back, reading the folders, or progress for the current
setup step. *Cancel* remains available while the screen waits. While core ends a
cancelled setup, the screen says *Cancelling…*, and then the form or the folders
come back; once a setup is past its last point to stop, the screen offers no
*Cancel*. A sign-in that the provider refuses says why, with *Sign in…* to sign
in again. Leaving a screen that waits on a sign-in or on a folder list stops
that wait, so a later answer changes nothing. A change of screen fades over
150 ms, and reduced motion shows the new screen at once. Setting up is the
form's one action, *Set up*. On the S3 form *Set up* is off until the person has
typed the region, the bucket, the access key ID and the secret access key, and
Return in a field presses it. A setup that fails leaves the form as typed and
shows why, under the field that the reason names or else above the fields, and
the next setup clears the reason. A build that offers one provider, as baeium
offers S3, has no list: the sheet opens on that provider's screen, and *Cancel*
closes it. On a Mac the sheet is at most as tall as the room under the place
where it hangs in its window. A taller step scrolls, with its buttons in view
below it.

Setup ends on the library's restore code, for every provider, because bae can't
tell whether the computer's keychain carries the code anywhere else, and losing
the computer could otherwise lose the library. Once the storage is connected
the sheet shows the code masked, as Settings does, with Show, Copy and Print…
and *Done*, which lands on the Sync page, whose Restore code section holds the
same code, which Settings keeps there alone. When the person presses *Done*
while bae still makes the code, the Sync page shows the code once core answers.
Escape does nothing on this screen.

**What setup shows while it runs.** Setting storage up, or reconnecting
it after signing in again, waits on the provider, at
most a minute of rate limits, and on a reconnect loading what other devices
published. So setup shows each step coven reports
([coven §20.8](https://github.com/bae-fm/coven/blob/main/spec/coven.md#208-checking-a-provider-before-use)):
checking the location holds nothing but this library on S3, Dropbox and
OneDrive, detecting the settings on S3, preparing iCloud, reading the account
on Dropbox and OneDrive, connecting and checking the provider,
creating the library in the cloud home, or loading with loading's own steps, and
recording changed access. The apps show the step's name and indicate
progress. They count the progress of loading steps. Signing in to Dropbox or OneDrive in
the browser, listing the provider's folders, and making a new folder (which
Dropbox also shares) each say so while they run, on both apps, the last naming
the folder. On macOS, Windows and Linux the check of a folder the person chose
on Dropbox or OneDrive names it too, "Checking the folder Music…". The dev reset
reports connecting storage as one step of its own.

**Cancelling, and a setup bae was stopped partway through.** coven journals
each setup before its first write to storage, and from its point of no return,
creating the library in storage or recording changed access, a setup finishes
rather than undoing ([coven
§11.6](https://github.com/bae-fm/coven/blob/main/spec/coven.md#116-every-call-that-writes-to-storage-in-steps)).
A setup sheet offers Cancel while a setup runs until it reaches that point;
once the setup is past it, the sheet hides Cancel and stays to show the setup
finishing. Cancel undoes the setup between its steps, not in the middle of a
request, so the sheet says "Cancelling…" in place of the step until the setup
ends as cancelled, which shows nothing; then the sheet shows the provider's
screen again as it was entered. Closing the setup's screen cancels its setup
the same way. A setup bae was stopped partway through is undone as the
library opens if it hadn't reached that point, and otherwise finishes once
sync starts, which the library does at launch for it as for a library with
storage set up. While a setup runs, the Sync page says "Setting up your cloud home…"
in place of any state that names no problem; a library with no location
recorded yet shows that where Settings would offer setting up sync, and
Settings shows the location once the setup ends. The Sync page shows every
storage setup that ended undone, why with *Dismiss*, until the person dismisses
it or starts another setup. On Windows and Linux the notice reads *Setup
stopped* / *Your music stayed on this computer.*, with *Details*, which gives
why, and *Dismiss*. Starting a setup while another runs, a call still under way or
one from before that sync finishes, is refused, saying to try again once it
has. A cancel counts from the moment the setup's call starts.

Every library has its storage location to itself: S3 storage, a Dropbox
shared folder or a OneDrive folder
([coven §20.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#203-where-a-store-lives)).
coven can't tell how far an S3 access key reaches, so it takes every key to
reach all of the S3 storage, and every member of a Dropbox or OneDrive library
reaches all of its folder: a member of one library could otherwise delete
another's objects. Setting a new library up refuses a location holding
anything but that library's own folder and coven's marker naming it, with a
line saying to use empty S3 storage or a folder only this library uses.
Reconnecting, restoring and joining read only the marker, and refuse a
location whose marker is missing or names another library.

**Dropbox and OneDrive setup.** The person signs in through the browser, then
picks the empty folder the library lives in, in one folder picker for both
providers. The picker shows the folders to choose from, marks the choice,
offers *New folder…* and *Look again*, and identifies the folder if setup
found it held other files. Only the provider's facts differ. On Dropbox the
folder is shared so the household can join. The list is flat, and the picker
creates new folders at the top of the person's Dropbox and shares them.
On OneDrive, the picker names the current folder, lets the person open
its subfolders, and creates new folders inside the current one. On the Mac,
clicking the row chooses the folder, and the chevron opens it. VoiceOver reads
each folder as a button with the folder's name. Pressing the button chooses
the folder, and the *Open folder* action opens it. On Windows and Linux the folder
is a button that chooses it, and on OneDrive its chevron is a second button, *Open
folder*. There a folder's name keeps to one line, and a name too long for it is
cut in the middle. A long list of folders scrolls inside the picker. *New
folder…* shows a name field, and *Create* adds the new folder to the list and
chooses it, and Escape in the field closes it. Folders that share a name each
have their own row. An empty list says *No shared folders yet* on Dropbox and
*No folders here yet* on OneDrive. When a folder there already has the name,
the picker refuses it, leaving the list as it was, and shows a notice with no
background: *That name is taken*, with *Choose another name.* under it. The
picker says one reason for why its last call stopped, a taken name, a folder that
holds files or a failure, until its next call or setup. A folder that setup
finds holding files replaces the reason before it, and a setup that fails for
another reason says only its own. Set up
needs a chosen folder, and checks it first: a folder holding anything returns to
the list, saying the folder isn't empty and to choose an empty one or make a new
one, and that folder isn't set up until another
is chosen. On Windows and Linux that notice is *Folder occupied*, with *Choose an
empty folder or make a new one.* under it. The picker moves into a folder only once its folders have loaded; a
listing that fails leaves the person where they were and shows the failure.
If the top folder fails to list, the picker shows only the failure. On
the Mac *Look again* lists the top again after someone makes or shares a
folder elsewhere, and *Up* goes to the parent folder. coven holds the sign-in.
bae never sees its tokens. bae's Dropbox app has access to the whole
Dropbox because the household needs a shareable folder and Dropbox does not
share app folders.

**Cloud home rows.** On macOS, Windows and Linux, the Sync page's *Cloud home*
shows the provider first. S3 then shows the endpoint, when the library records
one, the region, the bucket, and the access key ID with *Replace key…* (§6.2).
Dropbox and OneDrive show the account, once coven has recorded it, and the
folder, when it has a label. iCloud shows the provider alone.

**The folder in Settings.** Every connection to a Dropbox shared folder or a
OneDrive folder reads the folder's name and web address as the signed-in
account names them, and coven records them with the location
([coven §20.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#202-the-providers-and-signing-in)).
Settings' Sync page shows that name as *Folder*, under the account, with
*Open in browser*, which opens the folder's page at the provider, on Windows
and Linux in the default browser; when no app on the device opens it, the
section says so, and the line stays until the person tries again. S3 and
iCloud show neither, and nor does Dropbox's App folder, which has no label. A
folder renamed at the provider shows its new name in Settings as soon as a
connection has recorded it, on a Mac and on Android.

**iCloud setup.** On a Mac, bae uses the Apple Account on the device and
keeps the library in its iCloud container, `iCloud.fm.bae.desktop`.
On Windows and Linux, bae omits iCloud and selects Dropbox when the
build offers it.

A device can hold several libraries, each its own coven store, and remembers
which it last opened. coven keeps each store under `~/.bae/stores/`; bae keeps
a library's cache in `~/.bae/libraries/<library id>/`, and this device's
settings for it in its database (Appendix C). One library whose
storage settings can't be read never hides the others: the list carries each
library with its settings or why they can't be read, shows that reason in
place of the account, and offers no Open for it. A store whose name can't be read is listed by its id
instead of failing the listing, with no Open either. Launch and switching
libraries pass over it. A switch to the next or previous library opens the one
after or before the active one among those that open, wrapping at the ends,
and does nothing when no other library opens. On a Mac, *Open Library* in the
*File* menu lists the libraries, and bae reads the list again when a library
opens, when the open library takes a new name and when bae becomes the active
app. When bae cannot read the list or the name, the menu keeps the last list.
The phones' Libraries screen lists every library on the device, in any state.
Switching keeps the open library until the next one has opened; a switch whose
open fails leaves the open library on screen with the failure shown over it.

### 6.3 How bae declares its tables

coven syncs only the tables it is told about. bae declares each library table
with:

- **its row identity**: a *shared key*, an id computed from the fact the row
  states (§2.6), or an *independent* id minted fresh for each row: releases,
  tracks, files, audio formats and segments, track credits and works, role
  credits, plays and playlists. A cover takes its release's id, and a rating
  its person and what it rates;
- **its audience**: every library table is in the store; `history` and
  `playlists` name theirs per row, and `playlist_entries` take their
  playlist's (§5.3,
  [coven §15.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#151-declaring-audiences));
- **whether it is an owner table**: `profiles`, `ratings`, `history`,
  `playlists` and `playlist_entries` are (§5.5);
- **the columns that reference a coven file**
  ([coven §17.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#172-files-and-references)),
  each with its binding
  ([coven §17.4](https://github.com/bae-fm/coven/blob/main/spec/coven.md#174-bound-and-trailing-references)):
  `file` on `release_files`, `original_file` on `covers` and `original_file` on
  `release_embedded_pictures` are trailing, so a
  write setting one goes out at once and other devices see the file on its
  uploading device until it is stored; `browse_file` and `large_file` on
  `covers`, `preview_file` on `release_embedded_pictures`, `file` on
  `release_file_previews` and `person_images` and
  `avatar_id` on `profiles` are bound, so
  a write setting one goes out only once its file is stored, together with it
  (§4.1): with coven's default limit of 1.5 MiB, except `browse_file` (4 MiB)
  and `large_file` (16 MiB).

bae declares its kinds of file when the store opens, each a coven
*namespace* with its kind and this device's cache budget (§4.3):
`release_files`, the person's own; `cover_browse`, `cover_large`,
`cover_originals`, `embedded_pictures`, `release_previews`, `person_images` and `avatars`, bae's own. Each file is downloaded when it is first read.

Appendix B lists every declaration. Every table bae creates is either
declared or listed as device-local, so a new table stays on one device only
when that was decided.

Two devices' edits merge cell by cell: an edit to a column the other left alone
survives, and of two edits to one column the later wins
([coven §8](https://github.com/bae-fm/coven/blob/main/spec/coven.md#8-merging)).

### 6.4 When sync stops

Sync runs in the background. A library opens and plays from its own copy
whether or not storage is reachable.

**The Activity button.** The button indicates when this device is sending
files, downloading offline copies or downloading metadata, which is the data
bae downloads about people (§2.3, *A person's data*). It also indicates any
problem the person has not dismissed from the Activity panel, even when files
are moving. Dismissing every problem clears that indication. The button shows a
spinner while files move or bae downloads metadata, whatever holds the queues.
When it does not spin, it shows a pause symbol while the upload or download
queue is held with at least one waiting release. A queue is held while the
Activity panel shows *Paused*, *Waiting for network*, *Waiting for Wi-Fi* or
its retry time in place of its count. Metadata that waits is no held queue and
does not make the button appear: the button shows the pause symbol for it only
while Activity is open. The button shows the warning mark while a problem needs
the person, beside the spinner or the pause when both hold, on every platform.
The button is absent when none of these conditions holds. A sync pass alone
does not make the button appear. On desktops an open Activity panel closes when
the button goes. Waiting metadata keeps the button of an open panel, so the
panel stays open until the person closes it, and MusicBrainz being busy does not
close it while the person reads it.

The button and each line of the Activity panel come from a live query of their
own, and each query returns what its view shows. The indicator's query returns
sync's failure, the full disk that stopped a write, whether the button spins (a
file is being sent, the download queue downloads a release, or people are left
to download and nothing makes the downloads wait), whether it shows the pause
symbol (it does not spin, and a queue with a wait has a line) and whether
metadata waits. The panel lists sync's failure and the full disk under *Needs
attention* from that query. A second query returns whether coven's sync state
says Syncing, which the Syncing changes line shows. The Uploading, Pinning and
Moving to This Mac lines each have a query that returns a row only while the
line's batch holds a release: the batch's done and total counts and what holds
the line's queue. The Downloading metadata line's query returns a row only
while anyone is left to download: the batch's done and total people and what
the downloads wait for. A change to one line reruns only that line's query. The
bars stay on their own stream.

Clicking the button opens the Activity panel, a popover on desktops and a sheet
on phones. The panel follows the Sync page's status and shows what the upload
and download queues hold. *Needs attention* comes first, with one entry per
problem. The app lists sign-in settings it can't read and, on desktops, a
library that failed to open while another stays open. Each entry gives the
title of the problem. The panel also lists a failure to read the sync state and
any sync failure. A sync failure offers *Open sync settings*, which closes the
panel and opens the Sync page, on iOS through Settings and its Library page.
The panel lists *bae could not save a change* when a full disk stopped a write
that nobody waited for, such as a scan's or the download queue's. bae lists the
first such write and adds no entry for later ones, and the entry stays until
the person dismisses it or the library closes. While sync's own failure is a
full disk, sync's entry stands for both. A failure to read the sync state stays
listed until that read answers again. On the Mac, iPhone, Windows and Linux
apps a failed read of a transfer line's bar stays listed until bae reads that
line's bar again, whatever the other lines' bars do. Android does the same for
the Uploading and Pinning lines, and lists no failed read for Moving to This
Mac, a line a phone does not have. bae draws no bar for a line whose last read
failed, even while the line's transfers progress, until it reads that line
again (§9.2). A file that can't move shows where the person can retry or cancel
it, on its release in Storage Manager, and a change that can't go out shows in
its change box, which offers *Dismiss* once the change has ended and no retry,
never in the panel. Nothing in the panel retries. A row shows no error:
clicking it closes the panel and opens the alert with what to do and the causes
(§9.6); on Android a tap closes the sheet and opens a dialog with the same
words and causes, and on iOS an alert. Each problem offers dismissal without
fixing it. The problem still shows where the person can fix it, and a problem
that leaves the list and comes back shows again. While a library is open these
problems show only there. Then *Transfers* lists each operation and its
progress. Syncing changes shows without a count while coven's sync state says
Syncing (a pass receiving or sending, a file a write waits for uploading, or
the next pass's turn with nothing holding it). Uploading ("1 of 2 releases")
comes next, then Pinning ("1 of 3 releases"), which opens the Pinning screen on
phones. The desktop also shows *Moving to This Mac* on macOS or *Moving to This
computer* on Windows and Linux ("0 of 1 release"). A move to this device
changes where files live for every device. A pin only keeps a copy on this one.
Every count of files is in releases. bae counts a release as done once all its
files are done. A file line's progress counts bytes transferred (for uploads,
the bytes the providers confirmed). A completed release contributes its full
size, an upload contributes its stored files and the shares of its files on the
way, and a pin or move-to-this-device contributes the share downloaded. bae
updates progress as transfers move and counts a finished file or release as
done once it records the file or release as stored. Android shows a counted
transfer bar in Activity, in Pinning or on the album page while it has a byte
measurement. A release removed from the library contributes no bytes. Each file
line's bar comes from its own live query and its own progress source (Uploading
from the upload queue's byte progress, and pins and moves to this device from
the download queue's progress for each kind), so a change to one line's batch
or progress recomputes only that line's bar. Progress updates while files
transfer, before the count changes. A batch is everything the queue has held
since it was last empty, so a count only grows, and it starts over once the
queue empties. Pinning and Moving to This Mac share the download queue but each
counts its own batch: the releases queued to pin, or to make local, since none
of that kind waited or downloaded. Uploading counts the releases with files
queued to upload; a cover or picture on its way counts in no line. A release
that leaves its batch without finishing, cancelled, failed or removed from the
library, stays in the count and never counts as done. A queue's hold (Paused,
Waiting for network, and for uploads Waiting for Wi-Fi or Retrying at its time)
stands in place of its count, as on the Storage manager's list (§4.2): the
upload line shows Paused while sync isn't running too. On the desktop each
queue's line ends in Pause, or Resume while the person paused that queue;
pinning and moving to This Mac are one queue, as in Transfers settings, so
their lines pause and resume together. While a queue's line shows, *Open
storage manager* under the transfer entries opens the Storage Manager. On the
phones the Pinning line ends in Pause or Resume too, and opens the Pinning
screen.

*Downloading metadata* comes last under *Transfers*, while anyone is left to
download (§2.3, *A person's data*). Its count ("3 of 12 people") and its bar
are in people, both from the line's own query: the bar is the done count over
the total. Its batch is each person bae has had to download data for since none
was left (`person_download_batch`), so each new person adds to its total and it
starts over once nobody is left. A person is done once bae has saved what it
was downloading about them. When something can never download, such as a
picture that is no image, bae logs it and the person counts as done. A person
removed from the library or merged into another leaves the batch. While a
merged person is still to be downloaded, the person they were merged into
counts in their place. While the downloads wait, what they wait for stands in
place of the count, the first that holds: *Waiting for network*, *MusicBrainz
is busy*, or *Retrying at 6:40 PM* once every person left waits to be asked
again. The line has no Pause, and its waits are no problem under *Needs
attention*.

With nothing to show, the panel says everything is up to date. The panel doesn't
offer *Retry now*: the Sync page's fix does.

**The Sync page.** On computers and phones, the Library page's *Sync*
control opens Sync. The Sync page shows
*Status*, the state in words, what happened, what to do, and the button
that does it, in that order. The page leaves out anything the state does
not have. For states listed below under waits or failures, *Last synced*
follows the status and any action. The line says how long ago sync last
finished, such as *2 hours ago*. On macOS, iOS, Windows and Linux it says
*1 second ago* when sync finished less than a second ago. The library's storage
settings (§6.2) follow the status.
coven gives the state
([coven §19.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#191-what-the-app-sees)),
and when several hold the first of these shows: Not synced, Removed from the
library, Device needs reset, New restore code, Update needed, Signed out, No
access, Folder missing, Clock is wrong, Cloud full,
Offline · unsent changes, Offline, Sync failed, Syncing…, Waiting to sync,
Synced. The apps share the Mac wording and buttons below unless a state
lists a platform difference. Lines and buttons say *this Mac* on macOS,
*this computer* on Windows and Linux, and *this device* on Android and iOS.

Every line that names the provider names the library's: the lines below use
Dropbox. OneDrive and, on Apple devices, iCloud use their own names. An S3
library reads *your S3 service* in place of the provider's name and *S3
storage* where the line names the place the library is kept.

- **Ordinary sync states.**
  - On macOS, Windows and Linux, bae shows *Not synced* for a local library.
    *This library is only on this Mac.* / *Set up a cloud home to
    invite people and use it from your other devices.*, with *Set up a cloud
    home…*.
  - On macOS, Windows and Linux, *Setting up your cloud home…* replaces
    the normal status during setup unless sync reports a problem (§6.2). *Creating
    the library in Dropbox.* / *Your music stays on this Mac until you move it
    to the cloud.*
  - Syncing…, only while coven sends or receives changes or files, with no
    line under it.
  - Synced, with no line under it. Synced covers data and files. A file still
    uploading is Syncing….
- **Waits and warnings.**
  - Waiting to sync while the provider asked bae to wait: *Dropbox asked bae
    to slow down.* / *Resuming in 42 seconds.*, the seconds counting down.
  - Waiting to sync after a failure that clears by itself, a network error or
    a server error: *Syncing with Dropbox did not go through.* / *Retrying in
    18 seconds.*, the seconds counting down, with *Retry now*.
  - On iOS a line that counts down wraps when it is wider than its row.
  - Waiting to sync while this device waits for another to save a fresh copy
    of the library: *This Mac needs a fresh copy of the library from your other
    devices, so nothing comes in or goes out.* / *Open bae on one of them so it
    can save one.*
  - A paused upload, or one held for the network, puts no state on the Sync
    page: Transfers shows it (§4.2).
  - Offline: *Syncing resumes when this Mac reconnects.*
  - Offline · unsent changes, while changes or files wait to go out, with no
    count: *Syncing resumes when this Mac reconnects.* / *Your changes stay here
    until then.*
  - New restore code, after a new restore code replaced this device's keys,
    naming the person's device that made it: *You made the new code on your
    iPhone.* (left out when an admin made the code, or this device has not
    read who did) / *Enter the new restore code to restore the library on this Mac. The restore
    discards any changes this Mac has not sent.*, with *Enter restore code…*.
    On Windows and Linux the line's last sentence reads *You will lose changes
    this computer has not sent.*
    Sync stays stopped until the person scans the code, and the scan restores
    this device as a new device that takes its place (below).
  - Update needed: *Another device uses a newer bae.* / *Update this one to
    keep syncing with it.*, with *Update…* (on Android and iOS, *Update*).
    Desktop apps use the same update check as About (Appendix C). Android opens
    bae's page in the Play Store. On iOS, bae opens its releases page on GitHub.
  - Signed out of Dropbox, and of OneDrive with its name: *Your changes stay on
    this Mac until you sign in to Dropbox again.*, with *Sign in to Dropbox…*.
  - Signed out of iCloud, on the Mac and iOS, while iCloud refuses the account:
    *Your changes stay on this Mac until you sign in to iCloud in System
    Settings.*, with *Open System Settings…*. On iOS the line reads *Sign in to
    iCloud in Settings to keep syncing.*, with no button: an app opens only its
    own page in Settings, not iCloud's. Sync starts again by itself once the
    person has signed in. When nothing opens System Settings, the section says
    *System Settings did not open.* under the button, under Cloud full too.
  - Signed out of iCloud on a device that holds no sign-in for the library's
    storage: *Your changes stay on this Mac until you sign in to iCloud again.*,
    with *Sign in to iCloud* (on iOS, the line says *on this device*), which
    sets the recorded location up again at once.
  - Signed out of S3, while storage refuses the library's access key: *Your
    changes stay on this Mac.*, with *Sign in to S3…* (on Android and iOS, *Sign
    in to S3*), which opens the same S3 key sheet as
    *Replace key…* (§6.2). The page keeps showing the recorded key's id, and a
    saved key shows the same line about deleting the old one.
  - For Dropbox, OneDrive and S3, a sign-in that expired reads the same as none
    saved.
  - A sign-in started from the Sync page that fails says why on the page, also
    when the sync state stopped offering the sign-in while it ran.
- **Failures.**
  - Removed from the library, when an admin removed this device: *An admin
    removed this Mac from the library, so it no longer syncs.* / *To reconnect,
    add this Mac from one of your other devices.*; when an admin removed the
    person: *An admin removed you from the library, so this Mac no longer
    syncs.* / *To reconnect, ask an admin to re-add you.* Both have *Remove
    from this Mac…* (on Android and iOS, *Remove from this device*).
  - Device needs reset, when another copy of bae replaced this device: *Another
    copy of bae replaced this device in the library.* (*this Mac* on a Mac,
    *this computer* on Windows and Linux), with *Reset from cloud…*.
  - Device needs reset, when data in cloud storage is damaged, so that coven
    refuses a change from another device, or an upload or other work of this
    device: *Some of the library’s data in the cloud is damaged and cannot be
    used.*, with *Reset from cloud…*. A retry reads the same bytes, so the page
    offers none. The reset discards this device’s unsent work, a refused upload
    among it, and loads the newest snapshot, which gets past a damaged change
    that the snapshot covers. Until a snapshot covers it, the reset device
    stops at the same change. It shows where Sync failed would in the order
    above.
  - No access to the cloud: *This Mac can no longer reach the library in
    Dropbox.* / *Ask the person who shared it to give you access again.*, with
    *Reconnect*.
  - Cloud folder missing: *The library’s folder is gone from Dropbox.* /
    *Restore it from Dropbox’s deleted files to keep syncing.*, and for
    OneDrive *from OneDrive’s recycle bin*. An iCloud or S3 library says only
    *The library is gone from iCloud.* or *The library is gone from S3
    storage.* Each has *Reconnect*.
  - Clock is wrong, for S3 only: *The storage service refuses this Mac’s
    requests because its clock is off.* / *Set the date and time automatically
    in System Settings.*; on Windows and Linux, *in the system’s settings*; on
    Android and iOS, *in Settings*. With *Reconnect*.
  - Cloud full: *Changes, new music and covers cannot upload until there is
    space in Dropbox.*, with *Open in browser* for a Dropbox or OneDrive
    library whose folder has a label to open. *Open in browser* opens the
    folder from the same storage location bae used to show that sync status.
    An iCloud library has *Open System Settings…* on the Mac, and no button on
    iOS: an app opens only its own page in Settings, not iCloud's. A library
    with neither a folder to open nor iCloud, such as an S3 library or a
    Dropbox library in the app's own folder, has *Retry now*, or *Reconnect*
    while sync also holds a failure until the person has fixed its cause. An
    S3 library reads *Your S3 service has no space left for this library.* /
    *Ask whoever manages it for more.* bae tries again by itself, waiting up
    to five minutes between tries unless the provider asks for longer, and
    syncs once there is space.
  - Sync failed, for any failure with no state of its own, always with a
    button. Sync holds some failures until the person has fixed their cause,
    such as a request the provider refused: their button is *Reconnect*, which
    starts sync again and tries at once. Every other failure has *Retry now*
    unless named otherwise, and bae retries it by itself too:
    - the device has no space: *There is no space left on this Mac. Free some
      space and bae will try again.*; on Android and iOS *This device is out of
      space. Free some up and bae will try again.*
    - bae can't read its saved keys: on the Mac *bae cannot read its keys
      while the keychain is locked.* / *Unlock it to keep syncing.*; on
      Windows and Linux *The system keyring is locked.* / *Unlock it to keep
      syncing.*; on Android and iOS *bae could not read its saved keys on this
      device.* / *Restart bae.*
    - the provider refused a request and retrying won't clear it, told as the
      provider told it: *Dropbox refused bae’s request (Invalid request).* /
      *If retrying does not help, restart bae.*, with *Reconnect*. When the
      provider gave no words, the line leaves out the parentheses
    - the library's database, the device's disk, decryption, an operation of
      coven's own, coven's copy of an image bae made (a cover, an artist
      image or an avatar) failing its check, or a bug in bae: *bae ran into a
      problem on this Mac.* / *If it does not clear, restart bae.*; on Android,
      *this device*
    - a start that failed: the line for the kind of failure the start met, such
      as *Could not reach the cloud. Check your connection.* for a network
      failure, with *Reconnect*.

A file that can't be uploaded, missing or changed since import, shows on its
release in the Storage manager, not on the Sync page.

The page never says "Sync stopped", "Checking sync…" or "Disconnect". Until
the status is first read it shows nothing in the block, and if it can't be
read the block says "Could not read sync status", with *bae could not read
this library’s sync status.* / *Restart bae.* The Library page's Sync row shows the state only, and the
Library row in Android Settings and the Library item in Mac Settings show
the state only for the waits and failures listed above.

The Sync page lists no pending records: the page's status says what stops sync,
a file's upload, pin, download or move shows on its release in Storage Manager,
a change the person made (an invite, a role, a rename) shows in its change box
where it happens, and what only waits for coven to retry shows nowhere but the
status's Waiting to sync.

A failed start never shows beside the state that a later start or storage
setup brought.

**Signing in again to the recorded storage.** A device has no way to drop its
storage sign-in and stay in the library: removing the library from the device
is how it leaves. Its credentials can still go missing on their own, such as
a keychain entry deleted by hand, while coven keeps the location it recorded.
coven then reports the state Signed out, with no cause
([coven F.4](https://github.com/bae-fm/coven/blob/main/spec/coven.md#f4-opening-closing-and-sync)),
and the Sync page shows it as it shows any sign-out: the recorded storage's
rows and the fix that connects that location again, never other storage: a
new access key for its S3 storage, the provider's sign-in for Dropbox and
OneDrive, iCloud's own setup for iCloud. A provider sign-in started there
shows its steps until it ends, and why if it fails, even while the status
offers no fix, as while the cloud home sets up. On macOS, Windows and Linux,
the Sync page shows *Not synced* and offers cloud setup when the library
has no cloud home.

The Sync page's cause names no file. A release's files upload as trailing
files, which never reach coven's sync state, so no state a pending record
names is about a release file: the line for a file that is missing, changed or
refused to bae says so without a name. While a library is
restored or joined, its waiting list names each record by what it is about,
such as an operation or the connection, and a file as a file, since no library
on this device names it yet. In the upload list a file's row already names it,
so its record there says only why it waits.

**Files another device hasn't uploaded.** A row references its coven file from
the write that stages it
([coven §17.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#173-staging-a-file)).
Ana's Mac imports an album to storage and uploads its files over the next
hour; her phone shows the album at once, each row referencing its file, which
coven records on the Mac only until the last of the album's files is stored
and one write switches them all to storage. Until then the phone can't read
the files, and can't tell an upload still running on the Mac from a release
the Mac keeps local: either way the release reads as on Ana's Mac (§4.2), and
a picture this device cannot read appears as missing, as does a picture
that is still loading. bae does not report progress for the picture or
mark an album or track as on its way. No device waits for another's upload,
and a read of a file that fails leaves nothing pending, so no pending record
is about another device's upload.

Ben's laptop has two problems: Dropbox wants him to sign in again, which the
Sync page's status names, with a *Sign in* button, and a file of his vinyl rip
moved before it uploaded, which its release's row in Storage Manager names.
*Sign in*: bae signs in with the access the library's folder needs, then
connects that location again. On a library in
S3 storage, *Sign in* asks for a new access key for that S3 storage instead, the same
form Settings shows a device that lost its key, and connects the S3 storage again
with it. The release's row
offers to restore the file: put it back where it was imported from, and coven
retries the upload. A file that changed instead stops its release's move to
storage, and its row offers *Cancel upload*, which ends the move and
leaves every file of the release on this device only (§4.2). A pin the download queue couldn't
finish offers *Retry*, which queues the release's pin again, the failed entry
in its place or the release anew if it left the queue (§4.3). bae never asks for a storage
administrator's credentials: the person makes and deletes S3 access keys in the
provider's console, and no record asks them to delete one
([coven §14.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#143-s3-access-keys)).
A wait the person can't help, such as for another device to come online,
offers nothing.

- **A removed device.** When this device, or its person, was removed from the
  library, its sync state is Removed from the library, and the Activity panel
  lists sync's failure as "This device was removed from the library.", with
  its details behind the row. Resetting would
  register the device again under keys that no longer count, asking storage to
  take back a device the library removed. A phone whose join the library's
  history refused to admit, which only a faulty or hostile writer can cause,
  was never in the library: coven stops it for good, and bae shows it as a
  removed device, in the same words, with Removed from the library as its
  sync state
  ([coven §13.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#132-adding-a-person-invites)).
- **New restore code.** When a new restore code replaces this device's keys,
  this device stops syncing, and its sync state is New restore code, naming
  the device that made it when it is one of the person's own (§6.4, *When sync
  stops*). No device can send the changes this device has
  not sent: coven refuses every write signed with the keys the new code
  replaced
  ([coven §12.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#123-replacing-a-members-keys)).
  So the state says, before the scan, that the restore discards them.
  *Enter restore code…* opens the restore screen, where the person pastes or scans
  the new code, on the Mac, on Android and on iOS. On macOS, Windows and Linux,
  bae closes the library before it shows that screen, Settings says *No library
  loaded*, and going back from the screen opens the library again. Before any
  sign-in, coven checks that the code restores this library; another library's
  code, or an invite, changes nothing. coven then restores this device with the code: a new device
  loads the library beside this device's copy, takes its place once it has
  loaded, and starts without the changes the old copy had not sent
  ([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).
  A scan that fails before the new device registers, such as one of an older
  code or with storage out of reach, leaves the library as it was: the scan
  screen says why, an older code saying that the code from the other device
  restores the library, and the person can scan again. A restore that stops
  after the new device registers stays unfinished until the person finishes
  it (below).

"Synced" means coven finished a pass and nothing is pending. Until the status
has been read the line says it is checking rather than claim the library is
synced. A screen's first read of the library's own database lands at once,
so nothing stands in for it, neither a spinner nor a line, until its rows
arrive, and a failed read shows why in its place: the library's lists and
detail pages, search, downloads, the Storage manager and its inspector, an
import folder's draft and imported release, what is waiting, what sync is
doing, and who is in the library. A local action that ends at once shows no
spinner either, its control only disabled while it runs: deleting a saved
restore code, saving the MCP and Subsonic servers' settings, and the
invite form reading where the library is stored, whose access fields show once
it has. While Android removes a release's download, its control says so.

A list's read that answers another list's rows or count, which core never does,
is a bug: bae reports it, logs it at error level and fails the read. The list
shows its failed read in its rows' place, as for any other failed read. On the
iPhone and Android the list reads again when the person leaves it and comes
back. A media browser's request that waits for such an answer fails.

- **Launching offline.** A failed connect at start-up opens the library with
  sync not running, and the Sync page says why, with *Reconnect* as the fix,
  which starts sync again. A reconnect runs to its end when the person leaves
  the page, and on iOS one that fails after they left shows in an alert,
  *Could not reconnect sync:* followed by why. Core offers it after a failed
  start with storage set up on this device, whether or not sync runs, and while
  sync runs and a failure waits for the person to fix its cause: No access, Folder
  missing, Clock is wrong, a Sync failed that sync holds, and a Cloud full with
  no page or setting to open while sync also holds a failure. The apps show it
  where core offers it. A running loop retries any other failed pass by itself,
  and with no storage set up on this device there is nothing to start, so signing
  in again to the recorded storage is the way back instead. A start that breaks on a
  bug is reported as one and shows on the line the same way. Why the start
  failed is a row of a host table (`sync_start_failure`), whose rows coven
  keeps in this process's memory, so no attempt outlives the process that
  made it. bae deletes the row as each attempt to start sync begins: a
  reconnect's, the start as the library opens, and each storage setup call,
  which starts sync inside coven, signing in again among them. A failed
  attempt puts its own row in place of the old one, and an attempt that
  succeeds leaves no row, even when its passes end the way the last one's did.
  A reconnect can also fail while sync runs, such as when this device lacks the
  newest store key, and the line then shows that failure until a later attempt
  succeeds. The row holds the failure's class, and
  for a storage failure coven's reason with what that reason names (the
  access a sign-in lacks, a size and its limit), each in a column of its own,
  so the line words it as it words the same failure from a pass. A read
  whose bytes changed on their way to this device, which coven tells by two
  reads of one stored object disagreeing, is worded as data damaged on its
  way here, not in storage. A panic in coven's own storage work is a bug,
  kept as `internal`, never as a storage reason; so is it anywhere else bae
  words a storage failure, a pending write's or a pass's among them. A start
  fails only in the classes coven's sync errors map to, or as a bug; a class
  outside them is refused as a bug rather than kept.
- **The network coming back.** Each attempt that finds no network backs off
  longer, up to five minutes. While Ana's phone is locked and idle, Android's
  Doze mode blocks bae's network (App Standby does the same to an app left
  unused), so every pass and upload fails that way; once she unlocks it
  the network is back, but the next attempt would still be minutes away.
  coven watches the device's network itself while a library is open, and the
  apps report nothing: when the device gains a usable network or moves to
  another, Doze or App Standby ending among them, coven ends every wait whose
  last attempt got no answer from storage and runs a pass at once; a wait
  after storage answered, such as with a server error, keeps its time
  ([coven §6.7](https://github.com/bae-fm/coven/blob/main/spec/coven.md#67-waiting-and-retrying)).
- **Retrying now.** Pulling the library down to refresh on a phone asks to
  retry everything now: every ordinary backoff ends, whether storage
  answered the last attempt or not, and a pass runs
  ([coven §6.7](https://github.com/bae-fm/coven/blob/main/spec/coven.md#67-waiting-and-retrying)).
  A cover another device has just uploaded comes down at once instead of
  after its download's backoff. Each wait keeps its count, so a retry that
  fails again waits longer. Provider cooldowns, failures that never retry,
  and waits for the person's own action hold. bae's own triggers, such as
  opening a library, only ask for a pass.
- **How the retry went.** The Sync page indicates that the retry is in
  progress until the first pass after the request ends, however long that
  takes. The page also says what sync is doing during the wait. A pass already
  running when the person pulls doesn't count: it read the store before they
  asked, so the next one answers. If the retry didn't sync, the reason shows
  once it's known: on Android a snackbar, whose *Retry* asks again. The reason
  is the pass's failure, such as being offline; the provider asking every
  request to wait, with the date and time it ends, after which sync goes on by
  itself; or that sync isn't running. A pass held by such a wait, or by a
  failure only the person can clear, answers at once. The Sync
  page's *Retry now* waits for the same answer and shows a retry that didn't
  sync where it is on macOS, as a snackbar on Android.
- **A newer schema.** Data written by a newer app needs an update;
  reconnecting can't fix it.
- **Pausing** stops uploads of release files and keeps their place, across
  restarts too. A cover, artist image or avatar goes on uploading: the write
  naming it waits for it (§4.1).
- **A cover, artist image or avatar that can't upload** fails as a release
  file's upload does. bae never removes the image to let sync go on: a failure
  coven retries by itself, such as a full account, waits and retries, and one
  only the person can fix, such as refused credentials, waits for them, its
  pending record showing it. Meanwhile coven holds the write naming the image, and
  every later write of this device, and sends them once it has stored the
  image. That image's pending record names the image as the file holding sync.
  coven sends a release file's row without waiting for its upload, so the
  upload holds no write and its record names no holding file.

**Resetting a device.** Opening can fail because bae can't use this device's
copy of the library's data, such as a damaged database file or a schema that
doesn't match the app's (the failure's Details name the object that differs),
and sync can find that another installation replaced
this one
([coven §19.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#193-another-copy-of-the-same-device)),
which coven reports as the last pass's failure, or that data in cloud storage
is damaged. There, and only there (a copy
behind another installation resets at once, below), bae
offers Reset from cloud: load the library from storage again under a fresh
device id. A failed open offers Reset from cloud only when the library has
storage to load the library from, beside the failure, where the app shows it
(§5.6). A failed open whose database is busy offers *Retry* and no reset.
Before bae resets, a warning says
that bae will discard edits on this device that haven't synced. bae warned
the person before they chose, so bae shows nothing after; bae doesn't
present coven's reset notice. When sync finds either, the Sync page says why
on each platform and offers *Reset from cloud…*. On Android and iOS that
button opens the alert below over the page. On macOS, Windows and Linux it
opens a screen that says why and offers *Reset from cloud…* again (on Windows
and Linux it is titled "Device needs reset" and says "Another copy of bae
replaced this computer in the library.", or for damaged data "Some of the
library’s data in the cloud is damaged and cannot be used."; on a Mac it is
titled "This device cannot sync." and says "Another copy of bae replaced this
Mac in the library.", or the same line for damaged data). On a Mac, Windows
and Linux, the screen that a failed open's *Reset from cloud…* opens is
titled "Could not open" and says "Something is wrong with this library’s
data." Either way, *Reset from cloud…* opens an alert (a dialog on Android, a
confirmation dialog on iOS), titled "Reset from cloud?", which gives the
warning, with *Reset* and *Cancel*. On macOS, Windows and Linux, *Reset*
closes the open library before it resets it, and the library shows again once
the reset finishes. Leaving the screen without resetting, by
*Cancel* on a Mac, Back on Android or a swipe from the screen's leading edge
on iOS, returns to the open library, to the Mac's library list, or on a phone
with no library open, to onboarding. A reset that fails shows the reset
screen, saying "Could not reset from cloud", with *Retry* when its category
offers one (§9.6), which resets again without the warning the person already
accepted. A reset
that fails because Dropbox or OneDrive refused the saved sign-in instead says
that the device is signed out of that provider, such as "Signed out of
Dropbox", and offers *Sign in again…*: it opens the provider's sign-in, then
resets, also without a second warning. A sign-in that the person declines, or
leaves until it times out, fails the reset with *Retry*, which resets with the
refused sign-in and so offers *Sign in again…* once more. On macOS, Windows
and Linux, bae shows "Signing in to Dropbox in your browser…", naming the
provider, with *Cancel* while it waits for the sign-in. *Cancel* gives the
sign-in up and returns to the screen the reset started from, with its failure
and *Sign in again…*. A reset
that began before the cancel reached it goes on. On Android and iOS,
closing the provider's page leaves the failure on screen. A reset
fails as a busy database when another handle holds the library's copy, and as a
local file (G.1) when the file system refuses a change to the library's files,
such as while another process holds a file. Each cause can go away, so bae
offers *Retry* for both. A restore and a join class these failures the same way.

**A copy behind another installation resets at once.** When sync stops with
coven's reason *Device ID in use* (this copy found another installation of
its device, such as a restored backup or a cloned disk, using its device id,
and this copy is the one behind), bae asks nothing. bae then closes the open
library, which stops
playback for the few seconds the reset takes, and calls coven's reset, showing
the reset's steps on the screen a reset shows. The reset registers this copy as
a new device of the same member and replaces nothing, so the other
installation keeps its id and keeps syncing. When the library opens again the
app shows one notice: "Another installation of this device had newer changes,
so bae reset this device’s copy from the cloud.", then "bae did not keep N edits that had
not synced." when N is above zero, then "bae did not keep M files that had not
uploaded." when M is above zero, each with its own plural forms in every
language. The counts are the edits and files coven's sync state says this
copy had not sent, and with none unsent the app shows no notice. A reset
that fails shows "Could not reset from cloud", with *Retry*, which resets
again, when its category offers one: a phone and the Windows and Linux app show
it on the screen that offers Reset from cloud, and a Mac on its welcome screen.
Each offers *Sign in again…* there instead, as above, when the provider refused
the saved sign-in. A later try that opens the library shows the notice. On
Windows and Linux, a decision that comes while bae quits waits for the quit. A
quit that ends bae resets nothing. A quit that stops and leaves the library open
resets the copy once that library shows: when its playback save fails, when the
person picks the open library in *Open Library*, and when the person picks
another library whose open fails, and Activity still shows why that open failed
after the reset. While the picked library's locked keychain or unfinished
restore takes the window, the reset waits until the open library shows again. A
quit that stops because the person opens another library resets nothing. When
another installation replaced this device, or the member's keys changed, bae
still asks before it resets. The reset starts at most once for each open
library, and a library that closes first resets nothing and shows nothing.

**A reset or restore that stops partway.** A reset, or a restore with the
person's current code, loads the new copy beside this device's copy, records
itself, registers the new copy's device, then swaps it into place. If it
stops once it recorded itself, by a failure or when the app quits, the
library waits for it to finish
([coven §19.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#193-another-copy-of-the-same-device)).
bae still lists the library, under the name the new copy loaded, with the
call that began it, and opening it fails with that call's own line:
"Restoring this library on this device did not finish." or "Reset from cloud
did not finish." Coven keeps what finishing needs on
the device: a reset's device name, and a restore's code, its S3 key inside
the code, and its provider sign-in. A reset goes on with the library's own
sign-in. So bae finishes either without the code or a sign-in, and so does
running the call that began it again, unless Dropbox or OneDrive refuses the
sign-in coven kept. Then finishing needs a new sign-in. A restore takes it
with the code, from the provider the code names. For a reset, bae signs in to
the provider of the library's location, then finishes the reset through
that sign-in. The other call is refused before anything changes: a reset would load
a restore's library under the keys the restore replaced, and a restore would
delete the copy a reset keeps.

The apps show such a library with that line, in red, where they list
libraries that can't open: the Mac's library list, and the Libraries screen
on phones. Its row offers *Finish restoring* or *Finish reset from cloud*, and that,
or opening the library, such as at launch, finishes it at once: finishing
needs nothing from the person unless Dropbox or OneDrive refused the sign-in
coven kept, and the library can't open until it is done,
as a join under way goes on at launch (§5.6). A reset finishes on the screen
a reset shows, with no warning, which the person accepted when it began; if
it fails, the screen says why and *Finish reset from cloud* tries again. When
Dropbox or OneDrive refused the sign-in coven kept, the screen says that the
device is signed out of that provider, such as "Signed out of Dropbox", and
offers *Sign in again…* in place of *Finish reset from cloud*: it opens the
provider's sign-in, then finishes the reset. A restore
finishes on the screen that asks for the person's current restore code,
which shows how far it has come and offers *Cancel*. If it fails, the screen
says why and the code finishes it too, signing in to the provider again, as a
refused Dropbox or OneDrive sign-in needs; *Cancel* while it signs in gives up
only the sign-in, and the restore stays to finish. A reset under way can't be
cancelled, so finishing one offers no *Cancel*, apart from the one macOS,
Windows and Linux offer while bae signs in again first. The Mac's screen offers
*Close*, which
leaves the reset waiting. Cancelling a restore before
its new device registered gives it up, and this device's copy is the library
again; after, coven keeps it, and the cancel shows "The restore cannot be
cancelled: this device was already added to the library. Finish restoring to
use the library." Going back leaves the library waiting and returns to the
open library, to the Mac's library list, or on a phone with no library open,
to onboarding.

**Lost values.** When two devices edit one cell and one edit is replaced
unseen, coven records a lost value
([coven §8.2](https://github.com/bae-fm/coven/blob/main/spec/coven.md#82-lost-values)).
bae shows none and dismisses none. coven keeps each one, and any file it names,
until an app dismisses it, so nothing is gone while bae doesn't show them.

**The keyring.** The library's encryption key lives in the system keyring. A
keyring that is locked right now, by a locked session or a sleeping display,
is told apart from a broken one: bae asks again after unlock instead of
reporting the library unusable.

**Backups of the phone.** Android's backup and its transfer to a new phone
leave out every library and its stores and the keyring: they are this
device's, and a copy elsewhere would be a second copy of it (coven's
[§19.3](https://github.com/bae-fm/coven/blob/main/spec/coven.md#193-another-copy-of-the-same-device)).
The restore code saved in Block Store goes with the backup, so a phone set up
from one lists it on its first screen (§5.6).

**Removing a library from a device.** Dan stops using his old laptop. Removing
Household from it first removes the laptop from the library, then deletes its
directory and the secrets the laptop keeps for it; the library stays in storage. Leaving
is an admin entry, so it needs storage. Offline, removal says so and waits
rather than deleting the local copy and leaving a device listed that will
never come back. A library that doesn't sync was never synced: it has no
members to leave and exists only on this device, so it is deleted at once, and
the Mac calls that **Delete**, never Remove. If the laptop has left but closing
its copy then fails, coven discards the closed copy without opening it, and the
removal goes on to delete bae's files for it. Only if that discard fails too does the removal
fail, saying the laptop left the library and its files are still on it.

- **The confirmation.** On a Mac, Remove asks "Remove “Household” from this
  Mac?", naming the library, and Delete asks "Delete “Household”?"; on Android
  Remove asks "Remove “Household” from this device?", and on iOS "Remove
  “Household” from this iPhone?". Remove says
  "The library will remain in the cloud and on your other devices." Delete says
  the library isn't synced, so it will be deleted for good, and that the audio
  files stay in their folders. The first screens on a Mac, on Android and on
  iOS ask this way, and no platform's Settings removes the library. A
  phone's Libraries screen offers the same menu on each row: removing the
  open library closes it first, then the first screen shows and asks. On a Mac, a library that
  doesn't sync offers *Delete* in place of *Remove*. No platform
  asks the person to unlock the device first: the confirmation is the only step.
  *Remove* leaves the library in the cloud and is the Mac alert's default.
  On a phone's first screen no library is open, so a library that opens is
  opened to count what it hasn't sent and again to leave its store. Its row
  shows each step and offers no menu during removal. A phone can remove a
  library that cannot open, as on a Mac. A removal that fails, or the count
  before it, shows an alert on a Mac and iOS and a dialog on Android, "Could not remove
  “Household”", with the error's line, *Retry* and *Cancel*: *Retry* counts and
  asks again, or runs again the removal the person confirmed, and the row goes
  back to its name; one that left the store but not this
  device's files goes on to the screen that finishes deleting them. On a
  phone's Libraries screen, a dialog says why the files remain instead, with
  *Retry*, which finishes deleting them, and *Cancel* when core says another
  try can work, or *OK* alone; the open library stays open. While that *Retry*
  runs, the iPhone shows the finishing's steps in place of the list of
  libraries, and a try that fails opens the dialog again with its new reason, on
  the Libraries screen that shows then or else on the next one. A removal asked
  for while that *Retry* runs, as from the open library's sync page, is counted
  and asked about once it ends. bae runs one removal at a time. On a Mac,
  Windows and Linux the other rows stay on while a count runs, and another
  *Remove*, *Finish removing* or *Discard…*, or leaving the first screen, before
  the count ends drops that count's question. A removal that fails there is said
  as it ends, before the lists are read again.
- **Unsent edits.** Dan's laptop still holds edits it hasn't sent. Before
  removing, bae asks coven what this device hasn't sent, and the confirmation
  says so: it leads with "Unsent changes will be lost", which a Mac's alert
  puts at the start of its message. The library keeps running while
  bae asks, so *Cancel* changes nothing; for a library that isn't open, bae
  opens its store just long enough to count. If Dan confirms, the laptop
  leaves without sending them. Refusing instead would tie his removal to
  uploads that may be stuck; the confirmation lets him decide.
- **What the removal shows while it runs.** Leaving waits on storage, and
  deleting a large cache takes a while, so a removal reports each step as it
  starts: stopping
  the desktop's servers, playback, and identification and import, ending the
  library's background work, leaving the library, then deleting this device's
  files. For an open library, the apps name each step on the waiting screen.
  For a closed library, the row names each step and offers no menu while the
  removal runs. On the Mac, the other libraries' rows draw dimmed while it
  runs, since none of them can be opened or changed until it ends. The row
  names the steps for opening to count changes, then
  the steps for removal. For a library that cannot open, the row reports only
  leaving the library and deleting its files.
- **A library that can't open.** A library whose settings or name can't be read, or
  whose reset or restore stopped partway, can't be opened to count what it
  hasn't sent, nor to leave. Its confirmation says it can't be opened, so any
  changes on this device that weren't sent are lost. Removing it deletes it
  from this device without opening it, through coven's delete of a closed
  store: the secrets this device keeps for it and its directory, then bae's
  files and the record, as in any removal. The device stays among the
  library's members until it is removed from them (§5.6). For a reset or
  restore that stopped partway, the delete takes both copies, the one the
  call loaded and the one it replaced, so giving up on the call is the other
  way out of it.
- **A leaving that stops partway.** Once the device's leaving is under way
  in storage, coven's delete only goes forward: if it fails there, as when
  storage refuses the answer, the library stays on the list as being
  removed and says "Removing this library from this device did not finish."
  coven refuses to open it. Its row offers *Finish
  removing* in place of *Open*: coven opens the library and goes on as the
  removal would, publishing the leaving if it hadn't, and bae's files and
  the record follow as in any removal, its steps shown on the row as a
  removal's are. On Android, opening such a library, or a removal of the
  open library that stops this way, lands on a screen with that line and
  *Finish removing*. Opening it from anywhere else fails with that line. A
  restore or reset of it is refused the same way. *Remove* deletes it
  without leaving, as for any library that can't open.
- **Signed out of the library's storage.** A device that holds no
  credentials for the library's storage can't tell the library's other
  devices it left, so removing the library is refused before anything
  changes, saying "Sign in to this library's storage again, then remove
  it."
- **A removal that stops partway.** bae and coven can't commit together, so
  bae writes a record of the removal in its own directory before coven
  deletes the store, and deletes the record last. A removal that stopped is
  found from its record, never from bae files that coven's store list lacks:
  a library hidden from that list, by unreadable settings or a first restore
  or join cut off partway, still exists. A failed deletion of a removed
  library's files offers *Retry*. At launch bae shows a recorded
  removal whose store coven no longer lists, with *Retry* when asking again
  can get past the failure (G.1), and opens no library while it shows.
  That library already left its store, so it offers no *Reset from cloud…*.
  *Retry* deletes only what is left on this device; it never tries to leave
  again. While it runs, the screen reports progress through earlier removals,
  counted by removal. Before the first step, the screen says it is removing
  the library. On a Mac, Windows and Linux, the welcome view keeps the notice
  while it runs, its *Retry* off, with those steps under it. A *Retry* that
  succeeds clears the notice, and one that fails replaces its reason. *Retry* is
  also off while another library is removed, and on a Mac while one is counted.
  A record whose store coven still
  lists stopped before the delete: it is cleared, and bae says the library is
  still on this device, with nothing to retry.
- **The restore code stays.** The restore code and S3 key coven saved in iCloud
  Keychain are Dan's, not the laptop's, and every one of his Apple devices sees
  them. Removing Household from the laptop keeps them: his other devices still
  offer restoring it, and so does the laptop, now that it no longer holds the
  library (§5.6). They are deleted when Dan leaves the library, by one of his
  devices as it applies his removal, whether an admin removed him or he removed
  himself, or when he deletes the code from the iCloud Keychain list (§5.6)
  ([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).
  On an Android phone the code coven saved in Block Store is that phone's
  own, and removing a library from the phone keeps it too: the phone's first
  screen offers restoring it. It goes when Dan deletes it from that list, or
  when the phone applies his removal from the library.

---
## 7. Playback

Playing a record well means more than decoding files. An album should play
without gaps where it has none, stop where the record has to be turned over,
keep its hidden pregaps, and sound as loud as the next one. And a device should
play from its own disk, the cache or storage without the listener knowing.
This section covers the queue (§7.1–§7.2), how tracks join (§7.3–§7.4),
loudness (§7.5), where the audio comes from and goes to (§7.6–§7.7), and what a
device remembers (§7.8).

### 7.1 The queue

The queue has two parts: *Up next*, then what's *playing from*.

On macOS, Windows and Linux the side pane beside the library shows the queue,
the playlists or History (§5.3), with the tabs *Queue*, *Playlists* and
*History* and *Close*. Each tab comes back as the person left it, with its open
playlist or whose plays History shows, also after the pane was closed. The
Queue tab starts with the now-playing card, which shows the playing track, its
position and *Play* or *Pause*. The card has no artist line when neither the
track nor its album credits an artist. A click elsewhere on the card opens the
playing album at the track and leaves the pane open. For a track the library no
longer has, a click on the card does nothing. When the library loses the track
after the card offered the click and before the person clicked, bae says that
something went wrong.

Ana plays her CD rip from its third track. The release becomes what she is
playing from, with the cursor on track 3. She then adds two tracks of Ben's
download to Up next:

```
now playing   Album Title, track 3          (from the release)
up next       Ben's track 1, Ben's track 5  (played first, then gone)
playing from  Album Title, tracks 4–11
```

When track 3 ends, Up next drains first, then the release continues at track
4. While the next track loads, the now-playing bar, the queue's now-playing
card, the full player on Android and iOS and the system's media controls show it, with its
title, artists and cover, so the app shows a track at every moment of a track
change.
The album's track list identifies the track loading, and Go to Now Playing
opens its album. On a Mac, Windows and Linux each queued track shows its cover,
title, artists, album and length, with no number. Remove from queue appears
while the pointer is over its row, and a double-click on the row skips to its
entry. On Android and iOS each queued track, and the track playing, is
the track row with the track menu (§5.3), and *Remove from queue* is in the
menu of each queued track. On a Mac, Windows and Linux a queued track's context
menu is the track menu (§5.3) with *Remove from queue* added; its *Play* skips
to the entry, and *Play next* and *Add to queue* add the track again as a new
entry. Core gives each queue entry its track as every list that shows
tracks does (§9.7), beside the entry's id.

What's playing from is a release, several releases in the order chosen, a
list of tracks in the order it was sent, or the whole library. The queue's
heading for it says which: "Playing from" and the album's title for one
release, "Playing from" alone for several, "These tracks" for a list, and
"Your library" for the library. The queue keeps
which of the four it is, and the release when it is one; which releases
several were, or which tracks a list named, is the tracks they filled. A play
of several of which only one has tracks plays that release. A list of tracks
plays from the track at the index it names, with the tracks before it behind
the cursor; it leaves out any track the library doesn't hold and plays a track
named twice twice. A start the list doesn't have, or a start track the library
doesn't hold, plays nothing. Albums picked together in the album grid, played, queued or
dragged to the queue, go in the grid's order under its sort and grouping,
whatever order they were picked in. Its rows are filled once, when playing starts; after that they
can be removed and reordered but never grow. A release named twice among
several plays twice. Removing the playing row leaves the track after it
next. Once its last row leaves, removed or its track deleted from the
library, nothing is playing from. Every entry, in Up next or what's playing
from, is its own, so the same track queued twice is two entries, each
removable, reorderable and skipped to on its own.

| Command | Effect |
|---|---|
| Play a release, from a track or shuffled | Up next is cleared; the release is what's playing from |
| Play a list of tracks, from one of them or shuffled | Up next is cleared; the list is what's playing from |
| Play next / add to queue | tracks go to the front or end of Up next |
| Remove, reorder, skip to | acts on one entry, within its own part |
| Clear up next | empties Up next only |
| Clear playing from | drops what's playing from; the current track plays on, then Up next, then playback stops |

bae offers *Shuffle library* while the library holds a track.

A spoken request to play something ("play" and a name, from a car's controls)
plays the first track the library search finds, else the first track of the
first album it finds that has a track on its main release. The search says
which, and nothing plays when it finds neither. Each page that Android Auto
shows of the albums, the composers, a composer's page, an album's tracks, a
work's children or the albums a search lists shows, after every write, exactly
the rows at the page's places, including after a write that moves a row across
the page's first place, and none for a page past the list's end.

Every play (a release, several, a list of tracks, the library shuffled)
answers whoever asked with what it did, and the app shows it in words unless
it played everything named:

| Answer | Meaning |
|---|---|
| Playing | everything named plays |
| Playing without releases | those of several releases that hold no tracks are left out; the outcome carries how many, and the line says it |
| Playing without tracks | those tracks of a given list the library doesn't hold are left out; the outcome carries how many, and the line says it. A play of tracks the person picked (§2.1) leaves out the ones the library lacks and says nothing of them |
| Nothing to play | what was named holds no tracks; the queue is as it was |
| Start track gone | the track to start from is no longer on the release or in the library, or the list has none at its index; the queue is as it was |

A reorder names the entry and the entries above and below the place where the
person dropped it. bae puts the entry above the one below that place. When that
one has left the part or playback has reached it, bae puts the entry below the
one above. When both have, bae puts the entry first in the part, because
playback takes entries from the front. A reorder of an entry that has left its
part, or of a track that playback has reached, moves nothing. A reorder answers
whether it moved its entry.
A remove, a skip to an entry and either clear answer too: a remove or skip
whose entry is no longer in its part changes nothing and answers that it is
done, and a failed write answers its error. So does every other queue command:
play next, add to queue, adding a release, insert, repeat and shuffle answer
once they are done or why they are not. Each of these answers arrives after the
app has the queue's new rows (§11.1). When a queue command requires positions
and finds none, bae returns an error and leaves the queue unchanged. The app
shows a failed write's error. When the queue can't say what plays next or can't
record the move to
it (Next, Previous, a track ending, a side's pause ending, the playing track
deleted), playback stops with an error shown. It shows nothing for a command that changed nothing because the queue
changed: that is rare, and the screen already shows the queue as it now is,
so the gesture just ends.

When shuffle turns on or off, the queue keeps showing the rows of the old order
until the new order's count and first rows arrive, so the list never empties
between the two.
On Windows and Linux, the queue opens the upcoming rows and count while the
pane shows a playing context. The pane closes those reads when the context
ends or the pane closes.

While a queue entry loads, the Mac and the app on Windows and Linux show gray
shapes in place of the track row's cover and two text lines.

When the read of what's playing from's tracks fails, the rows it hasn't read
stay placeholders, and under them the queue says it couldn't read the rest,
with *Details* and *Retry*, which reads them again. Turning shuffle on or off
opens the list in the other order, and the new list shows no failure of the old
one. On Windows and Linux the heading of what's playing from and that message
show also when not even the count of its tracks was read; a Mac then shows
neither.

On Android, the system's playlist (the notification, the lock screen and
Android Auto) is the current track, then Up Next from its first track, then
the tracks after the current one in the order of what's playing from, at most
100 in all, and it follows the queue as it changes. When bae can't read those
tracks, the queue screen shows its error in place of the rows until it can
read them again.

Dragging a row in the queue sends nothing until it is dropped: the drop is the
one reorder, however many rows the held row passed. On a Mac, Windows and
Linux, the dropped row shows once, where the person dropped it, while bae
stores the move. When playback moves on during the drag, the drop still moves
the row the person dragged. On Android and iOS a long press opens a row's menu
and moving the held row moves it, and a tap on a row skips to it and closes the
sheet. On iOS, when a second finger adds a row to the drag, the drop moves the
row the person lifted last. While the person drags, the
queue indicates where the entry will land. On a Mac, Windows and Linux it gives
no indication if the entry would stay where it is or if bae has read neither
row beside the gap. There the entry lands above the row under the pointer while
the pointer is above that row's middle, and below it otherwise. There an entry
moves only within its own part, and an entry of what's playing from dropped on
Up next adds its track to Up next at that place. Tracks and albums dragged from
elsewhere go into Up next where they're dropped, and at its start when nothing
is queued. On a Mac, Windows and Linux,
while a remove is out, no row of the queue starts a drag, and a removed row
leaves without waiting for the remove. There, when a drop, a remove, playback,
a sync or another client changes the queue's rows, each row on screen moves from
where it stood to its new place on the spring of the album grid's column change
(§2.1). A row that leaves the queue fades out in its place, and a row that comes
into it fades in at its place. A row that comes back while it fades out, such as
after a refused removal, goes on from the opacity and the place it shows, also
when its entry arrives after its row does. A dropped row moves from the place it
was dragged from. It shows above the other rows until it is there. A row that
fades out takes no pointer, and a screen reader doesn't read it. A drop while
rows move lands by
the places the rows move to. A change that comes while rows move starts from
where they stand, at the speed they have. The rows show at once when the queue
first shows them, also after it emptied. They also show at once when bae plays
another list, or the same one again, while the old and the new one both have
tracks still to come. Shuffle, a skip and a move change the rows of one list, so
there the rows move. With reduced motion the rows are in their places at once.

While nothing is to play after the playing track, the queue says so under the
track's card in place of its two parts: a Mac says *Queue is empty*, with *Drag
tracks here or play an album* under it, and Windows and Linux say *No tracks in
the queue*. Tracks and albums dropped there go into Up next.
Before bae reads the queue's status, a Mac, Android, Windows and Linux show
nothing under the track's card. When that read fails, a Mac, Windows and Linux
say *Could not read your library* there, with *Details*, and Android shows the
read's error, until a later read succeeds.

The queue screens keep a row dragged to a new place there until its move
returns. On Android, on a Mac, on an iPhone, on Windows and on Linux the other
rows on screen stay where the drop left them, and when the move fails, the first
row on screen that the person did not drag stays where it is as the dragged row
goes back. After a move in what's playing from, the queue keeps in place the
track of what's playing from that it kept at the drop, also after a scroll,
except that the iPhone's queue keeps the first row on screen after the scroll.
Android chooses that track when the person lifts the row they drag: the first
track of what's playing from on screen, or the next one when the person lifted
that first one. On a Mac, Windows and Linux the part keeps its other rows too as the drop left
them, so the dragged row shows once: a change that playback or another
client makes in the meantime shows when the move returns, and a row the person
removes leaves at once. On Windows and Linux a part that empties shows no
rows. On a Mac, Windows and Linux, while a move of an Up next row is out, Up
next takes no dropped tracks and shows no line for them, since its rows may
differ from the stored ones. When the dragged row
has left the part before the drop, the queue on a Mac, the iPhone, Windows and
Linux still shows it at the place where the person dropped it until the move
returns. On the iPhone, when playback took the lifted track, the drop moves
nothing, and the part shows its stored rows once the move returns. During the
move, the iPhone keeps the lifted track in the gap where the person
dropped it, even if playback advances. The lane accepts another drag when the
move finishes. When the move returns, the part draws its rows, which show what
is stored: the row in its new place, or where it was when the move failed or
moved nothing. A drop puts the entry between the two rows where the person
dropped it, also when entries have left the part during the drag. When bae has
read one of the two rows, the entry goes beside that one. When bae has read
neither, the drop moves nothing.

A track deleted from the library leaves every place it sits in the queue. A
deleted track that is playing stops, and playback goes on with what's next;
one loaded to play next is let go. This holds however the track was deleted.
From the delete until playback moves off the track, the now-playing bar, the
queue's now-playing card, the full player on Android and iOS, Android's home-screen widget, and
the system's media controls show the track as removed: they keep their place and the transport
keeps the state playback is in, while the title reads "Removed from
library", with no artists, no cover, and no album for Go to Now Playing to
open.

### 7.2 Repeat, shuffle, previous

**Repeat** is off, the whole of what's playing from, or the current track. The
button steps off, then everything, then the track. Commands set a mode; they
never toggle, so a repeated command lands in the same place. On the desktops
the button's tooltip names its mode, a screen reader reads the mode as the
value of *Repeat*, and the button's place stays empty until bae has read the
mode.

**Shuffle** rearranges only what's still to come in what's playing from. The
current track and those before it don't move. Every row of what's playing from
has two places, one in its own order and one in the shuffled order, and the
mode says which the list reads in. Turning shuffle on gives the rows after the
current track new places in the shuffled order; turning it off changes only the
mode, so the whole list reads in its own order again with the current track
still current. Tracks played while shuffled that come after the current track
in that order are to come again. A row taken out while shuffled is gone from
both orders, and a row moved while shuffled is moved in both: it sits just
before the row it was put before, in the shuffled order and in its own.
Repeating a shuffled list shuffles it afresh for each pass.

Like repeat, shuffle is a mode of its own: with nothing playing, turning it on
or off records it, and the next play starts that way. While it is on, a play
shuffles what it plays, starting from the track it names when it names one. A
play asked shuffled turns it on. Clearing what's playing from leaves it as it
was.

**Previous** goes back one track within the first three seconds of a track,
and restarts the track after that. Playing an Up next entry, previous goes back
to the track of what's playing from that it interrupted.

When the system's media controls offer Next or Previous during a file preview,
the command ends the preview. The next available skip goes to the library player.

### 7.3 Gapless, sides and discs

Tracks join without a gap: the next track is decoded ahead and the audio
output crosses to it within one buffer. This needs both tracks in one sample
rate and channel count; otherwise the output is rebuilt between them, with a
short silence.

There is an optional pause between sides or discs. Ben plays his 2×Vinyl rip.
When side A ends, playback pauses and shows "Side A ended"; he presses Play,
or Next, to start side B. A CD box set pauses between discs the same way. On
macOS, Windows, Linux and iOS, the now-playing bar keeps showing the artist
while the prompt is open. Once the prompt closes, the bar says "Side A ended" in
place of the artist.

The prompt is a dialog that a screen reader names by its title, such as "Side A
ended".

On the Mac, the prompt disables the controls in the window behind it.
Disabled checkboxes and plain buttons dim to 40% opacity.

- **When it pauses.** Only between two tracks of one release, on different
  sides, while playing that release in order. Up next entries and a shuffled
  list never pause: they aren't a record being played.
- **Side or disc.** A boundary is where the heading of the tracks' side or
  disc changes (§2.2), and the prompt names the side or disc that ended by its
  heading: a record or cassette pauses at a side ("Side A ended"), a CD at a
  disc ("Disc 2 ended"). A medium with no physical carrier, a download or a
  disc of unstated carrier, never pauses.
- **The countdown.** The pause can end on its own after 5, 15, 30, 45 or 60
  seconds. Every device counts down to the same moment, so they show the same
  number: the seconds left, rounded up and never under zero. Closing the prompt stops the countdown and waits for Play.
  On iOS the countdown's line wraps when it is wider than the prompt.
- **The box.** The prompt holds a box, checked, that keeps the pause on. Clearing
  it turns the setting off when the prompt is answered, and the prompt then says
  where to turn it back on: Settings › Playback. A new prompt starts checked.
- **Answering.** On Windows and Linux the prompt is a card at the top of the
  window, over a scrim that dims the window. A click on the scrim, Escape or
  **Close** stops the countdown and waits; Return or **Play** starts the next
  side or disc. The card stays until the person answers it or the pause ends,
  also when a sheet under it closes, and a sheet that opens over the card stays
  open when the card closes. The card takes one answer. A failure to save the
  cleared box still plays or waits as answered, and bae states the failure. bae
  tells a screen reader that the card is modal.
- **Settings.** Pausing is on by default: a side break is part of how the
  record was made. Turning it on also catches a crossing already prepared.
  Playback settings show *Pause between sides and discs*, then *Resume
  automatically* (Never, or after 5, 15, 30, 45 or 60 seconds). The app
  disables *Resume automatically* while pausing is off.

### 7.4 Pregaps

Pregaps play as on the disc. A track's stream starts at its first sample, its
index 00; the track itself starts at index 01, after the pregap. The player
shows time from index 01, negative while the pregap plays.

- **Playing straight through** plays each pregap, as the disc does.
- **Choosing a track** — clicking it, Next, Previous, skipping to an entry —
  starts at index 01 and skips the pregap.
- **A generated pregap**, from a CUE `PREGAP` line, is silence bae makes before
  the track's first stored sample.

A pregap, stored or generated, is kept only as a count of samples. Its length
on the track's timeline comes from that count and the track's sample rate.

### 7.5 Loudness

Playback evens out loudness by the *Loudness* setting, which has three
choices: *Off*, *Per track* and *Per album*. The default is *Per album*. The
setting belongs to one device. Changing it changes the gain of the track
playing and of the track staged after it at once; it doesn't restart the
track.

The gain is worked out at play time from the loudness stored at import
(§3.7), never stored itself:

- it brings the chosen loudness to −18 LUFS;
- it is capped so the track's loudest true peak can't clip;
- *per album* keeps the album's tracks loud and quiet relative to each other;
- with the chosen measurement missing, the other is used; with neither, or
  off, the track plays unchanged. A near-silent track has no stored loudness,
  so it plays unchanged under every choice.

A Cast or UPnP receiver is sent each track as stored or converted (§7.6), so
the setting doesn't change what it plays.

**Loudness in the Playback settings.** Every app's Playback settings have a
Loudness section. On the Mac, Windows and Linux it sits below the pause and
restore settings and above Play on other devices; on the iPhone it is the last
section of the page. It offers Off, Per track and Per album, with Per album
chosen by default. Per album keeps an album's quiet and loud songs as the artist set them
and evens out one album against another; Per track evens out every track, for
shuffle and playlists; Off plays every file as it is. The Mac, Windows and
Linux draw the choices as radio buttons, each with its own sentence under it. The phones draw a list of
options with one checked and one note under it, which says what Per album and
Per track do. Android's Playback page puts the section below the card of the
pause and restore settings and above Play on other devices. On the Mac, Windows
and Linux, a choice that bae cannot save says why in an alert and the stored
choice stays chosen; a choice that another replaced before bae answered shows no
alert.

### 7.6 Where the audio comes from

Playback plays files on this device, or streams them from storage.

A track's file is read through coven: from the original on this device for a
local release, imported here or moved to this device again (§4.4), moving to storage
or not, from the cache or a pin for an uploaded one, and otherwise fetched from
storage a range at a time
([coven §17.7](https://github.com/bae-fm/coven/blob/main/spec/coven.md#177-reading-a-file)).
Reading ahead keeps playback from waiting on the network, and a seek fetches
only what is under the new position. One buffer per file serves every track
that plays from it, so the eleven tracks of a disc image share one. The buffer
holds the file in memory as 64 KiB chunks and fetches up to a 4 MiB window at a
time. For each position a track plays from, it keeps the window behind the
position and up to 32 MiB ahead of it, and it drops every other chunk, so the
memory a track uses does not grow with its length. When fewer than 4 MiB are
buffered ahead of a position, the buffer fetches until 32 MiB are. A position
whose track end is not known yet, as while the decoder reads the file's header,
gets one window ahead. The buffer keeps the file's start while the file is open, and the file's
end when the demuxer reads it as it opens the file. When a track starts deep in
a file, the buffer fetches the window the decoder reads first beside the
header, and keeps it until a reader reads from that window. A reader can
probe the file's end first and still find the window when it reads there.
If a fetch for that window fails, bae logs the byte range and the cause.
A reader that needs those bytes requests them again.
A seek into a range the buffer holds fetches nothing for that range: a seek
tells the buffer it replaces the decoder, and the buffer keeps what the old
decoder's position kept until the new decoder is ready to play. The new decoder
reads the file's header, and for some formats its end, before it jumps. A
position that closes with no seek under way leaves nothing kept.

A track starts at its first sample, and a seek inside a track plays from the
sample asked for, in every format bae plays: bae uses where import recorded
each track's start, the file's own index where it has one, and the scrub
points import recorded (§3.7), so a seek fetches about one window instead of
searching across the file. The scan read every disc image, so import can
always read where each of its tracks starts; an image where it can't fails the
import, so no track is stored without its start. A seek bae can't place fails
the playback, as does a recorded position that can't be a start, and the
failure names the record: bae never plays from wherever a failed seek left
the reader. A track's load, or a load at a saved position, fetches first the
window its decode reads first.

Playback controls follow time and level, not text. In Arabic and Hebrew, on the
Mac, iPhone, Android, Windows and Linux apps, the transport, a seek bar with its
times, and the volume run from the left as in other languages, and the rows
around them run from the right. The Play and Next of the iOS mini player and of
Android's home-screen widget keep their order too. On the Mac, iPhone and
Android, screen readers read the transport from Previous to Next there too, and
the iOS mini player's Play before its Next.

The seek bar never leaves the player. On a Mac, VoiceOver reads the window's
title bar, then its content, then the side pane when it is open, then the
player. While a sheet, the document viewer or a lightbox is open, VoiceOver
reads only the one opened last (§9.6), as it does for an alert. In the player it reads the track, the transport, the
seek bar, then Play on, Queue, Mute and Volume when those controls are present.
VoiceOver reads Volume as a slider. On iOS it reads the volume's value as a
percent and the seek bar's as a slider whose value is the time played.
On Windows and Linux, screen readers read the seek bar, named *Position*, and
Volume as sliders with a whole percent. Tab reaches each, and the arrow keys
move the focused one by five percent, as a screen reader's step does.
In the queue's now-playing card, VoiceOver reads Now playing, the title and
the artist, then Play or Pause, then the position strip.
On Windows and Linux, screen readers read the card's button, *Go to now
playing*, before the same content, and VoiceOver on macOS reads it after.
On iOS and Android, screen readers read the mini player's track as *Now
playing, <title> by <artist>*, or its title alone when no artist is
credited, then Play or Pause, then Next.
On iOS, VoiceOver reads the content of the library screen and its detail
pages before the mini player.
While the keyboard is open on a phone, it covers the mini player, and on
iOS screen readers skip the mini player until the keyboard closes.
While the full player is open on iOS, screen readers skip the library and the
screens pushed over it, and read only the full player and the sheets over it.
Screen readers can reach the track title and playback controls even when
they start reading after the player opens. They can reach More when the
track belongs to the library.
On iOS, the library stays visible until the full player knows the track and
its playback settings. If the queue status read fails, bae closes the player
and shows the read error.
The seek bar of the now-playing bar on macOS, Windows, Linux and Android
shows which ranges of the current track its file's buffer holds, as a lighter
stretch under the played part. bae maps each buffered byte range to the track's timeline using
its first and last bytes and its scrub points (§3.7), and spreads the bytes
between two points evenly over the time between them. The bar updates as
chunks arrive, before and after the first sound. bae stops showing any
range the buffer drops, including more than a window behind the playhead,
until the buffer gets it again. The bar shows no buffered ranges for a track
a receiver plays (§7.7) or a track of unknown length. The full player on
Android and iOS shows no buffered ranges.

While the person drags a seek bar, on every platform and in every bar (the
now-playing bar, the full player, the import preview's), the position time it
shows follows the dragged position: the elapsed time, and the remaining time
where the bar counts down. The playing position, which keeps moving while
they drag, doesn't move the time, and neither the time nor the fill steps
back to it between the drop and the seek landing. On release the player
seeks there, the bar shows the seek's target from the next frame, and the
playing position follows from there. The bar keeps the dropped position until
playback takes the seek, including a seek that leaves the track or the clip
where it was, and then shows the playing position again. A seek that fails
ends playback with its error, as any failure of the player does (§7.6), and
the bar then shows no time, as it does when nothing plays: the dropped
position is never left standing. On Windows and Linux, when playback ends or
the track loses its length while the person drags, the drag ends and bae
seeks nowhere.

A label whose text changes over time while nothing else on screen does keeps
its width as its text changes: the seek bars' times, the side pane's
elapsed time, a transfer's bytes, speed and percent, and the count of the
identifying popover, which keeps the width of the widest count of as many
digits as the batch has releases. The label's width is
that of the widest text it can show, or the width its row gives it, never the
width of its current text, and its digits are as wide as each other. On macOS,
Windows and Linux, a clock label reserves the width of a localized clock with
three hour digits. A countdown reserves the width of `-999:59:59`, and a length
reserves the width of `999:59:59`. On iOS the full player's two times
take half the row each. On Android a seek bar's time label is as wide as the
digits of the longer of the bar's two clocks, and keeps room for a minus sign
only while it shows a remaining time, so the line moves once when the person
switches between elapsed and remaining time. The player leaves the remaining time blank while the
track's length is unknown. A new time or speed redraws only the label and lays
out nothing around it. A clock's text is worked out only when its seconds
change: bae sets one timer for the moment the shown second changes, and sets
none while the line stands.

While a track or a preview plays, the playhead and the fill move steadily
along its line. On Apple platforms the system's compositor animates them, and
bae runs nothing for each frame. Android has no such animation, so bae moves
them only on the frames where the playhead reaches a new pixel. On Windows and
Linux, bae works out from the line when the fill next reaches a different
physical pixel, wakes once at that time to redraw it, and runs nothing for the
frames between. When the system reduces motion, bae shows the latest reported
position and schedules nothing.

Progress moves at most four values a second: core sends each transfer's,
step's and buffered stretch's latest value at most once a quarter second, and
sends at once the first value, the end of the progress, and a value that
follows a quarter second with no change. Each progress bar, transfer ring and
held stretch of a seek bar glides from where it shows to each new value over a
quarter second, the time until the next value can arrive. A bar that starts
to show, a bar that fills, a held
stretch that appears or goes, and a new step show at once, with no glide, and a
label's bytes, speed, percent or step words change at once. On Apple platforms
the system's compositor runs each glide. On Android, bae moves a bar's end only
on the frames where it reaches a new pixel. On Windows and Linux, bae samples
a glide on frame callbacks and redraws the affected component when its edge
reaches a different physical pixel. A transition to or from zero, a completed
bar, a new step or a value that appears or disappears shows at once. When
the system reduces motion, the component shows the latest value at once.

While the person waits on a track to start, or on a seek to land, and one
of the playing track's reads fetches from storage, an arc turns around the
play/pause control; on iOS the mini player and the full player turn a spinner
in the control's place instead. Reading ahead while the track plays, a preload of the
next track, and a load this device serves from its own copy or the cache show
no arc. A screen reader reads the arc as *Downloading the track…*. On Windows
and Linux the arc stands still while the system reduces motion.
The playing track's reads, in every file it plays from (a pregap at
the end of the file before included), go ahead of a preload's, which waits
while one of them is fetching. The control itself shows pause while a track loads to play, and a
press lands the load paused. A track makes no sound while it loads: it starts
once bae has decoded four seconds of it, which is longer than the next
window of a file in storage takes to arrive, so playback does not run dry
while that window comes. A track shorter than that starts once it is
decoded whole.

Offline, a track whose bytes aren't on the device stops playback with a typed
reason the UI shows. A decoder that stops producing for good is caught and
reported, rather than left behind a frozen position bar.

A panic in playback is a bug, reported to the crash reporter. One that
leaves the track unable to go on stops playback with an error the person
sees, rather than a frozen position bar, and the player serves the next
command. A preview that can't start (its file can't be read, or its audio stream won't
open) or that fails as it plays or as it is moved (a seek, or starting again on
a new device) ends with an error of its own, which the
screens show as they show a playback error. It never stops the main player: that
plays on, or gets back the resume the preview owed it.

### 7.7 Outputs

| Output | How it plays |
|---|---|
| This device | bae decodes and plays through the system output |
| AirPlay | bae decodes, and sends the audio to the receiver |
| Chromecast | the receiver fetches the track from bae over HTTP, driven by commands |
| DLNA renderers | the same, over UPnP |

Switching to a receiver keeps the queue and sends the current track at its
current position. Ending the session returns to this device, paused where it
was, at the volume and mute last set: there is one volume, whatever plays.
However a session on a Chromecast or UPnP receiver ends, the receiver is told
to stop once, unless the link to it is already lost, and bae then closes its
connections to a Chromecast.
It runs from silent to full, and a level asked for past either is held to it
where it is set, so this device, the receiver, the stored row and every screen
hold the same level. A volume slider moves this device and the receiver as it
is dragged; the stored row and the other screens take the level the drag ends
on, in one write. The slider shows the level the drag ended on until that write
returns, which it does once the app has the stored level (§11.1), and then shows
the stored level. A UPnP renderer that describes no volume control can't take
a level: the set fails and is told to the person as a command the receiver
refused, not taken as done. Each receiver says whether it takes a volume: a
Chromecast and an AirPlay receiver do, a UPnP renderer does when its description
has a RenderingControl service. For one that does not, the now-playing bar on
macOS, Windows and Linux and the full player on Android and iOS show no mute and
no slider, and say
"Volume is set on" the receiver's name in their place, so the refusal is never
reached from the screen. On macOS, Windows and Linux, when playback moves to
such a receiver while the person drags the slider, the drag ends and bae stores
no level for it.

**Fetching receivers.** A Chromecast or UPnP renderer fetches each track from
a small HTTP server bae runs for the session, on the local network, with a
random key that every URL it hands the receiver carries; it refuses a request
without the key. A track stored as one whole file in a codec and container
the receiver plays is served as its own bytes, declared as the type of their
container: `audio/ogg` for an Opus file, `audio/wav` for PCM in a WAV file.
Both kinds play FLAC, MP3 and AAC files; a Chromecast also plays Opus and WAV
files, and neither plays AIFF. Anything else — a slice of a disc image, a
track whose pregap is in another file or generated, a codec or container it
doesn't play — is converted on the way: to MP3 at 320 kbps, or to WAV at its
stored depth, as the person chose. A UPnP renderer is never counted on to play
WAV or Opus, stored or converted, so it gets MP3. (DLNA's required audio format is uncompressed PCM sent as
`audio/L16`, not a WAV file; bae doesn't serve L16.)

bae talks to a Chromecast with a Cast client of its own. It answers the
receiver's keep-alive as it comes, and it pings a receiver that has sent
nothing for five seconds. A receiver that stays silent ten seconds after that
ping is lost, and the session ends as when the link drops. bae waits at most
ten seconds to connect to a Chromecast and start its media app.

A Chromecast's media app ending ends the session the same way. It can be
stopped from another device, replaced by another app, or have another sender
load its own media into it. Another sender's pause or play is followed, and
the session goes on.

A load or command the receiver refuses, or doesn't answer within ten seconds,
is reported and the session goes on.

A Chromecast tells bae of each change as it happens: a pause from its buttons
or another device, a track's end. bae doesn't ask it for its status after
connecting. A UPnP renderer is asked twice a second.

On a Chromecast or UPnP receiver, the position shown moves on at the play rate
from the last status the receiver gave (§9.4), and a play counts toward history
the moment the receiver's position, worked out at the speed it stated, reaches
the threshold, not at the next status. A receiver that states no speed bae can read keeps its position
where it was until its next status. bae logs an invalid rate or a position it
cannot calculate and uses the receiver's last stated position. If the clock
moves back to before the last status, bae uses its position until the clock
catches up.

**AirPlay** receivers of both generations play. An AirPlay 2 receiver that asks
for no PIN or password pairs with the password-less transient pairing. A
receiver that asks for a PIN (every time it plays, or once), a password, or AirPlay 1
device verification pairs when the person enters the code it asks for, as
described under Pairing below. bae refuses a receiver that offers only an
encryption it does not implement, with that reason, before it connects, and
refuses the same way a receiver whose AirPlay advertisement says it plays only
from people in its home, only from its home's admins, or only from its owner's
account; an AirPlay 1 receiver takes that from its AirPlay advertisement too.

A receiver that advertises on both AirPlay service types is one entry, whichever
advertisement arrives first. An AirPlay 1 receiver is connected at the port and
with the encryption its RAOP advertisement states; its AirPlay advertisement
states neither, so a receiver seen only there is not offered.

**Pairing.** bae pairs with an AirPlay receiver when playback on it starts, before
playback moves. Every request bae sends an AirPlay receiver, to pair or to
play, gives the receiver this device's name as Your devices lists it. A
receiver that shows a PIN shows that name with it, and a receiver that asks
its owner to accept the connection, as a Mac's AirPlay Receiver does, names this
device in that prompt.
A receiver that asks for a PIN or a password does not fail
playing on it: bae asks the person for the code in a sheet (the desktops) or a
dialog (Android), and playback on it goes on when the receiver accepts the
code. On the desktops the app presents the sheet even after the picker or
settings closes. On
Android the app shows the dialog from the Play on picker or Playback
settings if one is open, and elsewhere in the app otherwise. On iOS the
sheet opens over the Play on sheet while it is open, over the full player
while it is open, and over the library otherwise. Closing the
picker or settings leaves the dialog open. Cancel closes it, plays nothing, and leaves the receiver showing its PIN
until the receiver ends it. When the person cancels a prompt or starts another
cast, bae stops asking for the earlier cast's code.

The sheet's title gives *Pair with* and the receiver's name. The sheet
says why it asks and what to enter, and offers a field, Cancel and Pair. A PIN
field accepts four ASCII digits and keeps leading zeros. When a prompt supplies
six digits, the field accepts six. On the Mac, Windows and Linux, a paste or
typing puts in those of its ASCII digits that fit beside the digits it leaves,
in order, so an edit drops no digit outside the selection, and an edit with no
digit that fits changes nothing. In each language the first digit is in the
leftmost box, because a number reads from left to right in Arabic and Hebrew
too. On the Mac, iPhone and Android, the boxes as a group start at the side
where the sheet's text starts. The Windows and Linux field draws a cell for
each digit and rings the next or final cell while focused. An error replaces
the focus ring. When the caller returns focus after enabling the field, the
editor selects the existing digits. The password field masks its text. Pair
stays off until the PIN has all its digits or the password has a character. On
a phone the field takes the keyboard as the sheet or dialog opens, the number
pad for a PIN.

- first pairing: "Enter the PIN it shows."
- a receiver that asks for a PIN every time: "Kitchen asks for a PIN every
  time. Enter the PIN that it shows."
- a receiver that no longer knows this device: "Kitchen no longer knows this
  device. Enter the PIN that it shows." A receiver that asks for a password
  says "Kitchen no longer knows this device. Enter the password set on it."
- a password receiver: "Enter the password set on it."

A receiver can ask for a PIN and then a password while bae connects to it once,
as an AirPlay 1 receiver with device verification and a password does. The
password's field then starts empty and takes the keyboard.

A wrong code keeps the sheet open and preserves the typed digits. The
sheet says "That PIN did not match." and "Enter the PIN it shows now.",
since a wrong PIN makes the receiver show a new one. For a password it says
"That password did not work." bae never tries again by itself. While bae
pairs, the sheet says "Pairing…" and disables the field and Pair. Cancel
still works. On a desktop, when the receiver refuses the code, the field takes
the keyboard again and selects the refused code, so typing replaces it. When
the receiver answers a wrong code with a wait before the next try, the
sheet takes the next code at once and says "Pairing…" until bae sends it
when the wait ends. bae refuses a code of the wrong shape
before it connects and says "Enter the 4-digit PIN." or "Enter the password."

A receiver that asks its owner to accept the connection, as a Mac set to allow
AirPlay for anyone on its network does, holds bae's first request on a
connection until the owner decides, and asks again once its approval lapses. So
on each connection bae opens to pair with an AirPlay 2 receiver, bae waits up
to 60 seconds for the reply to its first request, where it waits at most ten for
any other reply (see When playing on a receiver breaks). bae cannot tell a
receiver that holds the request for its owner from one that is slow, so every
AirPlay 2 receiver gets this wait; bae waits no longer on an AirPlay 1
receiver. After 5 seconds with no reply, the receiver's row says "Accept on
Kitchen…" with the receiver's own name, until the receiver answers (see
Finding receivers). Past 60 seconds with no reply, playing on it fails as on a receiver
that does not answer: "Kitchen did not answer. Check that it is on and on this
network, then try again."

A receiver that refuses fails playing on it with a line that says what is wrong and
what to do. macOS, Windows and Linux show it in an alert titled "Could not play
on" and the receiver's name, with OK, wherever the person is. Android shows it in the Play on
picker while the picker is open, as a notice with the same title, and in a
snackbar otherwise. iOS shows it in the Play on sheet while the sheet is open,
as a notice with the same title, and in an alert with OK otherwise. The lines
are:

- locked after too many wrong PINs: "Kitchen refuses more PIN attempts. Reset
  it, then try again."
- busy pairing with another device: "Kitchen is pairing with another device.
  Try again when it is done."
- asking to wait a stated time before another try: "Kitchen asks to wait 30
  seconds before another try. Try again after that."
- not accepting new pairings: "Kitchen is not accepting new pairings. Allow
  pairing on it, then try again."
- paired with as many devices as it allows: "Kitchen is paired with as many
  devices as it allows. Remove one in its settings, then try again."
- plays only from people in its home: "Kitchen plays only from people in its
  home. Join that home to play on it."
- plays only from the admins of its home: "Kitchen plays only from the admins
  of its home. Change who can play on it in its settings."
- plays only from the account that set it up: "Kitchen plays only from the
  account that set it up. Change who can play on it in its settings."
- a reply that doesn't check out: "Kitchen did not complete the pairing. Try
  again."
- a receiver that can't be reached: "Kitchen did not answer. Check that it is
  on and on this network, then try again."

If the receiver sends an unreadable password challenge during pairing, bae
reports that pairing failed.

A receiver that forgets this device while playing ends the session on this
device with the playback error "The AirPlay speaker no longer accepts this
device.": on macOS, Windows, Linux and iOS in an alert titled "Could not play on the receiver",
with Pair again… and Cancel, and on Android in a snackbar with Pair again…. Pair again… plays on the
speaker again, which opens the pairing sheet. A receiver that answers the first pairing step
with HTTP 470 asks for a PIN, and so does an AirPlay 1 receiver whose
advertisement asks for nothing but that answers bae's first request
(OPTIONS) with HTTP 403: bae asks for its PIN once and keeps the pairing.
A Mac whose AirPlay Receiver plays only for its
current user refuses to show a PIN, and bae says it plays only from the
account that set it up.

bae keeps its pairing with a receiver that asks for a PIN once (AirPlay 1
device verification included), or for a password, in this device's
keychain, one entry per receiver and kind of code, for every
library on the device: later playback on the receiver pairs with it and asks
nothing. For an AirPlay 2 receiver with a password, bae keeps the password
beside the pairing, since the receiver asks for it again on each connection.
An AirPlay 1 receiver with a password has no pairing of its own, so bae keeps
its password in an entry of its own. One that verifies the device and has a
password asks for the PIN, then the password, and bae keeps each in its own
entry. When the receiver no longer accepts a kept pairing or password, bae asks
for the code with "no longer knows this device", and the new pairing replaces the kept one once the
receiver accepts it. A PIN that a receiver asks for every time it plays covers every
connection bae makes to it during that session, and bae keeps nothing of it
after. Once bae sends the code, the pairing and the keychain write run to
their end even when playing on the receiver is called off meanwhile, and a write the
keychain refuses fails playing on it.

bae sends audio ahead of what the receiver plays by the delay the receiver
reports when the connection is set up, or two seconds when it reports none.
When the stream starts or resumes, bae sends at most 64 packets of audio
(about half a second, and never more than the delay) at once, because a Mac's
AirPlay Receiver drops the packets of a burst past about the 90th. From then
on bae sends audio at the pace the receiver plays it, so the receiver starts
playing that half second less than the delay after the start or resume. When
the audio runs out partway through the stream, the stream's time goes on at
that pace and the receiver plays silence. When the audio comes back, bae sends
at most 64 packets of it at once again, leaves silent the rest of the time it
fell behind, and the receiver plays the audio that came back that half second
less than the delay later. The position shown and the play
recorded in history follow what the receiver is playing: until the receiver
starts playing, the position stays where the stream started or resumed, and
after that it is behind the audio bae has sent by the audio the receiver has
not played yet, which is the delay less any silence in it. Each track ends the
delay after bae sends the track's last audio.

The stream bae opens to a receiver, AirPlay's realtime one, carries 44.1 kHz
stereo, so bae converts every other track on the way out. (AirPlay's buffered
streams can carry 48 kHz 24-bit ALAC; bae doesn't open one.) A track bae
can't set up a conversion for doesn't play on the speaker, which says it can't
play the track's sample rate; it is never sent
unconverted. A conversion that fails partway stops playback with an error and
is reported as a bug; no audio is skipped silently.

bae keeps every AirPlay receiver's clock in step with its own over NTP: it
answers the receiver's timing requests from the moment it starts setting up
the session, since a receiver such as a Mac's AirPlay Receiver syncs its clock
before it accepts the stream. bae marks where the stream's audio falls in
time with a sync packet right after the burst that starts or resumes the
stream, and one each second after. Each sync packet counts the stream's time
from the clock, not from the audio bae has sent, so the receiver keeps the
stream's time while the audio runs out. bae runs no
PTP clock, so it asks no receiver for PTP timing, even one that advertises PTP.

How to connect is read from what the receiver advertises, never guessed. An
AirPlay advertisement must state its features; a RAOP one without them states
none, and a receiver without status flags sets none, as older receivers do; a
RAOP receiver that states no encryption types takes an unencrypted stream. A
receiver whose features, status flags, `acl` or encryption types can't be read, or
whose AirPlay advertisement states no features, shows as one bae can't connect
to because it advertises settings bae can't read, even when its other
advertisement reads; the log names the setting and the text it carried.

A receiver that advertises as both AirPlay and RAOP is one receiver. Its id is its MAC
without colons, in capitals, whether it came from the AirPlay `deviceid` or the
MAC that begins the RAOP name, and it shows once, at the AirPlay 2 dialect when
it has one.

**Finding receivers.** Play on other devices is off by default: it browses the local network
and serves audio from this machine. While on, devices are searched for only
while the Play on picker or the Playback settings are open, and on the phones the settings
count as open only while the app is on screen. The two share one search: the
second to open joins it and keeps what it found, and it ends when the last of
them closes or Play on other devices is turned off. Desktops and Android browse the network
themselves. The iPhone finds Chromecast and AirPlay receivers through the
system's Bonjour service, which needs no special permission from Apple, and
finds no UPnP receivers; once Apple grants bae the multicast networking
entitlement, the iPhone can browse the network itself, which finds UPnP
receivers too. The Chromecast and AirPlay
receivers found, and what the picker and the settings show of them, are the
same either way. On macOS and iOS the first search makes the system ask the person to let bae
use the local network, under the line "bae searches your local network for
receivers, such as speakers and TVs, to play your music on.", in the device's
language. While the person refuses, the search finds no receivers. While Play on other devices is off, Android's and iOS's
players offer no Play on.
The picker and the settings list the receivers found, by name, after the receiver
playback is on, which stays listed while a new search hasn't found it
again. bae keeps what discovery found in a device-local table, which it empties
as the library opens, since no discovery outlives the process that ran it. A
receiver carries, besides its
id, name and kind, the model it states of itself and the address discovery
found it at. The model is the Cast `md` record, the AirPlay `model` record
(`am` on a RAOP service), or the UPnP description's `modelName`; a receiver that
states none has none. The address is the IP address a Cast or AirPlay service
resolved to, or the host a UPnP description was fetched from. Once the person
picks a receiver, the picker or the settings name it while bae connects, until
playback on it starts or fails. The receiver's row says "Connecting…" in
place of its kind. Once an AirPlay 2 receiver has held bae's request for
5 seconds while its owner decides whether to accept it, the row says
"Accept on Kitchen…" until the receiver answers (see Pairing). On macOS the picker and Settings both follow the app's connection. The
Play on button's tooltip also reports it ("Connecting to Kitchen…", then
"Accept on Kitchen…"). Closing the picker or Settings leaves the app
connecting, and a failure shows an alert wherever the person is. A connection that succeeds closes the picker that started
it, never one opened after. On Android it is the open library's too: closing the
picker or the settings leaves it connecting, both name it, and a failure
says why in the picker while it is open and in a snackbar otherwise. A connection that
succeeds closes the picker that started it, never one opened after.
On Windows and Linux, the library session keeps a connection in progress
after its picker or Settings closes. The picker that started the connection
closes when that attempt succeeds.
Picking a receiver replaces the pick before it, whether that one is connecting,
has connected or was refused: the apps show the new receiver connecting, and
the earlier pick closes no picker from then on.
Stopping playback on the receiver, turning Play on other devices off, or picking another
receiver while one connects calls that connect off: it moves nothing, and
nothing says it failed. A connect to a Chromecast already under way runs to
its end and is closed, which leaves the receiver as an ended session does.
Turning Play on other devices off while a receiver plays asks "Stop playing on
Kitchen?", with no line under it.

**The Play on picker.** The button that opens it is named "Play on…", and
"Playing on Kitchen" while a receiver plays. The picker's header is "Play on".
A list with no receiver says "No receivers found". The receiver playing says
"Playing" in place of its kind. The picker's list is one live query, which the
Playback settings' receivers share: it returns one row for each receiver, the
one playback is cast to first and marked as that one, then every receiver
discovery found, by name in the device's language, then id, and no rows when
nothing is listed. Each app draws those rows as they come. Whether the picker
lists nothing, which the phone apps show as the spinner and the desktop apps
as "No receivers found", is a live query of its own,
one row with a flag that is true until a receiver is cast to or found; the
apps never test the rows for emptiness. On the desktops the picker is a
popover above its button. On Windows and Linux, when bae cannot read the
receivers, the popover and the Playback settings say why in the list's place.

**Play on in the Playback settings.** Settings has no Casting section: the
receivers sit in Playback, as a group under the pause and restore settings. The
group holds the switch Play on other devices with its help text, "Scan for Cast,
AirPlay, and UPnP receivers on your network.", and, while the switch is on, each
receiver found, with its name and kind (Chromecast, AirPlay or UPnP), and below
them Convert to, which sets the format of tracks a receiver can't play as they
are. Picking a receiver plays on it, as in the picker. While a receiver
plays, its row says Playing in place of its kind. Each receiver's menu offers
*Details…* and offers *Disconnect* for the one playing. On Android and iOS, the
screen reader names each receiver's More button by the receiver, such as
*Options for Kitchen*. Details opens a
sheet on the phones and a popover on macOS, Windows and Linux, titled with the
receiver's name and showing its Type, its Model, left out when it states none,
and its Address. A long Model or Address wraps onto more lines, so the details
show each whole.
On macOS, VoiceOver reads the title and the detail rows. The popover shows
no status, since the row already says Playing. The picker shows each
receiver once the same way, with no separate row for the connection under way, and
keeps Disconnect on the row of the receiver playing, with no menu on any row.
The phones' picker reports that it is looking until it gets the first answers,
and the Playback settings say "Looking for receivers…" until then.
The search has no end state while the settings are open.

A UPnP renderer is known by its UDN, so it stays the same entry when its
address changes. One that states no UDN is left out of the picker, and the
log names its address. A receiver with several zones lists each zone as a
renderer of its own, with its own name and controls.

**When playing on a receiver breaks.** A panic in the work of playing on a receiver is a bug, reported to
the crash reporter, and ends only what it was doing. A thread sending audio,
sync or timing to an AirPlay receiver that panics ends the session the way a
receiver that stops answering does: playback comes back to this device,
paused, and the picker says the receiver was lost. The server a Chromecast or
UPnP renderer fetches from that panics ends the session, and the next session starts
a new one. Connecting to a Chromecast that panics fails playing on it as bae's own
error, not as an unreachable device. An advertisement or search answer whose
reading panics is left out of the picker, and browsing goes on. bae waits at most
ten seconds on an AirPlay receiver's control connection — to connect, send a
request, or hear back — so a receiver that stops answering without closing it
can't hold up ending the session. The one reply that can take longer is the
first on a connection that pairs with an AirPlay 2 receiver, which a receiver
holds while its owner decides (see Pairing).
A receiver that refuses a pause ends the session the same way, rather than
the app showing Paused while it plays on. A resume asks nothing of the
receiver: bae sends audio again, and the sync packet it sends right after the
first burst tells the receiver where that audio plays.

**This device.** On every platform, playback and a preview follow a change of
the default output device: they move to the new one at the same position. On
macOS and Windows bae starts them again on the new device, and on iOS it does
so when the system changes the route in a way the stream doesn't follow; a
paused one stays paused. On
Android bae reopens the output on the new device, and a change while paused
takes effect on resume. On Linux the sound server, PipeWire or PulseAudio,
moves them; with ALSA alone there is no default device to follow. On the
desktop, when the device goes away and there is none to move to, playback
stops and says the audio device isn't available, and a preview ends. A paused
track that has not played since it loaded has no output open, so it stays paused
and bae says nothing until the person plays or a preview that paused playback
ends.
Unmuting restores the level last set; muting leaves the level shown where it
was, beside the mute.

**Sample rates.** On macOS bae plays at the native sample rate: when the
output device supports the track's rate, a track or a preview that starts a
stream sets the device to that rate, and the track plays at it with no
sample-rate conversion; playback that moves to another device sets that one.
It isn't bit-perfect: the output still goes through Core Audio's shared mixer,
which mixes in other apps' sound, mixes in 32-bit float, and scales the samples
when the volume is below full. A change of rate between tracks leaves a gap, as
it always has, while the device switches straight from one track's rate to the
next's. The device goes back to the rate and format it had before bae set it
when playback stops, the app quits, or playback moves to another device; when
a preview played over paused playback ends, the device goes back to the paused
track's rate. bae has set no rate for a paused track that has not played, so
the device then goes back to the rate it had before bae set it. On a
device that can't run at the track's rate, bae sets it to
one it can and converts the track to that rate: one of the track's family
(whole multiples of 11.025 kHz, like 44.1 kHz, or of 8 kHz, like 48 kHz) when
the device has one, the highest at or below the track's rate, else the lowest
above it; only a device with no rate of that family gets the other family's,
chosen the same way. On Windows the system converts every track to the rate it mixes at. On Linux the stream
opens at the track's rate and the sound server, or ALSA's own conversion,
converts it to the device's; on Android AAudio's mixer does; on iOS the audio
session does.

**When the output won't start.** Playback that can't start its output — on
this device or a receiver — stops and says why, except when a paused track
resumes (below): the audio device was disconnected or isn't available,
it can't play the track's sample rate, the AirPlay speaker didn't accept the
connection, or the AirPlay speaker no longer accepts this device. These are the
device's or the speaker's doing. Any other failure is bae's own: it shows as an
error, is reported as a bug, and the log keeps the whole error with its causes.

bae opens this device's output when a track starts to play. A library opens,
and a track loads paused, with no output open, so on a computer with no sound
output bae says so when the person plays. With no sound output, changes to the
queue, the volume, mute, shuffle and repeat work and show no error. When the
output won't open as a paused track resumes, bae says why, gives the speaker
back, and leaves the track paused at its position; the next press tries again.
Picking an AirPlay receiver over a paused track connects to it at the pick.

**Sharing the speaker.** Android lets one app play at a time, through audio
focus. Every start of playback asks the system first — Play, playing a release
or the library, skipping to an entry, Next from a side's pause, the next track,
a side's countdown running out — from the app, the lock screen, a car, the
assistant or the widget alike. While something that outranks music holds the
speaker, such as a phone call, the system refuses: nothing plays, what would
have played waits paused and shows paused, and the system's reason is logged.
Playback gives the speaker back when it stops. Losing it to another app pauses;
a short loss, such as a navigation prompt, that paused playing music resumes it
when it ends. Desktops play without asking.

**Cars and other controllers.** On Android, a car, a watch or another app that
controls playback browses the library and plays from it through the system's
media session. Covers reach it as links it opens itself. Only an app connected
to the session can open them, and it loses access when its last connection
ends or the session closes. A composer there lists its page's rows (§2.4), a
work opening its parts and releases and a credit opening its album. An album
lists its main release's tracks, in playing order. A work lists its parts, in
their order, then the releases that perform it, ordered as its page orders
them, each opening its album. After the controller asks for a page of an
album's or a work's list, bae tells it each time a row on the page changes and
each time the list's count changes, and reads the page again when the
controller asks for it again. A search there lists the first 50 albums library
search finds, in title order, and bae tells the controller of changes to a
page of them the same way. bae answers a request for a page only for the phrase that controller
searched for last, and refuses one for any other phrase.
A controller that sends one track plays its release from that track; one that
sends two or more plays those tracks, in the order sent, as a list of tracks
(§7.1).

**The home-screen widget.** Android's now-playing widget shows the track the
open library plays, with Play or Pause and Next, and a tap elsewhere opens the
app. The widget changes with each change of track or of playing, and shows
what the in-app player bar shows. With no
library open nothing plays, so the widget shows no track and offers nothing to
resume.

### 7.8 What a device remembers

The queue and position are per device. The queue is stored as it changes: Up
Next, what's playing from (a release, several, a list of tracks, or the
library) and its tracks
in play order — shuffled or not, with the session's removals and reorders —
which track of it is playing, which play put its tracks there, and repeat and
shuffle. Beside it a device saves the entry playing and its position while a
track is loaded, the position never more than a second of playing behind, and
the volume and mute, which a resumed session comes back at (§9.4).

A restart takes the queue up as it stood: the same order, the same history
before the playing track, and the saved entry loaded paused at its position.
Nothing is shuffled again. A deleted track leaves the stored queue with the
library; when it was the one playing, nothing is resumed. Each app restores
on launch as a setting, on to start on a phone and off to start on a computer;
off, the library opens with an empty queue and forgets what it played. Mobile
apps save as they go to the background.

A restart that can't read the saved entry, the queue or the volume resumes
nothing and says why as a playback error. It never makes up a volume: the
next play reads the saved one first, and a play whose read fails again stops
with that error instead of starting at full volume. Until playback saves a track of its own, it leaves the saved entry as it is, so the
failed restart doesn't write over the place the person was in.

---

## 8. Servers

Some listening happens outside bae: a Subsonic app on a phone bae has no app
for, or an agent tidying the import list. bae can serve both from a desktop.
Each server is off by default, and its secret lives in the keyring. A server
that stops on its own — a failure, or a bug, which is reported — shows as
failed with why, not as running.

### 8.1 Subsonic

The Subsonic server lets other apps browse and play the library.

Ben turns it on and sets a username and password. His phone's Subsonic client
connects to his laptop, lists the artists, opens an album and plays it.

- **What it serves.** Browsing by artist and album, album lists, one song,
  search, streaming, cover art (Appendix D). A Subsonic album is a bae release.
  bae has no folder tree, so it shows one folder holding everything. An album,
  and each of its songs, shows the release's year: its pressing's, else its
  album's. A song numbers its medium's tracks as a saved file does (§4.6):
  its track counts them in playing order across the medium's sides, and its
  disc is its medium's position, stated only for a release of several
  mediums.
- **Streaming.** A track that is one whole file is served as that file, with
  byte ranges, under the type of its container (a WAV file is `audio/wav`,
  whatever codec it holds); its song's `contentType` says the same. Any other
  track is decoded from its segments and served as WAV.
  A client that asks for a transcode gets one, MP3 at 128 kbps unless it says
  otherwise. A stream that fails partway — a file that can't be read, a decode
  or encode that fails, a bug — ends with an error, never as if the track
  ended there. A bug among them, such as a read of the track that panics, is
  reported as one.
- **Login.** Only token login is accepted: the client sends its username, a
  salt of at least six characters, and the MD5 of password plus salt. It doesn't run
  without both a username and a password. Failures come back as Subsonic
  error documents, which clients read, not HTTP errors; a request that hits a
  bug is reported as one and answered with a generic error document. The messages in those
  documents are always English: the request carries no language, so bae has
  none to translate them into, and clients act on the code.
- **Where it listens.** On this machine only by default. Available on
  offers this machine only, each network the machine is on (Wi-Fi, a VPN),
  by name and address, or every network. On the Mac a network's name is the
  one System Settings gives it, else the interface's own name (`en0`). On
  Windows it is its adapter's, as Windows shows it; on Linux it is the name of
  the connection NetworkManager has up on it, else the interface's own name
  (`wlan0`). bae reads the names again when the list of networks changes.
  A network is kept as that network,
  not its address, so the server follows it to a new address, stops when it
  has none and starts when it has one again. A network with no address is
  offered only while it is the one chosen, marked not connected. The default
  port is 4533.
- **Settings.** The switch sets whether the person wants Subsonic to run.
  Settings reports whether it is running and, if not, why. While the server
  runs, *Available on* shows the address an app connects to and lets the
  person copy it. The address is `localhost` for this machine only or the
  network's own address. The app never shows `0.0.0.0`. Several addresses
  are listed, each with its network's name; a single address has no name
  beside it. Each address stays on one selectable line. The Copy button
  reserves its space and shows its icon on hover or keyboard focus. Copy
  sends the address alone to the clipboard and leaves the row in place.
  The pop-up names the
  network alone when closed ("Wi-Fi") and with its address in its menu. Why it isn't running: a
  missing username or password goes with its field, an occupied port goes
  with the port, and a network with no address is a network status.
  Other failures appear as general server errors. On Windows and Linux,
  Settings offers *Details* and *Retry* for a general start failure.
  *Retry* asks bae to start the server with the saved settings.
  The switch stays on, and bae starts the server as soon as it can.
  While another program holds the port, bae tries it again every second, so
  the server starts when that program lets go, with no change to a setting.
  Each field saves on its own when the person presses Return or leaves it, and
  the port and the username also after a pause in typing. The password field
  waits for Return or for the person to leave it, since half a password is a
  wrong one. A saved password shows as dots, bae does not read
  it back, and its field is empty again after a save. An empty password field
  saves nothing, so the saved password stays. On Windows
  and Linux bae stores the password in the system keyring. A port or network
  change restarts the server at its new address, and a username or password
  change applies to the next sign-in.
  While Subsonic is on but the server is stopped, Settings indicates the
  problem for Subsonic. An entry under *Needs attention* in Activity opens
  Subsonic settings. Both distinguish a server that could not start because
  of its own failure from a warning. The person can dismiss the entry from
  Activity until the server has run and stopped again.
- **Ids** carry their kind: `ar-` an artist, `al-` a release, `tr-` a track. A
  cover's id adds a version, so a client caching art fetches a new cover.
- **Out of scope.** Playlists, stars and ratings, play counts, podcasts,
  jukebox. Scrobbles are accepted and ignored; album lists that need play
  counts or genres come back empty.

### 8.2 MCP

The MCP server offers the automation tools, for agents.

An agent connects to `http://127.0.0.1:47777/mcp` with the bearer token bae
shows. It can list watched folders and import candidates, search the
catalogs, pick a candidate's release, set its fields, labels, pressing facts
and cover, start its import, and read, edit, export or move a library release
(Appendix E). Each tool's input is a JSON schema; a tool that fails returns its
typed error.

The server listens only on this machine, and every request must carry the
token. A request that hits a bug is reported as one and answered with an
internal error: HTTP 500, or, for a tool call, the call's own internal error
in the response stream already under way.

While the server is on and its port is taken, bae tries the port again every
second, so the server starts as soon as the port is free, with no change to a
setting. A switch between two libraries that both have the server on one port
starts the next library's server this way, once bae has closed the library it
left.

On desktop, Settings' Automation page turns the server on or off and sets its port.
Its Status row shows what the server is doing now: the page reads the status
live, so the row changes as the server starts, stops or fails, a start on a
port that has just come free included, with nothing for the person to press.
If bae can't read the status, the page shows why, with *Retry* when reading
again can help.
Its switch shows the new setting while bae saves it, and the stored setting once
the save returns, so a save that fails puts the switch back. *Save*, Return in
the port field and the switch each save the typed port with the switch's
setting, and *Save* and the token buttons are off while a save or a token
button's call runs. A save and a token rotation run to their end when the person
leaves the page, turning the switch ends no rotation, and a save or token button
that fails after they left shows why in an alert.
*Copy token* copies the MCP token and shows *Token copied*, and *Rotate token*
makes a new token, copies it and shows *Token rotated and copied*.
If the server fails to start while the switch is on, Automation offers
*Details*, which says why. On Windows and Linux it also offers *Retry*, which
asks bae to start the server with the saved settings.

---
## 9. Across the apps

Every app does the same things with a library: open it, read it, watch it
change, import, play, move files, sync, and change settings. Every app
follows the same rules for each, which this section states.

On the Mac and iOS, closing a screen does not stop a write that the person
started there, and a write that fails after its screen closed shows why in an
alert. On the Mac, the alert also shows when the library closed before the write
failed. Where this spec says that closing a screen ends an operation, as
for a storage setup or for adding a device, that rule holds instead.

### 9.1 Opening a library

bae keeps its own directory, `~/.bae` under the person's home, and registers
each library there by id.

On the iPhone, bae gives the files in each library's store, which coven keeps
under `~/.bae/stores/`, Apple's file protection class *complete until first user
authentication*, and does not rely on Apple's default, which is the same class
today. Once the person has unlocked the iPhone after a restart, bae can read and
write these files while the iPhone is locked, whatever Apple's default becomes.
bae's cache of a library, in `~/.bae/libraries/<library id>/`, keeps Apple's
default. In a simulator bae asks for no class: a simulator is never locked, and
its files are on a Mac's volume, which may keep no classes.

Creating a library registers this device under the device name the person
gives it and gives the creator their profile, under the name they typed, in
the same step (§5.4). Given no library name, bae names the library itself. A
blank creator's name fails before anything is made.
On Windows and Linux, Create stays disabled until the person enters a name.
bae trims the name before it creates the profile and chooses the library name.

Deleting a saved restore code (§5.6) deletes it, readable or not, with the S3
key beside it; no library, storage or device's copy changes, and deleting a
code that is already gone succeeds. The question the apps ask first names the
library of a readable code and names none for an unreadable one.

When the system keychain refuses a library's key for now, the Mac shows the
keychain screen and opens the library again once the person unlocks the
keychain, and Android shows the failed open with *Retry*. iOS shows the
failed open with *Retry* and opens the library again once the person
unlocks the iPhone. The Windows and Linux app shows “Library locked” and asks
the person to unlock the computer and choose *Try again*. The lock screen
shows that action alongside the unlock instruction. The app also tries once by
itself when the computer wakes, when Windows or Linux's logind reports that the
session unlocked, and when the person comes back to its window. A sign that
arrives while that open runs starts no second one, and a desktop that reports
no unlock keeps *Try again*.

On Windows and Linux, bae reads the computer's libraries again when the person
comes back to its window, for the menu that switches libraries. A read that
fails keeps the list it had. With no list, or with a list that says nothing
about the library a screen asks about, such as one that failed to open, the
menu and that screen show why the read failed.

On Windows and Linux, bae checks for unfinished removals and uses the
device's library order, which puts the active library first. When a removal
stopped with files left to delete, the welcome view says why. When another
try can work, the view offers *Retry* to finish the removal, also after a
*Retry* that failed, as the Mac and phone apps do. When the first library
cannot open as it stands,
the view shows the reason for that library. A failure to discover or open a
library shows its own notice and offers *Retry* when the reported cause
allows another attempt. A failed open shows once the list has answered, under
its library's row, or above the list when the list does not have the library.

The Windows and Linux welcome list refreshes after a removal. A row's ⋯ menu,
or a right click, offers *Finish restoring* or *Finish reset from cloud* for a
library whose reset or restore stopped partway, *Finish removing* for one whose
removal stopped partway, *Details…* for one that opens, and then *Delete…* for an openable
library kept on this computer or *Remove…* for a synced library or a copy it
cannot open. *Details…* opens a popover beside the ⋯ with what the Mac's
shows. A library whose name cannot be read has a *Remove…* button on its row
in place of the menu. Under the list, *Add library…* offers *Create new
library…*, *Scan code…* and *Enter code…*. Before removing an openable
library, bae checks for unsent changes. If that check fails, retrying repeats
the check and asks for confirmation. If the removal fails after confirmation,
retrying repeats the confirmed removal. When a device has already left the
library, retrying deletes the remaining local files (§6.4).

The Windows and Linux setup screen starts a scanned code once it has the
information it needs. A typed or pasted code waits for Continue. The screen
asks for an S3 key when the code lacks one. An invitation asks for the
person's name unless this computer has a join under way for that library.
The app resumes an unfinished join before an unfinished restore. If an
installation cannot resume because bae cannot read it, the welcome screen
asks before discarding it.

**How far an open has come.** Opening a library can take a while on a large
one: after an app update it runs the migrations the library hasn't run, and
after a new version of SQLite or of one of bae's orders or functions it
rebuilds the indexes they changed. An open reports each of these steps as it
runs, with how much of it is done: first rebuilding, counted in rebuilds, then
migrating, counted in migrations, at most four times a second within a step
([coven E1](https://github.com/bae-fm/coven/blob/main/spec/api.md#e1-opening)).
An open with neither step reports no step progress. The apps show each
step and how far it has come while opening or switching libraries,
restoring over this device's copy, and, on the Mac, counting what removing
a closed library would lose. During a wait the app names what it is doing.
Windows and Linux show the step's name above a bar that fills to the reported
fraction or moves while the total is unknown. The opening stage centres the
progress group and aligns the name with the start of the bar. The stage shows
the step that is already running when it appears. When the stream clears the
step, the app centres the spinner with the operation's waiting message. A row
that already shows a spinner can show the step's name in place of the bar.
Screen readers on Windows and Linux announce the work by name and report a
number when progress has a known fraction.
At launch bae can be finding the device's libraries or opening the library.
On desktop it can also be setting a library up, closing it, removing it or
resetting from cloud, and on iPhone it can be closing it, removing it or
resetting from cloud. A reset says "Resetting from cloud…" until it first
reports a step.

**How far a setup has come.** Creating a library, a restore and a join each
report their steps the same way: a restore or a join reports where it stands
(connecting, waiting for approval with the confirmation number and when it
checks next, loading, or the records it waits on), and creating a library
reports its one step. A dev reset, which a dev build runs on the Mac or Linux,
reports finishing earlier removals, removing each library on this device
(counted by library), deleting their saved restore codes (counted by code),
deleting this device's pairings with speakers, deleting bae's files on this
device, creating the profile's library, setting it up, and connecting it to its
storage. The first step that fails stops it. The apps show the step's name and
how much of it is done. The app indicates progress without a count for a step
with no units and for each storage setup step other than loading.

A restore, a join and a device reset load the library from storage, and say
where they stand state by state: signing in to Dropbox or OneDrive, when they
need to, then a new installation's database opening, then
connecting, waiting for approval (a join's), loading, registering this device
(a restore's and a reset's: the admin's approval registered a joining device),
and finishing: keeping this device's keys and publishing the library, the last
work before it opens. A join reports loading for the check that finds its
approval, then finishes, then reports loading again for the library it
published
([coven E10](https://github.com/bae-fm/coven/blob/main/spec/api.md#e10-joining-and-restore)).
Loading reports its steps with how much of each is done: reading the library's
history for the person's keys, counted in slots, when the saved copy holds
none for them; downloading each saved copy, the one every member reads and
then each circle's, counted in bytes; writing the copies into the library
here, counted in tables; applying the changes saved with them, then
downloading and applying the changes made since, counted in changes. A step
runs only when it has work. The apps name each step and show its progress
when restoring, joining or resetting. While they
sign in, macOS, Windows and Linux say "Signing in to Dropbox in your browser…",
and Android and iOS "Signing in to Dropbox…", each naming the provider.
Registering and finishing have no count, since how much the registration reads isn't
known until it has read it: the apps name each as they name connecting, and a
join that has found its approval can no longer be cancelled. A restore can be
cancelled until it ends, a join while it signs in, opens or connects, and a
reset while it signs in and not after; the apps show Cancel only while it can.
On Android and iOS a reset's screen shows none: closing the provider's page
gives the sign-in up.

On Windows and Linux, a failed open offers *Reset from cloud…* under its
library's row, with "Something is wrong with this library’s data.", when core
reports that reset can recover the copy. It opens the reset screen, titled
"Could not open", with the same line, *Cancel* and *Reset from cloud…*, which
asks before it resets: "You will lose edits on this computer that have not
synced." A confirmed reset that fails says "Could not reset from cloud" and
offers *Retry* after a network failure, or *Sign in again…* when Dropbox or
OneDrive refused the saved sign-in, which signs in and then resets. On a Mac,
Windows and Linux, that refused sign-in also shows a line under the title that
names the provider, such as *Signed out of Dropbox*. A Mac does the same on its
welcome screen for a reset that fails there. A busy database offers *Retry*. An
open that fails because a reset stopped partway
finishes it at once, and one that fails because a restore did goes on with it
at once from what core kept, on the screen that shows how far it has come and
offers *Cancel*. If that restore fails or is cancelled, the sheet that asks for
the person's current restore code, titled "Finish restoring this library", with
*Scan code…*, *Cancel* and *Finish restoring*, shows over the library list.
When finishing a reset fails because Dropbox or OneDrive refused the saved
sign-in, the screen offers *Sign in again…*, and after any other failure it
offers *Finish reset from cloud* again.

A phone gives back the memory that the open library's store keeps cached: on
iOS when the system warns of low memory and when the app goes to the
background, and on Android each time the system asks apps to trim their memory.
Later reads load what they need again.

**Closing a library** stops the desktop's servers, then playback, saving where
it was, then identification and import, then the library's background work, and
last closes the library's store, which stops sync. A close waits for no storage
provider: closing the store drops each upload, download and read under way, the
sync pass, and each other call waiting on the provider, and the next open goes
on from what they recorded. A server's stop, the cast session's included, waits
for no client: it ends each of its connections and gives up each request and
tool call under way. A close waits for no AirPlay receiver: it gives up each
connect to a receiver, each request that a receiver has not taken and each
reply that a receiver has not sent, so a pairing or a session's setup under way
fails there. A pairing by code, which the receiver keeps, is the exception:
once a request made from the code has gone to the receiver, the pairing runs to
its end. A close still sends the TEARDOWN of a running session, so that the
receiver stops, and does not wait for the reply. When the connection cannot
take the TEARDOWN at once, the close closes the connection without it. A close
waits for no catalog's answer and for no import to run to its end: it gives up
each identification whose answer is not yet being written, it cancels the
lookups of each typed search, it gives up each release, album or cover a person
picked that bae is still reading from its catalog, and it cancels each import
that has not begun writing its release, as *Cancel all* does (§3.7). An import
that is writing its release finishes the write. A close also gives up a read of
a folder's file tags once the file under way is read, and bae stores nothing of
the pick or file decision the read was for. A close gives up each removal of a
watched folder that has not begun writing, and bae keeps watching the folder. A
close the app shows reports each step as it starts: stopping the desktop's
servers, stopping playback, stopping identification and import, ending the
library's background work, and closing the store. The apps name each step and
indicate progress while it runs. Before and between steps, both apps say what
they are waiting for: closing or removing the library. That covers closing a
library, the close before restoring or resetting this device's copy, and, on
Android, the close of the library a newly opened one replaces. Quitting the Mac
app, and the close after a removal or a failed open, show nothing. On Android,
when an open fails or is cancelled, a cancel while core is still opening the
library included, the app closes the library that core opened. Once the Android
app starts to close an open library, a cancel of the action that asked for the
close doesn't stop it. A step of the close that breaks on a bug is reported as
one and fails the close, and the steps after it still run. Core reports as a
bug each close that fails, including a close of a library that is already
closed. The library is closed either way, so the Mac and Android apps go on as
after a close that succeeded: each ends the library's session and goes on to
the welcome screen, or to the restore or reset the close came before, and there
shows core's line for the failure, such as *Something went wrong.* The Mac app
shows the line in an alert, with the cause behind Details, and the Android app
shows it in a snackbar. A failed close from Quit stops the quit to show the
alert on the welcome screen, and the next Quit quits. A failed close of the
library that a newly opened one replaced shows over the new library: the Mac
alert is titled *Could not close the previous library*, and the Android
snackbar has no title.

On Windows and Linux, a switch keeps the current library open until the
requested one has opened, and the window shows how far that open has come.
Asking to switch makes bae ignore the answer of each file picker that still
waits for one. The system dialog stays on screen until the person closes it,
and the sheet that opened it can then open another.
Once the new library opens, bae closes the previous one, which stops its reads
and clears its profile. A switch whose open fails leaves the current library
open and shows the failure over it, in Activity. A locked keychain instead
shows the locked screen until the library is tried again (§9.1). On a Mac,
Windows and Linux, asking for the library that is already open shows it again,
opens nothing and gives up an open of another library that is still under way.

When reading a library's initial settings fails, the Mac, iOS, Windows and
Linux apps close that library and show the settings failure. With no other
library open, Retry repeats the original open request when the cause allows it,
and when the close fails too, an alert also shows the close's failure. The Mac,
Windows and Linux apps title that alert *Could not close the library*. With
another library open, the screen doesn't show the failure of that close. If the
settings read itself ends with a cancellation or a shutdown and the close
fails, the app shows the close's failure. When the person opens another library,
closes or resets the open one, or quits before this open ends, the app logs a
failure of this close and doesn't show it.

On Windows and Linux, closing the main window and *Quit bae* do the same: bae
saves the playing place, shows closing progress and then quits. The *Settings*
and *Storage Manager* windows close with the main window, and closing either of
them leaves bae running. *Close library* shows the same progress and then the
welcome view. A failure to close leaves the window open on the welcome view and
shows *Could not close the library* with the cause, and the next close of the
window quits. A request that comes while a library closes
waits for that close and gets its result: bae closes a library once. A request
to open a library while the window closes cancels the quit. A request made
before the close does not: the quit goes on whether that request ends on a
locked keychain, an unfinished reset or restore, or a newly opened library.
*Cancel* on the screen that finishes a restore cancels the quit. A playback save
that fails stops the quit and shows the failure, after a switch has replaced its
library too. bae accepts no later launch from the start of a quit, and accepts
later launches again when the quit is cancelled or a save or close fails. bae
finishes closing a replaced library before it starts the next open.

**The main window's size on Windows and Linux.** The main window opens at the
size a library opens at, in the middle of the primary display: 1350 × 850
logical points, cut down to the display's usable area, and never under
900 × 600. A Wayland compositor places the window itself. While a library is
open, the person can't make the window smaller than 900 × 600. A setup screen,
which is the welcome, a locked keychain, a reset, an unfinished restore or a
failed start, keeps the window at 690 × 600 with *Maximize* off, and keeps its
top left corner where the platform lets an app place a window. A loading screen
keeps the size and limits the window has. A library that opens after a setup
screen takes the size a library opens at on the window's display. Where bae
can't read the desktop's displays, the window opens at 1350 × 850 logical points
in no place bae chose, or, as a library opens after a setup screen, keeps its
size within the library's limits, and an alert says that bae could not use the
window position.

### 9.2 Reading and watching

Every screen shows the library as it stands, and changes as soon as a write
changes what it shows. A read that fails shows its failure, and the screen
goes on following the library, unless the library closed or can no longer be
read or written. A read that fails before it reads anything, as when the
database doesn't open for it, runs again after the next write, whatever that
write changes.

The Windows and Linux app's title bar shows the person's picture or initials
in the button that opens their menu, and leaves the button's place empty until
the first read answers.

A screen draws the facts its own reads give each row. No screen works out a
fact by comparing the rows of one read with those of another: a track list
marks the current track because its own read joins what playback names
(§9.7), not because the app compares each row with the now-playing row.

On iOS, a screen reads only while it shows. A screen that a push or a
full-screen cover hides stops its reads, and so does a sheet that a
full-screen cover hides. When Back, a swipe-back or the cover's close uncovers
the screen, it reads again and shows its last content until the new answers
arrive, never its loading state. The screen under a sheet stays partly in view,
so it goes on reading.

On Android, a screen reads only while it shows. A screen that a push hides
stops its reads. When Back uncovers the screen, it reads again and shows its
last content until the new answers arrive, never its loading state; an album's
page comes back on the release it showed. The screen under a sheet or a dialog
goes on reading.

On the Mac, a view ends its own reads when it leaves, and a sheet ends its
reads when it closes.

On Windows and Linux, a screen that leaves view suspends its own reads. When
it returns, the screen keeps showing its last answers while it reads again.
The session's shared reads continue while the library is open. A person or
work page uses answers for the current library and selection. Returning to a
work already shown keeps its last page while its reads restart. Placeholders
use the dimensions of the line, cell or picture they replace. An empty pane
centres its title and shows the description and actions that the screen
supplies.

On Windows and Linux, an album page waits for the head, release choices,
chosen release and track list for its current request. While another release
of the same album loads, the page shows its previous answer. Choosing another
album clears the page.

On macOS, Windows and Linux, a failed read of an album's page shows its error
and Retry in the page's place, also when the page showed the release before it,
and Retry starts fresh reads for the current request. The page comes back when
the failed read answers again.

On macOS, Windows and Linux, the library search keeps the previous results
while the trimmed text changes, until core answers the new text. One live read
follows the new text after 300 milliseconds without typing. The search shows
answers for the latest request and clears immediately when the field is blank.
The library starts the playlist list, the add targets, their counts and the
create permission together when a screen or menu first needs them. Those reads
continue until the library closes. The playlist page moves its head and entries
reads to the selected playlist and stops them on dismissal.

On Android, moving progress bars, the logo on the welcome screen and About, a
downloading picture's pulsing tile in the gallery's strip and the arc that
turns around play/pause while a track waits on storage hold still when the
system turns animations off.
On Android 12L and earlier, they also hold still during Battery Saver.
Android's render thread plays a moving progress bar's piece, the logo's float,
the tile's pulse and the arc's turn, so the app runs no work on each frame
while they move, and the system's animator scale sets their speed.
On Android 12L and earlier, a change of the animator scale from one speed to
another while one of them moves can leave it moving at the earlier speed until
it starts again.

**Long lists.** The album grid, the artist and composer lists, a composer's
page, the sections of a person's page, the download queue, the Storage manager,
the phones' Releases page, an artist picker's search, the merge finder, the
queue's upcoming tracks, History and the import list each sort by terms that
end with a unique one, so every row has one place. A list reads its rows and
the place of the first of them from one state of the library, so a change that
moves rows and adds or removes others shows in one step. The list of each
section of a person's page reads from that state where the section ends on the
page, too: for *Works* how many of its rows the page shows, and for each other
section how many rows it has. A list shows a placeholder
at each place whose row it hasn't read yet. When rows come or go
above the rows on screen, the list keeps the top row on screen where it was,
however many rows come or go at once. On a Mac and on an iPhone, the top row
that the artist and composer lists, a composer's page, a person's page, the
whole list of one of its sections, the merge finder and History keep is the
first row that starts on screen. That row also stays where it was when the row
above it, which the top edge of the screen cuts, leaves. The same holds for an
artist picker's search on a Mac, and for the album grid, the Releases page and
the download queue on an iPhone. The album grid on Android and on the iPhone
keeps the line of its first album on screen at the same height, in
whichever column the album then is, and stays at its top while the person has
it there. History and the queue, on a Mac, on an iPhone, on Windows, on Linux
and on Android, stay at their top while the person has them there, so a row
that arrives above the first one shows, and on a Mac so does an artist
picker's search. While a queue on Android, on a Mac, on an iPhone, on Windows or
on Linux shows a move that core has yet to store, it keeps the first row on
screen that the person did not drag. When the person scrolls during a move in
what's playing from, the queue goes on keeping the track of what's playing from
that it kept at the drop, and as the move returns puts it at the distance from
the top that the scroll left it at. The iPhone's queue instead keeps the first
row on screen after the scroll. When another order,
a reopen or a jump changes the list, the list keeps drawing the rows it has until
the new rows arrive, so the screen never empties. When a read of another order's
rows or count fails,
the album grid, the artist list and the composer list on a Mac, on Windows and
on Linux keep the old order's rows, and the window's alert shows the failure. On
the iPhone the list shows the failure in its place. On a Mac these three lists
change to another order once the new order's rows and count have answered, and
for the grid grouped by artist its artists' headings too. A list that replaces
another opens with the screen size of the one it replaces, so the swap happens
once the new rows fill the screen and no frame shows placeholder rows. §2.1
(*How the album grid moves*) states how the album grid on macOS keeps its place
as its rows change. On Windows and Linux the laid-out rows set the window's
visible range, including partially visible rows: the album grid's range is the
positions of its cards in view, and counts no artist heading or open album.
The queue's range differs while a move in what's playing from is out: on a Mac,
on Windows and on Linux it starts at the track of what's playing from that the
queue kept at the drop and counts a screen of rows or more, wherever that track
is, on screen or off it. A
jump requests the target's page and keeps that request while the target is still
in range and its row has yet to arrive. The list keeps the top row's identity
and offset when rows shift above it. If the row disappears, the list uses the
current position. When a change gives the top row another place in the order, as
a rename does in a list sorted by name, the import list and the other lists on
Windows and Linux use the current position, though the album grid on Windows and
Linux still follows its top album (§2.1) and the queue there follows its top
track. Elsewhere the list follows the row if the rows it reads around the screen
still include it, and otherwise uses the current position. When a track of Up
next on top of the iPhone's queue leaves the queue, the next row on screen stays
where it is. When a track of what's playing from on top of it leaves, the track
that then has its place shows there. When tracks come or go above while the
iPhone's queue still scrolls after the finger has lifted, the scroll ends there
with the rows in place. When rows come or go above while the person scrolls the
artist or composer list, a composer's page, a person's page, the whole list of
one of its sections, the merge finder or History on a Mac or on an iPhone, the
scroll goes on, and so does the momentum after a trackpad's gesture or a
finger's drag. The same holds for an artist picker's search on a Mac, and for
the album grid, the Releases page and the download queue on an iPhone. On
Android, a list or the album grid that the person drags or flings scrolls on as
rows come or go above. The import
list's headers and broken folders keep their positions instead (§3.2). On a
person's page on a Mac, on Windows and on Linux, while the header, the bio or a
section's heading is the first thing on screen, the page keeps that where it
was. Before the artists or composers list has counted its rows, it asks for the
rows that cover its view at the scroll it keeps, and one more. It builds only
the rows in view, and laying a row out to measure the rows asks for no picture.
On Windows and Linux, an artists or composers list that comes back into view
opens on the row it left at its top, though rows came or went above that row
meanwhile. When the person changes the list's sort order, the list keeps its
scroll offset and follows no row.

The artist picker's search puts the artists whose id or name the text matches
exactly first, then those whose name starts with it, then the rest, by name
and id. Until the rows for new text arrive, the picker shows the rows the
previous text found; when the new text's first read fails, the picker shows
that failure instead of a list.

**The Storage manager's selection.** A click or an arrow key changes the
selection, and an arrow key with Shift extends it. Command-click on macOS and
Ctrl-click on Windows and Linux toggle a release in the selection. Shift-click
selects the range between two releases in the list's order, including both
ends. On macOS a Shift gesture adds its range to the selection, and Shift with
an arrow key back toward the release picked last without Shift takes out the
release it leaves. That press takes out none when the list doesn't show either
of those two releases. A Shift-click that only shortens the selected range
takes out the releases it drops. With no release picked and none selected, a
Shift-click selects only the release clicked. On Windows and Linux the range replaces the
selection. Select All, Command-A on macOS and Ctrl+A on Windows and Linux,
selects the full list. Both include releases beyond the visible rows. Choosing
another of *All*, *Local* and *Cloud* clears the selection, and the window
opens with no release selected. An arrow key moves from the release the person
picked last, wherever the list is scrolled, and the list scrolls to show the
release the key picks. When the person picked none, as after Select All, the
Down key moves from the last selected release in the list's order and the Up
key from the first. With no release past the one it moves from, the key picks
that one. When the list doesn't show the release the key would move from, or
the person picked none and no release is selected, the key picks the first
release in view. A held arrow key moves the selection as fast as the list
answers: a press that arrives while the list still finds the release for the
press before it waits, in place of any press that waited already. A click,
Select All, a scroll by the person or another sort, search or filter drops the
presses that have not moved the selection yet. On Windows and Linux a Shift
gesture selects from the release the person picked last without Shift, or
selects only its own release when they picked none. A Shift-click moves the
release picked last at once and selects its range once the list has read it. A
Shift-click made while the list still reads a range does not stop that read:
the list selects that range, then reads the range to the release picked last.
Shift with an arrow key reads the release it picks and the range to it
together, then moves the release picked last and selects the range at once, in
place of a range the list still reads for a Shift-click. On Windows and Linux
the Menu key and Shift-F10 scroll the list to show the
release picked last and open its menu under its row. When the person picked
none, they open the menu of the first release in view. When the list doesn't
show the release picked last, they open no menu. Pressed while the list still
finds the release for an arrow press, they wait for it, then open the menu of
the release it picks. The app offers only the storage actions every selected
release allows. A row's menu acts on the row the person clicked, or on the
selection when that row is in it, and its *Inspect* selects the clicked
release alone and opens the inspector. The menu of a selected row shows that
it is reading until bae knows which actions the selection allows. A double-click on a release
opens the inspector, and another one closes it. The inspector shows, and the
storage actions act on, a selected release only while the list holds it: a
release that finishes uploading out of the Local list, no longer matches the
filter, or is deleted leaves the inspector and the actions' targets as it
leaves the list. An action that asks first, or that opens a folder or save
prompt, runs on the releases that the actions' targets named when it asked. For
Move to cloud, Unpin and Move to This Mac or This computer, core passes over
the ones that no longer offer the action (§4.2). A new sort lists the same
releases, so a Select All that bae still reads goes on. A new sort drops a
Shift range or an arrow key's move that bae
still reads, since the answer depends on the order.

**The Storage manager's inspector** shows the release's files and its entries
in the download, export and upload queues as they stand together. With no
release selected, or several, it says *Select a release*. While bae reads a
changed selection, and then the release it newly names, the inspector keeps the
release it shows. A new sort leaves the inspector and the selection's actions as
they are. The inspector also keeps that release while bae reads which selected
releases a new filter or search lists. When that read fails, the inspector says
*Select a release*. When the inspector's read of a release fails, the
inspector says why in place of the release, the one it showed before included,
with *Details* (§9.6) and, where reading again can help, *Retry*. For a
release with no files, it says *No files* in place of the file list. The Storage
Manager's queue controls apply to the whole queue (§4.2). For an
upload, the inspector counts files uploading, queued and stored, omits
zero counts and offers cancellation. While files are moving, it shows
the bytes stored or sent and their rate. Each file shows its name and
size, and whether it is waiting or moving. A moving file shows its byte
progress. When a file waits on a reason, pointing at it shows why. While a
pin runs, the inspector counts files pinning, queued to pin and pinned, omits
zero counts and offers cancellation. During the download, the inspector shows
how many bytes the release holds and how fast they arrive. Each waiting file
indicates it is queued, and each downloading file shows its progress. During a
move to This Mac, or to This computer on Windows and Linux, the inspector
counts files moving, queued and done, omits zero counts and offers
cancellation; before a file moves, the count of waiting files names the move.
While the move runs, it shows the bytes downloaded of the release's size and
of the current file. Each file indicates when it is waiting or downloading and
shows its download progress. The status clears once coven places the copy. A
screen reader reads each file's status as Queued to upload, Queued to pin,
Queued to move to This Mac, Uploading, Pinning, Moving to This Mac…, Waiting
for a file or Could not move to the cloud, with This computer in place of This
Mac on Windows and Linux. For a failed pin, the inspector says the pin failed
and offers *Details* (§9.6), retry (§4.3) and cancellation.

A click or an up or down arrow key selects a file, and selecting it shows its
details under the file list, which keeps the selected file's row in view.
Selecting another file keeps the details shown until bae has read that file.
When the read of the selected file fails, the inspector keeps the list and says
why under it, where the details go, with *Details* (§9.6) and, where reading
again can help, *Retry*. A
button closes the details, as does clearing the selection. When the read of the
release answers that the library no longer holds it, the inspector clears the
file selection. The inspector shows the file's name and folder within the release's folder, what
kind of file it is, its audio format, and its size. A file's kind
comes from the role and document kind its import stored (§2.2): a CUE sheet,
parsed or not, a rip log, an AccurateRip report, a playlist, text, or a
damaged image; and from its content type, an audio file's or an image's
format, and a PDF.

### 9.3 Importing

The import list and the pane show the step each candidate's import is at, and
how far through it the import has got. The search form suggests the clues the
candidate's run is reading, else the clues stored for it. Two edits of one
candidate never leave its rows disagreeing about which rows belong together.

### 9.4 Playing

A preview's Pause and Play are each their own command, and a preview already
paused or playing stays so, so a pause from the lock screen or a media key
never starts a paused preview.
On Windows and Linux, the preview controls send their pause, resume, seek and
stop commands to the file preview. The now-playing bar sends its transport
commands to the library player.

What playback is doing is one row that coven keeps in this process's memory,
`playback_now`: the playing track, its phase and whether its load waits on
storage, the volume, the mute, where playback is going (a receiver by its id,
name, kind, model, address and whether it takes a volume) and the preview. Why
playback last failed is a row of its own, `playback_failure`, until playback
next plays or the person dismisses the failure notice. A failure because an
AirPlay speaker no longer accepts this device names that speaker as a
receiver is named above, and Pair again… plays on it. Starting playback with
the library starts the row at stopped. The library's file keeps the volume and
mute in `playback_level`, which playback takes up when it resumes what it
played, and resets to full and unmuted when it doesn't. A track the library no
longer holds shows as a removed track (§7.1).

The failure notice shows wherever the person is while `playback_failure` holds
a row: an alert on macOS, Windows, Linux and iOS, a snackbar on Android. A
second failure while the notice shows replaces the first, and the notice shows
the latest. When the notice ends (the person presses the alert's button or the
snackbar's dismiss button, or the snackbar times out), bae deletes the row, so
a later failure shows again, even one with the same reason as the one before
it.

A full disk leaves `playback_now` and `playback_failure` writable, since they
are in memory: a song goes on until it needs the disk, to move the queue on,
record a play or buffer from storage, and then stops with the full disk's
line. When bae can't keep the volume for the next start, the song goes on.
When bae can't put either row in memory, playback stops with an internal
error, reported as a bug, so the row, the audio and the screens agree.

Each command that puts tracks into Up next (add to queue, play next, add a
release, insert) adds only the tracks the library holds, and the screen that
sent the command shows how many it added, on the queue button on macOS, Windows
and Linux, in a snackbar on Android or in an alert on iOS. When an add puts no
tracks in, no screen shows a count, and only the screen that sent an add shows
its count. On Windows and Linux, a screen reader reads the count until the count
starts to fade out.

On macOS, Windows and Linux the now-playing bar runs along the bottom of the
main window. The playing track's cover, title and second line are one button,
which a screen reader names *Now playing, <title> by <artist>*, or its title
alone when the bar shows no second line, and which opens the playing album at
the track. The bar shows no artist line when neither the track nor its album
credits an artist. For a track the library no longer has (§7.1), a press on the
button does nothing. A right click on the button opens the track's menu (§9.7).
While no track is loading, playing or paused, the bar shows no such button, and
Play does nothing. On Windows and Linux, when bae can't read what's playing, a
notice in the track's place says *Could not read what is playing.*, with
*Details* for the causes. The queue button opens and closes the side pane, and
albums or tracks dropped on the queue button go to the end of Up next.

Five live queries, each its own, give the apps what the queue and the
now-playing surfaces show, so a change to one concern reruns only its query:

- The *queue status* is one row: whether shuffle is on, what the queue plays
  from (its kind, and the album's title when it plays one release), how the
  queue repeats, whether a track can follow and whether one can come before the
  playing track, and whether nothing is to play after the playing track.
- *Up next* gives how many entries it has and one row for each, in the order the
  queue plays them, with the entry's track as the lists show it and this
  person's rating of it.
- *Now playing* is one row: what playback is doing (stopped, loading, playing
  or paused, with the track), the volume and mute, where playback is going,
  why it last failed, and the playing track as the library shows it now, with
  this person's rating of it, or that the library no longer holds it. It names
  neither the repeat mode nor the preview.
- The *file preview* is no row while the preview player holds nothing, and
  otherwise one row with the stretch of the file it plays or has paused, and
  how long that stretch lasts.
- The *media controls* are one row that says what the system's Now Playing and
  remote controls show: the stretch of the file the preview player plays or
  has paused while it holds one, and otherwise the playing track as now playing
  gives it.

The macOS app reads the file preview to show the import's preview controls.
On Windows and Linux, the library session keeps the playback, preview and
media reads open as its windows change. Closing the library stops the reads.

On Windows and Linux, bae connects one system media session to the open
library. A playing or paused preview takes precedence. The session reports the
track's title, artists, album, known duration and cover, or the preview's name
and duration. The preview's local path stays private. The system advances the
position from each matching timeline update. The position holds during a pause,
load or stall.

The system's Play and Pause commands set the state of the player it shows.
Next and Previous follow the library queue's availability, including while the
preview plays (§7.2). Seeking requires a known positive duration and stays within
the track or preview. A skip from the current position also needs that position:
bae ignores one made before the first timeline update of the track or preview,
while a seek to a position goes through. Linux rejects a seek that names a
different playback occurrence. The system receives media keys while bae handles Space in its
focused controls.

Stopping playback clears the session's metadata and playback controls. When
its Windows window closes and another remains, bae attaches the session to
the surviving window. Closing the library releases the system session, its
command handlers and its cover. If the system reports a media session error,
bae keeps playing and shows an alert that directs the person to bae's playback
controls. A cover that cannot be loaded is no such error: the session shows the
track with no picture and bae shows no alert.

bae's seek bars, the side pane's strip and their clocks, the operating
system's media controls and Media3 all move the position on themselves, from a
line in another row in memory, `playback_timeline`. For the
playing track and for a preview, a line is a position, the moment the position
was true, whether it moves on from there at the play rate, and how many of the
seek bar's seeks playback has taken of the track or clip. Each surface works
out the position from the line and the time since that moment on the device's
clock. Past the track's stored length the position holds at the length.

bae writes a new line only as playback leaves the one it holds: playback takes
a seek, even one to where the line puts the track, moves to another track or
clip, pauses, resumes or learns a new length, the pregap ends, or a position
lands off the line. A position from this device's output is off the line when
it differs by more than 50 ms, and a position a receiver states (§7.7) when it
differs by more than a second, since its statuses cross the network. A line
stands while no audio flows: while a track loads, while the output waits for
bytes, and while an AirPlay receiver fills its buffer. Starting playback with
the library resets the row to no line.

An output reports where it is every 250 ms of audio it plays, and at once as
it starts or resumes, moves to another track or place, and reaches a track's
end. A pause reports where it stopped. While a track plays on a Chromecast or
UPnP receiver, each status the receiver gives is a report.

A line's position is negative while the pregap plays, and bae's views count it
up to the start. The operating system's media controls and Media3 show no time
before a track's start, so they show the start, standing, until the line that
begins as the track does.

When the person seeks, with a seek bar or through Media3, that surface shows
the target until a line counts more seeks than the line did when they sought.
When playback accepts the seek, every view that draws the track (the seek bar,
the queue's strip) or the preview shows the target at once, and no earlier
position follows.

When playback ends on a bug of its own, bae says so once: playback stops with
why, on this device, with no preview, and the bug goes to the crash reporter.
The next command starts playback afresh and is served, so the next press works,
and nothing else starts it: each failed start is told once. A command that can't
be served fails
with "Something went wrong". Commands sent meanwhile are served in order.

Playback that starts afresh holds the queue with its repeat mode, the volume
and mute, and the saved entry, loaded paused at its position (§7.8), whether
or not the app restores on launch. Nothing plays until a command plays it, and
a next or previous from the loaded track stays paused. The rest ends with the
playback that ended: a session on a receiver, which is told to stop so it
doesn't play on while the app says stopped, a preview, a preloaded next track,
a side-pause countdown, and the side-end reason of a pause, which comes back
as a plain pause. A play under way keeps what was last saved of it.

### 9.5 Settings

This device's settings for the library are the `preferences` row. Each change
edits the stored row in one write, and every screen follows it with no
restart. Appendix C lists the settings.

The desktop sidebar lists **Appearance**, **Library**, **Playback**,
**Transfers**, **Storage**, **Import**, **Save as**, **Subsonic**,
**Automation** and **About**, in that order. Settings opens on Appearance
when no action names another pane. Up and Down in the sidebar choose the pane
before and after the chosen one, and stop at the first and last panes. The
sidebar shows a *Paused* chip on Transfers while this device's uploads or
downloads are paused, with ↑, ↓ or ⇅ for which, and screen readers
read *Uploads paused*, *Downloads paused* or *Uploads and downloads paused*.

A pane follows what it shows while it is open. Leaving the pane ends those
reads. A change that the person made in the pane still saves after they leave,
and bae still shows its failure.

On Windows and Linux, the Settings window is 690 × 600 logical points and
shows its own caption buttons above the sidebar and the pane. The pane list is
one stop in the keyboard order, the first. A pane longer than the window
scrolls under its title.

On desktop, Settings groups related rows on a surface with a divider between
adjacent rows. A section can show an eyebrow and heading above its rows and
a note or a notice below them. Click a disclosure header or activate it with
the keyboard to show or hide its indented rows. The closed rows take no
space and leave keyboard and screen reader navigation.

On Windows and Linux, Space and Return toggle the focused header. The app
exposes the header's expanded state to screen readers. When a section closes
with keyboard focus inside, the app returns focus to the header.

On a Mac, Settings and Storage Manager each reopen where the person left
them. Settings fits the content it opens with and keeps its previous top-left
corner when the new size fits there. On first open, bae centers each window
within the usable area of the display that shows its main window. When the
main window is closed, bae centers each window on the primary display. If
the previous display is disconnected, macOS fits its saved frame to an
available display. When macOS has no saved frame, bae centers the window as
it does on first open.

If macOS cannot identify the connected display a window is on when bae
saves its position, bae shows an error in the open window and keeps the
last position it saved.

On a Mac, Settings insets its three title bar buttons from the side where
macOS puts them. If the Settings window lacks any of the three buttons or
cannot move them together, bae reports a bug and shows an error in Settings.

On Windows and X11, Settings reopens at its saved top-left corner and fits
its current content. Storage Manager starts at 1100 × 660 logical points and
reopens at its saved normal size and position. bae fits both windows to the
display’s usable area. On first open or when the saved display is missing,
bae centers the window on the main window’s display, or on the primary
display when the main window has no display. Wayland places both windows.
bae requests the content size for Settings and saves a separate Storage
Manager size for Wayland, so a Wayland resize preserves the X11 placement.

bae stores companion placement in device preferences after a move or resize
settles, and before closing a companion. Minimizing, maximizing and entering
fullscreen leave the saved normal placement in place. A companion reopens in
normal mode. On Windows and Linux, a request for a companion that is open brings
its window to the front, and both companions show the new library after another
one opens in place of the old one. If bae cannot identify the display or save the position, it
reports the error and keeps the previous saved placement.

On a Mac, Library settings first shows **Name**, with the library's name
and *Rename…* for an admin or for anyone when the library isn't synced,
then **Library folder**, with *Show in Finder*. When Finder does not show the
folder, an alert in the Settings window says "Could not show the folder in
Finder.", and when the folder is gone, "The folder is no longer there." The
File menu's *Reveal Library in Finder* shows the same lines in an alert in the
main window. With storage, **Sync** and
**People and devices** follow and open their own pages. Sync shows the
sync state. People and devices shows the counts, as in "2 people · 3
devices". For a library with no storage, **Sync** says "Not synced",
explains that the library is only on this Mac, and offers *Set up a cloud
home…*. VoiceOver reads the label and the explanation as one button, the
status as text, and *Set up a cloud home…* as a separate button. The first
screen's library list offers removal (§6.4).

On Windows and Linux, Library settings shows the same rows, with *Open
folder* beside **Library folder**. For a library with no storage, **Sync** says
"Not synced", explains "Your library stays on this computer." and offers *Set
up a cloud home…*. **Sync** and **People and devices** open their pages inside
the pane. A page's heading names it and goes back to **Library**, which returns
the keyboard to the row that opened the page. A read that fails shows why in
its place, with *Retry* when reading again can help.

On desktop, admins can change the systems in **Ratings** through **Albums**
and **Tracks** pop-ups. Each offers *Stars*, *Heart* and *None*. The section
says "Applies to everyone in this library". Members can read both systems
and the note.

On Android and iOS, **Library** in Settings opens the Library page. The page offers
**Name**, with *Rename* for an admin, **Sync**, with its state, and
**People and devices**. Rename opens a field under which "Everyone in the
library sees this name." A phone's library always has storage; on iOS a
library without it is a bug, reported, and the page says "Something went
wrong". On Android and iOS each item opens its page, and on iOS the More menu's
Libraries, not Settings, switches libraries.

On a phone, the library screen's More menu (⋮ on Android) offers
**Libraries**, which lists each library on the device with its storage
provider and account, or why it doesn't open. A tap on another library opens
it in place of the open one. When it can't open, the open library stays and
says why.

**Ratings** follows on the Library page. For an admin, **Albums** and
**Tracks** show the current system and open the choices *Stars*, *Heart*
and *None*. The section says "Applies to everyone in this library". A
member can read each system and the note. The choices stay closed. On iOS,
the app disables the choices while it saves a new rating system.

### 9.6 Errors

Every failure has a category and a detail: the app shows one translated line
per category, and offers the detail, the error's chain of causes, untranslated,
to copy. A category says what the person can do: fix credentials, retry the
network, unlock the keyring, wait for an identification. Appendix G lists them.

An app offers the detail only when it says something the category's line
doesn't: a path, an underlying cause, the provider's or the network's own
message. A notice shows the category's line or gives the failure a title
and says what to do. To see the causes, the person chooses *Details*.
A notice that is one row of a list of problems has no *Details* button, and a
click on the notice opens the causes.
The details start with the category's line if the notice omitted it.
The person can copy all the causes at once, with a Copy button at the
corner of the causes, and the causes wrap before that button so that no
line runs under it.
On desktop, the named Copy control stays in keyboard and screen reader
navigation while its glyph is hidden. Moving the pointer over its text or
panel, or focusing the control, shows the glyph without moving the text.
Activating Copy writes the supplied text once to the system clipboard.
GPUI uses the first line of a diagnostic for a compact summary and shows an
excerpt in Details. GPUI adds an ellipsis when the summary exceeds 180
characters or the excerpt exceeds 400 characters. The Copy details button
appears when the pointer enters the diagnostic panel or the button takes focus.
For a titled notice that leaves out the error category, the details start
with the translated category. Copy details preserves the original causes
and their order, including text beyond the excerpt.
GPUI keeps the notice's buttons in place and disables them while Details is open.

On a Mac, bae says that it copied a text only when the pasteboard took the text.
When macOS refuses the text of a copy button or of **Copy Library ID**, the
window's alert says that bae could not copy it; **Copy details** shows no alert.
A token that **Rotate token** made stays the new token when its copy was refused,
and **Copy token** copies it.

On Windows and Linux, an alert appears in the window where the action
started. Its accessible name and description give its title and message.
Two buttons share a row when their labels fit. A longer label or a third
button makes the buttons stack. Return activates the first action when it
is enabled and safe. Escape activates Cancel when the alert offers it. When
the sheet under an alert that states a failure closes, the alert stays on the
window or sheet below. A confirmation closes with its sheet, as if the person
had pressed Cancel or its only button.
If bae cannot read this build's sign-in settings, the welcome screen or
Activity can show that problem alongside a library failure.
The Mac, Windows and Linux apps have a shared error alert, which shows one
error at a time. An error that arrives while the shared alert shows another
waits its turn: when the person dismisses the alert, the next one shows, the
oldest first. When an error's title, message and causes match those of an
error that is showing or waiting, the app shows the first of the two and drops
the later one. The alert shows on the window the error arrived for. When that
window has closed by the error's turn, the alert shows on the frontmost window,
and while no window is open, the error waits for one. On Windows and Linux, the
frontmost window is the window the person used last, and the alert also moves
to that window when the window that shows it closes before the person dismisses
it. An error that arrives after its library closed shows on the same alert.
Some failures have alerts of their own, such as a playback failure, a
receiver's refusal to play and a failure to remove a library, and those alerts
don't follow this order.
Desktop and iOS alerts and Android dialogs show the causes. On iOS a bug's alert,
"Something went wrong.", asks the person to copy the details and send them
with a bug report, and an alert that offers *Retry* also offers *Cancel*.
An iPhone alert too tall for the space between the status bar and the home
indicator, or above the keyboard, scrolls its title, message and causes
together, and its buttons stay in place. An iPhone alert puts two buttons side
by side when the words of each fit on one line there. Otherwise it stacks them,
with the first button, such as *Cancel*, at the bottom, and VoiceOver reads the
two in the order the person sees them. It stacks three or more buttons in their
order. An iPhone alert is 270 points wide, and at the accessibility text sizes
320 points wide, as iOS's own alert is. At those sizes it draws its text at the
largest size, up to the person's, at which each word of its title, message and
buttons fits on a line. A word too long for its line at the smallest
accessibility size, such as a long device name, breaks and does not shrink the
alert's text. The alert hyphenates no word. On a Mac every alert and
confirmation is macOS's own alert (NSAlert), which macOS draws with bae's app
icon as a sheet on the window, sheet or panel it opens from: bae draws no alert
of its own. The alert blocks pointer, keyboard and VoiceOver access to that
window until the person dismisses it. When the sheet, document viewer, audio
preview or lightbox under an alert that states a failure closes before the
person dismisses the alert, the alert shows again on what is below, so the
person still sees the failure. When the window under a viewer, preview or
lightbox closes, the alert on it closes with the window, as if the person had
pressed Cancel or its only button. A confirmation closes with what is under it, as
if the person had pressed Cancel or its only button, and so does the alert that
a notice's Details opens, since the notice states the failure. VoiceOver
announces the alert by its title, and it holds its message and buttons. An
error's causes, with their Copy button, show under the message, and so does the
box that stops an alert asking again. A message taller than fifteen and a half
lines scrolls inside the alert, and the title, the causes, the box and the
buttons stay in place.
On a Mac an open sheet, the document viewer and a lightbox keep the pointer,
keyboard and VoiceOver inside them in the same way, until the person closes
them. The keyboard shortcuts of the window under one stop answering, and the
main menu's commands answer as before. A click on the window of one of them
brings bae forward.
The side pause, the document viewer and a file's audio preview dim the whole
window behind them, title bar included. Every Mac sheet and alert is a system
sheet, which macOS hangs from the window or from the sheet it opens from, such
as Change cover from the release editor or the alert Unpin raises from Storage,
and adds no dimming of its own: what the sheet hangs from shows only the dimming
macOS draws. A sheet that sizes itself to its window, such as the release
editor, takes its size from the window, also when it hangs from another sheet,
as Pictures does from the person editor, and follows the window as it resizes.
The first button is the default. Return presses it unless it is destructive,
since macOS gives a destructive default no Return key. Escape presses Cancel. A
category whose line
names the whole fault, with the counts, discs or folder it carries, shows the
line alone, since its detail is the same sentence again in English.

An app offers *Retry* on an error only when making the same call again can get
past it: a busy database, the network or a keychain locked this second can
pass; a damaged database, a bug, an edit to fix or a call only another call
answers can't. A database failure says which it met, from SQLite's or coven's
own answer: busy (another connection held it past SQLite's wait, the store
open in another process, coven's own work the call waits on, or what it read
changed under it), damaged (a page SQLite can't read, a file that isn't a
database, a stored value nothing writes), or refused (anything else). A full
disk is none of these: whatever operation meets it, the failure is `DiskFull`.
bae-store's `database_failure.rs` classes `CompiledSchemaUnchecked` as refused,
and so `CompiledSchemaDiffers`: an open refuses a library whose schema differs
from the one bae's build compiled for it.
Appendix G lists which categories offer it.
The network category's line, "Could not reach the cloud. Check your
connection.", leaves out "try again", since *Retry* says it.

A failure while bringing a library up has a step as well as a category: bae
starting, opening secure storage, reading sign-in settings, listing this
device's libraries, or opening, resetting, closing or removing one. Each app
titles the failure by its step, so a
keychain that won't open never reads as a library that failed to open; the
category's line and the detail are what its *Details* opens. The notice's
button is the fix: a failed listing, open or reset offers *Retry*, which runs
the step again, when its category offers *Retry*, and no line tells the person
to try again. A step that no button can run again says in a line under its
title what is wrong and what the person can do: when bae could not start, "bae
cannot set itself up on this device. Restart the device, then open bae
again."; under "Could not open secure storage", "Without it, bae cannot open
any library. Restart the device, then open bae again."; and when bae cannot read its
sign-in settings, "Sign-in unavailable" over "This copy of bae cannot sign in
to Dropbox or OneDrive. Reinstall bae.". A listing fails as a configuration to fix
when a folder or a file under it can't be read, as deleting fails when it
finishes a library's recorded deletion, and as a bug, "Something went wrong",
when coven's work for it panicked.

When bae cannot read sign-in settings at launch, the problem stays visible
through the run even if the library opens or another failure occurs.
While a library is open, the problem appears only in Activity (§6.4).
When no library is open, it appears on the Mac's welcome screen or
Android's screens for opening a library. A keychain that won't open stops the launch, since
listing, opening and removing libraries all need it. On Linux the keychain is
the desktop's secret service.

### 9.7 Tracks in lists

Every place an app shows a library track draws it with that platform's one
track row and offers that platform's one track menu, configured by place.

Core gives every list that shows tracks (a playlist's entries, the queue's
entries, History's plays, search's tracks, a work's recordings and a composer's
track credits) one record of the track: its id, its release's id and its
album's id, its title, its credit line (§2.3), its album's title, the cover of
its release, its length (§2.2) and the rating the row shows, which is this
person's rating of it under the library's rating system for tracks (§5.3)
worked out in the row's SQL. Each list adds only its own fields:
a playlist entry's position id, number and whether it moves up or down; a queue
entry's id; a History play's id, start, day, whether it opens its day and whose
it is; a composer's track credit's role and artist. Each list reads its own
rows through its own live read. The value of the playing track, which the
now-playing surfaces show, carries this person's rating of it too, so the
playing track's menu can rate it.

The read of each list that marks the current track (an album's tracks, a
playlist's entries, search's tracks and a work's recordings) joins the track
that playback names while it loads, plays or is paused (§9.4) onto its rows.
That track's row carries what playback does with it, loading, playing or
paused, and every other row carries no mark. The app draws the row's mark: it
never compares a row with the now-playing row. The read of an album's releases
marks the release that holds the current track in the same way. The current
track's title is in the accent. On the phones, on a row that shows a position,
the speaker replaces the number while the track plays and the play mark
replaces it while the track is paused. On macOS, Windows and Linux the speaker
replaces the current track's number whether the track plays or is paused, and
under the pointer Pause replaces it while the track plays and Play while it is paused.
Each app draws the row of a track that loads as playing, as the transport draws
playback through a track change. A change of track or of state reruns these
reads, and a change of the volume or of where playback goes does not.

A track's Credits open from the track's id alone, so any list can open them:
the read of a track's Credits gives the track's position as the album's track
list shows it.

The rule has these exceptions:

1. The album page leaves out each row's cover and album, because its header
   shows the album, and leads with the track number.
2. A tap plays within the list it is in: the release on the album page, the
   playlist from the entry on a playlist, a skip to the entry in the queue.
3. *Remove from playlist* appears only on the owner's playlist page, and
   *Remove from queue* only in the queue (§5.3, §7.1).
4. History rows mark no current track and remove nothing: History is a record
   of past plays. The queue's upcoming rows mark no current track either: the
   queue shows the current track in its own now-playing row, and an upcoming
   entry of the same track is not the entry that plays.
5. With several tracks picked, the menu offers only what acts on several
   tracks: Credits, Rate and Save as… act on one track (§2.1).
6. A track shown as "Removed from library" in the queue or on the now-playing
   surfaces offers only *Remove from queue*: no track remains to act on (§7.1).
7. On macOS, Windows and Linux, the track menu offers *Rate* under
   *Stars* (§5.3) and *Save as…* (§4.6). The phone apps omit both.
   The menu offers *Add to playlist* when the person can make playlists (§5.3).
8. The queue's playing row has no Remove and does not move: it is playing.
9. Android Auto, the widget, the notification, the lock screen and the system
   media controls draw the track themselves with transport only, and offer no
   menu.
10. The phones' mini players open the full player on a tap and keep only
    transport: they are a control strip, not a list.
11. The release editor and the import mapping show draft tracks, not library
    tracks, and the rule leaves them out.

---

## 11. Crates and conventions

### 11.1 Crates

Each bae crate is one of six kinds, and the Kind column of the table below
names each crate's kind. A crate whose parts are of two kinds names both.

- **Domain.** A domain is the only code that writes a set of the library's
  data, and it keeps that data correct with its rules. Its tables, triggers,
  writes and tests are in its own files. Other code reads its tables only
  through its fragments and changes them only through its writes and
  operations. Its fragments state every public fact of each thing it knows,
  derived facts included, and name no caller. A domain may run the work that
  keeps its data, such as import's scans. A domain uses the domains below it,
  through their fragments, writes and operations, and never uses an
  interface. One crate may contain several domains.
- **Interface.** An interface serves one kind of caller: the apps through the
  bridge, agents through MCP, Subsonic clients through Subsonic's REST API, or
  fetching receivers through the cast session's server.
  An interface writes no table. An interface answers its callers with reads of
  its own and with the domains' writes and operations. Its reads use fragments
  of its own, written over domains' fragments and never over tables, and each
  of those fragments selects only the columns its callers use. An interface
  never calls another interface's code: two interfaces that need the same work
  call the domain that does it. An interface may also contain layout math that
  its apps share.
- **Composition root.** The composition root makes, opens and closes a
  library: it opens the library's store, builds each domain's owner, starts
  each long-lived service once, gives the apps' interface the open library and
  each other interface the parts of it that the interface uses, starts the
  interfaces, and closes everything in order. Starting an interface is the only
  use another crate makes of an interface's crate. The composition root starts
  each server it runs, applies changes to the server's settings and reports
  the server's status.
- **Shared.** A shared crate writes none of the library's data and serves no
  caller: the store over coven, values, codecs, protocols and utilities that
  domains and interfaces use.
- **Build tool.** A build tool runs while bae builds, and no running app
  calls it.
- **App.** An app is a program that shows the library through the bridge.
  An app's crates use the bridge crates, the app's UI framework and the app's
  crates below them, and no other bae crate.

`deny.toml` lets only bae-app-desktop depend on bae-mcp and bae-subsonic,
which it starts, and only bae-app-base depend on bae-cast, which it starts.
Only bae-bridge and bae-bridge-settings depend on bae-app-desktop. bae-bridge
opens and closes each library through one composition root, bae-app-desktop in
the desktop apps and bae-app-base in the phone apps. The apps' Settings screen
reads the servers' status through bae-app-desktop, which re-exports Subsonic's
status types for bae-bridge-settings.
`deny.toml` names the direct GPUI crate imports in §11.9.
The dependency checker enforces their order and separates the GPUI crates from
the core crates the bridge serves.
bae-app-base also does domain work for the library manager beside its
composition root work.

| Crate | Kind | Holds |
|---|---|---|
| bae-app-base | composition root, with the library manager's domain work | the composition root: the bootstrap that opens a library, builds every long-lived part of it once and starts its services, and `OpenLibrary`, the open library, whose parts each interface takes and which closes them in order; casting, whose controller the bootstrap starts with the library's services and closing the library ends after playback, with its session server; the library, files and sync integration: the library manager and the long-lived parts it drives, which follow the preferences they act on, and the library's schema, assembled from each crate's parts of it (a phone's without import's) |
| bae-views | domain (the library views), with the apps' screen reads | the library's listing fragments that the interfaces read. Triggers update the listing tables in the write that changes their source data. The apps' remaining screen queries return generated records or types the crate defines by hand. bae-bridge-playlists runs the playlist screens' reads, and bae-bridge-search runs library search's |
| bae-import-base | shared | import, desktop only: the values import's domains and the import service share, and the reading of a folder: the candidate key and the watched folders' paths, the drafts, the folder scanner, file tags and their snapshots, cue sheets, Disc IDs, rip readings, a candidate's documents and left-out inputs, audio layout and probes, cover art, triage, the track table and the mapping table, the groupings' values, the pane's session values and its draft, import failures, scan statuses, catalog sessions, the stored standings of a candidate with their runtime snapshot, and `ImportError` with every type it names. It writes none of the library's data. |
| bae-import-tables | domain | import's tables, desktop only: watched folders, skipped candidates, folder scans, picture copies, import origin, release groupings, source releases, catalog apply steps, release sheet decisions, candidate state, credit resolutions and the release edit's reads, with `ImportTables`, a candidate's preparations and the part of the schema these tables make |
| bae-import-list | domain | the import list, desktop only: its tables, triggers, reads and writes, its values and the pane's values its reads build, with its owner `ImportList` |
| bae-import | domain | import, desktop only: the import service over the parts below it: `ImportServices`, the event bus, scan passes and watching, extraction, identification and its queue, a candidate's runtime and its work, loudness measurement, release reads, the import worker that runs each commit and writes a candidate's release into the store, pictures, the release editor, which opens a library release's form, applies a catalog, the files' tags or cleared values to it and saves it, and edits a release's metadata and pressing, and stopping what asks a metadata source when it is switched off |
| bae-playback | domain | playback: the service that plays the queue on this device's output or a remote renderer, the queue, its resume point and play history as the store keeps them, the outputs it plays on, the preview player, and the renderer session a connected Cast or UPnP device is driven through |
| bae-identify | shared | identification, desktop only: the reducer that asks every key a candidate's signals put in effect and ranks what the catalogs return, the release groups and pressing evidence it ranks by, the view a surface shows of a run, and the verdict a finished run stores |
| bae-track-audio | shared | reading a track's stored audio for a decode, for playback, a save or export, import's loudness pass and a transcode: the readers that fill a sparse buffer from a release file, which they open through a `ReleaseFileSource` their caller passes in, or from a local file its caller opened, with no dependency on bae-records and no store or owner held, what of the buffers a decode reads, where a decode of a track's stream starts in each of its segments, the streams a client outside playback reads a track through (a release file's bytes, or the track decoded from its first sample), the stretch of a file a preview plays, and why a read failed |
| bae-audio-http | shared | a track's audio and a library image served over HTTP: a stored file's bytes with byte ranges, a track's stream converted to MP3, Opus or WAV on the way, and an image in its format, each from values its caller passes in (bae-types' resolved track audio and library image) and with no dependency on bae-records, which Subsonic's `stream` and `getCoverArt` and the cast session's server each call under their own URLs and credentials |
| bae-preferences | domain | this device's preferences for a library: the `preferences` row and its save presets, the values they hold, the fragments other crates read the row and the presets through, which catalogs a lookup asks, the setters that write each preference, with the transfer concurrency they accept, and the MCP and Subsonic servers' secrets in this device's keychain |
| bae-transfers | domain | the library's transfers: `Transfers`, which moves a selection's releases to the cloud, pins and unpins them, moves them to this device, exports and saves them, and runs the transfer queues: the download queue that keeps releases on this device or makes them local and the export and save queue, each worked through one release at a time, paused, cancelled and retried, their entries as this device's tables hold them, each ended in the write that does its work; the save encoder that writes each track in a preset's format with its tags; and the rule that says which storage actions a release offers, and the fast values of the transfers' progress: how far each file being sent or downloaded has got, and how far and how fast each release being sent goes |
| bae-store | shared | the library's store over coven, with no table: the `Store` every read, write and live query runs through, the coven calls bae makes on a library (storage setup, sync, keys, files, pins, uploads, invites, restore codes), the contexts every read, write, bulk write and schema hook runs in, which run only the statements bae's build generated (`read!`, `write!`, `fragment!`) and coven's write steps by name and take no SQL text, so that no other crate runs SQL text on the library (owner-construction-check.toml's SQL text capability refuses a SQL text call, a coven SQL context or a hand-written statement type in every crate but bae-store, tests included; the playback queue benchmark runs SQL text on its own SQLite file, which is no library), the schema's shape (each crate's parts, run in crate order as one migration, each part with the fingerprint bae's build made of it, which coven checks at open; bae-store's own part is the view of its fragment, and it creates no table) and the SQL functions and collation the parts declare, the generated `read!` statements it runs by their type in a one-shot read, a write or a live query, each with the footprint bae's build compiled for it so that no read builds one as it runs, checking that a read returns the number of rows its caller expects, live queries of two such statements, which a request becomes and which read one snapshot, the generated `write!` statements it runs by their type in a write, a bulk write or a before-commit function coven runs at the end of a write, each returning how many rows it changed, or the rows its RETURNING gives, checking that there is exactly one, or at most one, where its caller expects that, the types of list windows (each the rows from one key of a list's order on, at most a limit of them, which each list reads with a generated statement that starts at that key, in its sort's index where the list keeps an index for the sort, or, for a window from the list's top, which has no key, with a generated statement of its own that reads from the order's first row, each with the position of its first row, which a second generated statement counts on the same snapshot as the rows, beside generated statements that read the key at a position) and of list pages (each at most a limit of rows from a position in the order on), what a reader of a release file asks of the library that owns it, the file's stream and the other device that alone holds one that this device can't read (`ReleaseFileSource`, which bae-records implements), the cancellable live queries a surface pulls values from and the live reads over them, whose request the caller changes on the same query, each request saying whether a read that finished after it was replaced still answers the request now set (a read of another window or of another id does not), what each live read has yet to deliver to a screen, which a save waits for (below), what a failed database call met (busy, damaged or refused), and the names a person enters |
| bae-records | domain | the library's records and where each release's files are: artists, albums, releases, tracks, works and labels with their files, an artist's kept pictures resized to the stored picture, the queue of the people whose data is to download and the worker that downloads it, the requested deletion of an album or release, the rules that resolve credits and labels and merge identities, the row writers an import and an edit call inside their own writes, the album a change of a release's records files it under, release storage, the reads of a library image's bytes, and the language this device orders names in, with the `Records` owner over them |
| bae-members | domain | the library's members and each person's own data: who is in the library and on which devices, pairing a new device with its restore code, removing a device and confirming it cut off, cancelling an invite and where an open invite stands, the admin changes this device asked for, profiles with their avatars resized to the stored picture, plays, ratings and playlists with the position ids of their entries, with the `Membership` and `Profiles` owners |
| bae-sync-status | domain | the sync status as the Sync page and the Activity panel show it: coven's sync state, the release file its failure is about, what a retry would do, why this device's last start failed and where its storage setup stands, the calls that set storage up on S3, an account provider or iCloud, and the check of a new S3 key, with the `SyncStatus` owner; and the full disk that stopped a write nobody waited for, which the Activity panel lists, with its `FullDiskWriter` |
| bae-app-dir | domain | bae's own directory and what it holds before any library opens: the libraries registered on this device and the one last opened, the installation id, the keyring namespace, and the transfer limits a library runs under before its preferences can be read |
| bae-diagnostics | shared | how a failure is told: the closed catalog of telemetry events and their upload, the bugs core hands the platform's crash reporter, the panic hook that reports each panic once, the tasks and threads that end what a panicking one served, the set of tasks an owner runs until it closes, which closing ends and waits for, and the error categories a person is shown |
| bae-catalogs | shared | the MusicBrainz, Discogs and Wikidata clients and the rate their requests are admitted at, the catalogs bae knows and the pages they publish, the covers they offer and the download of their images, and the source a person's picture is fetched through (which bae-local-cache gives); what the catalogs say about a release in bae's terms: searches and lookups, the documents a release is read from and what they state, each catalog's release mapped onto bae's values, and why a lookup failed |
| bae-audio | shared | the audio codec over FFmpeg (decode, encode, probe, resample), the sparse buffer a decode reads a file's bytes from, the stream a decoded track plays from, and the art an audio file's tags carry |
| bae-pictures | shared | pictures through libvips: copies at fixed sizes, and the tiles a viewer zooms a picture from, each made from one read of the original in chunks a job stops between, with orientation and colour applied; the job that requests for one picture share; and how many reads a volume takes at once, and which waits first |
| bae-local-cache | domain | the local cache: the viewer's tiles and the catalog images found while importing, which this device makes or downloads and never syncs, in one table, `cached_entry`, with a budget for each kind: the tile cache, which cuts a picture's tiles once with bae-pictures and keeps them, and the catalog image cache, which downloads an image once with bae-catalogs and keeps the answer |
| bae-util | shared | what the other crates build on, with no library vocabulary and nothing else in bae beneath it: content types, duration labels, outbound HTTP and its retries, error text, the natural order of names and the folding library search compares text by, stored images, text encodings, the embedded-server lifecycle, the log subscriber every app installs |
| bae-types | shared | the domain values the catalogs, identification and the library share: what a pressing is and the words the apps show its facts in, how two pieces of written text name one thing, how a barcode is read, what a track's stored audio resolves to (its segments, where each sits in its file, and the frames a scrub starts at), and a library image as a client takes it |
| bae-bridge | interface: the apps | the host that opens the library, the handle that closes it and gives the apps access to the albums, release editing, import, people, playback, playlists, search, settings, sync and transfers areas, and the remaining uniffi exports, with the types it writes by hand and the records of bae-views' reads, which the crate's records macro passes it to declare for uniffi. The remaining exports, and the area crates', call the part of the open library (`OpenLibrary`) that answers each one, and the desktop apps' settings calls for the MCP and Subsonic servers call bae-app-desktop's services. A call goes through the apps' library service (`AppServices` here, and each area's services) when the service adds something for the apps: a live read the screens pull, which closing the library ends, a read of the interface's own, or one call composed of several parts, such as the tiles the viewer zooms a picture from, the tracks an add to Up Next or a playlist names, switching a metadata source off and a bulk action on the import list's selection. The apps pull list pages, list counts and keyed fast values through its concrete subscriptions. |
| bae-bridge-shared | interface: the apps | what the whole of the apps' interface uses, with its uniffi exports: the error the calls fail with and its categories, the runtime the calls run on, the code that delivers live reads, details and keyed fast values, and each long list's view, which keeps the window around the rows on screen, the cancellation an app sends a running call, the fragments several areas read, the order core reads the tracks a person picks in a list in, the state a setup call says it stands at, the declaration of each stream of fast values, and the records and enums that several screens hand the apps, including the artist and composer rows, the track table and file rows with their CUE sheet choices that Mac import and the release editor both show, how an artist field stands to the library, the album a draft files under, and the apply of a catalog release that the app follows, and how soon the app wants a picture it asked for. The bridge and its area crates use it |
| bae-bridge-motion | interface: the apps | the springs that the desktop apps move their screens on, with their shapes, and the rectangle that their motions place things with. For the apps' motion tests, which a release compiles without, it also has the record of what one display frame shows of a scrolled view and the checks that judge a run of such frames. The album grid's crate, `bae-bridge-playback` and the GPUI app use it, and so does the Mac app |
| bae-bridge-album-grid | interface: the apps | the album grid's layout and motion, as functions of what an app measures and knows of the list: its rows, the slot on top and how it carries into another list, the open detail's place, which spring a change of layout moves on and where each slot starts and ends that motion. For the apps' motion tests, which a release compiles without, it also has the record of what one display frame shows of the grid's detail and heading, beside the shared record of `bae-bridge-motion`, and the checks that judge them. The GPUI app calls it. The Mac app calls it for the columns, the rows and their slots, the slot on top, the scroll and heading, the open detail's place, and the spring of a change with where the open detail starts it and where each leaving slot starts and ends it; it finds where a card or a heading starts by its album or artist itself. Its motion tests call the checks |
| bae-bridge-albums | interface: the apps | the album grid, artist and composer browse lists, album pages and release details, with their live reads, records and actions. The open library's handle gives the apps the albums object through `albums()` |
| bae-bridge-editing | interface: the apps | desktop release editing: the form a release editor holds and each change to it, the calls that open the form, change it from a catalog release or the files' tags, and save it, the live reads of the editor's parts, and their records. The open library's handle gives the apps the editing object through `editing()` |
| bae-bridge-import | interface: the apps | desktop import: the import list with its counts, selection and bulk actions, a candidate's pane and each change to it, watched folders, identification and typed search, the cover pickers and a candidate's pictures, and the calls that start and cancel imports, with their live reads and records. The reads of the folder scans' statuses, of the folders being scanned, of the folder images a lightbox shows, of a candidate's cover picker, of the head, images and files of a folder that failed validation, of the list's queue summary, of the import counts, of the list's selected rows and the keys it shows, of a release's position in the list and the release beside the selected ones, of what a view change comes to, of where a revealed candidate shows, of the key at a position of the list, of which candidate bae identifies first, of a candidate's pane's head, album artists, filed album and left-out audio, of its typed search and of its identify state and match cards are the crate's own, over the import domain's fragments. The pane's summary, track table, unplayed files and images run the import domain's own reads, which its operations run too. The statuses, the folders being scanned, the folder images, the queue summary and the import counts generate their records, and the crate builds the picker's groups and the cover it shows from one row of its read. A phone's build of the crate holds nothing. The open library's handle gives the desktop apps the import object through `import()` |
| bae-bridge-people | interface: the apps | the person, composer and work pages and artist pickers, with their live reads, records, catalog requests and edits. The open library's handle gives the apps the people object through `people()` |
| bae-bridge-playback | interface: the apps | playing and the transport, the preview player, the playback queue with its long list of upcoming tracks, which row the desktop queue keeps in place while a move waits, where the desktop queue's rows start when they change and on which spring they move, and casting, with their live reads, records and calls, what a drop on the desktop queue does, the fast values of how much of the playing track this device holds, and what the platform tells playback: its time zone, its audio focus and the answer to an AirPlay code request. The open library's handle gives the apps the playback object through `playback()` |
| bae-bridge-playlists | interface: the apps | the playlist lists and whether each is empty, the Add to playlist menu's targets, the check that this person can make a playlist, a playlist page's head and entries, and the calls that make, change and play a playlist, with their records. The open library's handle gives the apps the playlists object through `playlists()` |
| bae-bridge-search | interface: the apps | library search (§2.3): the live results, the track a spoken request plays, and the albums a media browser pages through, with their reads over the domains' fragments, the records those reads generate and the live results' subscription. The open library's handle gives the apps the search object through `search()` |
| bae-bridge-settings | interface: the apps | what the Settings screens and the people pages beside them show and change: the preferences and save formats, this device's storage and store key, the library's name and languages, the people and devices with their invites, join requests, admin changes and restore code, the person's profile, ratings and history sharing, and, in the desktop apps, the MCP and Subsonic servers' settings and status and the Discogs token, with their live reads, records and calls. The open library's handle gives the apps the settings object through `settings()` |
| bae-bridge-sync | interface: the apps | the sync status, the activity indicator, the Activity panel's Uploading, Pinning and Moving to This Mac lines apart from their progress bars, its Downloading metadata line, pausing uploads and limiting transfers to unmetered networks, retrying and reconnecting sync, cancelling a release's transfer, the copy reset, and setting up and signing in to the library's storage, each storage setup with the stream of its steps, with their records. The open library's handle gives the apps the sync object through `sync()` |
| bae-bridge-transfers | interface: the apps | the Storage Manager, the phones' Releases page, the download queue, the transfer queues, saves and exports, and the progress of each transfer, with their live reads, records and actions. The open library's handle gives the apps the transfers object through `transfers()` |
| bae-app-desktop | composition root of the desktop apps | the root that opens a library through bae-app-base, starts the MCP and Subsonic servers over it and stops them before it closes or removes the library, and the servers' settings, secrets and status: their settings read through the library manager and written through the preferences row, and their secrets through bae-preferences |
| bae-subsonic | interface: Subsonic clients | the Subsonic server, with its own reads over the domains' fragments; its `stream` and `getCoverArt` serve through bae-audio-http |
| bae-mcp | interface: agents | the MCP server and its tools, with their JSON shapes |
| bae-cast | interface over bae-playback: connects speakers to playback, and serves fetching receivers | the AirPlay, Google Cast and UPnP protocols and receiver discovery, which implement the renderer channel and the AirPlay sink that bae-playback defines, and the session server, which serves each track and cover through bae-audio-http under URLs of its own that carry its random key |
| bae-mirror | shared | the macros that write field-for-field conversions |
| bae-gen | build tool | what the generators share, with nothing beneath it but std: the write that leaves a generated file alone when its bytes did not change |
| bae-loc | build tool | the string catalog: checks it and writes each platform's resources |
| bae-app-icon | build tool | the Linux app's icons, drawn from the design system's sheep |
| bae-theme | build tool | the shared theme, written as Swift for BaeKit, Kotlin for Android, Rust for GPUI and CSS custom properties for the website. GPUI uses the Mac theme's roles, with Inter for text and the design tokens' scale factors for Material Symbols. |
| bae-schema-manifest | build tool | the build step that writes each crate's schema parts from its `schema.toml` |
| bae-fragments-build | build tool | the build step that each crate holding a `fragment!`, a `read!` or a `write!` runs: it checks the crate's `fragment!`, `read!` and `write!` calls against the library's schema on coven's readable objects (a desktop build checks a desktop's schema, and a phone's too for a crate a phone holds, but for a call that only a desktop build compiles, by its own `#[cfg]` or a module's around it; a phone build checks the phone's schema alone), writes the Rust they include, with each `read!` statement's footprint, which coven's sqlive-compose builds against the schema of the device the build targets (the phone's for iOS, Android and the phones' build on a desktop, the desktop's for every other build) and compresses, and which the app decompresses when the statement first runs, hands the crate's fragments to the crates that spread them, and fails the build when a call reads a table of a domain whose homes don't hold the call's file. It also writes the record that a `fragment!` or a `read!` declares, with the function that builds it from the call's columns, and the crate's records macro, which passes each `pub` record to the crate that declares it for the apps. It also writes the crate's view part, the views of its fragments with no inputs, for a crate that bae-app-base's `schema.toml` lists a part of; a crate the list leaves out, such as an interface's, has an empty view part, and each of its fragments with no inputs is a WITH entry of each statement that spreads it, and the fingerprint of that view part and of each of the crate's parts and test parts, and bae-store's build the base of coven's setup and SQLite's builtins. It prepares every statement with SQLite built as the app's, with an expression depth limit of 4,000, so a statement that SQLite would refuse, because it reads a WITH table after 4,000 tables or nests an expression deeper, fails the build and never the app. The build fails on each column of a read, or of a fragment its domain doesn't mark complete, that no Rust code reads: the call removes the column or declares it for SQL alone. A domain marks complete each fragment that other crates spread, since such a fragment states every public fact of what it reads whether or not a caller reads it. Its `sql-only-columns` check, which the commit hook runs apart from every crate's build, reads the fragments that each crate's build step hands on and fails on each column that a fragment not marked complete declares for SQL alone and no statement of any crate names |
| bae-uniffi-bindgen | build tool | the bindings generator, and the list of the fields screen reads answer, which each bridge build writes beside its bindings. After an app's build compiles it, a check fails the build on a listed field that no app reads, unless `screen-fields.toml` names it. A second check reads the Mac app's Swift sources, with no app compile, and fails on a listed field that no Mac Swift file can read, unless `screen-fields.toml` names it |
| bae-desktop-cfg | build tool | the `desktop` cfg, which each crate with desktop-only code sets from its build script, and the test that says whether a build is a desktop's: a build for a desktop OS is, unless the `bae_phone` cfg makes it the phones' build on that desktop, which the Android app's unit tests load; that build lists the cast receivers a test wrote in the app folder, where the phone's build browses the network |
| bae-gpui-bae-kit | app | Bridge types, the theme, display text, logging, crash reports, dedicated workers that decode images, and the slot for a task that a newer one replaces. |
| bae-gpui-bae-kit-store | app | Separate traits for screen reads and fast streams, the tasks that follow reads, the count of first answers due, the records the stores read and the glide of a fast value to its next one. |
| bae-gpui-bae-kit-services | app | The traits for the host, library handles and settings, the progress of an open, a close and a setup, the session’s initial values, the services and stores that run app actions and read screens, and `AppService`, which makes the services and stores of one open library that the Mac and iPhone apps share, and closes the library. A library’s image store shares requests by source version, pixel size and whether the slot crops the picture or fits it, and keeps up to 256 MiB of decoded images. Focused requests go ahead of visible requests and prefetch. |
| bae-gpui-bae-kit-views | app | Shared components and views. |
| bae-gpui-services | app | Navigation, the settings navigation included, screen stores, actions and values for the lightbox and sort pills, the album and track selections, the browse lists’ sort order, the queue that sends writes one at a time and each found folder’s queues of writes, the build’s Dropbox and OneDrive sign-in settings, and the desktop services of an open library: the Automation and Subsonic server's calls, the Subsonic server's status, storage setup with a provider, export and the save formats, Save as, and the rating systems and library name that Settings shows. |
| bae-gpui-form-fields | app | The shared borders, backgrounds and labels for form fields. |
| bae-gpui-search-signals | app | Badges for the signals that identify a release. |
| bae-gpui-document-viewer | app | The import document viewer. |
| bae-gpui-components | app | The desktop design system components and views that screens share. |
| bae-gpui-album-tracks | app | Track rows and their menus. |
| bae-gpui-picture-gallery | app | The library pages’ picture gallery. |
| bae-gpui-sort-pills | app | The controls that change a library list’s sort order. |
| bae-gpui-storage-cells | app | The Storage Manager’s table cells. |
| bae-gpui-import-confirmation | app | The cover gallery and confirmation banners for import. |
| bae-gpui-import-preview | app | The import inspector’s audio preview. |
| bae-gpui-album-grid | app | The album grid, its motion and its pinned library heading. |
| bae-gpui-library-kit | app | The library session and the track lists that library pages share. |
| bae-gpui-page-heading | app | Headings for library pages. |
| bae-gpui-release-editing | app | The release editor, identification search and track mapping. |
| bae-gpui-storage-manager | app | The Storage Manager. |
| bae-gpui-import-window | app | Import candidates and the panes that show their details. |
| bae-gpui-library-browse | app | The artists and composers lists, and the person and work pages. |
| bae-gpui-playlists | app | Playlist views in the side pane. |
| bae-gpui-album-page | app | The album page. |
| bae-gpui-playback-panes | app | The side pane’s play queue and history. |
| bae-gpui-now-playing | app | The now playing bar. |
| bae-gpui-settings-window | app | The settings window. |
| bae-gpui-welcome-screen | app | The welcome screen and its steps and sheets. |
| bae-gpui-library-screen | app | The library screen that shows the album grid and library pages. |
| bae-gpui | app | the Windows and Linux app, drawn with GPUI. The program opens the active library in a window titled "bae". Its `AppService` contains the kit services crate's `AppService`. |
| bae-gpui-fake-core | app (test support) | The fake host, library and subscriptions let tests supply bridge answers and control when the app receives them. The fake library also answers the desktop services. |
| bae-gpui-shots-harness | app (test support) | The screenshot harness. |
| bae-gpui-work-budget-table | app (test support) | Work counters and their baseline table. |
| bae-gpui-work-budgets | app (test support) | Work limits for each tested interaction. |
| bae-gpui-fixtures | app (test support) | Fixture data for tests and screenshots. |
| bae-gpui-test-support | app (test support) | The tests’ waits and readers. |
| bae-gpui-app-test-support | app (test support) | Windows that tests open. |
| bae-gpui-app-host | app (test support) | The started app and its service over the fake core, what the app's tests share, and those tests, one target for each area. |
| bae-gpui-grid-test-support | app (test support) | The grid helpers and motion checks. |
| bae-gpui-shot-staging | app (test support) | Windows, boxes and screens for screenshot scenes. |
| bae-gpui-component-shots | app (test support) | The design system component screenshot scenes. |
| bae-gpui-shots | app (test support) | The app screen screenshot scenes. |
| bae-gpui-motion | app (test support) | The real-window motion scenes, frame recorder and offline scorer. |

bae-cast is above bae-playback, which holds the renderer session: bae-cast uses
playback, and playback uses no bae-cast code. bae-playback holds no device
protocol and serves no HTTP: it drives a fetching receiver through a command
channel and hears its status as the receiver sends it (Cast) or asks for it
(UPnP), and drives an AirPlay receiver through a sink it hands decoded audio
to. bae-cast implements that channel and that sink for each device it connects,
and hands them to playback. Its session server serves the audio through
bae-audio-http, which Subsonic's server calls too, and neither server calls the
other. bae-app-base starts bae-cast's controller with each library it opens
and supplies it to bae-bridge through the casting commands bae-playback
defines. The bridge uses those commands to start and stop discovery and to
move playback onto or off a receiver. The controller starts the session
server with the first cast. When the library closes, bae-app-base stops the
controller and its server. Nothing in bae-playback depends on a server crate.

A save is a call of the apps' interface that writes the library's rows, a play
included. A save's call returns to the app once each screen read that has yet to
deliver a change committed before the save's work ended has delivered it: the
app has taken the new result and has asked the read for the next one. A screen
read is a live read that the app pulls, or the window read of a long list's
view. So a control that holds the person's choice until the call returns
draws the new value as it lets go. A save does not wait for a screen read whose
first run has not begun: that run reads what is committed, and the screen shows
no row of the read yet. A save that fails waits the same way, since part of its
work may have committed, and then answers its error. While another writer keeps
committing, a save waits for two runs of one read at most. A read
stops keeping a save waiting when the app asks it for the next value, when it is
cancelled, ends or drops, and when a run of it gives a result equal to one that
the app has already asked past. Closing the library and cancelling the call end
the wait too, and no timer does. A save that has waited five seconds logs one
warning that names the call and each screen read it still waits for, and logs
how long it waited when it returns. A call that writes no row, such as one that
reads an image's bytes or a set of ids, does not wait, except the change of a
library release's editor's form, which the paragraph after this one describes.
No save waits for a fast
value or a server's status, which no live query reads for a screen.
`save_playback_state` does not wait either: the apps call it as they go to the
background, where no control waits for it and the system may stop the process.
Code that awaits a save pulls its live reads in another task, since a save
awaited between two pulls of one task waits for itself.

A change of the form of a library release's editor writes no row, so the rule
for a save does not cover it. The app sets the new form on the read of each
part, and the change returns once the app has taken each read's answer for that
form, or for a newer one, and has asked for the next. The answer arrives also
when it equals the one before. A read that fails or ends stops the wait, no
timer does, and a wait that has lasted five seconds logs as a save's does. The
form contains a change whose read failed, so the change answers as stored, and
the editor shows the read's error.

### 11.2 Languages, telemetry and failures

- **bae is lowercase** in everything a person reads.
- **Strings are translated.** A string a person reads is translated into every
  shipped locale in the change that adds it, unless this spec says that bae
  shows the text in English in each language, as it says of Discogs' notice on
  each About page (Appendix C).
- **Locales.** bae is written in English and ships 27 other locales: German,
  French, Spanish, Italian, Dutch, Polish, Czech, Slovak, Hungarian, Romanian,
  Greek, Bulgarian, Croatian, Ukrainian, Turkish, Hebrew, Arabic, Brazilian
  and European Portuguese, Swedish, Danish, Norwegian Bokmål, Finnish,
  Japanese, Korean, and Simplified and Traditional Chinese. They are the
  languages of the markets where people use desktop apps and expect them in
  their own language.
- **Telemetry is typed.** What leaves a device is a closed catalog of events
  with typed fields. A string can't be a field, so a name, path or title can't
  leak. Events from one installation share an id bae makes once and keeps in
  `~/.bae/install-id`, never coven's device id, and each launch adds an id of
  its own. The baeium edition sends none. Development builds of the Windows
  and Linux app keep diagnostics on the device. A build of the Mac or iPhone
  app that lacks one of the values telemetry needs, as a development build
  does, sends none and logs which values it lacks. As the Mac app or the Windows
  and Linux app quits, bae sends the events it has not sent yet. bae waits at
  most one second for the send and then quits, even when the send fails. As the
  iPhone app goes to the background, bae sends the events it has not sent yet,
  before iOS suspends it. bae keeps an event it could not send in memory and
  sends it when the app runs again, unless iOS ends the app first.
- **Errors keep their cause.** A failure reaches the person who can act on it
  with its reason, and bae never puts a default in place of an error. A logged
  error keeps its whole chain of causes and its stack.
- **Windows and Linux startup failures.** If bae cannot read the initial
  locale preferences or load a bundled font, it reports the failure as a
  bug. The opening window shows “bae could not start” and asks the person
  to restart the device and reopen bae. Details shows “Something went wrong.”
  in an alert and lists the causes on separate lines. The person can copy the
  list and dismiss the alert with OK.
  bae uses English until it reads the locale and uses the platform's font
  if a bundled font fails to load.
  The person can close the window.
  If bae cannot open the window, it logs the cause, writes one error line
  to standard error and exits with status 1.
- **bae logs bugs and panics.** When bae finds code that broke its own
  guarantee, it logs the bug with its causes. A full disk is no bug: bae logs
  the failure, tells the person, and sends the crash reporter no event.
  Development builds of the Windows and Linux app keep bugs and panics in the
  local log. When crash reporting is enabled, bae sends the platform's crash
  reporter a non-fatal event naming the operation.
  A panic counts as a bug on the thread where it
  occurs. bae reports each panic once, with its stack, the operation it
  interrupted, or "work outside every catch", and the file, line and column
  where it began. The report of a panic has the instruction addresses of the
  panicking thread's stack, and the crash reporter finds each address's
  function, file and line in the symbols that the release uploads. An
  error's or a panic's message can contain music paths, tag values and
  credentials, so the event of a bug or a panic that bae's core finds never
  has that text, and neither does the event of a bug that an app's own code
  finds. Such a bug's event has a fixed description, or one that bae wrote
  for upload, and a panic's event says where the panic began. The event of a
  bug that bae's core or an app's own code finds also says what kind of
  failure it was, in fields that can have no text from the error: the
  error's type and those of its causes, SQLite's result code, the system's
  error number, and the place in the code that found the bug. The event has
  the fields that the error gives. An error that the platform gives, such as
  a file error, gives its type and its code: on the Mac and iPhone the
  domain and code that the system gives the error, and on each platform the
  system's error number when the error has one. When an app's own code
  reports an error, the event's description also names the error's type. The
  Windows and Linux app's event names no type when the report is of a wrong
  value, such as an address that isn't a web address, when the code has the
  error only as text, or when a failure to draw returns an error with no
  type of its own. On the Mac, iPhone and Android, the event of a bug has a
  stack: that of the error that the Android app's own code reports, and
  otherwise that of the thread that reported the bug. It also names the
  app's release, edition and commit. When the Mac app stops itself because
  it could not start its library host or create bae's folder, the crash event
  also has the fields of that error. The device's log keeps the full text,
  and a panic's stack as text. When the Mac, iPhone or Android
  app crashes, the crash event has the type of the exception or signal, the
  numbers of a signal and the stack. On Android the event also has the types
  of the exception's causes, and the system's error number when the
  exception or one of its causes has one. The event has no message, because
  the message of an exception or of the Swift runtime can contain the same
  private text. The device's own crash log keeps the message. When the Mac
  or iOS app finds that the web address of a library's folder is not a URL,
  its event leaves the address out, and the device's log keeps it.
  Identification also reports each input it leaves out (§3.3) this way,
  naming the step, such as reading a rip log's Disc ID. The event gives the
  reason in the same fields, with the file's format and whether its watched
  folder is on a network drive, and no path, file name or tag text, since
  the names of the person's music stay on the device, while bae's log line
  there has the path and the whole error. bae reports a panic while reading
  an input once, as it does every panic.
- **A catalog request bae cannot make is a bug.** bae reports a bug when its
  code makes a request to MusicBrainz, Discogs or Wikidata, or for a picture,
  that bae cannot build, and when its code asks MusicBrainz to search with
  nothing to search by. bae reports it where it makes the request. The event
  names the kind of request and, except for a picture's download, the
  catalog. It has nothing the person typed and no address. The app that shows
  the failure logs it and sends no second event. bae reports no bug when a
  catalog refuses a request, the connection drops or the catalog does not have
  the release. It reports none when a catalog redirects a request in a loop or
  to no web address, and shows that as the catalog's error. bae leaves out an
  image address in a catalog's answer that is not a web address.
- **Windows and Linux crash reports.** The primary process of the full release
  sends native crash dumps and non-fatal bug reports to the same crash
  reporter. A bug report includes the operation, its description, the fields of
  its error and the instruction addresses of the original stack, which the
  crash reporter resolves as it resolves a panic's. bae names operations using
  text from its code.
  Native crash collection omits command-line and environment data.
  Development builds, tests, screenshot builds and baeium keep diagnostics
  on the device. A second launch and a launch that cannot determine its role
  log locally. If the crash reporter cannot start, bae logs why and continues.
- **A panic ends what its work served.** The operation that asked for the work
  fails with "Something went wrong", never left waiting, and the failure is not
  reported again. A later call that waits on a service a panic ended fails the
  same way. Every call on a library an earlier bug failed shows "Something went
  wrong" until the library reopens.
- **Logs stay in the platform's log.** bae's log lines go to the platform's own
  log on the device: the unified log on macOS and iOS, logcat on Android, ETW
  on Windows, the systemd journal on Linux. A Debug build of the
  macOS or iOS app has the unified log save every level of its lines; a
  release keeps the system's defaults, which save default, error and fault
  lines and drop the rest, so bae doesn't fill a person's log with its detail.
  A desktop app also prints its lines to stdout when stdout is a terminal.

### 11.3 Core Animation layers

A layer that the Mac or iOS app's code creates and adds as a sublayer refuses
implicit animations from its creation, through one BaeKit helper, so a change to
it takes effect at once and needs no transaction around it. An animation that the
code adds to the layer runs.

### 11.4 Counted Compose work

In a debug build, every composable function and View class of the Android app
counts the work it does while a test counts: each composition run of a
composable, and each measure, placement and intrinsic size question of the node
it emits, of a View class and of a callback that a layout runs when a node's
size or position changes. A test reads the counts by the function's or class's
name, and the frames in which anything measured or placed. Compose's
composition tracer counts the composition runs. Each composable that emits one
root node ends that node's modifier chain with a modifier that counts the
layout questions, and a composable that emits no node of its own, or several,
counts its composition runs alone. A commit hook refuses a composable, a View
class or a position callback of the Android app that does not count its work,
and an optimized build counts nothing.

A test also reads each name's instances: the distinct nodes or Views that did
layout work under it. An interaction test fails when a composable or View class
does more than its budget in the interaction. By default, a budget is what
Compose itself does with a composable that has no work of its own in the same
place, which a test of the counter measures: one composition run for each
instance, and for each instance in each layout frame one measure, one placement
and two intrinsic size questions. An instance in a dialog's window, which sizes
itself to what it shows and so is measured more than once in a frame, may be
measured three times and placed twice in each frame. A composable with no
instances in an interaction may run as often as the runs of the app's own code
that call it, and once on its own. A composable's two forms under one name, one
calling the other, count as one run. The window may lay out in at most one frame
for the person's input and one for each value the app takes from core. The
tests' budget table names each exception to a default: the composable or the
window, the interaction, the number and the reason, which says what the app's
code does that takes more work.

An interaction that starts playback has a budget like any other when its test
runs on a fake core (§11.5), which hands on each playback state, so a play takes
the same work on every run. A test of a play on the real core checks what the
screen shows and no counts: playback writes that the track loads and then that
it plays, and whether core reads the library between those two writes depends
on the machine, so the work the same play takes differs from one run to the
next.

### 11.5 What the Android app waits for

A debug build of the Android app counts what it waits for core to answer: each
live read until its first value or failure, each item a detail page's read moves
to until the value of that item arrives, each call on the open library's handle
until it returns. The app's scopes and screens count their reads, and the open
library counts its calls except for the wait for a copy reset, which lasts
while the library is open. The debug app also counts retrying library discovery,
opening a library, closing it to show the library list, and the removal and
standing requests from the library lists.

The Android welcome lists installed libraries when it opens and refreshes the
list after a successful removal.

An interaction test tracks the welcome's library listing, saved restore code
reads and host requests from the removal flow until each answers. The test also
tracks each save of appearance preferences until the file is written and each
pull's retry until it answers. The test tracks each picture
load and each load of a level or tile in the picture viewer until the caller
receives the picture. When callers share a picture fetch, the test counts each
caller until it receives the picture. The app decodes pictures after core answers.

An Android interaction test on a fake core opens the app's own activity over a
fake of the bridge's host and of each library's handle, built from the bridge's
generated classes, with the state its test gives as the bridge's own records:
the libraries the device lists, and for the open library its albums, tracks and
settings. The test starts no storage, no second device and no native library. A
join, a restore, a removal or a cut-off is a state the fake answers or a call it
records, and a call that no test fakes fails the test naming it.

The fake answers the pin state of each release a test offers to pin: not
pinned, queued, failed, or pinned. It also answers the download queue's counts
and rows, the Activity sheet's Pinning line and the sync indicator, from that
state. A pin call changes the state as core would: while the queue is paused a
queued pin waits, and otherwise it pins the release at once, or fails with the
reason the test set. The reads then owe the new values, each only when it
differs from the last one it owed. The fake records each pin call with its
arguments, so a pin test checks what the screen draws and which call each
action made, and no test makes a cache folder read-only to fail a pin.

The fake answers each album's page from the state its test gives: the album's
releases with their tracks and gallery pictures, which release is the primary
release, and the album's rating under stars or hearts. A write the app makes
changes that state as core would, and each of the page's reads whose answer
changed then owes the new one, as core's live queries send only a changed
result: a rating or a heart changes the album's rating, a new primary release
changes the release the page opens on, and a delete takes the album from the
grid and from the page's reads. The fake records each delete, rating, heart, primary
release, play, queue and playlist call with its arguments, so an album page test
checks what the screen draws and which call each action made. A play's test
hands the app the playback state that the play starts, so a play counts the same
work on every run. The Mac album page tests, those of *Go to Now Playing* and of an
app that opens on a paused track among them, run over the fake core: they open
the page alone, or in a window over the fake where an action needs the grid, the
side pane or the now playing bar.

Android's people and works tests give the fake person pages, catalog results,
pictures, works and recordings. They check the rows, dialogs and picture
actions the screen shows, and the bridge calls that open or change them. A
merge preview can fail on its first read and return the preview when the person
retries. A recording's play and queue actions use the fake's playback state.

The Android library lifecycle tests give the fake the device's listing and
the result of opening each library. The fake reports a failed listing, a busy
or damaged library, a recovery that stopped partway, or files left after a
removal. The tests check the next screen and the bridge calls that list,
open, close, recover or remove the chosen library. On Welcome, the tests tap
a library to open it and open Details to see its unsent changes and last sync.
They count the app's work for each action.

The Android settings tests give the fake a library's settings, profile, devices,
invites, storage and sync status. They check the changes shown on the screen
and the bridge calls that requested them. The fake returns a result for replacing
an S3 key and records the key the app sent. Appearance and restore-on-launch
tests check the phone's own saved preferences.

The People and devices tests give the fake a pending join request, other
members and devices, and the provider step and result of a cut-off. They
check what the app shows when the person approves or declines a join, changes
a role, removes a person or device, or confirms or defers a cut-off. They
check the calls and their arguments, including that closing a confirmation
leaves the library's state as it was. The role test finishes two changes before
it dismisses the first and checks that the second remains visible.

The Android welcome tests give the fake a phone with no library, with a saved
restore code, or with a restore that stopped partway. They enter synthetic
invite and restore codes through the code field. The fake records the join,
restore and saved-code calls with their arguments. A join waits for the test
to give its outcome. A successful join or restore returns a library for the
app to open. The tests check what the welcome, recovery screen and open library
show after those calls.

The fake answers when the test hands an answer on, one at a time. The app
processes each answer as it arrives. The fake queues a live read's first value,
its next value after the test changes the state, and the answer to a suspending
call. A blocking call answers at once. The test hands on the next answer when
the app finishes composing, laying out and animating, takes the previous answer,
and finishes work outside the fake that a caller waits for, such as saving the
app's appearance or decoding a picture. The app takes a read's answer when the
read resumes and a call's answer when its caller resumes. The fake sends reads'
answers before calls'. It orders reads by their first pull on the app's main
thread and calls by name and arguments, then by arrival. The wait
tells the work counter of each answer it hands on, so that the window may lay out
once for each. A read that waits in the fake for its next value keeps the app
from nothing. So an interaction counts the same work on every run. A test may hold the calls of one name: the wait for the app to settle
then hands none of their answers on, and the fake still owes them without the app
counting that as work of its own, so the test can look at the screen while the call
runs. The test hands on a held call's answer itself, the one that arrived first.

The app cancels a screen's read when the scope that pulls it ends, and an open
that fails or is cancelled while it takes its first values cancels the reads it
opened.

The fake records each read the app opens, by name and arguments, until the app
cancels it. Each time the app settles, an Android interaction test compares the
screens on the library's back stack. After a push, the app has cancelled the
reads of the covered screen. The reads that the open library keeps for its whole
life stay open. After Back, the app has cancelled the reads of the screen it left
and reads again what the uncovered screen read, by name and arguments. Before
the fake hands on the new answers, the words, descriptions and progress that the
uncovered screen shows are the ones it showed when covered, or the ones it shows
once they arrive. A sheet or a dialog covers nothing.

The Android smoke tests run a debug build on the real core. The test process
keeps the library's keys in memory. The grid, rating and playback tests share
a fixture of one album and one track. The process prepares the local library
once, closes it and copies it into each of those tests' app directories.
The creation test starts with an empty device and creates its own library
through the host. The fixture track lasts a second. The audio output stops
pulling after three quarters of a second, so a play counts (§5.3) and the
output stops pulling before the track ends. An optimized build counts no work.

The Android app's `CoreWiringSmokeTest` runs four tests on the real core, in the
app's own activity: the grid shows the
albums that core reads, a rating chosen on an album's page shows there from
core's live read, Play on an album's page starts playback and the now playing
bar shows its track, and a device with no library gets one from the host's
calls, which the app opens. Each test waits for its result on the screen with
its target's timeout as the limit and counts no work. The welcome on a phone
creates no library, so the fourth test has the launch make the host's
create-and-open calls that the Mac's welcome makes.

### 11.6 Counted SwiftUI work

In a debug build, every view of the Mac app, of the iOS app and of BaeKit, the
Swift code the Apple apps share, counts the SwiftUI work it does in a window
that a test opens: each run of its body, and each time SwiftUI asks a view its
body builds for its size, places that view or asks where one of its alignment
guides is. A menu, a popover or an alert's details that a view of the window
opens count their work with the window's views. The counter counts a layout
question the first time SwiftUI asks it of a view: a later ask of the same view
with the same proposal, bounds and guide adds nothing, in the same interaction
or a later one. AppKit and UIKit lay a window out again for events of their
own, as while a sheet closes, and SwiftUI asks a view again what it no longer
remembers. How many such passes and asks an interaction gets varies from run
to run with the events' timing, so a count that included them would differ
between runs of the same code. An interaction that returns the window to a
layout it has shown since the test opened it counts no question. The counter groups a view's
specializations under its type name.
The name includes enclosing types and omits generic arguments, including
function types. Each view declares
a property that counts a run of its body when the body reads it, and the body
reads it once: it passes it to a modifier at its end that counts the layout
questions. A view whose parent reads something of what its body returns that
the modifier would hide, such as a form's section header or a grid's row,
counts its body runs alone, and so does a view where the modifier would change
what the window builds, such as the root of a view that AppKit or UIKit hosts.
A commit hook refuses a view of the Mac app, the iOS app or BaeKit that does
not count its work, and an optimized build counts nothing.

The Mac test bundles that open windows and the iPhone app's hosted tests start
the app with Apple's AttributeGraph environment variable `AG_ASYNC_LAYOUTS` set
to 0, which Apple does not document. AttributeGraph then prepares the layout
that SwiftUI compares a view type's values with on the main thread, when SwiftUI
first needs it. Without the variable, AttributeGraph prepares it on a
background thread, and until it is ready SwiftUI runs the body of each view of
that type again even when its values are equal: the first cases of a launch then
count body runs that later cases don't, in amounts that vary with that thread's
timing. The person allowed the variable for the test apps. The app people run
never sets it.

A Mac case whose count depends on what earlier cases of its launch did, through
state that no case can reset, runs in a test module of its own, which CI runs
in a launch of its own. The welcome's name step and the People and devices
page's rename sheet each run in one.

A test also reads, for each view type, how many of its instances ran their
body and how many views of its bodies SwiftUI laid out, and the turns of the
main run loop in which SwiftUI asked a view of the window a layout question
for the first time. Two questions about lengths that differ by a rounding error,
such as widths of 65 and 64.99999999999999 points, count as one question. An
interaction test fails when a
view type or the window does more than its budget in the interaction. By
default, a budget allows one body run for each instance that ran its body.
The budget table may name a view type whose instances each run their body a
set number of times in every interaction, with what the view shows on each
run: on the Mac, each cover's picture runs its body twice, once to draw the
plain tile and once to draw the picture when its load ends.
The Mac budget also allows the window to lay out in at most two turns by
default. The iOS test prints its interaction's layout questions and turns as the Mac test does. UIKit can schedule
the same work across different turns. On both apps, a budget limits size,
placement and alignment questions in one total for
each interaction, over all view types: SwiftUI asks a view as many of them as
the stacks around it are deep, whatever the view holds. A
run over that total names the five view types that SwiftUI asked the most
questions, with each one's count. A test of each app checks that a counted view with no work of its own, in each
container the app's views stand in, stays within these defaults. The tests'
budget table names each exception to a default: the view type or the window,
the interaction, the number and what the app does
that needs it. Each number of the budget table is a ceiling: no lower than the
highest count that repeated runs give on the interaction's fixture. A Mac or iPhone
interaction test prints its interaction's layout questions and turns, so the
log of a run has the counts, and a number above its interaction's counts is
set to the highest of them. A run that counts more fails. On a Mac with a macOS
before 27.2, whose SwiftUI asks the views of a menu or a sheet more questions, a
run checks the body runs and the layout turns, and prints a total over its
budget. When a
change to a view raises a count, the fix raises the number with a reason that
names the views that ask more and what they now do, or fixes the view. When
repeated runs of the same code give different counts, the fix finds what
differs between the runs before it changes a number.
The fix finds the cause first when the count is pathological: it grows with
the rows or items on screen, a view runs its body several times for each
instance with no change it shows, or repeated runs give counts far apart. A view that runs
its body more often than its budget allows gets an exception only for a change
to what it shows, such as a loading state and then the loaded one; a change to
state it reads but doesn't show is fixed in the view. On the iOS app and the Mac app, opening
the twelve-disc album's detail from the grid, over the fake core, checks that the detail lists the
album's tracks and that every view stays within its budget. The iOS tests
also count interactions in the Activity sheet, on the Pinning screen and
on Storage's Releases page, and count Pin and Unpin from the album menu.
When a click on an album card opens its detail on the Mac grid, the window
may lay out in up to four turns.
The click, core's answer with the card's position, the album read and the
detail's measured height each require a layout.

The Mac welcome tests give the scanner a fake camera. They count the view work
when **Scan code** opens the scanner, **Cancel** returns to the chooser, and a
scanned code starts a restore without **Continue**. They check that the fake
core receives one restore call for the scanned code and that the library
opens, even if the camera repeats the code. They also check that the app
ignores a code that the camera reports after **Cancel**.

The GPUI scanner tests open the scanner from a test screen with a fake camera,
whose pictures go to the real decoder and the real code form. They check a
turned code, a refused code the camera goes on showing, an accepted code, a
camera whose access is off and a missing one, **Cancel**, Escape and closing
the window, a camera that answers after its sheet closed, the sheet's
accessible names and keys, and that a burst of pictures draws once.

The Mac album grid and heading tests give the fake ordered album and artist
rows, groups, covers and album details. The tests check what the grid draws
as the person opens a detail, picks cards, switches views, changes the sort,
or groups the albums. They check the calls that read and update the
selection, open details and artist pages, play and queue albums, and delete
an album. A test can also take an album away in the fake to check how the
grid closes its open detail when a later read leaves it out. The tests use
the view menu to switch between the albums, artists and composers. They check
that the app reads the artist and composer lists when each first opens, keeps
open subscriptions on return, and restores the list's scroll position and
heading. They count the view work of switches to loaded lists, empty lists
and lists that fail to read.

The GPUI artists and composers list tests mount the view over the fake core,
under Back and the heading's scroll list. They pick a person, go back, scroll,
switch between the two lists, reverse the sort while the new rows are still to
come, fail a first read and retry it, and drag the window shorter. A click that
picks a person or goes back takes two draws, as does Space on a focused row. A
turn of the wheel takes two, one for the scrolled rows and one for the rows the
list then reads, and draws nothing of the picked person's page again. A click on
*Retry* takes five: the press, the release, the count, the rows and the rows the
list then reads. A drag that makes the window shorter takes a draw for each size
and one for each change of the rows in view.

The Mac library search tests open a window over the fake core. They count
work as typing shows results or *No matches* and as choosing a result shows
an album, reveals a track or opens an artist, composer or work page. Each test
that types a query advances the search clock after the field schedules the
query. The tests check when the app opens the search area, the query text it
sends and the IDs it sends when it opens a result.

The Mac release editor interaction tests open *Edit release* from an album's
page, which they show alone in a window over the fake core; the two tests of
the release's documents open it from the album grid in the library window.
They check the form, artist dropdown, album picker, confirmation and viewers
against the fake's answers and check the IDs and values the editor sends.
They count work from the interaction to the first settled reading. The save
test checks that the album page shows the new artist. The cover test checks
that *Use as cover* writes the cover while the release form remains open.
The catalog search test types an artist into the editor's search form and
presses Return. The fake core answers the search's head, sources and cards with
the results the test gives, and the test counts the search's work from Return
until the found release shows.

The Mac import list tests open a fresh window over the fake core for each
interaction. They check the rows and counts that appear when the person opens
Import, changes tabs or sort order, narrows Found with the menu or text
filter, or folds and unfolds the list's folder groups. They check the rows,
tab count and list request for All, Needs you, Identified, Unmatched and Not
looked up. They check that In progress is disabled when its count is zero.
They check that the folder menu sends Refresh and Remove folder for
the chosen watched folder and shows the resulting folder state. They check
that Select All asks core for keys beyond the loaded window and shows the
selection count.
They check the highlighted rows and folder detail after a click or arrow
key and the selection and range requests from Command and Shift gestures.
They check the rows and tab counts after Skip selected and after separating a
broken combined folder. Each test counts the window's work at the first
settled reading.

The Mac import pane tests open the import window over the fake core with one
Found folder selected, and the test gives the folder's draft, tracks, files,
images and cover choices. They check that Automatic asks core to identify the
folder and opens its results, that Return in the search form lists the
releases the catalogs find, that a click on a pressing applies its release to
the draft, that Return in the album title field writes the typed title, that
Use as cover in Change cover makes the picture the draft's cover, and that
Import starts the import and the pane shows its progress. Each test checks the
key and values the pane sends to core and counts the window's work from the
action until the pane shows its result.

#### Counted GPUI work

A debug GPUI interaction window counts renders by view type and entity and
counts draws by window. The root counts a draw when its paint marker runs.
The window reports frame callbacks separately. A test counts from its settled
setup to the first settled result. A settled app has drawn its open library's
pictures, so a count includes the draws that show them, however long the
pictures take to decode. A discrete input has a budget of two draws
across its windows. Each participating entity may render once per draw. A
test that allows more work names its limit and the visible change that needs
the work. Budget failures name the interaction, the limit and the views and
windows that contributed. Custom element work, such as grid layout requests,
shaping and uploads, has separate counts from view renders.
The GPUI app compiles these counts into debug builds alone: in a release build
each counting call does nothing. The source check requires each app view's
render method to start with the call that counts the render.
GPUI redraws the whole window on each move of the pointer during a drag, so a
drag's budget is a draw for the press and one for each move, and each view may
render once in each. A drop's budget is a draw for the release, one for the
drag's end and one for each of core's answers. GPUI also redraws the whole
window at each new size of a resize, so a resize's budget is one draw for each
size, and each view may render once in each. GPUI renders a cached view again
when a draw moves it, changes its size or renders a view around it, so a budget
counts those renders too.

The GPUI album grid's tests open the grid over a fake library and act on it as
a person does: they open, switch and close details, pick cards, reveal tracks,
resize, scroll, group and sort. With the grid's motion running they write what
each frame shows (the scroll offset, the cards and the details) as the grid
model's frame record, and the model's checks judge the frames: the scroll stays
inside the content, cards follow their path as the side pane or a spring moves
them, the rows under a detail follow it, the detail stays through a switch, a
detail that opens or closes is on every frame as tall as its spring has it then,
the cards that a close brings into view move up with the rows, and a regroup
keeps the old grid until core answers and then lands in one frame. An album
grid test that holds one input to a budget checks the budget after each draw, so
that a grid that draws without end fails the test at its first draw over the
limit. The tests that
count the frames of a motion also limit its draws on displays of 60 and 120 Hz.
Opening a detail, or switching it to
another row, takes at most 38 and 69 draws, switching it within its row 5 and
5, closing it 34 and 65, a change of columns from a window resize 35 and 66,
one from the full-width setting 34 and 65, and opening or closing the side pane
28 and 53. Closing a detail on a grid scrolled into the Library's heading's
collapse takes the same 34 and 65 draws, because the heading and the cards come
out of one draw. A quick run makes six of these inputs, each before the spring
before it rests: each input takes at most 6 draws, and the frames between and
after the inputs take at most 53 and 102 draws in all. In the main window a
toggle of the side pane stays within its 28 and 53 draws, and a change of
section takes at most 14 and 26.

The GPUI person and work page tests mount the pages over the fake core, under
Back. On a person's page, a click on *See all*, or on Back over the whole list,
takes five draws, a press that opens what it names or shows the rest of the bio
takes three, *Retry* under a failed section takes six, and a turn of the wheel
takes two. A click that opens a work's page takes five: the press, the release,
the empty card, the work and Back's title. Back from a work's page takes four,
*Retry* on a work whose read failed takes four, and a choice of *Credits* in a
recording's menu takes three.

The GPUI library search tests open the main window over the fake core and
search from the title bar's field. A click in the field, and a press or a turn
of the wheel outside the results, each take at most two draws, and a choice of
*Search* in the View menu takes three. A typed query takes a draw for each
letter, one for core's answer, and one more as the first key after a click
turns the window from the pointer to the keys. A click that opens an album or
reveals a track stays within the grid's limit for an opening, and a click that
opens an artist's, composer's or work's page takes six, one of which turns the
window back to the pointer.

An ordinary input test locates controls by their identities and measured
bounds. It finishes counting before it activates accessibility and draws the
tree. An accessibility case can locate a control by role and label, confirm
its identity and press it at the bounds from that window, or ask the control
for a click as a screen reader does. The tests open fresh app contexts for the
active and inactive cases.

### 11.7 When the Mac and iOS apps have settled

The Mac and iPhone interaction runners prepare the app, bundle and test library
while other tests can use the foreground. macOS activates the iPhone app as it
launches, so the iPhone runner reserves the Mac's foreground before it calls
Xcode to launch the app and releases it when the app registers. Each Mac test
launches the Mac test host from a folder of the build volume's test-host
folder, one for each build of the host, which the runs of that build on the
Mac share. macOS scans an app the first time it starts it from a file and
shows a window that takes the Mac's key focus while it scans. So the run that
copies a build of the host into the folder has macOS scan the copy with `gktool
scan`, which shows no window, before a run can start it, and the Mac UI test's
runner scans its copies of the app and of Xcode's test runner app before it
calls Xcode. When a scan fails, the run fails and prints the scan's message. The
Mac runner keeps the three builds that runs used last and removes the other
builds that no run uses. The Mac test host launches as a background-only app,
which macOS never activates, so the Mac runner's launch takes no turn. Once
launched, the host becomes an agent app with no Dock icon, which a test
activates in a turn. On a Mac, the iPhone test host moves its window to the test
display before it finishes registering. If that move fails, the host ends the run before XCTest
starts a case. A Mac test that needs the Mac's key focus and an
iPhone test that opens a menu on the Mac take turns in the foreground. A Mac
test's window opens while bae is in the background, takes none of the key focus
and draws as a window of an inactive app, and the test clicks, scrolls, reads
the window and counts its work with no turn. AppKit puts click recognizers on a
window's frame for clicks on its title bar, which take part in a click while the
window isn't key and can then take it from a control there. The windows the
harness makes turn them off, so that a click on a control that a screen draws in
the title bar's strip reaches that control each time. A Mac test holds a turn
only during a key focus scope, one call that the test wraps around the steps that
need the key focus: typed keys, a command of the main menu, the life of a
sheet, an alert, a layer's panel, one of bae's menus or a popover that takes
the keyboard, and a step whose behavior or work budget differs while bae is in
the background. The scope takes a turn, activates bae and makes the window key,
runs the steps, then gives the key focus and the turn back and waits until the
window has drawn again as an inactive app's window, so that a count after the
scope starts from a settled window. A count runs whole inside one scope or
whole outside every scope, and fails when bae's activation changes during it.
Each take waits in the Mac's queue for other runs' turns. Making the window key
and handing the key focus back each take from about 0.05 s on an idle Mac to
about 0.4 s on a loaded one, so a test covers two steps that need the key focus
with one scope when less than that separates them. A test whose own window
outside the harness windows takes the key focus as it opens holds its turn for
its whole length. A test of the release editor on an album's page holds one
turn while its window is open: its first step opens the editor, whose sheet and
the sheets, alerts, popovers and viewers over it keep the key focus until the
window's close closes them. An interactive layer panel, one of bae's menus
and a popover that takes the keyboard take the key focus even while bae is in
the background, and a sheet, an alert among them, takes it while bae is the
active app. The window that macOS's AutoFill opens beside a focused text field
takes the key focus in the background too, so the host of a Mac window test,
other than a shots run, starts with AutoFill's field heuristics off. A turn
ends by handing the key focus to the app that was in front
as the turn began, or to Finder when that app was a test host or has quit, so
that macOS never picks another run's test host. The turn's end fails when
macOS refuses to activate that app, when bae stays active, or when a window of
bae, such as a layer's panel, stays key. Outside a
turn bae is never the active app. The Mac test host fails a test in which a window becomes key or
a sheet begins while the test holds no turn, and fails a step that types or uses
the main menu while bae has no key window. The
iPhone app never becomes the Mac's active app, and its scene stays
active while other apps take the foreground, so an iPhone test takes no turn
for its screen. An AppKit menu tracks the mouse and keys through the Mac's key
focus, which a Mac test takes for its window during its turn, so an iPhone test
takes a turn before it opens an AppKit menu and releases it once AppKit has
ended tracking every menu. A test whose AppKit menu opens outside a turn fails.
An iPhone test reaches the view, screen or sheet its steps start from without
a menu where it can: the library opens on the view and the pushed screen that
the test names, and a sheet opens over an empty screen. A test opens a menu to
check the menu, or to reach a screen or sheet whose checks need what a person
sees under it.
A Mac or iPhone test that shows windows draws them on a virtual display that
builds leases to its test action, and no test run adds or removes a display.
Each Mac that takes window tests runs a display keeper, which keeps one virtual
display of 1600 by 1200 points at 2 pixels a point for each of the Mac's
display slots, from before a run starts to after it ends, so no run's start or
end changes the Mac's displays or moves another run's windows. Each test action
that asks for a display leases one of them for as long as its processes run and
reads its id in BUILDS_DISPLAY, and no two actions share a display. A test that
finds no leased display fails and names BUILDS_DISPLAY.
A Mac window test places each window wholly on the leased display before the
window shows, and fails without showing a window that does not fit there. A
sheet, an alert, a layer's panel, a menu and a popover open over their window,
on the same display. The window of a component's test opens in the middle of the
display, so that a sheet or an alert larger than the window has room there.
The Mac's pointer can rest over a leased display, so each window that a Mac
interaction test opens over the fake core or hosts a component in answers that
the pointer is outside it, and SwiftUI hovers none of its views. A test hovers a
view through the view's own tracking, as it sends its own clicks. macOS hides
the pointer of the whole Mac while someone types into a text field, another
run's test included, and SwiftUI hovers no view while the pointer is hidden, so
the Mac test host answers SwiftUI that the pointer shows.
A Mac UI test passes the leased display to the bae it launches, and each window that
bae opens (the main window, Settings and the Storage Manager) opens on that
display, so no window of a UI test shows on the Mac's own screen. A debug build
reads the display only when BAE_UI_TESTING_DISPLAY names one.
A track row's menu is a layer of the app's own window and takes no turn. The
Mac shots draw a scene's windows as key and main without the Mac's key focus,
and take no turn for them. A screenshot layer panel leaves keyboard focus to
the renderer from staging through teardown. macOS draws a default button's
accent and a system alert's glass as in use only for the window that holds the
key focus, so a scene with a default button or a system alert takes a turn.
The renderer settles the scene, takes a turn, makes its front window key,
settles the scene again, captures it, closes its windows and releases the
turn. When the front window loses the key focus before the capture ends, the
renderer makes the window key, settles the scene and captures it again in the
same turn, and the scene fails when the turn's time runs out first. When a
default button or a system alert appears while the renderer captures a scene
outside a turn, the renderer discards that capture and takes a turn for the
scene. The capture takes a picture of the test host's own windows, with their
shadows, and macOS shows the person no screen recording prompt for it. The Mac
test host launches as a background-only app and gives up the
key focus after each such turn. The
Mac's UI launch test drives the Mac's mouse and keyboard from XCTest's UI
runner, outside the app, so its runner takes one turn before it calls Xcode and
holds it until the run ends. The test launches a copy of the app with a bundle
id and an executable name of its own. Other tests' runs keep the test host
running on the same Mac, and XCUITest finds the app it launches by bundle id
and ends a running copy first. XCUITest also fails the test when any process
with its app's executable name crashes, such as a test host that another run
closes as it crashes. The runner grants launch, test and UI run requests in the
order they enter the queue. A host that asks for another turn waits behind
earlier requests. If a waiting host disconnects, the runner removes its
request. The runner reports how long a launch, test or UI run waited and used
the foreground, including interrupted turns, and a waiting run names the run
and case that hold the foreground.

The GPUI launch test on Linux runs the app in a private X11 display and a
private Wayland display. The test brings pinned display tools and sends
keyboard input through each display.

The build program gives a run's whole test filter to each target the run names. The runner
reports each name of the filter that a target ran a test for, and each that it
ran none for, as properties of its report, and no error of the target: builds
fails the run for a name that no target ran a test for. A name of a target's
own filter that the target ran no test for is an error of the target.

An iPhone launch's turn or a test's turn may last 90 seconds, longer than a launch takes and
longer than a hosted wait lasts. A run whose turn lasts longer fails and names
the case, so a hung run ends itself and the runs behind it go on. A window test
target's limit, and the Mac UI launch test's, counts its own work and not its
waits for other runs' turns: the runner ends a run whose own time passes its
target's limit times the number of times the run repeats its cases, names the
case it was in, and reports the time it spent and
waited. XCTest's minute per case would count a case's waits for other runs'
turns, so a Mac window test target leaves XCTest's time limit off. The UI
launch test's run holds its turn for its whole run, so its limit of 60 seconds
also bounds that turn. When a run passes either limit after its hosted app
registered, the runner prints what each thread of that app was doing before it
stops the run.
The Mac shots target's limit, unlike a window test target's, counts its waits
for other runs' turns too.
A run on a Mac slower than those these limits were set on can name a factor,
and the runner multiplies the 90 seconds and the limit on the run's own time by
that factor.

When a run names iPhone window test targets alone, their cases repeat in one
launch. A Mac hosted Swift Testing target starts a test host for each
repetition.

The host reports when its test bundle finishes. A host that cannot set up its
app for the tests, such as one that finds no virtual display, sends the runner
the reason, and the runner prints it and fails the command. If the host exits
before its bundle finishes, the runner stops Xcode and fails the command with the original
test output. A host that crashes sends the runner the signal and the crashed
thread's stack, and the runner prints them with the last case that started and
the Mac's name. When the host exits without sending a reason, the runner names
the Mac and the folder where macOS may have a crash report. A replacement host
cannot register and replay the cases. If the host had the foreground, the
runner keeps it through shutdown. Other tests can run while a test uses the
foreground. The runner also reserves each
bundle ID of an iPhone app for one launch at a time on that Mac, so two runs
of one bundle ID run in turn and runs of different bundle IDs run at the same
time. Several tests can share one launch.

A Mac smoke test waits for the window to finish laying out and animating and
for the app's reads and calls to receive their answers. The test also waits
for core to finish pending work and deliver live query changes, including
changes from playback. The desktop bridge's debug test hooks report two counts
for the open library on macOS, Windows and Linux. One counts work core can
finish without another pull from the app. The other counts pending live query
changes, including playback changes that have yet to reach the store. The Mac
test reads both counts from the library open at each check. The app stays busy
while it shows the loading screen during an open, close or reset, or while the
welcome creates a library or reads its libraries and restore codes.

A hosted test on the fake core (§11.8) waits for the fake to send its owed
answers and for the app to take them. The app's pending first reads and
picture loads must be waiting in the fake before the wait sends another answer.
Each read that the fake owes an answer must be waiting in the fake too. The
fake counts that answer from the moment it owes it until the read pulls it, so
the app has not settled while the read is on its way to the fake. The count
covers a setup's states, which BaeKit does not count. The wait fails once the
app takes longer than 30 seconds over one answer, since a busy machine can take
more than 5 seconds to decode a picture or to load the keyboard the first time a
field takes it. Each answer that the fake hands on gives the app the whole 30
seconds again. A wait also fails once the fake has handed on more than 1,000
answers. The failure says what the app was doing: what the wait's last look at
the app found, or, when no look came since the last answer, what the wait was
waiting for then, such as a display frame or an idle of the main run loop.
When a Mac or iPhone test opens or switches libraries on the fake core,
the test delivers answers while the app finds, opens or closes a library.
The test waits until the next screen replaces the loading screen. Mac tests
also wait through a library reset. A Mac screen test on the fake core
builds the app's `AppService` over the fake in a window of its own, and the
test's wait for the app to settle hands on the fake's answers. The Mac screen
test host starts without opening a library. When a Mac test's hosted window
ends, the harness takes the test's views down before the next test starts, so
each view's disappearance runs, as it does when the person closes a window,
whether or not the test clicked in the window. AppKit gives every SwiftUI text
field of the app one field editor, which keeps the views of its last text after
the window closes, so the harness then empties that editor and lays out its
text. The next window's first focus of a field then counts the same work
whichever test typed before it. The Mac Sync page tests give
the fake a library with storage, a sync status and a restore code. The tests
check that the Library pane requests the code, that the Sync page shows the
status and that Show reveals the code the app has already received. They count
the work of opening Sync and revealing the code.
Core counts a result
until its read pulls again or ends, and a read pulls again only after it handed
the value on to the screen, so the signal sees each turn between core's answer
and the screen. A result that core passes on before a screen has it, such as a
long list's window, an Activity bar or the outbox's transfers in a
stream of fast values, counts until the app pulls again from the object that
gave it the value. A result that playback reads for itself counts until
playback has acted on it. Each result on its way lasts as a part until then in
every build, since a save waits for the parts of screen reads (§11.1), and debug
builds alone count the parts. A call counts until it returns, a save's wait
included. Each read that a view schedules counts from the body
that schedules it, or opens in the model instead of in `.task`: a view
schedules a read through `readTask`, `readOnAppear` or `readOnChange`, which
count it in the view's window from the body until its task or action starts.
When SwiftUI can build a view without showing it, as with lazy rows and
navigation destinations, `readTaskOnAppearance` counts from each appearance.
A hosted test over the fake checks the interaction's result at the first
settled reading. The motions are the
Core Animation animations of the window's layers, such as the side pane's and
the album grid's springs, and every SwiftUI animation. Animations that repeat until their view goes, such as the
progress bar's march, the storage wait's arc, the logo and the text caret's
blink, never keep the app from settling, and neither does a seek bar's fill
while it runs with the track or preview clip that plays, nor the fade of a
revealed row's flash, whose end does no work. BaeKit counts the unanswered reads in its read path, in debug
builds only: each screen read until its first value or failure, each item a
detail read moves to until the value of that item arrives, each image
until it is decoded or fails, each read of a zoomed picture's tile levels or of
one of its tiles until the viewer has it or the read fails, and each answer a
fixture owes. A detail read that moves to another item before its first value or
failure counts once, not once for the read and once for the item. A read that
answers only when its value changes owes no value, so BaeKit counts none: a
stream of fast values, and a setup's states, which answer once the setup reports
a step. When several views share a picture load, the fake owes one answer.
The test counts that load once through decoding and delivery. The Mac app
delivers the result to those views together. A Mac test reads a hosted window
after each frame of the display leased to the run, which comes whether or not
the window draws it, as a closed window draws none. Each SwiftUI
animation of the Mac app, the iOS app and BaeKit starts through one helper, or one modifier,
which a debug build counts until SwiftUI removes the animation, and a commit
hook refuses an animation that starts any other way, except one that repeats
until its view goes, which starts through `withRepeatingAnimation`, which no
count sees. A Core Animation motion whose end does work, such as the grid
removing the slots that left with a spring or the side pane unmounting once
its spring ends, commits its animations through one helper, which a debug
build counts until the motion's completion has run: Core Animation runs the
completion only once it next renders the moved layers, which can come well
after the animations' end time, so the settled signal waits for the work the
end does on a fast Mac and a slow one alike. The commit hook refuses a Core
Animation completion that does not commit through the helper. An AppKit
animation, such as the Mac lightbox's zoom on a double-click, runs through a
helper of its own, which a debug build counts until AppKit ends it. A hosted test performs an
interaction, waits until the app has settled, and then reads what the
interaction did. The Mac release editor test gives the fake the catalog's
results and checks that the editor lists the release after the window settles.
A Mac test that counts work fails if bae's activation changes during the count.
A count outside a turn runs while bae is
in the background, which no other run's turn changes. When another app is
active as a count in a turn begins, the test first activates bae and waits for
it to settle, so the count holds the interaction's work and none of the
activation's. The app announces an event of a change's end only where the settled signal
cannot see the end: AppKit ends a scroll of the person's wheel on its own
schedule, and a track's reveal ends as its row's flash begins, which the
signal leaves out. The app also announces the start of the side pane's spring, which the
test's recorder times against the grid's springs. An optimized build counts
nothing. The Mac smoke tests use a local fixture library.

A debug build of the iOS app tells a hosted test the same way: no view of the
test's windows waits to lay out (no view's layer needs layout), no motion with
an end runs (UIKit screen transitions, Core Animation animations of the
windows' layers and SwiftUI animations), and no read is unanswered. A
hosted test on the fake core (§11.8) adds the fake's side: the fake owes no
answer, every answer it handed on has been taken, and each read that waits for
a first value and each image that waits for a picture waits in the fake. A read's answer is taken when its reader
pulls again or ends, and a call's when the fake's method returns. After each
frame and run-loop idle, if the test's windows are quiet
and the fake has no answer in flight, the wait hands on the next answer the
fake owes and reads the app again. The wait hands on reads first,
in the order the app made them, then calls by name and arguments, one at a
time. The fake holds each answer until the test hands it on. The app takes
each answer directly, so the wait counts the work that follows that answer
before it hands on the next.

Each fake counts the unanswered screen reads and images of its own library.
The hosted wait checks those counts against that fake's pending answers.

A sheet that must close before opening another screen or showing an alert
keeps its chosen action pending in that window until the dismissal callback
runs it. The Activity, Add library and New playlist sheets use this handoff.

The album grid, paginated lists and detail pages count reads when their
views appear, until their tasks start.

The welcome's startup reads count until they process their results. A name
sheet's save counts from submission until the sheet handles success or shows
the error. The settle wait can hand on fake answers while these tasks run.
A command that the app sends core after a press, such as a play, a change of
the queue, of a playlist, of a person or of a release's storage, a rating, a
heart, a change of the release editor's form, a command of the import window
such as a search, an identification or a change of a folder's draft, the cover
picker's save, a command of the Settings window, a create, a restore, a join
or a removal on the welcome, a device reset, a close of the open library to
leave it or open another, the finishing of a reset or a removal or an iPhone
screen's command, counts from the press until it ends, in the count that the
library's host gives the screens. A read that a press asks for with a call,
such as a shift-click's range or a list's Retry, counts as a command does, and
so do the call that opens a person's source menus, source pictures, catalog
search or catalog people and the call that ends a screen's read. A command that
first asks the person a question counts from their answer, and one that waits
for the person to stop typing counts from the end of that wait. A write that
waits for an earlier one to save, such as a
Detail choice in Settings or a change of the release editor's form, is part of
that one's command: the two count once, and not while a call of either waits in
the fake. On a Mac, a drop of a folder on the window, and a drop of tracks,
albums or a folder's image in the app, counts as a command from the drop, while
bae loads what the person dropped, until what it starts ends. The end of an Add device pairing counts from the press that closes the
sheet. A read that a command opens and a screen keeps reading is no part of
the command, and neither is the open of a library, which the loading screen
covers. A command keeps the app from settling while it runs. When a question,
an alert or a save panel follows a command, the command counts until its task
has asked for what follows. When it waits for an answer in the fake, the wait
can hand on that answer. The fake takes a
screen's read, such as a listing, a picture or a source menu that a screen
reads as it shows, apart from a command. A Mac interaction test fails when a
call it expects reached the fake from no command that counts in the fake's
count. An iPhone hosted test on the fake core fails when the fake takes such a
call after the test's screen first settled, whether or not the test expects
it. A screen's read fails neither. The wait can end before an uncounted call
arrives.

The Mac import list counts a requested change to its tab, filter, sort order
or folds from the time it queues the change until the new rows and count
replace the previous list or the change ends without replacing the list. The
settle wait can hand on fake answers while the change waits its turn or reads
the new rows and count.

An iOS hosted test on the real core waits for its result on screen. A Mac hosted test that counts an
interaction fails when bae's activation changes while it counts, since the
windows then lay out again as those of an active or an inactive app. Each Mac hosted test bundle asks the
app for its accessibility role as the bundle starts, since SwiftUI builds a
window's accessibility elements only after an assistive client first asks the
app for one: each test's window then has its elements from the bundle's first
test on. A hosted test performs an interaction
and waits for the first settled reading, then checks what the interaction did
once. An optimized build counts nothing.

A Mac hosted test reads a window through the accessibility API. The API lists
a window once macOS's window server has put it in place, which on a busy Mac
comes after AppKit shows it, so the harness opens a window and waits until the
API lists it before the test's first step. To press or
find one enabled control of the window by its role and name, the test asks the
API for each element's role and children until it reaches the control. It asks
for the names of the elements of that role, and for the position of an element
only when the element is the control. A test that checks the tree, or looks for
a control in a sheet or popover, reads every element's attributes. When the API
refuses an attribute of an element, the read fails with an error that names the
element and the roles of the elements that contain it. Both reads leave out an
element of another process, with the elements it contains.

#### When the GPUI app has settled

A GPUI interaction test counts first reads from scheduling through the
application of their result or cancellation. It counts a command from the press
until it ends, except while the command waits for an answer that the test hands
on: a call's answer in the fake, a list's answers, the end of a read or the
person's answer to a question. A read that a command opens is no part of the
command. It counts pictures through delivery after decoding. A finite timer or
frame callback counts until its work ends. An idle read waiting for a future
value, a repeating indicator and ordinary playback progress leave the window
free to settle. The app counts its unanswered reads and commands in debug builds
only.

The harness drains ready tasks and the resulting draws. It hands on one
answer when the app's pending first reads and picture fetches have reached
the fake and the previous answer has reached its reader. A read stays in
flight until the reader pulls again or ends. Loading screens can receive
answers. The harness advances the manual clock for a finite timer or
frame request, then drains the tasks and draws again. The test checks the
first quiet state. When work can finish outside GPUI's scheduler, as a
picture's decode on a worker thread does, the harness waits for the scheduler
to wake it and keeps the test clock fixed. A wait fails once the app takes
longer than 30 seconds over one answer. Each answer that the fake hands on
gives the app the whole 30 seconds again, so the time that a chain of answers
takes together does not run the wait out. A wait also fails once the fake has
handed on more than 1,000 answers, and the failure names the last ten calls
and reads that the fake answered. A failed wait reports the pending app work
and the fake's reads and calls.

### 11.8 The iOS app's hosted tests

The iOS app's hosted tests run either inside the iPhone app on a Mac ("My Mac
(Designed for iPad)"), with no simulator, where a hosted test takes tens to
hundreds of milliseconds and the run boots no device, or in the simulator. An
iPhone app on a Mac scales no text, so the tests that need large text are a
bundle of their own, `baeAppTextSizeTests`, which runs in the simulator alone.
CI runs it with the bundles that run on a Mac, and no test of the iPhone app is
skipped.
The tests on a fake library run as four targets, `baeAppTests1` to
`baeAppTests4`, which CI runs at the same time. A Mac runs one copy of an
iPhone app for each bundle ID, and starting a second closes the first, so each
target has a signed host app of its own, which differs from the other hosts in
its bundle ID alone: `fm.bae.hosted-tests-1` to `fm.bae.hosted-tests-4`. The
smoke tests' host has the app's bundle ID, `fm.bae.bae`. Each folder of
`TestModules/baeAppTests` is a module, which one of the four targets runs, and
the build fails for a folder that no target or two targets name. In the
simulator, `baeAppTestsInSimulator` runs the cases of all four targets.
The selected cases of a target run in one app launch. The app starts with an
empty window scene. Each fake library case starts its own window with fresh
navigation, library state, device preferences and work counters. The fake
core records each call the screen makes, and keeps the set of subscriptions
open, each by name and arguments, from its subscribe until its cancel. The test
hands the fake's answers on
one at a time as it waits for the app to settle (§11.7). A hosted test
counts the same body runs and layout questions when it repeats an interaction
on the same fixture, give or take the work that lands in a different run-loop
turn from run to run. The test prints its interaction's layout questions and turns. The fake stops the test and names the call when the
test supplies no answer for it. The harness tests
its settle wait on the fake core, and the device reset confirmation shot uses a
fake host. The playback, scroll and Settings cases run in the fake interaction
bundles. The playlist and queue tests locate the tracks on screen, check
that the list permits a move, and exercise the list's drop handler. They
check the library request and the order on screen. The queue test counts
the work of dropping a track as playback advances and the count changes.
After counting, the test checks the order before the rows arrive, when
they change and when the move returns.

The simulator run turns on the
simulator's accessibility default that SwiftUI reads before it builds the
elements the tests read. The runs on a Mac and in the simulator check one set of
work budgets, so both open
their screens in a window of 375 by 667 points, the size of the iPhone app's
window on a Mac, and both keep the keyboard off the screen: the simulator's
keyboard, and the bar 44 points tall that the iPhone app shows on a Mac in its
place. A larger window shows more rows, and a keyboard that shows or hides lays
the screen out again, and each adds layout questions. The
run on a Mac
starts the iPhone app hidden, moves its windows onto the virtual display that
builds leases to the run (§11.7), and only then shows the app without
activating it, so no window of the run shows on the person's displays.
The run launches the app with an argument that turns the same accessibility
default on for that app alone. macOS's UIKitSystem, the process that serves
iPhone apps on a Mac, turns the Mac user's own setting off each time it starts,
and it can start with the app. When SwiftUI gives the app no accessibility
elements as the test bundle starts, the run fails before its first case with an
error that names the setting.
A library that a bundle carries names its audio
files by paths relative to its own folder, and the app's bundle holds the tests' bundle, so the app
reads the library inside its sandbox wherever it runs. The app logs the tests'
run to a file in its own temporary folder, which it can write inside its
sandbox. The tests show the welcome with no camera, as the simulator has none,
so that Scan code finds none wherever the app runs: a Mac's camera asks for a
permission that no test answers. The welcome tests open Scan code and Enter
code from Add library and open Enter code directly on a phone with no
libraries. They count the views' work and check the fake's calls for each
interaction.

The fake registers a deferred cancellation in the same operation that stops
counting the read's last answer. The fake cancels a waiting pull when the test
hands on the cancellation call's answer.

On a Mac, UIKit shows a menu as an AppKit menu and a confirmation dialog as an
AppKit alert, outside the UIKit windows. The tests read menu rows through
UIKit and read and activate confirmation elements through AppKit accessibility.
A menu closes before its row's action runs. A test that chooses nothing from
a menu closes it.

Each time the app settles, the iPhone harness compares the screens it shows
with the ones it saw before: the navigation stack, then each full-screen cover
over it. After a push or a cover, the reads of the covered screen, and of a
sheet over it, have ended. The reads that the app's stores keep open while the
library is open stay open, as does the read of what the device keeps, which
Settings and its Storage page share. After Back or a cover's close, the
uncovered screen reads again what it read, by name and arguments. Before the
fake hands on the new answers, the screen's accessibility tree is the one it
showed when covered, or the one it shows once they arrive, such as with a
setting chosen on the pushed screen. The harness treats a sheet as covering
nothing.

A tap waits for the screen's pushes, pops and presentations to end, since
UIKit presents nothing over a presentation that has not ended. The run turns
UIKit's animations off, so each of them ends at once.

Four smoke tests run the real core in a separate app launch. Their
`baeAppSmokeTests` bundle carries the fixture library. The app opens the
fixture at the start of that launch. The smoke tests count no work.
The startup UI tests launch the app separately. Each hosted smoke
test waits for its result on the screen. The grid shows the fixture's albums.
A rating chosen on an album's page shows there once core's live read answers.
Play on the fixture's playing album puts its first track in the now playing
bar. The fourth test uses the host to create and open a library because
the iPhone welcome offers Scan code and Enter code. The test checks for
an empty grid, reopens the fixture and removes the library it created.

### 11.9 The Apple apps’ Swift modules and the GPUI app’s crates

The Mac app, its tests and its shots are one Swift module for each folder of
Swift files. A module takes its folder's name.

The app's folders in `apps/bae-macos/bae/Modules` import each other in no loop;
each imports only folders above it in this list, and a folder's subfolders
are modules of their own:

| Folder | Contains |
|---|---|
| MacServices | the app's state and services: navigation, the stores the screens read, the actions they run, and the values the lightbox and the sort pills show |
| MacComponents | the design system's components and the views the screens share, with FormFields, the fields' chrome |
| AlbumGrid | the album grid, its motion, and the library heading it pins |
| LibraryKit | what the library's pages share: the library session and track lists, with AlbumTracks (track rows and their menus), PageHeading, PictureGallery and SortPills |
| ReleaseEditing | the release editor, and the identify search and mapping that import and the album page both show, with ImportConfirmation (the cover gallery and the confirmation banners) and SearchSignals |
| LibraryBrowse | the artist, composer, person and work pages |
| StorageManager | the Storage manager, with StorageCells, its table's cells |
| ImportWindow | the import window's candidate list and its panes, with DocumentViewer and ImportPreview |
| AlbumPage | the album page |
| PlaybackPanes | the side pane's queue and history, with NowPlaying (the now playing bar) and Playlists |
| SettingsWindow | the settings window |
| WelcomeScreen | the welcome screen |
| LibraryScreen | the library's view, which shows the album grid, the album page and the library's other pages |
| bae | the app: its delegate, windows, menus and main window |

Another folder uses a declaration only when the declaration is `public`.

BaeKit, the Swift that the Mac and iPhone apps share, is split the same way:
one module for each folder of `apps/BaeKit/Sources`. Besides `BaeBridge`, the
module of the bridge's generated bindings, each folder imports only folders above
it in this list:

| Folder | Contains |
|---|---|
| BaeKit | the bridge's types, which it exports, and the words and values the apps show of them; the theme; logging and crash reports; image loading; and `Bundle.baeKit`, the bundle of BaeKit's strings and pictures |
| BaeKitConcurrency | the tasks that a view or service starts and cancels |
| BaeKitStore | the screens' subscriptions to live queries, the latest values of the fast-changing ones, and the records that the stores read |
| BaeKitServices | the services and stores that open the library and run playback, sync, import, cast and the screens' reads and writes |
| BaeKitViews | the design system's components and the views that both apps draw |

BaeKit's test-only modules are in `apps/BaeKit/UITestSupport`, and both apps'
tests import them. `FakeCore` is the fake core that a test builds the app's
service and screens over: it contains subclasses of the bridge's generated
handle, host, areas and subscriptions, which have no core object behind them.
A fake answers each read from the state its test gives it, records each call it
receives with the call's arguments, and fails naming a call that no test fakes.
Each answer that a fake owes waits in one line until the test hands it on, one
answer at a time, and the test waits for the screen to settle before it hands
on the next. The line hands on reads before calls: reads in the order the app
made them, and calls by name and arguments, then by arrival. An answer counts
as on its way from its hand-on until the app has taken it. A save, a call that
writes the library's rows, makes its change on its turn. When the change gives
a read a new value, the save answers on a later turn, after the app took that
value. A release editor part's wait for its form (§11.1) is a call that the fake
records and that takes its turn in the line. The line owes its answer once the
app has taken the values the part's read owes and has asked for the next, or the
read has ended. The line owes the answer of a wait on a read that owes no value
as the call arrives. A test can hold the wait or have it fail. A test of what the
app does over a host, such as opening, creating, restoring or removing a library,
uses the fake host, which hands out its own progress objects, since the bridge
makes the real ones from a real host.

The tests and the shots are split the same way, into the folders in
`apps/bae-macos/bae/TestModules`, all of which are test-only code. A folder of
`baeTests` and `baeAppTests` contains the tests of one folder of the app or of
BaeKit, such as `baeTests/AlbumGridTests`, or, in `baeAppTests`, the tests
of the library window: `GridAppTests`, of its motion,
`GridPicturesAppTests`, of its pictures through a change,
`GridSidePaneAppTests`, of its side pane, `GridInputAppTests`, of the clicks,
switches, scrolls and resizes it takes, `SearchAppTests`, of searching from
the title bar's field, and `EventsAppTests`, of the menus, keys and clicks that
reach several screens. Four folders of `baeAppTests`
contain the tests of `Modules/MacComponents`: `MacControlsAppTests`, of its
buttons, choices, lists and steps, `MacFieldsAppTests`, of its text fields,
`MacOverlaysAppTests`, of its alerts, sheets and layers, and
`MacPicturesAppTests`, of its pictures and codes. Six folders contain the
tests of `Modules/PlaybackPanes`: `PlaybackPanesAppTests`, of its side pane,
`NowPlayingBarAppTests`, of its now playing bar, `SeekBarAppTests`, of its
seek bar and timeline, `CastAppTests`, of playing on a receiver,
`QueueAppTests`, of its queue, and `PlaylistAppTests`, of its playlists.
Three contain the tests of `Modules/SettingsWindow`:
`SettingsWindowAppTests`, of the window and its appearance, playback, receiver
and server settings, `SettingsLibraryAppTests`, of its library, import,
transfer and storage settings, and `SettingsSyncAppTests`, of sync and cloud
homes. Four contain the tests of `Modules/ImportWindow`:
`ImportWindowAppTests`, of its layout, modal focus and watched folders,
`ImportListAppTests`, of its list, `ImportSelectionAppTests`, of selecting
rows and acting on them, and `ImportStoreAppTests`, of the import store and of
the screen's tabs and place as values change. Three contain the tests of
`Modules/ReleaseEditing`: `ReleaseEditingAppTests`, of its fields and searches,
`CoverAppTests`, of choosing and viewing covers, and `ImportIdentifyAppTests`,
of identifying and committing an import. `AlbumDetailAppTests` contains the
tests of an album's detail and card menu. Of the album page's tests,
`AlbumPageStorageAppTests` contains those of its Storage sheet, and
`AlbumPageAppTests` the rest. Of the import pane's tests,
`ImportPaneSourceAppTests` contains those of its metadata sources and failures,
`ImportPaneSearchAppTests` those of its identifier band and search form,
`ImportPaneFilesAppTests` those of its track table and of a skipped folder's
pane, `ImportPaneFindOnlineAppTests` those of *Find online*'s commands,
`ImportPaneWritesAppTests` and `ImportPaneSeveralFoldersAppTests` those of
*Import*, of the pane's and the import list's commands and of edits of the draft
while core has yet to answer a write or a read, the first over a list of one
folder and the second over a list of two, and `ImportPaneAppTests` those of
lookups, of a Found folder's pane and of its draft's label rows and track rows,
the rows' tests over an unanswered write among them.
`MacMenuAppTests` contains the tests of BaeKit's Mac menu.
A test of the library window opens the window with the fewest parts that show
what the test checks. A test that reads only the Library opens the Library
alone over the fake core, in a window that shows the Library's heading, the
album grid, the album detail, the Library's pages and the window's sheets, and
no other part of the main window. A test that uses the title bar, the sidebar,
the now playing bar or the side pane, or that counts the main window's hosting
views, opens the whole main window over the fake core. The smoke bundle opens
the main window over its real library.
The bundle's own folder contains the tests of the app's own folder. The test
bundles and the shots import ShotsHarness, the shots harness; Fixtures and
baeTestSupport, the fixtures and the tests' waits and readers; and, in the
bundles of the started bae, baeAppTestSupport, the windows the tests open,
which imports no app folder but the ones its windows draw with;
baeAppHost, which gives baeAppTestSupport the started bae, and the app's
service over the fake core in a library of the test's own (`FakeApp`), and is the one
module of a bundle that imports the app's own folder for it;
baeGridTestSupport, the library window's helpers, the checks of its motion and
the album page's album over the fake core;
and baeWorkBudgets, the views' work budgets. The shots' scenes of components, in
`baeShots/Components`, and of screens, in `baeShots`, both import
`baeShots/ShotStaging`, which builds the windows, boxes and screens that the
scenes show.

The Mac's `baeAppSmokeTests` bundle runs four tests of the started bae on the
real core and a fixture library of six albums: the grid shows the albums that
core reads, a rating chosen on an album's page shows there from core's live
read, Play on an album's page starts playback and the now playing bar shows its
track, and the welcome creates a library and the app opens it. Each test waits
for its result on the screen and counts no work. The create test reopens its
starting library and removes the library it created. The Close Library and
sheet cancellation tests run in `baeAppTests` with a fake library per case.
The Mac groups tests that open no window in `baeTests`. The screen tests run
in `baeAppTests`, its per-module bundles and the separate
`baeWorkPageAppTests` bundle. Two screen test modules run in separate launches
because AppKit carries text field layout work between cases.
`baeAppSmokeTests` uses a fixture library, and `baeUITests` checks startup.

The smoke test runner gives each launch a separate home, fixture library and
app log. If the library fails to open, the tests
show the end of their own log.

The Mac shots launch the app with the multicolour accent of macOS, so that the
controls macOS colours draw bae's own accent colour, whatever accent the Mac
that draws the shots is set to. When the Mac moves or shrinks a window during
a shot, the test restores its size and position and lets the window settle
again within the scene's time limit. The picture and the accessibility data
describe the same complete window.

The iPhone app is split the same way, into the folders in
`apps/bae-ios/bae/Modules`. Each folder imports only folders above it in this list:

| Folder | Contains |
|---|---|
| IosServices | the app's services, the screens and routes it shows, the calls the settings make, and the messages a session shows |
| IosComponents | the design system's components and the views the screens share |
| IosWelcome | the welcome screen, its steps and sheets, and the screens that recover or remove a library |
| IosLibrary | the library's pages: the album grid, the album page, the artist and composer lists, the gallery and the playlists |
| IosStorage | the downloads and the releases that the Storage screen lists |
| IosSettings | the settings screens, with IosPeople (people and devices), IosSync (sync and its key) and IosAddDevice (the sheet that adds a device) |
| IosPlayback | the full player, the queue, the history and the cast picker |
| IosSession | the open library's screen and the alerts it shows |
| IosApp | the app's one window and what it shows from the launch through each library it opens |
| bae | the app: its entry and its delegate |

The iPhone app's tests and shots are split into the folders in
`apps/bae-ios/bae/TestModules`. The test bundles use the modules of the
folders of `baeAppTests` and the `baeAppTextSizeTests`, `baeAppSmokeTests`,
`baeKitTests` and `baeUITests` modules. Each folder of `baeAppTests` contains
the tests of one part of the app or of one thing its screens share, such as
`AlbumPageAppTests` or `ListTopRowAppTests`. The fake interaction, text size
and smoke bundles link `baeAppTestSupport` for the launch observer, windows,
element reads and input. `baeAppTestSupport` also contains the work budgets,
and the fixtures and helpers that several folders of `baeAppTests` or the text
size bundle use. The hosted test support and the shots runner use
`MenuActivation` to open UIKit submenus and choose
actions in visible menus. The shots host's folder, `baeShotsHost`, contains the host's
entry and the list of
every scene. Its subfolder `ShotScenes` contains the scenes of the screens
and the boards' data and staging that every scene uses, and
`ShotScenes/Components` contains the scenes of the components. `baeShots`
contains the test that runs inside the shots host app in the simulator.
The host starts in dark mode and keeps the status bar in that appearance
as it replaces one scene's window with the next.
The runner enables accessibility on the assigned simulator before it
launches the host. The test fails at startup if UIKit cannot report control
types. The test reads the scene's texts and buttons from the app's
accessibility tree and activates the controls the scene requests. The host
marks the settled scene's frame. For a frame taller than the display, the host draws
the window and saves its picture before it signals readiness. For a frame
that fits, the test reads the simulator display, including the system menus,
keyboard and status bar inside that frame. The test saves the picture when
two successive samples agree inside the frame. Changes outside the frame do
not delay the picture. The test reports the elapsed time and display capture
count for each completed scene. The wrappers in `InAppScreen` call Apple's
private functions to read control types and the display.

#### Windows and Linux

The GPUI app uses the Mac and BaeKit module layout. The table gives the
crate names in dependency order. The Rust program opens the app window.
The GPUI app gives the system the ID `fm.bae.desktop-gpui`, and its baeium
edition `fm.bae.desktop-gpui.baeium`. The Linux AppImage's desktop entry and
icons have that name, and the Windows installer gives the same ID to the app's
shortcuts. The Mac app's ID is `fm.bae.desktop`.
GPUI cancels a task when its owner drops it, so BaeKitConcurrency has no
crate of its own: the kit crate's `CancellableTaskSlot`, which keeps a GPUI
task, does its work.

The kit exports the bridge’s records and typed errors. The app calls the
host, library handle, settings and subscriptions through Rust traits so a
test can supply its own answers. The host makes the progress objects for
opening and closing. Opening and closing block the calling thread, so
the opener can run them off the UI thread. The opener accepts a library id
or a prepared store.
The app starts the host and runs the blocking parts of opening and closing on
a background executor. The opener reads whether uploads have paused, how the
device saves, the storage the library records and the device settings before it
publishes a session. If reading the settings fails or a newer request replaces
an open, the opener closes the handle it acquired.

An open library has one `AppService` of the app. It contains the kit
services crate's `AppService`, which makes the services and stores that the
Mac and iPhone apps share, and adds the error alert's store, the reads of the
watched folders, the imports, the exports and the Subsonic server's status with
the stores they write, the library sort language, the folders that an open
request names, the file panels, the drags and the system's media controls. A library
that closes first drops its file panels and drags, then stops its reads, waits
for each cancelled read and for a write of the sort language under way, and
closes the handle, which saves where playback was. The app tells core its
language one write at a time, in order. When a write fails, the app shows the
error, and it writes that language again when the window next becomes active.

The session starts a read on demand and keeps its foreground task. The task
awaits one answer at a time. For the current request it updates the entity
through a weak reference, notifies observers and asks again. A recoverable
error reaches the entity like a value. When a read fails after an answer, the
entity keeps the last value beside the error. Cancellation and shutdown end
the loop silently. The session counts a screen read until its first value,
error or end. When a read of the library's playback, casting, configuration,
saving settings, recorded storage, uploads, downloads, watched folders, imports,
exports or Subsonic server status fails, the window that opened the library also
shows the error in its alert. The window does the same when the album list, the
artists list or the composers list fails to read after its first answer, and on
macOS, Windows and Linux the window does so when History's plays fail to read
after they show. A failed read of another order, while the list shows an order,
is a later failure, which the window's alert shows. The
album grid and those two lists show a failed first read in their own place, with
no alert: *Could not read your library*, with *Details* for the causes and
*Retry* when the same read can get past the failure. On macOS, Windows and Linux the window also shows in
its alert a failed read of the name Back shows. Back keeps the name it has, and
says only *Back* when the read failed before its first answer.

The host reports opening and closing progress through separate streams.
The view receives changes for its key on the UI thread without notifying
screen observers.
Progress streams owe no initial answer. The view cancels them synchronously.
The wait changes its words when the step changes. The track follows the
latest value for its step or transfer key. Within a step, the fill takes
250 milliseconds to move from the displayed fraction to the new one. The
track updates immediately at the start of a step, at completion, when a
fraction appears or disappears, and on transitions to or from zero. The track
redraws when the fill reaches a different pixel. A track of unknown length
moves a pill across it in 1.4 seconds. The pill starts outside the track,
passes through it and leaves the other end. On Windows and Linux every such
pill runs on one clock of the app, so a track that appears can show its pill
part of the way across. An empty track stays still.
If a progress row runs out of space, it drops the count before shortening
the phase. It reserves 48 points for the track.

When a detail pane changes its item, it moves the open subscription to the
new ID. The request waits for an answer to that ID, a failure or the end of
the read. A delivery for a previous ID leaves the pane and the wait unchanged.
The import pane keeps the previous candidate until each read of the new one has
answered. Suspending a read, retrying it or closing the session invalidates the
old request, drops the task and cancels the subscription. The session can wait
for cancellation before closing the library. GPUI finishes the cancellation
if the view disappears and cancels a subscription that opens after its
request has ended.

The GPUI fake implements the same traits. A test supplies bridge records
and errors, and the fake records calls with their arguments. When a test
omits an answer for a call, the fake fails the test and names the call and
its arguments. A blocking call returns immediately. The host supplies
progress streams for opening and closing.

The fixture shares one queue across the host and its libraries. The test
delivers one answer at a time. A read with a waiting reader and an answer
goes first, in subscription order. Then the fake answers asynchronous
calls in order of name, arguments and arrival. A test can hold calls by
name until it releases them. The app takes a read’s answer when it pulls
again or ends the read, and a call’s answer when the call returns.

A save, a call that writes the library’s rows, makes its change when the
fixture answers it. When a reader then waits with an answer, the save waits for
another turn, so it returns after the app took that answer, as a save of the
bridge does. A save whose change fails returns its error at the same point.

A release editor part's wait for its form (§11.1) is an asynchronous call that
the fixture records and answers in its turn. The fixture owes that answer once
the app has taken the values the part's read owes and has asked for the next, or
the read has ended. The fixture owes the answer of a wait on a read that owes no
value as the call arrives. A test can hold the wait or have it fail.

The test can check which reads remain open, which calls wait, how many
readers await a first answer, how many images the fake owes and whether
the app still needs to take an answer. An idle reader waiting for a change
lets the screen settle. Closing a library cancels that session’s work and
leaves the host available. Closing the fixture cancels the remaining
waiters. The fake reports requests that arrive after close.

| Mac or BaeKit module | Crate |
|---|---|
| BaeKit | `bae-gpui-bae-kit` |
| BaeKitStore | `bae-gpui-bae-kit-store` |
| BaeKitServices | `bae-gpui-bae-kit-services` |
| BaeKitViews | `bae-gpui-bae-kit-views` |
| MacServices (GpuiServices) | `bae-gpui-services` |
| FormFields | `bae-gpui-form-fields` |
| SearchSignals | `bae-gpui-search-signals` |
| DocumentViewer | `bae-gpui-document-viewer` |
| MacComponents (GpuiComponents) | `bae-gpui-components` |
| AlbumTracks | `bae-gpui-album-tracks` |
| PictureGallery | `bae-gpui-picture-gallery` |
| SortPills | `bae-gpui-sort-pills` |
| StorageCells | `bae-gpui-storage-cells` |
| ImportConfirmation | `bae-gpui-import-confirmation` |
| ImportPreview | `bae-gpui-import-preview` |
| AlbumGrid | `bae-gpui-album-grid` |
| LibraryKit | `bae-gpui-library-kit` |
| PageHeading | `bae-gpui-page-heading` |
| ReleaseEditing | `bae-gpui-release-editing` |
| StorageManager | `bae-gpui-storage-manager` |
| ImportWindow | `bae-gpui-import-window` |
| LibraryBrowse | `bae-gpui-library-browse` |
| Playlists | `bae-gpui-playlists` |
| AlbumPage | `bae-gpui-album-page` |
| PlaybackPanes | `bae-gpui-playback-panes` |
| NowPlaying | `bae-gpui-now-playing` |
| SettingsWindow | `bae-gpui-settings-window` |
| WelcomeScreen | `bae-gpui-welcome-screen` |
| LibraryScreen | `bae-gpui-library-screen` |
| bae | `bae-gpui` |

The program and its libraries depend on product crates. The program's launch
integration test also uses Fixtures, which prepares libraries through the
bridge. Fixtures needs no started app. The other test crates use the product
and test crates their windows or cases exercise.

The app tests of the GPUI app are the test targets of `bae-gpui-app-host`, one
for each area, as a folder of `baeAppTests` is one module. An edit of one
area's tests compiles that area's target alone.

GPUI's hosted interaction tests open the app over a fake library and use the
app's services for that library. They fix the dispatcher seed, locale,
appearance, fonts, viewport and scale before counting. The harness sends
pointer, keyboard, wheel and resize input through GPUI's test window and
closes the test windows and their sessions at the end of each case.

One GPUI real-library smoke test starts bae on a computer with no library, with
an in-memory keyring, creates a library from the welcome under a typed name,
waits until the new library's reads have answered, and checks that the person's
button shows that name's initials. Another opens a fixture library of six
albums, made through the debug bridge with an in-memory keyring, clicks Play on
an album's page, and checks that the now playing bar names the album's track.
That test counts no work. Its library plays to no sound device, so the test runs
on a computer that has none.
The album grid has its own real-library smoke test. The test opens a library of
six albums that have no covers, with an in-memory keyring and motion off, waits
until no read is unanswered, and checks that no cover is loading and that the
grid shows the newest albums' titles. The test counts no work. Another test
opens the same library, rates an album four stars from its page, and checks
that the page shows the four stars. These four GPUI smoke tests are one test
target, `test_smoke` of `bae-gpui-grid-test-support`, which CI counts as smoke
tests.
The launch test starts the app in a child process on the Linux display
supplied by its runner. It selects X11 when the runner sets `DISPLAY` and
Wayland when the runner sets `WAYLAND_DISPLAY`. Each launch has a private
home, fixture and log. The app reports each step through a pipe as its window
paints it. Once the empty library shows, the runner verifies OS focus and, through
the display server, presses *Import*, presses / and types a search, and quits
with Ctrl+Q. The headless Wayland display has no pointer, so the runner sends the
*Import* section's key there. The runner checks that the process exits. A launch
failure prints that launch's log tail.

GPUI shots open an offscreen window at the preview's logical size. They load
the bundled Inter Variable faces and their ordered fallbacks, fix the locale and
appearance, and turn off motion before opening the window. The tagged test
selects component and screen scenes together. A component scene refreshes and
draws its window. A screen scene opens the app view and uses the hosted test's
settle wait. A scene of two windows draws the second one's content over the main
window, in one picture, and opens no second window. The fake core supplies the
library answers. For a loading scene, the fixture holds the named answer until
after capture. The wait requires the app to reach that call and finish the other
work before the capture proceeds. A picture that a scene's fake core never
answers stays loading, and the wait finishes around it.
The harness then refreshes the window and records visible elements from the
final paint. The renderer reads pixels from that same draw. The shot saves
the picture at 2× and reports, in logical window points, element positions
and the box of each stand-in the app drew. A stand-in is the box
that a component's preview draws in place of content that another component
draws. The harness attempts each selected scene. For a scene whose draw
or write fails or panics, the harness writes the reason into
`<name>@gpui.failed` beside the shots, and after the last scene the test fails
and names each failed scene.

The GPUI motion recorder uses the fake core with GPUI and its platform
interface. A scene declares its fixture, initial pose, expected refresh
slots and final condition. The recorder dispatches simulated inputs through
the window. The moving rectangle changes on 120 refresh callbacks. Desktop
drivers can use the recorder’s events to coordinate a native border drag or
an output move while the rectangle moves.

One launch of the recorder runs the named scenes in turn. Each scene has a
window and a frame capture of its own, and the recorder supplies the capture
to GPUI before it opens the window. The recorder reports delivery as
incomplete on backends that supply no display receipts.

The recorder writes a versioned trace, a summary and a manifest with file
digests. The trace relates the window’s requests, inputs, draws and
submission attempts by ID. The scorer reads the trace without a display
and compares the painted poses with the scene’s expected poses. It reports
draw, signal-to-return and display intervals by action and refresh rate,
including the first nine intervals, retries, skips, missed intervals and
dropped changes. A pass requires the 95th percentile of draw and response
times to fit in one fixed refresh, the expected delivery gaps to fit their
slots, and zero missed intervals or dropped changes. Missing feedback,
trace loss, a mode mismatch or an unfinished scene produces an incomplete
result. A submission return supplies CPU timing evidence. A display
receipt supplies delivery evidence.

| Mac or BaeKit test module | Crate |
|---|---|
| FakeCore | `bae-gpui-fake-core` |
| ShotsHarness | `bae-gpui-shots-harness` |
| Fixtures | `bae-gpui-fixtures` |
| WorkBudgetTable | `bae-gpui-work-budget-table` |
| baeWorkBudgets | `bae-gpui-work-budgets` |
| baeTestSupport | `bae-gpui-test-support` |
| baeAppTestSupport | `bae-gpui-app-test-support` |
| baeAppHost | `bae-gpui-app-host` |
| baeGridTestSupport | `bae-gpui-grid-test-support` |
| ShotStaging | `bae-gpui-shot-staging` |
| Components | `bae-gpui-component-shots` |
| baeShots | `bae-gpui-shots` |

### 11.10 Releases

GitHub builds each release of a bae app from the source that it shows. A person
starts the release of one platform by hand and chooses whether the run
publishes. The person may give the release's version, which the run takes when
it has the form 0.N and is above the platform's newest release. A run that does
not publish keeps the apps as its own files. A run that publishes makes a
release on GitHub with the apps and their checksums.

| App | A release has |
|---|---|
| Mac | a signed and notarized disk image for Apple silicon and one for Intel, for macOS 15 and later |
| iPhone | a build in TestFlight, and the same app without a signature, which a person can sign with their own Apple ID |
| Android | a signed APK for arm64, which phones have, and one for x86_64 |
| Windows | a signed installer and a portable zip of signed programs for x64, and the same for ARM64 |
| Linux | an AppImage for x86-64 and one for arm64, for systems with glibc 2.41 or later, such as Debian 13, and FUSE 3 |

A Windows or Linux release has a signed update feed for each edition and CPU,
through which the installed app on Windows and the AppImage on Linux update
themselves. The Windows installer installs the app for one account and adds it
to the Start menu. Uninstalling the app keeps the person's libraries. The person
replaces a portable Windows copy by hand. The AppImage has a desktop entry
through which a file manager can open a folder with bae.

Each release has both editions (§1.2), except the iPhone's, which has bae
alone. An app has the code of one CPU, so that nobody downloads another CPU's.
Each app ships without its symbols. A run that publishes sends bae's symbols
to the crash reporter, and baeium sends no crash reports.

Each released app has the licence text of each library it bundles (FFmpeg,
libvips, the libraries they link and the code compiled into them) and a list of
those libraries: in `Contents/Resources/licenses` on the Mac, in `licenses` in
the iPhone app and the Windows folder, in `usr/licenses` in the Linux AppImage,
and in `assets/licenses` in the APK. The iPhone app bundles FFmpeg and no
libvips.

The same folder has `third-party-notices.txt`, which lists the app's other
third-party code (its Rust crates, Swift packages, Android libraries and crash
reporter), fonts and glyphs, each with its name, its version where it has one,
its licence, source and licence text, and says which packages bae changed. The
Linux and Windows lists also have the programs that packaging adds, with the
code and fonts compiled into each: on Linux the updater and the AppImage
runtime, and on Windows Setup, the launcher and the updater. The folder also has `rust-standard-library.html`, the Rust project's
notices for its standard library. These files are in English in each language
of the app.

A release whose app lacks one of these files or one of the libraries' texts
fails, and bae's checks fail when a package of an app has no licence text.

Each app loads FFmpeg from shared libraries in the app, so that a person can
put their own build of FFmpeg in their place. The iPhone app has them as
frameworks, in its `Frameworks` folder.

bae publishes a Mac, iPhone, Android, Windows or Linux release once the
platform's tests pass. Each release has its build log attached, which shows what
GitHub built and which tests ran and passed. A published release also has the
source of the libraries that the LGPL covers, with the scripts that build them.
On Linux that includes libfuse, which the AppImage runtime contains.

### 11.11 GitHub's check of main

GitHub builds and tests bae's `main` after a push, and the README shows whether
the newest check passed. One check runs at a time. A push that lands during a
check waits for its end, and a later push takes the waiting one's place.

The check builds the Rust crates and the Mac, iPhone, Android, Linux and Windows
apps, and runs their lints and tests. The check also compares the names of the
Mac app's tests with the names of the GPUI app's tests, and
`desktop-test-cases.toml` lists each test that one of the two apps lacks.

GitHub does not always have a free Mac. The check asks for one again for up to
three hours, and then fails.

The Mac app's tests stop after 170 minutes and the check fails, so that newer
pushes do not wait long behind a Mac that no longer starts apps.

GitHub's Macs run macOS 27.0, where the Mac app's tests leave out two checks.
AppKit there keeps a closed window until the tests end, so no test checks that
its window went. SwiftUI there asks more layout questions than on the Macs that
the tests' budgets were set on, so no test compares its total of them (§11.6).

### 11.12 What a read and a save may cost

A read of one album, or of one screenful of a list, takes at most 15
milliseconds of SQLite's work on an Apple Silicon Mac, on a library of 100,000
albums. The cost of a read depends on what the read returns, and not on how much
else the library contains: the statement and the indexes keep SQLite from
reading the rest. bae keeps no copy of what a read returned.

These reads take longer as the library grows, because SQLite passes each row
that they ask about:

- how many rows a list has, and how many come before a place in it
- a jump to a place in a list, and the tracks or releases that a person
  selected in one
- a search, which reads each match of its text
- a list whose filter keeps few of its rows, when no index has those rows alone
- a place in the import list, which numbers the folders before it
- the albums that a Subsonic client asks for in a random order
- how much waits to be sent, which reads each change and each file that waits
- how far the downloads are, which reads each release in the batch
- how many folders a scan has found so far

Two reads that no screen shows read a whole list at once: a scan reads what bae
knows of each file in a watched folder, and the automation tools list each
folder to import.

Each statement of a save has the same limit, on the same library, when the
number of rows that it changes does not grow with the library. How much else the
library contains does not change what the save costs. A save that changes more
rows in a larger library takes longer there:

- when the device's language changes, bae writes a new sort key for each name
- when a person renames an artist, bae moves each of the artist's albums to its
  new place in the lists that sort by artist
- when a person plays the whole library, bae adds each track to the queue, and
  when they shuffle, reorder or clear that queue, bae changes a row for each
  track that moves or leaves
- as a library opens, bae forgets what it was doing to each folder when the
  library last closed

---
## Appendix A. Schema

The schema is one migration, which coven applies as migration 1: each
domain's part of it, in order, each part running after the parts creating the
tables its triggers fire on. A library opens only when its schema, every
table, view, index and trigger, SQL function and collation, is the one bae's
build compiled for the parts the library creates, and a library that differs
fails to open, naming each difference. A schema can declare only one SQL
function of a given name. Each declaration specifies how many arguments the
function takes. bae's build writes the fingerprint of each part and of each
test part. bae merges a schema's fingerprints once in a process, into the
`CompiledSchema` that it gives coven at each open, and coven compares the
library's whole schema with it once as the library opens. coven checks what the
schema's triggers on coven's own tables may do at the first open alone, since a
library that matches the same schema has the same triggers.
The fragments with no inputs of each crate whose parts the
migration lists are views of the schema, named `<crate>__<fragment>` in
lowercase, which the crate's view part creates after the crate's own parts; a
statement reads such a view in place of the fragment's SQL. The migration lists
no part of an interface's crate, so each of its fragments with no inputs is a
WITH entry of the statements that spread it. A statement reads each fragment
with inputs once for each distinct set of inputs, as a WITH entry that keeps the fragment's case in its
name, except a fragment that reads a row around its use, which stays in that
place. Every table is `STRICT` and has a primary key, so
coven reruns a read only for a write to a row it reads (§3.2); coven's own
tables are coven's to key. "Syncs" means coven
syncs its rows (Appendix B); every other table stays on the device.
A phone's library holds no import tables: they never sync (§6.1), and a phone
imports nothing (§1.1). A phone's library holds the local cache's
table, whose `image` rows stay empty there (§4.7).

A list is stored as rows, one per item, when its items have an identity of
their own, when a query filters, sorts, joins, counts or indexes them, or when
it syncs and is edited one item at a time: a release's labels, barcodes, media
and Discogs details are rows, and so are a failed verdict's lookup failures.
Any other list that is read whole is one JSON value in one column: a draft's
media and Discogs details, which never sync and which core changes one at a
time by loading the draft and saving it whole, and a queued save's preset.
coven merges a synced row cell by cell, so a synced JSON list is one cell, set
whole by its editor.

bae gives coven the collation `natural_order`, which coven registers on every
connection to a library: it orders text the way a person reads folder names
("Disc 2" before "Disc 10", case aside, then by bytes, so two different
strings never tie). It gives the same answer on every device, and it carries
a version, 1: a change to what it compares bumps the version, and coven
rebuilds the indexes that use it when the library next opens for writing.
bae gives coven the collation `descending` the same way, at version 1: byte
order run backwards, which a list's descending sort columns declare.

It also gives coven the function `bae_catalog_rank`, a catalog's place in the
order surfaces list catalogs (MusicBrainz, Discogs, then the rest by name),
which indexes order records by, and bae's other SQL functions; each is
deterministic, with a version that works the same way. Each part of the
schema declares the functions and the collations its SQL names.

### A.1 The library (bae-records)

All sync.

| Table | One row per |
|---|---|
| `people` | each person a release or work credits: name, the source the person picked the name from, folded name, sort name, MusicBrainz and Discogs ids |
| `person_names` | another name of an artist: one a credit prints for it, or an alias of a catalog record its data comes from, keyed by the artist and the folded name (§2.3), with an index by the folded name |
| `person_merges` | artist absorbed into another (§2.3); the view `merged_person_survivors` follows each chain to the artist it shows as |
| `labels` | record label: name, name key, MusicBrainz and Discogs ids (§2.3) |
| `label_merges` | label absorbed into another (§2.3); the view `merged_label_survivors` follows each chain to the label it shows as, for the triggers that fill `label_shown_as` |
| `person_images` | a picture kept for an artist, any number each (§2.3), with its own id: its artist, the coven file it references (`file`), with an index by it, its type, the address of the source picture a Keep or a download of the person's data copied (none for a picked file) and its place among the artist's pictures. Owned by the records domain, with the artist |
| `person_main_pictures` | the one kept picture an artist's page shows, keyed by the artist. Owned by the records domain |
| `person_descriptions` | what MusicBrainz says of an artist in its short fields: its disambiguation, type, country, and the dates its life span begins and ends, as MusicBrainz writes them, keyed by the artist. A row says at least one of them. Owned by the records domain |
| `person_texts` | an artist's bio in one language: the text and its source (Wikipedia, Discogs or MusicBrainz), and the source the language's links were picked from, keyed by the artist and the language tag. A row exists only while the artist keeps a bio or a link in that language. Owned by the records domain |
| `person_links` | an artist's links in one language, each a web address with its position. Owned by the records domain |
| `person_members` | a membership: a band and one of its members, both artists, with what the member plays there as a JSON list of instruments and the catalog that named it (MusicBrainz or Discogs), keyed by the band and the member (§2.3). Owned by the records domain |
| `person_data_downloaded` | a person whose data bae has downloaded from each source of their records, keyed by the person (§2.3, *A person's data*). Owned by the records domain |
| `albums` | album: title, year, compilation flag |
| `album_people` | album's credit, one per place in its list, from position 0: its artist, the other name it prints (none: the artist's own) and what follows it |
| `works` | MusicBrainz work |
| `work_people` | work's credited artist, in order, with the role it holds (a key of bae's list, or `stated` with the catalog's words) and its qualifiers, and the other name it prints (none: the artist's own) |
| `work_parts` | work inside a larger work, in order |
| `releases` | pressing: its album and place in the album's order (§2.1), name, year, country or region, status, packaging, source folder name (its text, escaped as a file's name is, §3.1; never empty), the Discogs page its values came from (§2.5), album loudness and peak |
| `release_labels` | a release's labels: each at its position in the list, the library label it names and the catalog number it gives the pressing, either or both (§2.1) |
| `release_barcodes` | a release's barcodes: each at its position in the list (§2.1) |
| `release_media` | a release's media: each carrier with its count, at its position in the list (§2.1) |
| `release_discogs_details` | a release's Discogs details: each at its position in the list, each detail once (§2.1) |
| `covers` | release's cover, keyed by the release: the picture it is made from, exactly one of: one of the release's image files (`source_file`), one of the release's embedded pictures (`embedded_picture`), or a coven file of its own holding a catalog image (`original_file`), which comes with the image's catalog and address (`original_catalog`, `original_url`), set exactly when it is; its browse copy and large copy, each a coven file it references (`browse_file`, `large_file`), with an index by each file; and the type of both copies |
| `release_embedded_pictures` | distinct picture embedded in the tags of a release's audio files, once per set of identical bytes (`hash`, the SHA-256 of the bytes, unique for the release), in its place in the picker's order (`position`, unique for the release), with what the first tag that holds it says it shows (`picture_type`: front, back, booklet, medium or other): its original, a coven file (`original_file`) and its content type, and its preview, a coven file (`preview_file`, the original's own file when the original already fits) and its content type, with an index by each file; deleting the release deletes it |
| `release_embedded_picture_files` | audio file of the release whose tags hold an embedded picture, keyed by the picture and the release file, with an index by the file; deleting either deletes it |
| `release_file_previews` | preview of an image file of a release, keyed by the release file: the coven file it references (`file`), with an index by it, and its type; deleting the file deletes it |
| `release_files` | file of a release: name (its path in the release, each byte of it that isn't UTF-8 escaped, §3.1; none of its `/`-separated names empty), type, the role the scan gave it (audio, and only audio, stating audio facts) and, for a document and only a document, its kind, the audio facts the scan read, and the coven file it references (`file`, required), whose record holds its size and where it is, with an index by it; with an index of each release's files in `natural_order` of their names, id breaking a tie, the order every list of a release's files shows, read from the index; and by content type, name and id breaking a tie, another order a release's file table sorts by, read from its index forward or backward. Its order by size sorts the release's files by their coven files' sizes |
| `release_person_roles` | credit on a release, with the role it holds (a key of bae's list, `instrument` with an instrument's id, `voice` with a voice's id, `performer` with the catalog's words for its part, or `stated` with the catalog's words) and its qualifiers, and the other name it prints (none: the artist's own) |
| `release_records` | catalog record of a release: pressing or album, key, album key; bae builds its URL from these as it reads the record, from a key it checked before it stored it (§2.5) |
| `release_mediums` | a release's medium: its position, carrier and number of sides (§2.2) |
| `tracks` | track: title, place (its medium, side and number, all required), length (required: the import measures every track's audio), the length its source lists (none where the source lists none), playing order |
| `track_people` | track's own credit, one per place in its list, from position 0, as an album's |
| `track_person_roles` | credit on a track, with its role, qualifiers and printed name as a release's |
| `track_works` | work a track performs, in order |
| `audio_formats` | track's format, pregap, loudness and peak |
| `audio_format_segments` | span of a file a track reads: pregap or main, samples and bytes; one main and at most one pregap per format, each kept to one by a unique index. An index by file finds its segments for reads and deletion |
| `carved_tracks` | track a CUE sheet carves out of an image, keyed by the track: the sheet, one of the release's files, and the text of the sheet's `FILE` line the track's INDEX 01 is under; deleting the track or the sheet's file deletes it. A sheet is the disc its first track sits on, which the table does not store. An index by sheet and `FILE` line finds a line's tracks |
| `audio_segment_scrub_points` | frames a seek inside a segment can start its decode at, one row per segment that has any, keyed by the segment: each frame's first sample, its byte, and the first sample a decode from it plays exactly, packed in sample order in one blob; for a FLAC whose seektable is missing or sparser than the points' 10-second spacing, and for every MP3 (§3.7) |

Beside them, device-local tables:

| Table | One row per |
|---|---|
| `person_shown_as` | artist, keyed by the artist: the artist it shows as (§2.3) |
| `label_shown_as` | label, keyed by the label: the label it shows as (§2.3) |
| `person_download_queue` | a person whose data this device is still to download, keyed by the person, with when they were queued, which with the id orders the queue through an index, when bae is to ask about them again, and whether MusicBrainz keeps them waiting (§2.3, *A person's data*). Owned by the records domain |
| `person_download_batch` | person bae has had to download data for since none was left, keyed by the person, which the Activity panel's Downloading metadata line counts (§6.4). Owned by the records domain |
| `person_download_parts` | a part of a queued person's data that a download on this device gave them, keyed by the person, the part (picture, bio, links or name) and the part's language or folded name (§2.3, *A person's data*). Owned by the records domain |
| `release_storage` | release, keyed by the release: its files' count and size, whether they are uploaded, how many of them this device keeps pinned and whole, how many wait in this device's upload queue and the place of the first, the name of the file whose original failed a move of it, with the text of the error behind that failure when coven kept it, and the name of the file whose missing original a move of it waits for, each from the move's pending record, and the other device that the album and release views name as holding its audio (§4.2) |
| `name_sort` | one row: the language this device orders names in (`und`, the root order, until the app sets one) and the version of the collation data every stored name key was written with (§2.1) |

What the library lists, bae-views' part, kept by its triggers:

| Table | One row per |
|---|---|
| `composer_work` | work and artist shown credited on it |
| `composer_release` | release and artist shown credited on a work one of its tracks performs |
| `composer_unlinked_credit` | catalog role credit none of its artist's works links (§2.4), keyed by the credit: the artist it shows as and its release |
| `composer_listing` | artist the composer list shows (§2.4): its name, the name's sort key and its counts of works, releases and unlinked credits. Each way of each of the list's sorts is a column that sorts ascending and is never NULL, stored or generated from those, the descending name in the `descending` collation. One count and then the other, each its own way, is a generated column too, which has both counts in one number. An index leads with the name each way, and one with each count each way, alone or followed by the other, and then the name each way. A window of the list is a statement for its order, which reads from a row's key in that order's index, and a window from the list's top is another, which reads from that index's first row. So a window reads its own rows however many composers have the same counts |
| `composer_detail_row` | row of a composer's page (§2.4): a credited work under a work it is part of, a work heading a group, or an unlinked credit under its release, with what the page sorts it by, the sort key of the heading work's title or the release's album title, album and place, and a work's title sort key, a column that is never NULL for each of those that can be, so a window starts at a row by one comparison of row values, a window from the page's top reads from its first row with a statement of its own, and an index of the page's order |
| `album_listing` | album the grid shows (§2.1), keyed by the album: its title's sort key, year and date added, and its credits' sort names' sort key and ids in credit order. Each way of each of the grid's sorts is a column that sorts ascending and is never NULL, stored or generated from those, a descending text one in the `descending` collation, with an index that leads with it. A window of the grid is a statement for the sort the grid sorts by first, which reads from a row's key in that sort's index, and a window from the grid's top is another, which reads from that index's first row; the sorts after the first are the statement's parameters, which sort only the rows tying on the first; library search (§2.3) reads the albums it finds in title order from the title index and stops at its limit. A window from a row's key also counts the rows before the key, in a second statement of the same live query. So a write to the table a window sorts, `album_listing` or, grouped by artist, `album_person_link`, reruns a full window only when the written row's value in the column the window sorts by first, before the write or after it, sorts at or before the last row's (coven's spec). Grouped by artist, a window asked about the open album's card also reads that album's `album_person_link` rows in every artist's group, to find which of them is the card, so a write to one of those rows reruns the window wherever the row sorts. The count of the rows before a key and the read of the key at a position take no range from any window |
| `album_person_link` | album the grid shows and artist its credits show: the artist's sort key from its `artist_listing` row, and the album's title key, year and date added from its `album_listing` row, with generated columns for each way of each sort as `album_listing` has them, one of them the artist's sort key and id as one text, so the grid grouped by artist orders by this table's columns alone. An index leads with each way of the artists, and one holds an artist's page's order: year, an unknown year after every year, then title, then id |
| `artist_listing` | artist the artist list shows (§2.1): its name, the sort keys of its name and of its sort name (else name) and how many shown albums credit it, with an index for the sections of the grid grouped by artist. Each way of each of the artist list's sorts is a column that sorts ascending and is never NULL, stored or generated from those, the descending name in the `descending` collation. An index leads with the name each way, and one with the count each way and then the name each way. A window of the list is a statement for its order, which reads from a row's key in that order's index, and a window from the list's top is another, which reads from that index's first row. So a window reads its own rows however many artists have one count. When the list sorts by name first, the count is the statement's parameter, which sorts only the artists of one name |
| `release_listing` | release, keyed by the release: what the Storage manager (§4.2) sorts and filters it by — its album's title key and credit key, its media, when it was added, the year it shows (its own, else its album's), and from its `release_storage` row its files' count and size, whether they are uploaded and how many are pinned and queued — whether the download queue holds it waiting or downloading, and whether it holds it failed; whether a move of it failed; and where it sorts by storage, worked out from those: a failed download or move, uploading, pinning (a download in the queue), local, pinned, in storage only. Each way of each of the list's sorts is a column that sorts ascending and is never NULL, stored or generated from those, a descending text one in the `descending` collation, with an index that leads with it, alone and under the uploaded filter. A window of the list is a statement for its sort and filter, which reads from a row's key in that sort's index, and a window from the list's top is another, which reads from that index's first row; a searched list's window is a statement for its sort that sorts the releases the search finds and reads from a row's key, or from the first of them for a window from the top. A window from a row's key also counts the rows before the key, in a second statement of the same live query, so a write to `release_listing` reruns a full window, searched or not, only when the written row's value in the column the window sorts by first, before the write or after it, sorts at or before the last row's (coven's spec). The phones' Releases page (§4.2) reads these rows sorted by the album title's key, then when the release was added, then id: its windows from the title index, and those filtered by whether the row's files are all pinned here from an index that leads with that. The Subsonic server (§8.1) lists releases by title from the title index, and has an index for the latest added first and one for each way of the year, each going on with when the release was added and its id |
| `storage_totals` | value of a release's `release_storage` uploaded flag (local, uploaded), keyed by it: how many releases hold it and their files' total size, which the Storage manager (§4.2) reads as its count and total size under the Local and Uploaded filters, and adds up under All, when no search narrows the list |
| `upload_batch` | release with files queued to upload since none had any, which the Activity panel's Uploading line counts (§6.4) |
| `album_search`, `track_search`, `work_search`, `artist_search`, `artist_other_name_search` | album title, track title, work title, artist name and sort name, or other name, lowercased, in an FTS5 trigram index library search (§2.3) matches against, beside the searched row's key |
| `album_search_entry`, `track_search_entry`, `work_search_entry`, `artist_search_entry`, `artist_other_name_search_entry` | searched row, keyed by its own key: the integer its search row is found by; a track's and a work's entry also holds its title's sort key, which bae writes with the title and again when the device's language changes, and an index in title order that library search reads its first tracks and works from, stopping at its limit |

Local triggers write every table of bae-views' part in the same write as the
library rows they come from, so they always match those rows. A release's
storage row follows coven's records of its files, the pins `coven_pins` lists
as kept and coven's upload queue the same way, in the transaction that changes
one of them, whether bae's own write or coven's as a file is pinned, downloads,
uploads or is unpinned, and its listing row copies what it sorts by in that
write. Coven applies a write's rows parents first, so a row is never there before a
row it references and no trigger waits for one. An
album's listing row is written only when one of its values changes, and its
releases' rows only when its title or credits do, so a release added to an
album, even a box set of thousands, rewrites no other release's row.

Whether a release is local or uploaded is not a column: it is whether every
one of its files references a coven file that coven records as stored.

### A.2 Members (bae-members)

All sync (§5), except `admin_operations`.

| Table | One row per |
|---|---|
| `profiles` | profile, keyed by its member's `MemberId`: name, private circle, history setting (private or household), and the coven file of their avatar (`avatar_id`), with an index by it |
| `ratings` | rating by a person of an album or of a track, one to five stars, with an index by album and one by track; deleting the album or the track deletes it |
| `rating_systems` | the library's one row: the rating system for albums and for tracks, each Stars, Heart or None; admin-only |
| `library_languages` | one row per library language: `code`, a canonical language tag, and `position`, its place in the admin's order; the library always has at least one; admin-only |
| `history` | play: person, track, when it started, the day it was played on, how much was played, audience, with an index by track; deleting the track deletes it |
| `playlists` | playlist: whose it is, its name and its audience |
| `playlist_entries` | place in a playlist, keyed by the playlist and a position id: the track there and its position key, with an index by track; deleting the track deletes it |
| `admin_operations` | admin change this device asked for, while coven lists its operation: keyed by that operation, the library's new name, the person and their new role, the person removed, the device removed, or the person an approval lets in with the name their invite gave them (§5.6) |

### A.3 Playback

Never synced (§6.4). `playback_now`, `playback_failure` and `playback_timeline`
are host tables: coven keeps their rows in this process's memory, no migration
makes them, and no trigger follows them.

| Table | Holds |
|---|---|
| `playback_queue` | the one row of this device's queue: repeat, what's playing from (its kind, and the release when it plays one), which play put its tracks there (named by the entry number of that play's first row), whether shuffle is on, which of its rows is playing (its place in each of the two orders), the number the next entry of either part gets, never given twice |
| `playback_manual` | Up next entry, in order: the track it plays |
| `playback_context` | entry of what's playing from: its track, its place in the list's own order and its place in the shuffled order |
| `playback_state` | the one row of what this device was playing (§7.8) |
| `playback_now` | the one row of what this device's playback is doing: track and phase, whether a load waits on storage, pause prompt, volume, mute, receiver and its kind, and preview (§9.4) |
| `playback_failure` | why this device's playback last failed, while it stands, at most one row: the reason, with the AirPlay receiver that no longer accepts this device (§9.4) |
| `playback_level` | the one row of the volume and mute this device's playback resumes at (§9.4) |
| `playback_timeline` | the one row of where this device's playback is, for every surface that shows it: the playing track's line and the preview's, each a position, the moment it was true, whether it moves on from there and how many of the seek bar's seeks playback has taken (§9.4) |
| `cast_receiver` | receiver the Play on picker lists, as discovery last found it: its id, name, kind (Cast, UPnP or AirPlay) and whether it takes a volume |

### A.4 Watched folders and scans

| Table | Holds |
|---|---|
| `watched_import_folders` | watched folders, in order, no two overlapping: the write that watches a folder refuses one that holds or lies in a watched folder (§3.1) |
| `release_grouping`, `release_grouping_member` | folders read as one release, or kept apart, and by whom (§3.1) |
| `skipped_import_candidates` | candidates the person dismissed |
| `folder_discovery` | when each folder was first seen, and its date |
| `folder_scan_generation_sequence`, `folder_scan_roots`, `folder_scan_directory` | each watched folder's last scan, with how it ended once it stored that, and the directories it saw; whether a pass is reading the folder is in `folder_scan_held` (§3.1). The schema seeds the one row of `folder_scan_generation_sequence`, which numbers the scans, and a scan fails when that row is missing |
| `folder_scan_held` | what bae holds of each folder's scan that no scan stores (a pass reading it, or a failure its scan could not store); it lasts only as long as the process, so the library empties it as it opens (§3.1) |
| `scan_candidate`, `scan_candidate_file`, `scan_candidate_part` | the candidates a scan found, their files and their folders, and for each the image the folder's cover rules pick when bae reads no tags (its blank cover, which the scan writes with its files) and, for a broken one, why bae can't import it (which the scan also writes with its files), with an index on each watched folder's candidates by the folder each reads its files from; each file by its name in the release and its path, a BLOB of coven's bytes for it |
| `scan_candidate_tag_snapshot`, `scan_candidate_file_tag` | the tags read from a candidate's audio that place, name and seed it (no ISRCs, labels, copyright lines or store markers, §3.3), or for a file whose tags don't parse, why |
| `scan_candidate_embedded_picture`, `scan_candidate_file_picture` | each distinct picture the tags of a candidate's audio embed, by the SHA-256 of its bytes, with its content type, its bytes and its place in the order each first appears; and each picture of each audio file's tag, at its place in the tag, with the type that tag gives it |
| `import_picture_copy`, `import_embedded_picture_copy` | the copies of a candidate's pictures that this device made, one for each version of an image file (or each hash of an embedded picture) and each step, deleted with the candidate: when a scan stops finding it, when it is imported and when it is set aside; never synced |
| `scan_skipped_file`, `scan_skipped_tags` | a broken folder's files as the scan read them, and what its tags call it; two of its files can show one name, so each is unique by its path |
| `scan_sidecar`, `scan_sidecar_file` | files under a folder no release owns, each unique by its path, and the folders a download is running into, whose files are not stored |
| `scan_cue_sheet`, `scan_cue_track`, `scan_cue_index`, `scan_sheet_audio_file` | parsed CUE sheets and the audio each `FILE` line resolved to |
| `scan_candidate_unit`, `scan_candidate_sheet_offer` | each candidate's audio units in play order with each unit's length and preview range and the audio file its pregap is in, and each CUE `FILE` line's offered audio, written with its files |

Every folder path and candidate key in these tables, and in A.5 and A.7, is a
BLOB: a path as coven's bytes for it, a folder below a watched folder as its
names' bytes joined by `/` (empty for the watched folder), a candidate key as
its folder's path bytes or `grouping:` and an id.

### A.5 Import candidates

Keyed by the candidate's content hash.

| Table | Holds |
|---|---|
| `import_candidate_state`, `import_candidate_folder` | the candidate, its revisions, and where it was found, with an index on the candidates a file decision was made for, and one on the folders they were found in |
| `import_candidate_edit`, `import_candidate_edit_label`, `import_candidate_edit_barcode`, `import_candidate_album_person_assignment`, `import_candidate_track`, `import_candidate_track_person_assignment` | the draft's editable fields, its label and barcode rows, each with its id, as typed (a label row with the catalog ids its applied release gave it), each track's place and listed length (§3.6). Each draft row also holds whether the draft is blank and whether it would import. Every state of a folder this device did not import holds a draft row: the scan writes the blank one, and the write that deletes this device's release of the folder writes it again, from the folder's stored audio units; an imported one holds no draft, which the import deleted with its source, cover and link (§3.7) |
| `import_candidate_medium` | the draft's mediums |
| `import_candidate_track_role`, `import_candidate_release_role`, `import_candidate_work`, `import_candidate_work_credit`, `import_candidate_work_part`, `import_candidate_track_work` | the draft's roles and works, as values, each credit with its role, qualifiers and the name its catalog printed |
| `import_candidate_sheet_place`, `import_candidate_sheet_reference` | the person's CUE decisions |
| `import_candidate_cover`, `import_candidate_cover_copy` | the chosen cover, a catalog's with the bytes it served on the same row, so a catalog's cover is never stored without them and no other cover holds any; a cover that names a file or an embedded picture its scan did not store is a damaged row; an embedded picture's row names it by its hash, never its bytes |
| `import_candidate_album_pick` | the library album the person picked for it to join |
| `import_candidate_draft_provenance` | where the draft was read from |
| `import_candidate_release_link`, `import_candidate_release_link_partner`, `import_candidate_release_link_album` | the pressing or album the candidate is linked to |
| `import_candidate_claimed_record`, `import_candidate_offered_cover` | what the link claims (§3.5, §3.7): the records its claimed releases describe it by, merged, or a linked album's albums; and the covers a linked pressing offers the picker, in order. They follow each later store of a claimed release or change to the albums kept for its album, and go with the link |
| `import_candidate_pane_failure` | the pane's last command, when it failed, and why |
| `import_candidate_failure` | why the last import failed: the failure's category and its causes |

This device keeps its own cover fetches for each candidate.

| Table | Holds |
|---|---|
| `candidate_cover_fetch` | the candidate a picker fetched covers for, the link it fetched them for, and whether it was linked then; deleting the candidate's state deletes its rows |
| `candidate_cover_entry` | the covers a fetch found for a candidate, in the order offered, each as a stored cover with its catalog beside it, for the picker's section of that catalog |

Beside them, keyed by the candidate's key as the import list names it:

| Table | Holds |
|---|---|
| `import_candidate_standing` | where a candidate something is running for stands, and the only place that is held: its identification queued, running, writing its answer (drafting the pressing it picked unattended first, and whether Import was asked of that answer) or failed to write it or to start (what a run starts from, or whether an answer is stored already, could not be read), for the files it names; its import at the step it has reached: queued for the worker, validating its source files, looking up the people it creates, reading files, measuring loudness, or finalizing (writing its release). A change that cannot be written fails what asked for it. A candidate's identification ends in the write that removes the candidate, reads it with other files or combines it into another release, so a folder removed and found again starts with none, and in the write of a person's decision about it — a pick, its files' tags, a cleared draft, a linked album, a skip — or of an import's claim, so no read sees the decision beside the identification it answers. A second import of a candidate is refused while one stands. A panic while bae works out a candidate's state ends the app, after reporting it as a bug, since what the list shows could no longer be trusted. A stored verdict ends the run it answers in its own transaction, a release ends its import in its own, and a failed import's failure ends it in the failure's. What each run published is `import_identify_run`'s. No row outlives the process: the table is emptied as the library opens. An index has the rows that name files, by those files |
| `import_catalog_apply_step` | the network read each running apply of a catalog release (an import pick's or the release editor's) waits on: reading a release from its catalog or fetching the cover from the catalog that offers it, with that catalog, or, while MusicBrainz turns everyone away and keeps one of a release read's calls waiting, that MusicBrainz is busy (`musicbrainz_busy`). A row exists only while its read runs, and a write of the row that fails fails the apply with its error. No apply outlives the process, so the table is emptied as the library opens |
| `import_album_link_wait` | each candidate with a *Not sure* that MusicBrainz keeps waiting as it reads the releases of the candidate's pressings. Each *Not sure* that starts or stops waiting, or ends, writes whether any of the candidate's waits, and a write of the row that fails fails that *Not sure* with its error. No *Not sure* outlives the process, so the table is emptied as the library opens |
| `import_identification_batch` | the identifications counted as one batch for the count the list's chrome draws: each candidate admitted since the batch opened, and whether its identification has ended. Each change to an identification moves it in that change's own write; the batch's rows go once every one has ended, and the table is emptied as the library opens |
| `import_identification_count` | one row while `import_identification_batch` holds any: how many candidates that table holds and how many of them have ended. The count the list's chrome draws reads this row, so it reads one row however many folders the batch holds. Triggers on `import_identification_batch` keep the row in the write that changes a batch row |
| `import_identify_run` | each identify run in flight and the key it identifies. How the run stands is stored in the shape of the verdict it may end on (A.6), owned by the run instead of by a candidate's files: a verdict row, `running` while its lookups are out, with the ledger as it stands (clues still being read or scanned, cells queued or looking up, a title search waiting) and the releases its answers so far combine to as match rows, then the answer it reached while that is written; beside them the signals it last read, scans still going included, and how its rows stand against the text of those signals. A folder candidate's run has its rows only while its standing names the run, so no candidate shows a run its standing does not name, or a standing whose run published nothing. A library release's re-identify run, which has no standing, keeps its rows until it ends or the release's sheet closes. The pane and the release editor's search show the queue's wait or the run's state while identification does something for the key (for a re-identify session, its latest run in flight, else its latest answer), else the state of the candidate's stored verdict, else Idle, and show a verdict the same way in both. Every row a run owns goes with its row here, and the table is emptied as the library opens |
| `import_identify_run_musicbrainz_wait` | the identify runs that MusicBrainz keeps waiting by turning everyone away (§3.5). A run has its row only while one of its lookups waits, and the write that stores the run's answer deletes it |
| `import_candidate_search`, `import_candidate_search_source`, `import_candidate_search_pick`, `import_candidate_search_pick_album` | a person's typed search for a candidate (§3.5): the query as columns by mode (artist and album, catalog number, or barcode), and each catalog's part of it in the catalogs' order: not asked (switched off, or needing a credential the library lacks), searching, answered with the releases it returned (match rows the search owns, A.6), or failed (the catalog's failure with its HTTP status, or the error chain of bae breaking). A searching MusicBrainz part also says while MusicBrainz keeps it waiting by turning everyone away (§3.5), which the write of its answer and switching MusicBrainz off end. Each answer, pick and switch lays the whole list of the search's releases out again in its own write, and stores each release's pressing row, its card and its place among its row's records, the text of each card and what each row lists (A.6), and that write also stores what the grouping rules decide for each card: its place among the cards (the card with the best row first), its sections (one for each album where it holds two albums of one catalog), the place of each row in its section (by the year its lead record states), its cover and the catalogs it names. The search stands searching while a part is, else failed when a part failed, else no matches when a part answered and no part returned a release, else found. bae writes each catalog's answer in a write of its own, and only to a part still searching, of the search bae asked it for: a new search for the key replaces the row on a run number never used again and cancels the replaced search's lookups, so bae writes nothing for an answer to the replaced search, a second answer, or one for a part switched off. Retry puts only the failed parts back to searching, on the same run. Switching a catalog off closes its part of every search and deletes what it returned. A pick of a MusicBrainz release on the list stores what its documents state its album is on the other catalog, and the write lays the list out with every pick together: each MusicBrainz row holds the album bae works out for its group from every pick and the list; a release the list does not hold, a partner the pick claims included, is none of the search's. A folder candidate's search is of the files it names and goes in the scan write that leaves the candidate with other files or none; a library release's names none. Every row a search owns goes with its row, and the table is emptied as the library opens |

Beside the drafts, keyed by a credit's folded name and catalog ids:

| Table | Holds |
|---|---|
| `import_credit_resolution`, `import_credit_resolution_person` | for each distinct artist credit a draft holds, the library artist the rules of §2.3 name for it: none when importing would make a new artist, else one, with the ids and sort name the rules give it. The write that adds or changes a credit, or changes an artist the rules can name for it, stores the answer in the same transaction, whether this device made the write or applied another device's, and the write that removes the last credit holding a key deletes its answer |
| `import_credit_resolution_due` | the credits whose answers a transaction's writes may have changed. bae answers each one and empties the table before the transaction commits. If bae cannot store an answer, the transaction rolls back. coven runs the function only in a transaction where a statement or a trigger it fires may write the table, so a write that changes no credit, such as a playback save, runs none of the import's before-commit work |

Beside them, keyed by the release an import made:

| Table | One row per |
|---|---|
| `local_release_origin` | release this device imported, keyed by the release: the hash of the folder's files it read (§2.7), unique, so one hash is one release here. Importing writes it in the release's own transaction; deleting the release deletes it |
| `release_sheet_places` | the side or disc the person said a release's CUE sheet is on, or that the release ignores it, keyed by the sheet's `release_files` row; only a sheet the person decided has a row. Importing writes its rows. When a person changes a sheet's side or sets it to *Ignored*, Save in the release's editor (§3.8) writes that choice. Identifying the release again reads these rows and `release_sheet_bindings`. Deleting the sheet deletes its row. The table syncs (Appendix B) |
| `release_sheet_bindings` | the audio the person bound a `FILE` line of a release's CUE sheet to in the import pane or the release's editor, or cleared (no audio), keyed by the sheet's `release_files` row and the `FILE` line's text; only a line the person decided has a row. Importing writes the rows in the release's own transaction, from the candidate's stored decisions (naming each file by its path in the release; a line bound to audio the import leaves out gets no row); a save in the release's editor (§3.8) rewrites the row of a `FILE` line it binds to another audio file, in the save's own transaction; identifying the release again reads them. Deleting either file deletes the row. The table syncs (Appendix B) |

### A.6 Identification

| Table | Holds |
|---|---|
| `import_candidate_signals`, `import_candidate_signal_value`, `import_candidate_text_line` | the clues read off a candidate (§3.3), or those a run in flight last read (A.5). One index of `import_candidate_signals` leads with the files and goes on with the run, and one has the rows of a run in flight, by their run, each once |
| `import_candidate_lookup_choices`, `import_candidate_chosen_catalog`, `import_candidate_discounted_catalog`, `import_candidate_excluded_barcode` | what the person let the lookups use |
| `import_candidate_verdict` | what a run concluded: found, not found, manual only, failed or error; how each clue stood in the run it laid out; a medium conflict. Owned by a candidate's files, or by a run in flight (A.5), whose row may be `running`; this table names its owner; its matches, its failures and its ledger rows name the verdict. For a found verdict, the write that stores it also stores what it decides (§3.5): the release it picks, or why it picks none (the folder's files rule out the medium of every release found, it found nothing that fits, it found several pressings, it could not read a record in full, or bae cannot check the tracklist). One index leads with the files and goes on with the run, and one has the rows of a run in flight, by their run, each once |
| `import_candidate_verdict_failure` | the lookups a failed verdict's run could not get answered, in the order it sent them: the clue or fetch (a Disc ID, a barcode, a catalog number, the title search, the ISRCs, an offered row's pressing, the picked release's cover), the catalog that failed it, and how it failed. The pane says in lines of their own the ones no failed cell of the verdict's ledger shows: every one where the pane offers no releases; under offered releases, the failed fetches of the picked release, and each other lookup once as a line saying the list is missing its results, without repeats |
| `import_candidate_match` and its `_label`, `_barcode`, `_cover_copy`, `_link`, `_album_link`, `_medium` tables | every release a run returned, once: the ones it offers, the ones set aside, and the ones a lookup found that neither lists, with the pressing row of a listed one; each label with the catalog ids the lookup gave it; a Discogs cover with the page of the release or master whose document lists it. A typed search's releases are rows too, owned by the search and each under the catalog part that returned it, held only while that part stands answered (A.5). A search's release states its pressing row, its card (the list place of the card's first release), its place among its row's records, the section of the card its row shows in and the row's place in that section; a ledger cell's release states the same for the cell's own list. A release a verdict or run lists also states which of its fields the folder's text agrees with (Disc ID, barcode, catalog number, label, year, country, album title, album artist), and states its card and place the same way. A match's album's first year is not kept: it is read from the stored catalog release the match names (A.8), as that release is stored now |
| `import_candidate_lookup_value`, `import_candidate_lookup`, `import_candidate_lookup_release` | the run's rows (each Disc ID, barcode and catalog number, the ISRCs, the title search), each row's lookups by catalog with what each answered, and the releases each found, as the match rows holding them; a release a Disc ID's lookup found is what its Disc ID agreement is read from |
| `import_candidate_card_list`, `import_candidate_card`, `import_candidate_card_text`, `import_candidate_row_statement` | what the card rules decided for a list of releases: the list itself, as its owner's own list or the list of one cell of its owner's ledger; each card's place among the list's cards, the id that names it, the release whose cover it shows, the years its releases state, the catalogs it names and, for a card that holds two albums of one catalog, each section's album; the titles, artists and labels each card names; and what each row lists where its records state a fact (years, label lines with their catalog numbers, barcodes, areas, media), each value once with the catalogs that state it where the records differ. A typed search's list and each ledger cell's list have them |
| `import_candidate_lookup_provider`, `import_candidate_lookup_isrc`, `import_candidate_lookup_offered_catalog` | the catalogs the run asked, the ISRCs it looked up, and the catalog numbers it offered to pick |

### A.7 The import list

| Table | Holds |
|---|---|
| `import_list_placement` | where each row of the import list sits (§3.2): one row per release the queue lists and one per header of a group on Found, with its tab, its state on Found and why it needs the person (how many pressings, what the folder's files say, how bae broke), the group listing it, the row it sorts under (its group's header on Found, otherwise itself), the date and path it sorts by, on Imported the place in the upload queue of the first of its release's files waiting there, the text it shows (an imported release's library album title and credits) and that text case folded for the search, and what its commands are decided from: whether it can be acted on, whether its last import failed, whether its draft would import, what its lookup came to, whether a grouping reads it; for a header, whether its folder is offered to be read as one release. Triggers write it in the same write that changes any table it comes from, so it never lags behind them. A window is a statement that joins each row sorted under, a header or a row in no group, to the rows sorting under it, and orders them by the first one's sort values and then each row's own, the header first. So only a header holds its group's date, its newest member's, and a change to it writes no member's row. A window from a key starts at the key's row, and a window from the list's top has a statement of its own that reads from the order's first row. Each order has two indexes, one for each side of the join, so SQLite reads a window in its order without sorting it |
| `import_list_count` | how many rows of the placement each tab holds of each item (a release, a folder that failed validation, a group's header) and, on Found, how many releases each entry of the filter holds: what the tab bar, the filter and the list's count read (§3.2). Triggers on the placement change them in the write that places, moves or removes a row |
| `import_list_group_count` | how many of each Found group's members each entry of the filter holds: what a group's header reads to count its members while no search narrows the list, and what the list's count reads for the members of the groups it folds shut and, under an entry, for the groups holding the entry's releases (§3.2). Triggers on the placement change them in the write that places, moves or removes a member |
| `import_list_search` | each release's shown title and artists, case folded as the search folds what is typed, in an FTS5 trigram index under its placement row's number, kept by triggers on the placement in the write that moves a row (§3.2) |

### A.8 Catalog releases

Device-local: any device can fetch a release. A release is stored in the
write that writes the first row naming it (a match, a draft's provenance, a
link or a linked pressing's partner), and triggers on those four tables delete
it in the write that drops the last; a later write's copy replaces every row
under it only where it is the fuller of the two readings (§3.4). The
provenance, link and partner rows name it by a key checked as the write
commits, so the release and the row naming it land in either order.

| Table | Holds |
|---|---|
| `source_release` | one catalog release a row names, as fetched, and every fact an import reads from it but two it reads derived (§3.4): its album's year and its media counts, with an index by the album its catalog files it under |
| `source_release_label`, `source_release_barcode` | its labels, each with its catalog number and the label's catalog ids, and its barcodes, in order |
| `source_release_album_artist`, `source_release_role`, `source_release_entry_credit`, `source_release_entry_role` | its credits, each with its role, qualifiers and the name its catalog printed |
| `source_release_medium`, `source_release_medium_disc`, `source_release_entry`, `source_release_format` | its mediums, each with its carrier where stated and the Disc IDs registered against it, their tracklists, and its format entries |
| `source_release_work`, `source_release_work_credit` | its MusicBrainz works, each credit with its role and the name MusicBrainz printed |
| `source_release_link`, `source_release_album_link`, `source_release_record`, `release_group_album_link` | what it says it is on other catalogs. The generated column `own_album_key` of `source_release_record` is the album that the row names there, and an index by it finds the releases of an album |
| `source_release_cover`, `source_release_cover_copy`, `source_release_archive_group` | the images it offers a picker, a Discogs image with the page of the release or master whose document lists it |
| `source_release_unfetched` | linked documents the fetch didn't get, and why: the source failed, its catalog was not asked (switched off, or Discogs had no key), or a run's read stopped short of it (the release's own page, where the run read it from a Disc ID answer). When a catalog answers 404 for a linked page, bae stores no row for that page |
| `release_cover_fetch` | the library release a gallery fetched covers for, whether it names a catalog release, and the number of its latest opening (the greatest is the release opened last), for at most the 100 releases opened last: a fetch that stores a list deletes the rows of the others, and their entries; deleting a release deletes its rows |
| `release_cover_entry` | the covers a fetch found for a release, in the order offered, each as a stored cover with its catalog beside it, for the gallery's group of that catalog; deleting the release's fetch row deletes them |

### A.9 Transfer queues

| Table | Holds |
|---|---|
| `release_queues` | whether the pin queue and the export and save queue are paused |
| `download_queue` | release queued to pin or to move to this device, in the order queued: pin or move to this device, with a move-to-this-device's folder, a BLOB of coven's bytes for its path, and the release's file count and total size when it was queued; and queued, downloading, or failed with its category and causes, with an index by kind of the entries that wait or download (§4.3, §4.4) |
| `download_batch` | release and kind the download queue has held since that kind last had none waiting or downloading, keyed by the kind and the release, which the Activity panel's Pinning and Moving to This Mac lines count (§6.4) |
| `output_queue` | release queued to export or save, in the order queued: its folder, a BLOB of coven's bytes for its path, export or save with its format and save settings captured whole, the release's file count and total size when it was queued, and queued, writing, or failed with its category and causes (§4.6) |

The download queue keeps its entries and its pause across restarts; the export
queue opens empty and running.

### A.10 Settings

| Table | Holds |
|---|---|
| `preferences` | the one row of this device's settings for the library (Appendix C) |
| `save_preset` | save format, in the order listed: its name, unique, and its codec with the source's depth, 16 bits, or a bitrate (§4.6) |
| `save_filename_token` | piece of the one file name pattern every save names its files by, a value or typed text, in order |
| `save_folder_token` | piece of the folder name pattern, a value or typed text, in order |

### A.11 Sync status (bae-sync-status)

Never synced (§6.4). `sync_start_failure` and `full_disk` are host tables:
coven keeps their rows in this process's memory, no migration makes them, and
no trigger follows them.

| Table | Holds |
|---|---|
| `sync_start_failure` | why this device's last attempt to start sync failed, while it stands, at most one row: the failure's class and, for a storage failure, coven's reason with what it names; deleted as each attempt to start sync begins (§6.4) |
| `full_disk` | the causes of the first write that a full disk stopped with nobody waiting for it, at most one row, until the library closes (§6.4) |

### A.12 Local cache (bae-local-cache)

Never synced (§4.3, §4.7).

| Table | One row per |
|---|---|
| `cached_entry` | file or folder in the local cache's folders, keyed by its kind and its name: kind `tiles`, a folder in the tile cache's folder, named by the SHA-256 of what names the picture's bytes (a release file's id, an embedded picture's id, a cover's version, a catalog image's address, or an import picture's file and version or embedded hash), with the picture's width and height upright and the format of its tiles (JPEG, or PNG for a picture with transparency); kind `image`, a file in the catalog image cache's folder, named by the SHA-256 of the image's address, with none of those three. Each row has its size in bytes and its place in the order of its kind: for `tiles`, the cache's cuts and viewers opening the folder; for `image`, the cache's reads and writes, one past the highest each time bae writes or reads the file. Each kind's eviction removes the lowest of its own kind first |

---

## Appendix B. Synced tables

The table below lists the synced tables: the library's, the people's and the import's two, `release_sheet_bindings` and `release_sheet_places`. *Shared key* rows take an id computed
from their fact (§2.6); *independent* rows a fresh id. Every synced table's
rows reach every device that can read their audience: a local release's rows
too (§4.2). *Audience* is the store unless the table names one (§5.3); *owner*
tables are changed only by their author's devices (§5.5), and an *admins only*
table only by an admin's devices (§5.2). *File* names the
column that references a coven file, whether the reference is trailing or
bound (§6.3), and the namespace its files are in. bae declares no other table: `local_release_origin`, the import tables (A.4–A.8) other than `release_sheet_bindings` and `release_sheet_places`,
`import_candidate_standing`, `import_identification_batch`,
`import_identification_count`, `import_identify_run`, `import_catalog_apply_step` and `import_album_link_wait` among them, or the
transfer queues (A.9), so they never sync.

| Table | Identity | Audience | Owner | File |
|---|---|---|---|---|
| `people` | shared key | store | | |
| `person_names` | shared key (artist, folded name) | store | | |
| `person_merges` | shared key | store | | |
| `person_data_downloaded` | shared key | store | | |
| `albums` | shared key | store | | |
| `album_people` | shared key | store | | |
| `releases` | independent | store | | |
| `release_records` | shared key | store | | |
| `release_mediums` | shared key | store | | |
| `labels` | shared key | store | | |
| `label_merges` | shared key | store | | |
| `release_labels` | shared key | store | | |
| `release_barcodes` | shared key | store | | |
| `release_media` | shared key | store | | |
| `release_discogs_details` | independent | store | | |
| `tracks` | independent | store | | |
| `track_people` | shared key | store | | |
| `works` | shared key | store | | |
| `work_people` | shared key | store | | |
| `work_parts` | shared key | store | | |
| `track_works` | independent | store | | |
| `release_person_roles` | independent | store | | |
| `track_person_roles` | independent | store | | |
| `release_files` | independent | store | | `file`, trailing, in `release_files`: the person's own; set by the import; on the importing device only until moved to storage; read on first use |
| `audio_formats` | independent | store | | |
| `audio_format_segments` | independent | store | | |
| `audio_segment_scrub_points` | independent: its segment | store | | |
| `carved_tracks` | independent: its track | store | | |
| `release_sheet_bindings` | shared key: the sheet's file and the `FILE` line | store | | |
| `release_sheet_places` | shared key: the sheet's file | store | | |
| `covers` | shared key: the release | store | | `browse_file`, bound to 4 MiB, in `cover_browse`; `large_file`, bound to 16 MiB, in `cover_large`; `original_file`, trailing, in `cover_originals`: bae's own; each read on first use |
| `release_embedded_pictures` | independent | store | | `original_file`, trailing, in `embedded_pictures`; `preview_file`, bound, in `release_previews`: bae's own; each read on first use |
| `release_embedded_picture_files` | independent: its picture and audio file | store | | |
| `release_file_previews` | shared key: the release file | store | | `file`, bound, in `release_previews`: bae's own; read on first use |
| `person_images` | independent | store | | `file`, bound, in `person_images`: bae's own; read on first use; a merge moves the absorbed artist's pictures to the survivor, their rows naming the same files |
| `person_main_pictures` | shared key: the artist | store | | |
| `person_descriptions` | shared key: the artist | store | | |
| `person_texts` | shared key: the artist and the language | store | | |
| `person_links` | independent | store | | |
| `person_members` | shared key: the band and the member | store | | |
| `profiles` | shared key: the member's `MemberId` | store | yes | `avatar_id`, bound, in `avatars`: bae's own; read on first use |
| `ratings` | shared key: the person, and the album or track | store | yes | |
| `rating_systems` | shared key: the library's one row | store | admins only | |
| `library_languages` | shared key: the language's `code` | store | admins only | |
| `history` | independent, one per play | per row: the person's circle or the store, by their setting | yes | |
| `playlists` | independent | per row: the person's circle or the store | yes | |
| `playlist_entries` | shared key: the playlist and a position id | its playlist's | yes | |

---

## Appendix C. Settings

On Windows and Linux, a profile shows its round avatar or its initials while
the picture is unavailable. A picture beside the profile name needs no
separate spoken name. Status chips show the state's words and use the state's
tone. A status glyph beside those words adds no spoken repeat.

This device's settings for a library are one row of the library's
device-local `preferences` table, with its save formats as rows of
`save_preset` and its file and folder name patterns as rows of
`save_filename_token` and `save_folder_token`. They are never synced. A copy of the library new
to this device — created, added from another device, joined, or restored or
reset over this device's copy — starts at the defaults below; nothing carries
the settings of a copy it replaces. Each change writes the row in one write,
and a setting takes effect when what it decides next acts: playback as it
loads a track or reaches a side's end (a loudness change, at once), an import as it starts, an identification run
as it starts and as it settles, playing on other devices as the picker or the Playback settings
open, as the setting changes, or as playback on a receiver starts,
the MCP and Subsonic servers as the row changes, and the store's transfer
limits as the library opens and as either limit changes. The schema
refuses what no setter writes: a last-used format that
names no format, two
formats of one name, a format its codec can't write, a name pattern piece
that is not exactly one of a value and typed text, or is typed text of
nothing. A Subsonic server turned on with no username or password, or at a port
outside 1 to 65535 (kept as typed), is kept on and doesn't run until nothing
stands in its way. When the row can't be read, both servers stop and Settings
shows why, instead of showing them off.

On the Mac, Windows and Linux, a port field accepts up to five ASCII digits,
and takes a paste or typing as a PIN field does (§7.7). A port typed with zeros
in front is the number it writes: a field of a stored setting shows that number
once the person leaves it, and a draft port field once its form saves it. The
field sends stored settings on the text field's commit schedule. A draft port
field publishes accepted edits to the caller, which validates and submits the
form.

Desktop settings follow the section's reading order: eyebrow, heading, rows,
then footer. A row's title and note precede its control. The reader reaches a
disclosure's header before its open rows.
A fact's label precedes its value, and a network address precedes its network
name and Copy button.

The settings screens read three concerns, each through a live query of its
own, so that a write to one concern reruns only the query that reads it and
reaches only the views that show it:

- The preferences read returns the `preferences` row's settings, apart from
  the last-used format, and the library's id and folder. Every view that reads a
  setting follows it. A change to a save format, a name pattern or the
  recorded storage doesn't rerun it.
- The saving read returns every save format in order, the file and folder name
  pattern pieces with why each pattern can't make a name, if it can't (the write
  that stores a pattern stores that verdict with it), and the id of the
  last-used format with that format whole.
  Settings → Save as follows it, and a save panel, on Windows and Linux the
  *Save as* sheet, starts its Format menu at the last-used format from it. The
  menu then follows a read of its own, which lists the formats and marks the
  chosen one. When that read fails, the menu goes on showing the chosen format
  and the window's alert says why. An answer of the read that marks no format chosen is
  a bug: bae reports it, logs it at error level and fails the read with
  *Something went wrong*.
- The storage read returns the location recorded on this device, with its
  account and folder labels, as coven's sync status row holds it, and this
  person's access as the library records it (their provider account, or the
  id of their S3 key). Settings → Library, Sync and the invitations follow
  it, and a write to coven's sync status row reruns it, not the other two.

Each read also has a one-shot form for a caller that needs the value once,
which reads only the concern it uses.

| Setting | Default | What it decides |
|---|---|---|
| `discogs_key` | none | the stored Discogs key's state: unvalidated (checked while offline), valid or rejected; the key is in the keyring |
| `replay_gain_mode` | album | the Loudness setting: off, track or album (§7.5) |
| `save_preset` rows | FLAC (the source's depth), MP3 (320 kbps) | the save formats (§4.6), in order |
| `last_save_preset` | FLAC | which format a save starts with: the one last used; deleting that format makes the first format left the one last used |
| `save_filename_token` rows | track number, “ ”, title | the file name pattern (§4.6) |
| `save_folder_token` rows | artist, “ - ”, album | the folder name pattern of a release save (§4.6) |
| `save_embed_cover`, `save_cover_file`, `save_loudness_tags` | on, on, on | the cover in each file, `cover.jpg` in a release's folder, ReplayGain tags (§4.6) |
| `pause_between_sides` | on | pausing between sides and discs (§7.3) |
| `side_pause_countdown_seconds` | none | when such a pause ends on its own: 5, 15, 30, 45 or 60 seconds, or none to wait for Play |
| `max_concurrent_uploads`, `max_concurrent_downloads` | 3 | files moved at once, 1 to 8; adding this device, joining, and a restore or reset of this device's copy read the library from storage at the default, since the row is in the store being read; the library opens at the row's limits |
| `show_remaining_time` | off | the seek bar counts down |
| `library_full_width` | off | the Mac's Full-Width Library command lets the library page use the full available window width |
| `album_head_detail` | less | the desktop Detail setting in Appearance. More shows the release's edition and copy lines below the artist and year in the album header. Less hides those lines. The More sketch uses a sample country code and CD. While the Appearance pane stays open, the choice marks the selected level while bae writes it, then follows the stored setting. A person who opens the pane again sees the stored setting marked. |
| `ask_before_unpinning` | on | Unpin asks first; the dialog's Don't show this again turns it off, Settings → Storage turns it back on |
| `import_destination` | cloud | where an import goes: this device or the cloud. The import editor and bulk import both offer this choice. Settings offers it as Import to and disables it while automatic import is off. With no cloud storage, imports stay on this device and the app hides the choice. |
| `identify_automatically` | on | identifying found releases on their own |
| `import_when_identified` | off | importing what any run picks unattended |
| `ask_musicbrainz`, `ask_discogs` | both on | which catalogs are asked |
| `cast_enabled` | off | playing on other devices, the switch Play on other devices |
| `cast_transcode_format` | MP3 | what a receiver gets when a track needs converting |
| `mcp_enabled`, `mcp_port` | off, 47777 | the MCP server; its token is in the keyring |
| `subsonic_enabled`, `_port`, `_username`, `_network` | off, 4533, none, this machine only | the Subsonic server; `_network` is this machine only, one network by its interface, or every network; its password is in the keyring |

A save format holds a name and a codec: FLAC, WAV or AIFF at the source's
depth or at 16 bits; MP3 at one of the 14 bitrates its encoder writes at a
constant rate (32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256 and
320 kbps); AAC at 96, 128, 160, 192, 256 or 320 kbps; Opus at 64, 96, 128,
160, 192 or 256 kbps. A format switched to another codec keeps its depth
between lossless codecs and its bitrate between lossy ones when the new one
offers it; otherwise it starts at the source's depth, or MP3 at 320, AAC at
256 and Opus at 192 kbps. In the same write, core renames a format whose name
is still as it was made after the new codec, with the first name free among
the other formats' names as stored. A format the person adds starts as FLAC
at the source's depth, named "FLAC" or the first free "FLAC (n)". A name
pattern is an ordered list of pieces, each a value or typed text. The file
pattern's values are title, artist, album, album year, release year, track
number, disc number and track total;
the folder pattern's are artist, album, album year, release year, label and
catalog number. Settings → Save as edits both under Names, and a save keeps
the patterns it was queued with.

Platform settings, such as Appearance and restoring playback on launch,
live in each app. The Mac, Windows and Linux save the restore choice with this
computer's preferences and use it the next time a library opens. When the
Windows and Linux app cannot save that choice, it says *Could not save that
change.* with the cause behind *Details*, and keeps the choice it had. When the
app cannot read the
saved choice or it is invalid, the app starts, opens the library without
restoring playback and says in an alert *bae could not read your Restore on
launch choice, so it did not restore playback.* with the cause behind
*Details*. The alert's *Turn on Restore on launch* saves the choice as on.
Settings → Playback says the same under the switch, which shows off, followed by
*Turn on Restore on launch to save a new choice.*, and turning the switch on
saves a new choice.
Appearance offers Theme (System, Light, Dark), then Tone,
then Accent. Each control shows the current value: on the Mac, Accent names
the chosen accent in secondary text before its swatches. The apps start with the
System theme, Plum tone and Pink accent. Accent offers Blue, Orchid, Pink,
Lime, Mint and Sky, in that order. Every locale uses the labels Theme, Tone
and Accent and names each accent. On the Mac, Windows and Linux, a choice of
Theme, Tone or Accent changes each open window at once. The Mac and phone apps
use Pink when they cannot find the stored accent. On the Mac, Theme and Tone
are pop-up buttons. On the phones, each opens a screen of checked rows that
stays open after a choice. On Windows and Linux, Theme and Tone are pop-up buttons, as on the
Mac. On the phones, Settings' Playback row names what is on, "Pauses
between sides · Restores on launch", or says "Off". iOS's About page shows
the logo at 96 points over the version. The About page of each app ends with
the notice that Discogs' API terms require of an application, in English in each
language: "This application uses Discogs’ API but is not affiliated with,
sponsored or endorsed by Discogs. ‘Discogs’ is a trademark of Zink Media, LLC."
Changing the
app's Accent leaves system controls such as the menu bar and the save
panel's Format pop-up as they were.

On Windows and Linux, System follows changes to the desktop's light or dark
mode. Light and Dark keep the chosen mode when the desktop changes. Open
windows and their in-app overlays use the chosen tone and bae accent. At
startup, the app reads the edition's appearance preferences. The app uses the
default choices when the file is missing and uses Pink when the file omits
the accent. When the app cannot read the file or it contains an invalid
choice, the app starts with the default choices and says in an alert *bae could
not read your saved appearance, so it uses the default.* with the cause behind
*Details*. Settings → Appearance says the same above its controls, followed by
*Choose a theme, tone or accent to save a new one.* The file stays as it is
until the person chooses a theme, tone or accent, which replaces it with the
three choices that show. When the app also cannot read the saved Restore on
launch choice, it says that in a second alert, after this one. When the app
cannot find its configuration folder, it shows a window that says it could not
start, with the cause behind *Details*, and exits when the person closes it.
When the app cannot save a choice of theme, tone or accent, it says *Could not
save that change.* with the cause behind *Details*, and keeps the choice it
had. Native panels use the desktop's appearance. Before opening the player
window, the Windows app reads the system's client-area animation setting and
the Linux app reads the desktop portal's reduced-motion preference. On
Linux, the app uses the portal's GNOME animation setting when the portal omits
the standard setting.
The apps follow changes while they run and use ordinary motion when they
start without a desktop setting. With reduced motion, progress
fills change immediately and the pill on a track with unknown length holds
still. A spinner turns steadily, once in 800 milliseconds. With reduced motion
it advances instead in eight steps over 2.4 seconds. An unnamed spinner
announces “Loading”.
Shots freeze the indicators. On Windows and Linux, spinners,
progress fills and the logo also rest in a window that the desktop does not
show. The window draws again each time the desktop starts showing it, the
first time after it opens hidden included, and their motion starts then.

On Windows and Linux, bae saves the order, widths and visibility of the
Storage manager's columns on this computer, apart from the library's settings
and from the window's and the inspector's sizes. When the saved columns can't
be a table (one is missing or repeated, the release column is hidden, or a
column is narrower than its least width), bae shows the standard columns.

Mac popovers use the theme, tone and accent of the window that opens them,
as do the menus, popovers, sheets and alerts of the Windows and Linux app.
On desktops, screen readers read the accent swatches as a radio group named
*Accent*, with one radio button for each accent, and read the chosen one
as selected.
On desktops, Appearance then offers Detail, which sets how much the album page's
head shows. People choose between Less, the default, and More. Each option
shows a sketch of the header without a cover, above a radio button and the
option's name. Screen readers announce a radio group named *Detail*, each
option and which one is selected. The library stores the choice in
`album_head_detail` (Appendix C). bae saves Detail choices one at a time, in the
order people make them. While a choice waits for an earlier one to save, a newer
choice replaces it, and bae doesn't save the replaced choice. bae still saves a
choice that waits when the person leaves Appearance, and a choice they make
after they return doesn't replace it.

On the Mac, the app indicates which item a pop-up currently selects.
The app highlights an enabled menu item when you point anywhere on its row,
including its words, and chooses it when you click there.
People can use arrow keys, Return, Escape and typed letters in menus.
A Mac menu opens on the display that shows the control or point it opens
from, whatever display the pointer is on.
A Mac menu taller than the screen fits the screen and scrolls, and moving the
highlight scrolls the highlighted item into view.
Clicking outside a menu closes it, and a menu closes when the button that
opened it leaves the window. A Mac menu also closes when bae stops being the
active app, when its window minimizes, moves, changes size or closes, or when
another of bae's windows takes the keyboard. The menu stays open while its own
window gives up the keyboard and takes it back. A Windows or Linux menu closes
when its window gives up the keyboard, moves or changes size, and stays open as
its window takes the keyboard.
A context click opens the menu for
the item clicked. On the Mac, VoiceOver's command for a menu opens the same
menu under the item it reads. VoiceOver identifies menus and reads a control that
opens one as a pop-up that opens a menu. Pressing the pop-up opens the menu.
VoiceOver reads a menu's note, such as the line that names the sources bae can't
reach, as text, which a press does nothing to. When a placeholder names a
text field, VoiceOver focuses the whole field. VoiceOver skips an icon
whose control or nearby words already name its meaning. When an icon
alone conveys a state, VoiceOver reads the state, such as *Now playing*
or *Failed*. VoiceOver names progress bars and spinners by their labels,
such as *Pinning* and *Finding your libraries…*, and reads *Loading*
for an unnamed spinner. VoiceOver reads a row's title and the line under it
before the row's end control or spinner, and reads the mini player's error
line before its Play and Next buttons. Screen readers on Windows and Linux read
a library row that opens or picks something as one button, named by its title,
chip and second line, and a library row with a Remove button as those words and
then the button. On iOS, VoiceOver reads the mini
player's spinner after *Pause*. On Android, TalkBack reads the row
title and skips the artwork beside it in library lists. TalkBack reads a row's
title and the line under it before the row's trailing button, where it has one. TalkBack reads the labels and
percentages of progress bars, including pin progress.

Android Settings shows the current theme, tone and accent, the library
name and sync state, whether pausing between sides, restoring playback on
launch and playing on other devices are on, the number of simultaneous
pins, the space this phone uses for the library, and the version. The
space appears only after the first measurement, as in "3.9 GB on this
phone" (§4.7).

Mac Settings opens one window on Appearance, its first pane. From a
page inside a pane, the back button returns to the previous page and
has the accessibility name "Back to" followed by that page's name. Windows
and Linux use the same name when the destination is known and "Back" when
the destination is unknown. A button that dismisses a view says "Close".
VoiceOver names the list of panes down the window's side *Settings panes*.
VoiceOver names each Mac sheet that has a title as a group, by that title.
TalkBack says the title of an Android sheet that has one when the sheet opens.
Settings shows the sync state for Library only for the waits and failures
in §6.4, and says only *Signed out* for a sign-out. Subsonic says
*Offline* when the setting is on and the server is not running. About
shows the version. Android and the desktop apps label it *Version*.
The desktop apps show the build's revision under the version when the build
names one. Desktop apps offer *Check for updates…* in About and disable the button
in development builds. The logo on About floats on
each platform, as the welcome screen's does.
On the Mac and iOS the logo holds still when Reduce Motion is on.

On Windows and Linux, About, the app menu and Sync share one update check.
Release builds check once after opening the window and again on request. bae
checks the stable release for its platform and verifies the feed and full
package for its edition and CPU. bae downloads while playback continues and
starts the installer after saving playback, closing the library and flushing
diagnostics at quit. If saving playback or closing the library fails, bae stays
open and keeps the staged update. A launch while the installer still works
leaves that install alone: the launch's check skips that version, shows no
notice and does not count the install as failed. On Linux the same holds for a
launch whose AppImage the installer replaced while that launch ran, and the next
launch runs the new version. On Windows the installer closes each copy of bae
that runs from the app's folder. A launch while the installer works therefore
opens no window, and bae opens once the installer has ended: on the new version
when the install succeeded, and on the old version when it did not. That bae
takes in what the launch named, as any launch does (§1, §3.1), except a folder
whose name isn't valid Unicode, which the person opens again. When a later
launch finds that an attempted update did not install, bae downloads that
version again and installs it at the next quit. When that install fails too, the
launch after it explains where to download the update. Dismissing the notice
silences it and skips automatic installation of that version. When bae cannot
save the dismissal, the notice stays open and says so. Closing it again tries
to save it once more and closes it either way, and when that fails too, a later
launch shows it again. A manual check can retry the version.

A check that the person asks for shows its notice in a window of its own, and
a second request brings that window to the front. A request while a check runs
joins it, and a request with an update downloaded shows that update and starts
no check. The notice says that bae is checking or downloading, that bae is up
to date, that a version is ready to install, or that the check failed. A ready
version offers *Restart now* and *Later*. *Restart now* quits as closing the main
window does, then installs the update and opens bae again. *Later* leaves the
update for the next quit. A failed check says that bae could not download from
GitHub and to check the internet connection, that it could not save the update
on this computer and to check that the computer has free space, or that
something is wrong with the update and to try again later. It offers *Details*,
with the causes, and offers *Retry* when bae could not download. Closing the
notice leaves a check or a download running. When the notice's window does not
open, the window that asked says *Something went wrong.* in its alert. The check
at launch shows no notice.

When the person requests an update for a portable Windows copy or a Linux
AppImage that bae cannot replace, bae opens the release page for that platform,
and the notice names the edition, the system and the CPU to download. A release
that bae cannot update because the check of its installation fails opens the
same page, and the notice adds *Something went wrong.* under that line and offers
*Details*, with the causes. bae reports the failure as a bug, except when it
cannot create or use the folder it keeps updates in, which the person can fix:
bae logs it, and the notice says what to do in place of *Something went wrong.*
When that folder is there and bae cannot use it, the notice says *bae cannot use
its update folder. Delete the folder .bae-updates in your home folder, then open
bae again.* When bae cannot create the folder, the notice says *bae cannot create
its update folder. Make sure the disk has free space and you can write to your
home folder, then open bae again.* A baeium copy says *baeium* and
*.baeium-updates* in these words. When the browser
does not open the page, the notice says *Could not open the link.* under those
lines.
Development builds, including optimized development builds, skip the launch
check and disable the three controls. Tests and screenshot builds skip update
checks. Windows and Linux release builds ignore `--dev-reset`. A Linux dev
build accepts `--dev-reset <profile>` and runs the dev reset before it opens a
library. A reset that fails stops there, and the welcome screen says *Dev reset
failed* with *Nothing after the failed step ran. Fix what the error names, then
launch bae with --dev-reset again.* The Windows app has no dev reset, and a
player that already runs takes no reset from another launch.

On the Mac, a *release build* starts its updater at launch. The app
ignores `--dev-reset` and starts normally. GitHub's release workflow
signs, notarizes and publishes the Mac releases.
A *dev build*, including an optimized dev build, accepts
`--dev-reset <profile>`. Dev builds skip automatic updates and disable
*Check for updates…* in the app menu and in About. Sync's *Update…* (§6.4)
opens no updater in a dev build. Each edition has an update feed for Apple
silicon and one for Intel, so an app updates to its own edition and CPU.

A developer can install an optimized dev build of the Windows and Linux app on
a Mac, beside the Mac app. No release has that build. Its bundle ID is
`fm.bae.desktop-gpui`, and the Mac app's is `fm.bae.desktop`. The two apps open
the same libraries and read the same keychain items, and while one app has a
library open, the other cannot open it. The build has no iCloud entitlement, so
it does not sync a library kept in iCloud.

---

## Appendix D. Subsonic endpoints

Each is served at `/rest/<name>` and `/rest/<name>.view`.

| Endpoint | Returns |
|---|---|
| `ping` | an empty success |
| `getLicense` | a valid license |
| `getMusicFolders` | one folder holding everything |
| `getArtists`, `getIndexes` | every artist, by first letter |
| `getArtist` | an artist and their releases |
| `getAlbum` | a release and its tracks |
| `getAlbumList2` | releases by `alphabeticalByName` (album title in the device's name order, then when each was added), `newest`, `byYear` (only releases whose year is in the range, running from `fromYear` to `toYear`) or `random`; other types return none |
| `getSong` | one track |
| `search3` | the artists, releases and tracks library search finds (§2.3), artists by name, releases by album title and tracks by title, each paged by its own count and offset; an empty query returns the whole library in the same orders |
| `stream` | a track's audio (§8.1) |
| `getCoverArt` | a release's cover or an artist's image |
| `scrobble` | success, recording nothing |

---

## Appendix E. MCP tools

| Tool | Does |
|---|---|
| `config_get` | read the library's automation settings |
| `watched_folders_list`, `watched_folder_add`, `watched_folder_remove`, `watched_folders_scan` | manage and scan watched folders; the list gives each folder's path as text and a key, the hex of its path's bytes, which `watched_folder_remove` takes, so a folder whose name isn't UTF-8 is removed as surely as any other; `watched_folder_add` takes a path as text |
| `import_candidates_list`, `import_candidate_get` | read the import list and a candidate. Each answer reads the candidates the import list lists, in key order, with one statement over every candidate the answer gives, and no statement for each candidate. A candidate bae can import, until this device imports it, comes with its draft's form as stored: the album title and artists, the pressing with its labels, barcodes and what it is, each label and barcode with its id, and each track's title and artists, each text as typed and both years as text. Beside them `error` says why an import refuses the form (an empty album title, no album artist, a blank artist name, or a year that is not a number), and is null when none of these holds; the read succeeds either way. Imported and invalid candidates have no form |
| `import_candidate_skip_set` | skip or restore a candidate |
| `import_search` | search MusicBrainz or Discogs; its input names no other catalog |
| `import_candidate_release_select` | link a candidate to a MusicBrainz or Discogs release and read its draft from it; its input names no other catalog |
| `import_candidate_file_tags_read` | read a candidate's draft from its tags, keeping its link |
| `import_candidate_edit_field_set` | type one album field |
| `import_candidate_label_change` | add a label row with its name and catalog number, set one row's name or catalog number, or remove one row; a change or a removal names its row by the id `import_candidate_get` gives, and the other rows stay |
| `import_candidate_barcode_change` | add a barcode row with its barcode, set one row's barcode, or remove one row; a change or a removal names its row by the id `import_candidate_get` gives, and the other rows stay |
| `import_candidate_album_set` | pick the library album it joins, or leave it to its records |
| `import_candidate_pressing_fact_set` | choose its area, status or packaging, add or remove one Discogs detail, or set one medium's count: zero removes the medium, a medium the draft lacks is added after the others, and the other counts stay |
| `import_candidate_cover_set` | choose its cover; a catalog cover whose address is not an http or https address is refused |
| `import_start` | import a candidate as stored, or once the pick its run is reading is stored |
| `release_detail_get` | read a library release, with its failed move to the cloud |
| `release_export` | queue an export of a release's files |
| `release_storage_action` | move to storage, pin, unpin, queue a move-to-this-device, or cancel |
| `output_status` | read the export queue |
| `release_reidentify` | re-identify a release as a MusicBrainz or Discogs release: apply its every value to a form of its own and save it, records and album with it, into the album its records name or a library album given over them |
| `release_album_set` | move a release into a library album, which keeps its own title and artists, as the editor's album picker does |
| `release_metadata_update` | apply a metadata edit: the album fields, the pressing's year, labels and barcodes, and each track's title and artists (a track's place is the source's, not edited); the pressing's area, media, status, packaging and Discogs details stay as they are, and an edit that names them is refused. The edit reads the release, its album and its tracks in one statement, and its write runs the statement again: if they changed in between, it writes nothing and answers with an `import` error that says the release changed while it was being edited, and calling again edits the release as it stands |
| `release_pressing_fact_set` | choose a library release's area, status or packaging, add or remove one Discogs detail, or set one medium's count, as `import_candidate_pressing_fact_set` does for a draft; bae reads and writes the release in one write, so the other values stay as the library then holds them |
| `library_search` | search the library |

---

## Appendix G. Errors and states

### G.1 Error categories

A failure is a cancellation (bae shows nothing), the app ending (bae shows
nothing), a library that isn't there, or one of these categories with a
detail:

| Category | The person |
|---|---|
| `Database`, `Config`, `Internal` | reports it |
| `DatabaseBusy` | asks again: the library's database was busy with other work, or what the call read changed under it |
| `DatabaseDamaged` | can't go on with this device's copy: the library's database file is damaged, or holds a value nothing writes; a failed open with it on a library that has storage offers Reset from cloud (§6.4) |
| `DiskFull` | frees space, then asks again: the disk that a write went to is full, this device's own or the drive an export writes to |
| `SyncUpdateRequired` | updates the app |
| `DeviceResetRequired` | resets the device (§6.4): when another installation replaced this one, the member's keys changed or coven refuses data as damaged, bae asks first and shows the reset's warning; when another installation uses this device's id and this copy is the one behind, bae resets at once without asking |
| `DeviceRemoved` | stops syncing this library on this device for good: the device, or its person, was removed from the library, or the library refused a joined device's admission |
| `Import`, `ImportData` | reads the detail: an import couldn't finish, because a file or a picture couldn't be read, or its candidate or the library's artists changed before its write, and importing again works on what now stands; an import that could not look up a person it creates names the person in the detail |
| `FolderScan` | reads the detail: a watched folder's scan failed, because bae could not read the folder or could not store what it read, and a later scan may succeed |
| `UnreadablePicture` | picks another picture: the one they added, or the release's file or embedded picture they picked in *Change cover*, is not an image bae can read, and nothing was stored; for a cover, the detail names the file or says that the picture is embedded |
| `CatalogLookupFailed` | tries again later: MusicBrainz, Discogs, Wikidata or the Cover Art Archive did not answer a lookup, or the service that serves a picture did not give it (the Cover Art Archive, Discogs, Wikimedia Commons, or else the address's host), and the line names which one and says whether bae could not reach it, it did not answer in time or it returned an error, as it does for an address that serves no picture where bae needs one; the detail gives the cause |
| `CatalogAnswerUnreadable` | reads the detail: MusicBrainz, Discogs, Wikidata or the Cover Art Archive answered with something bae cannot read, or the service that serves a picture sent bytes that are no image, and the line names which one |
| `PlaylistGone` | stops: the playlist they changed was deleted, as from another device, and nothing was written |
| `PlaylistEntryGone` | looks at the playlist as it now stands: a track the change names, such as the track dragged or the one it was dropped beside, is no longer in the playlist, and nothing was written |
| `TypedRowGone` | looks at the labels, barcodes and tracks as they now stand: the label's, barcode's or track's row they typed in is gone, and nothing was written (§3.6) |
| `ChangedMeanwhile` | asks again, on what now stands: what a change acted on changed before it was written, and nothing was written (a release, album or file deleted before a change of it, an embedded picture that left the release before *Use as cover* saved it, an album or release a deletion was planned against, a release whose tracks came or went under an edit, a release that changed while MCP's `release_metadata_update` edited it, a cover or artist image replaced again, a track's row gone before a change of its artists, a release picked as its album's primary that moved to another album, an artist deleted or merged away before a person gave it a printed name, edited it or merged it, an artist that an import's or MCP's credit picked and that left the library, a candidate or the watched folders that changed under a change to them, a cancel that came after the import began writing) |
| `InvalidEdit` | fixes what they typed, as the line says: an album title, an artist, an artist's name, a year |
| `FilenamePatternInvalid`, `FolderPatternInvalid` | fixes the file or folder name pattern in Settings: a save named by a pattern that can't make a name wrote nothing, and the detail says why |
| `WatchedFolderOverlap` | watches another folder: the one they asked for lies in a watched folder, or holds one that bae started watching while it added theirs, and the detail names both |
| `CandidateImportInProgress`, `CandidateBeingIdentified` | waits |
| `DiscogsKeyMissing` | adds a Discogs API key in Import settings: a lookup needed Discogs, and this device has no key bae can use |
| `NoCatalogAsked` | sets up a metadata source in Import settings before searching |
| `FilesAlreadyImported` | finds the release this device already imported from these files; they aren't imported again |
| `AlbumGone` | picks another album or New album: the album the import files under was deleted after the import was prepared, and nothing was written |
| `MetadataTrackCount` | picks another release: its number of tracks can't be laid on the audio (§3.4) |
| `TiedMediums` | picks another release or uses the file metadata: several of its discs fit the folder alike, and the line names them |
| `ReleaseChangedSinceOpened` | cancels to see the release as it is now: it changed after the editor opened it (§3.8) |
| `TrackDataWouldBeLost` | answers the *Delete track data?* alert, and saves again if they accept: the save deletes a track that has a rating, a play or a playlist entry, and nothing was written (§3.8) |
| `GroupingBlocked` | combines again, separates, or waits for a download |
| `Export`, `Save` | reads the detail |
| `Storage` | does what coven's provider reason, which the line names, asks: frees space, fixes this device's clock, signs in again, retries the network |
| `StorageCheck` | changes what the check of the storage it failed names |
| `S3VersioningUnknown`, `S3VersioningUnsupported` | uses S3 storage whose versioning coven can read and work with |
| `StorageLocationChangeUnsupported` | keeps the library's storage location; it can't move |
| `StoreOwnerAccount` | signs in with the account that holds the library's storage: setting up its storage again or restoring it as the person whose account holds it, under another account, is refused, since their access can't move to another account ([coven §20.9](https://github.com/bae-fm/coven/blob/main/spec/coven.md#209-sharing-with-accounts)) |
| `Credentials` | fixes the storage settings |
| `Network` | retries |
| `Keyring`, `KeyringLocked` | fixes the keyring, or unlocks and is asked again |
| `KeychainEntitlementMissing` | installs a build of bae signed with its keychain entitlement; retrying or unlocking doesn't help |
| `SavedRestoreCodesFull`, `SavedRestoreCodeTooLarge` | on Android, learns the library's restore code couldn't be saved on the phone: Block Store already keeps as many entries as Android gives an app, or the code doesn't fit in one ([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)) |
| `Membership` | retries the membership step, with the advice it carries |
| `InviteJoining` | leaves the invite: cancelling it came after the inviting device began letting its person in, or after the invite ended (§5.6) |
| `AirPlayUnsupported`, `AirPlayHomeOnly`, `AirPlayAdminsOnly`, `AirPlayOwnerOnly`, `AirPlayUnreadableSettings`, `AirPlayNotPairing`, `AirPlayFull` | uses another receiver |
| `AirPlayPairingFailed` | reads the detail |
| `AirPlayLockedOut` | resets the receiver |
| `AirPlayBusy`, `AirPlayBackOff`, `AirPlayUnreachable` | retries, once the receiver is done pairing, the stated wait has passed, or the receiver can be reached |
| `Renderer` | reads what the device playback was sent to said when it refused a command |
| `ReplacementUnfinished` | finishes the reset or the restore of this device's copy that stopped partway: the one the category names, never the other (§6.4) |
| `RestoreRegistered` | finishes the restore: it was cancelled after this device was added to the library, so it can't be taken back (§6.4) |
| `MemberKeysReplaced` | scans the new restore code: another of their devices made a new restore code, and the scan restores this device as a new device, which starts without the changes this device had not sent (§6.4) |
| `StorageSetupUndone` | sets the library's storage up again: a storage setup ended undone, and the Sync page shows it until the person dismisses it or starts another setup (§6.2) |
| `StorageSetupFinishing` | waits for the storage setup already running, then tries again (§6.2) |
| `DeletionUnfinished` | finishes removing the library from this device, which stopped partway (§6.4) |
| `DeletionSignInRequired` | signs in to the library's storage again, then removes the library (§6.4) |
| `UnfinishedInstallationUnreadable` | discards the unfinished join or restore of the library the category names, which this device can't read; listing what is under way fails until it is gone (§5.6) |

These show their line alone, without the detail (§9.6): `SyncUpdateRequired`,
`DeviceRemoved`, `CandidateImportInProgress`, `CandidateBeingIdentified`, `NoCatalogAsked`,
`DiscogsKeyMissing`,
`FilesAlreadyImported`, `AlbumGone`, `PlaylistGone`, `PlaylistEntryGone`,
`TypedRowGone`,
`MetadataTrackCount`, `TiedMediums`,
`ReleaseChangedSinceOpened`, `TrackDataWouldBeLost`, `ChangedMeanwhile`, `InvalidEdit`,
`StorageLocationChangeUnsupported`, `KeychainEntitlementMissing`,
`SavedRestoreCodesFull`, `SavedRestoreCodeTooLarge`, `StoreOwnerAccount`,
`ReplacementUnfinished`, `RestoreRegistered`, `MemberKeysReplaced`,
`StorageSetupFinishing`, `DeletionUnfinished` and `DeletionSignInRequired`.
Every other category offers its detail with its message.

An error offers *Retry* only when making the same call again can get past
it (§9.6): `DatabaseBusy`, `DiskFull`, `CandidateBeingIdentified`,
`StorageSetupFinishing`, `ChangedMeanwhile`, `Import`, `FolderScan`,
`CatalogLookupFailed`, `Network`, `KeyringLocked`,
`Credentials`, `Membership`, `AirPlayBusy`, `AirPlayBackOff`,
`AirPlayUnreachable`, a `GroupingBlocked`
waiting on a download, and a `Storage`, `StorageCheck` or `S3VersioningUnknown` whose
provider reason coven retries by itself: the network, throttling, a conflict,
an expired session, an object not there yet, a read a transfer changed, the
provider's quota, a local file, or catching up first. A cancellation, a
library that isn't there, and every other category offer none.

### G.2 Why a found release isn't picked

| Reason | §3.5 |
|---|---|
| several | several pressings could be the folder's |
| unread document | the one release found couldn't be read in full, so the row says *Lookup error* |
| tracks unknown | the one release found lists no tracks to count |
| nothing found | no catalog has the folder, or the folder's files rule out every release found |
| nothing to look up | the folder has nothing to look it up by |

### G.3 Grouping blocks

A release read from several folders can't be worked on when a folder it reads
changed or is gone, its parent folder's files go with another release or are
claimed by several, or a download into that folder is still running.

---

## Appendix H. Catalogs and vocabularies

**Catalogs.** MusicBrainz and Discogs answer lookups. AllMusic, Apple Music,
Bandcamp, Deezer, Genius, Musik-Sammler, Rate Your Music, Spotify and Wikidata
are reached by the links those two state, and appear as records (§2.5).
MusicBrainz covers come from the Cover Art Archive.

**Pressing facts.** Each is a closed list keyed as stored:

- **Status:** official, promotion, bootleg, pseudo-release, withdrawn,
  expunged, cancelled.
- **Packaging:** jewel case, slim jewel case, digipak, cardboard sleeve, keep
  case, unpackaged, cassette case, book, fatbox, snap case, gatefold cover,
  discbox slider, super jewel box, digibook, plastic sleeve, box, slidepack,
  snap pack, metal tin, longbox, clamshell case, digifile, slipcase, other.
- **Medium:** CD, SACD, DVD, HD DVD, Blu-ray, vinyl, shellac, acetate, cassette,
  DCC, DAT, cartridge, reel-to-reel, digital, MiniDisc, LaserDisc, CDV, Video CD,
  video tape, flash memory, floppy, cylinder, DualDisc, VinylDisc, DVDplus, and
  the other carrier families MusicBrainz's and Discogs's format lists name,
  each format a person would call a different object.
- **Area:** an ISO 3166-1 country code, or a named region no code covers.
- **Discogs details:** what Discogs states about a pressing that no other
  field holds.

**Credit roles.** What an artist did on a work, release or track is one of
bae's roles or the catalog's own words, with the qualifiers the catalog states
beside it, in the order it states them. The roles bae names are a closed list,
keyed as stored: the *writing* roles writer, composer, lyricist, librettist,
translator, reviser, scriptwriter and reconstructor (MusicBrainz's `writer`
family, which make an artist a composer of a work), and arranger, producer,
engineer, mixer and mastering; and *performer*, which holds the instrument or
voice the catalog names (none for a bare performer). The instruments are
MusicBrainz's list of 1,062, each held by the id its relations carry, and the
voices are the 18 of MusicBrainz's `Vocal` attribute (the attribute itself, for
vocals of no stated kind, and lead, alto, soprano, choir, background, spoken
and the other kinds), held the same way; bae words each of them in every
language it ships. An instrument or voice neither list
holds is kept as the catalog wrote it. A qualifier bae names is
additional, assistant, associate, co-credit, executive, guest, solo,
pre-mastering or remastering. Every other role, and every qualifier bae has no
name for, is kept as the catalog wrote it. bae words the roles and qualifiers
it names in the viewer's language, a role followed by its qualifiers in
parentheses; the catalog's own words are shown as written. MusicBrainz's
`vocal arranger` is an arranger qualified by the vocals it arranged for
(`vocals` where it names none), an `instrument arranger` by its instruments,
and a `task` by its free text. A MusicBrainz relation that names an artist
without crediting work on the thing (a dedication, a commission, a premiere,
being named after the artist, a previous attribution) is not a credit.
A MusicBrainz `instrument` or `vocal` relation is a performer of each
instrument or voice it names by its id (the `Vocal` attribute itself for a
`vocal` relation naming none); one the lists do not hold is
kept as the credit prints it. Each relationship type page MusicBrainz publishes is
reproduced name for name with its reverse link phrase, which words a role bae
has no name for. Discogs's credits list is captured whole, and a table reads each of its roles: Written-By, Composed By,
Lyrics By and the like are the writing roles, Producer, Engineer, Mixed By and
Mastered By their roles (Co-producer, Executive-Producer and Remastered By with
the qualifier they state), and an instrument or vocal role a performer of the
instrument or voice on MusicBrainz's lists it is (Bass is bass guitar, Drums is
drums (drum set), Violoncello is cello, Backing Vocals is background vocals,
Choir is choir vocals, Solo Vocal is vocals qualified solo). Guest and Soloist
are a performer naming no part, qualified guest or solo, as Performer and
Musician are one with no qualifier. An instrument, voice or ensemble bae's lists
hold none for (Orchestra, Band, Ensemble, Drum Programming, Harmony Vocals) is
a performer of Discogs's own word, and every other role (Hosted By, Conductor,
Remix, Design, Narrator) is kept as Discogs wrote it, as is a role the list
does not hold.

**Audio codecs.** Lossless, stating a bit depth: FLAC, APE, ALAC, PCM, WavPack,
DSD. Lossy, stating a bitrate: MP3, AAC, Opus, Vorbis.
