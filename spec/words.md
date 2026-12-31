# The words bae uses

How bae writes, and what its own words mean, so every screen, platform and
locale says the same thing the same way. A new word, or a new meaning for one,
goes here in the commit that puts it on screen. [bae.md](bae.md) states what
bae does; this file states what it calls things.

## Capitalization

Sentence case everywhere: capitalize the first word and proper names only
("Rename library", "Sign in to Dropbox…", "Show in Finder"). This covers
buttons, titles of windows, sheets, dialogs and pages, settings rows, field
labels and notes, on every platform. The one exception is the macOS menu
bar's menus and items, which use title case as every Mac app's do ("Rename
Library…", "Open Library"). "bae" itself is always lowercase. Each
translation follows its own language's capitalization: German keeps its
capitalized nouns, and no language copies English title case.
scripts/loc-words.py refuses a capitalized word past a sentence's
start that is no name, acronym or other label named in the sentence, in the
macOS, Android and core catalogs, a translation whose every word is
capitalized, and a menu bar title not in title case.

## Punctuation

An ellipsis is one character, "…", never three full stops, in every language
("Sign in to Dropbox…", "Checking the bucket…"). bae-loc's catalog check
refuses three full stops in a core string or any of its translations, and
scripts/loc-english-skeleton.py refuses them in the macOS and Android
catalogs, source and every locale.

One-line text that doesn't fit ends where it is cut with "…". A file or folder
name is cut in the middle, so its start and its extension or date both show; a
title, a person's name and a sentence are cut at the end, since they read from
the start. The whole text shows where the row opens.

An apostrophe is the curly "’", never the straight "'" ("the library’s
files", "l’album"). The same two checks refuse the straight one, in a String Catalog
key as in a value.

## Contractions

English text writes the words out: "Could not pin", "cannot", "is not",
"it is", "you will". A possessive ("the library’s files") is not a
contraction. Other languages follow their own register and do not copy
English contractions. scripts/loc-words.py refuses an English contraction in
the macOS, Android and core catalogs.

## The library and where it lives

- **Library.** One catalog and its files. A synced library is kept in
  the cloud, or by a computer of the person's own, and is the same on every device
  that has it; a library not synced yet
  lives only on the Mac that made it. Say "the library", never "the cloud
  library" or "your local library": there is one library, wherever its copies
  are.
- **Synced / not synced.** Whether the library is kept where other devices can
  sync with it: in the cloud or on a computer that keeps it. A library starts not
  synced and becomes synced when a person sets up sync for it.
- **The computer that keeps the library.** A computer of the person's own that
  the library's other devices sync with, in place of a cloud. Screens call it by
  its name, as in "Kept on Ana's Mac", and "this Mac" or "this computer" on
  itself. A screen that does not know the name says "the computer that keeps this
  library". Never "server", "host" or "home".
- **Shared copy.** What bae keeps on that computer for the other devices to sync
  with. The audio that the computer imported stays in the person's own folders.
- **Cloud.** Where a synced library that no computer keeps is kept: the Dropbox or OneDrive
  folder, the iCloud container, or the S3-compatible bucket it syncs through.
  "The cloud" in everyday words, "cloud home" in the Sync settings section "Cloud
  home" and in the setup of a cloud, never "storage" alone for
  either. "The library will remain in the cloud and on your other devices." A
  release whose files are all in the cloud is "In cloud" beside "Local" and
  "Pinned", and moving a local release there is "Move to cloud". "Storage"
  stays for the Storage Manager, a release's Storage sheet and a device's own
  storage.
- **This device's copy.** What the library has on this phone or Mac: its
  catalog and the files downloaded here. Removing the library from this device
  deletes this copy; the library itself is untouched.

## Sync

- **Sync.** The page and the Library row about keeping this device's copy and
  the cloud, or the computer that keeps the library, in step. On screen it is
  "Sync", and a person starts it with "Set up sync…". The place it keeps in step is
  the "cloud home" or "Kept on Ana's Mac" in its settings section. The states it
  shows are coven's sync state
  ([coven §19.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#191-what-the-app-sees)).

## People and devices

- **Devices.** The phones and Macs that have a copy of the library. "This
  device" is the one in your hand.
- **Restore code.** The person's own code that adds a new device of theirs
  to the library, or gets the library back when every device is lost. For a
  library that a computer keeps, it adds a device while that computer has the
  library and cannot bring the library back once the computer is lost. Always
  "restore code", in the apps and in bae's spec, as coven names it
  ([coven §13.1](https://github.com/bae-fm/coven/blob/main/spec/coven.md#131-a-persons-new-device-the-restore-code)).
  An invite is another person's code, never a restore code.
- **Only me** and **Everyone.** Who sees a person's plays (the listening-history
  choice) or one of their playlists: only them, or the library's people. Not
  "Private", not "Household", not "Members". A new playlist starts on Only me.

## Removing and deleting

- **Remove.** Take a synced library off this device: this device leaves the
  library and deletes its copy. Nothing else changes. The computer that keeps a
  library has Delete in place of it.
- **Delete.** Erase a library that was never synced, or one that this computer
  keeps. The first exists only here, so it is gone for good. The second stops
  syncing for the other devices, which keep what they have. Audio files in your own
  folders stay.
