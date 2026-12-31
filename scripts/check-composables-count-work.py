#!/usr/bin/env python3
"""Refuse Android app code that does not count its Compose and View work.

In debug builds a test counts the work of every composable and View class of
the Android app (apps/bae-android/app/src/main). Compose's composition tracer
counts each composable's runs with no code in the composable, and this check
refuses what the tracer cannot count:

- A composable function that emits UI (one that returns nothing) ends its
  root node's modifier chain with `.countsLayout("<its name>")`, which counts
  the node's measures, placements and intrinsic questions. An overload whose
  root is another overload of the same name passes its modifier on, and the
  other overload counts the node. A composable with no single root node
  counts its composition alone: COMPOSITION_ONLY names each, with why. The
  home-screen widget's Glance composables lay out no Compose node, so a file
  that uses `GlanceModifier` has none to count.
- A class that extends one of Android's View classes calls
  `countsViewMeasure(this)` and `countsViewLayout(this)`, from its
  `onMeasure` and `onLayout`.
- Code passes an action to `onSizeChanged`, `onGloballyPositioned` or
  `onPlaced` only through a wrapper of fm.bae.app.ui.work that counts each
  run of the action: `countsOnSizeChanged` or `countsOnGloballyPositioned`.
  No code uses `onPlaced` yet, so its wrapper, `countsOnPlaced`, comes with
  the first code that needs it.

The check reads the tracked Kotlin files there, or the files named as
arguments.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

from app_folders import ANDROID_CODE
from source_tokens import (
    Package,
    Token,
    add_package_arguments,
    bracket_pairs,
    listed_files,
    package_of,
    tokenize,
)

SOURCES = ANDROID_CODE

NO_NODE = "it runs effects and emits no node"
CONTENT = "it emits the content its caller passes it, with no node of its own"
DIALOGS = "it shows dialogs, each in a window of its own, and each dialog counts its own node"
SEVERAL = "it emits several nodes into its caller's layout"
READS = "it reads state where it draws and emits composables that count their own nodes"
TITLE = "it emits the bar's title once its subject arrives, and the title counts its own node"

# Each composable, by file and name, that counts its composition alone, with
# why it has no single root node whose layout the modifier could count.
COMPOSITION_ONLY = {
    "activity/ActivityAppearance.kt:ActivityAppearance": NO_NODE,
    "activity/LibraryScreen.kt:ActivityDismissalsPruned": NO_NODE,
    "activity/PlaybackFailureSnackbar.kt:PlaybackFailureSnackbar": NO_NODE,
    "ui/FollowRowsOnScreen.kt:FollowGridRowsOnScreen": NO_NODE,
    "ui/FollowRowsOnScreen.kt:FollowPageRows": NO_NODE,
    "ui/FollowRowsOnScreen.kt:FollowRows": NO_NODE,
    "ui/FollowRowsOnScreen.kt:FollowRowsOnScreen": NO_NODE,
    "ui/StayAtTop.kt:StayAtTop": NO_NODE,
    "ui/albumpage/AndroidAlbumPage.kt:ActivateAlbumQueries": NO_NODE,
    "ui/albumpage/AndroidLightbox.kt:FullDisplayDialogWindow": NO_NODE,
    "ui/albumpage/GalleryZoom.kt:ReadTilesOnScreen": NO_NODE,
    "ui/components/AndroidDialog.kt:DialogScrim": NO_NODE,
    "ui/playback/FollowUpcomingRows.kt:FollowUpcomingRows": NO_NODE,
    "ui/settings/SettingsPlayOn.kt:PlayOnDiscovery": NO_NODE,
    "ui/welcome/OnboardingScreen.kt:CancelOnBack": NO_NODE,
    "activity/SessionPictures.kt:SessionPictures": CONTENT,
    "activity/SessionScreen.kt:SessionScreen": CONTENT,
    "ui/BaeTheme.kt:BaeTheme": CONTENT,
    "ui/BaeTheme.kt:PreviewTheme": CONTENT,
    "ui/components/AndroidMenu.kt:AndroidMenuItemStyle": CONTENT,
    "ui/components/AndroidSwitch.kt:AndroidSwitch": CONTENT,
    "ui/components/AndroidTextField.kt:RaisedLabelOnItsLinesTop": CONTENT,
    "ui/library/DetailAnswer.kt:DetailAnswer": CONTENT,
    "ui/components/StepFollowing.kt:IdleBetweenSteps": CONTENT,
    "ui/welcome/RunningProgress.kt:StatusUnlessStepping": CONTENT,
    "activity/ContentView.kt:CastCodeRequest": DIALOGS,
    "ui/albumpage/AndroidLightbox.kt:AndroidAlbumLightbox": DIALOGS,
    "ui/albumpage/AndroidLightbox.kt:LightboxDialog": DIALOGS,
    "ui/welcome/LibraryRemovalDialogs.kt:DetailsSheetHost": DIALOGS,
    "ui/welcome/LibraryRemovalDialogs.kt:FailedRemovalHost": DIALOGS,
    "ui/welcome/LibraryRemovalDialogs.kt:PendingRemovalHost": DIALOGS,
    "ui/welcome/SavedCodesSection.kt:PendingDeleteHost": DIALOGS,
    "ui/settings/ChoicesDialog.kt:ChoicesDialog": DIALOGS,
    "ui/settings/AndroidSettingsLibrary.kt:RenameLibraryHost": DIALOGS,
    "ui/settings/MembersDialogs.kt:AddDeviceShown": DIALOGS,
    "ui/settings/MembersDialogs.kt:CutOffRetryShown": DIALOGS,
    "ui/settings/MembersDialogs.kt:InviteFormShown": DIALOGS,
    "ui/settings/MembersDialogs.kt:RemovalConfirmShown": DIALOGS,
    "ui/settings/MembersDialogs.kt:ShownInviteDialog": DIALOGS,
    "ui/settings/MembersDialogs.kt:SignOutShown": DIALOGS,
    "ui/settings/MembersDialogs.kt:WaitingRequestShown": DIALOGS,
    "ui/settings/RatingSystemsCard.kt:RatingSystemSheet": DIALOGS,
    "ui/settings/AndroidSettingsStorageContainer.kt:StorageDialogs": DIALOGS,
    "ui/library/AndroidLibraryPerson.kt:PersonTaskDialogs": DIALOGS,
    "ui/library/AndroidLibraryPerson.kt:OpenLinkShown": DIALOGS,
    "ui/library/AndroidPersonLightbox.kt:PersonPicturesOpen": DIALOGS,
    "ui/welcome/LibraryRemovalDialogs.kt:LibraryRemovalDialogs": DIALOGS,
    "ui/settings/AndroidSettingsInviteCode.kt:AndroidSettingsInviteCode": DIALOGS,
    "ui/settings/MembersDialogs.kt:InviteDialogsShown": DIALOGS,
    "ui/settings/MembersDialogs.kt:MembersDialogsShown": DIALOGS,
    "ui/settings/PeoplePages.kt:YouDialogs": DIALOGS,
    "ui/settings/AndroidSettingsSync.kt:SyncDialogs": DIALOGS,
    "ui/tracks/AndroidPlaylistsAddToPlaylist.kt:AndroidPlaylistsAddToPlaylist": DIALOGS,
    "ui/components/PageDeletion.kt:PageDeletionConfirmation": DIALOGS,
    "ui/components/BarSubjectTitle.kt:BarSubjectSlot": TITLE,
    "ui/storage/AndroidPinsAtOnce.kt:AndroidPinsAtOnceContainer": READS,
    "ui/settings/AndroidSettingsStorage.kt:BeforeReset": READS,
    "ui/library/PersonEditFields.kt:KeptPicturesSection": READS,
    "ui/library/PersonEditFields.kt:LanguageSection": READS,
    "ui/library/AndroidLibraryPersonEdit.kt:PersonEditContent": READS,
    "ui/activity/Activity.kt:AndroidActivityButton": READS,
    "ui/library/PersonLinking.kt:SearchResults": READS,
    "ui/library/AndroidPersonPage.kt:ShownBio": READS,
    "ui/library/AndroidLibraryPersonPictures.kt:OpenedPicture": READS,
    "ui/welcome/AndroidWelcomeLibraryDetails.kt:StandingRows": READS,
    "ui/playback/AndroidFullPlayer.kt:ExpandedRepeat": READS,
    "ui/playback/AndroidFullPlayer.kt:ExpandedTransport": READS,
    "ui/playback/AndroidFullPlayer.kt:ExpandedVolume": READS,
    "ui/albumpage/AndroidAlbumPage.kt:AlbumDetailBarActions": READS,
    "ui/albumpage/AndroidAlbumPage.kt:AlbumPageOverlays": SEVERAL,
    "ui/albumpage/AndroidAlbumMenu.kt:AlbumMenuItems": SEVERAL,
    "ui/albumpage/AndroidAlbumMenu.kt:RatingMenuItems": SEVERAL,
    "ui/albumpage/AndroidAlbumRate.kt:AlbumRatingChoices": SEVERAL,
    "ui/albumpage/AndroidLightbox.kt:GalleryContent": SEVERAL,
    "ui/albumpage/AndroidLightbox.kt:GalleryPager": SEVERAL,
    "ui/components/AccountFields.kt:AndroidS3KeyFields": SEVERAL,
    "ui/components/AndroidCastRow.kt:CastReceiverDetailsRows": SEVERAL,
    "ui/components/AndroidCastRow.kt:CastReceiverMenuItems": SEVERAL,
    "ui/components/AndroidCastRow.kt:CastReceiverRows": SEVERAL,
    "ui/components/AndroidLibraryRow.kt:RowLinesRoom": SEVERAL,
    "ui/components/AndroidRow.kt:RowContent": SEVERAL,
    "ui/components/PageDeletion.kt:PageDeletionShown": SEVERAL,
    "ui/components/TrackMenu.kt:TrackMenuItems": SEVERAL,
    "ui/credits/DetailsRows.kt:DetailsCredits": SEVERAL,
    "ui/credits/DetailsRows.kt:DetailsRow": SEVERAL,
    "ui/credits/DetailsRows.kt:DetailsWorks": SEVERAL,
    "ui/library/AndroidLibraryHeader.kt:AndroidLibraryViewMenu": SEVERAL,
    "ui/library/ArtistEditing.kt:ArtistMenuItems": SEVERAL,
    "ui/library/AndroidHistoryPage.kt:WhoseMenuItems": SEVERAL,
    "ui/library/AndroidLibraryMoreMenu.kt:LibraryMoreMenuItems": SEVERAL,
    "ui/library/ViewSortItems.kt:SortItems": SEVERAL,
    "ui/library/ViewSortItems.kt:ViewSortItems": SEVERAL,
    "ui/library/ViewSortItems.kt:AlbumSortItems": SEVERAL,
    "ui/library/ViewSortItems.kt:ArtistSortItems": SEVERAL,
    "ui/library/ViewSortItems.kt:ComposerSortItems": SEVERAL,
    "ui/library/PersonLinking.kt:SearchAnswer": SEVERAL,
    "ui/library/AndroidPersonLightbox.kt:PersonLightboxPager": SEVERAL,
    "ui/library/AndroidLibraryAvatarMenu.kt:PersonMenuItems": SEVERAL,
    "ui/library/AndroidPlaylistsMenu.kt:PlaylistOptionsItems": SEVERAL,
    "ui/library/AndroidPictureViewer.kt:ViewerActions": SEVERAL,
    "ui/library/AndroidLibraryPersonPictures.kt:KeptPictureGrid": SEVERAL,
    "ui/library/AndroidLibraryPersonPictures.kt:AndroidLibraryPersonPictures": SEVERAL,
    "ui/library/PersonSourceMenu.kt:LinksMenuItems": SEVERAL,
    "ui/library/PersonSourceMenu.kt:MenuFrame": SEVERAL,
    "ui/library/PersonSourceMenu.kt:TextMenuItems": SEVERAL,
    "ui/library/PersonSourcePictures.kt:SourcePictures": SEVERAL,
    "ui/library/PersonSourcePictures.kt:SourceSections": SEVERAL,
    "ui/welcome/AndroidWelcomeLibraryList.kt:LibraryMenuItems": SEVERAL,
    "ui/welcome/BootstrapStatusLines.kt:StatusLines": SEVERAL,
    "ui/welcome/CodeScreen.kt:CodeButtons": SEVERAL,
    "ui/welcome/BootstrapStatusLines.kt:SpinnerUnlessCounting": SEVERAL,
    "ui/welcome/AndroidWelcomeJoinWaiting.kt:JoinSteps": SEVERAL,
    "ui/welcome/RunningProgress.kt:CancelWhileAllowed": SEVERAL,
    "ui/welcome/AndroidWelcomeLibraryDetails.kt:LibraryDetailsRows": SEVERAL,
    "ui/welcome/RunningProgress.kt:RunningLines": SEVERAL,
    "ui/welcome/RestoreForms.kt:RestoreAction": SEVERAL,
    "ui/playback/AndroidFullPlayer.kt:ExpandedSeekSection": SEVERAL,
    "ui/playback/AndroidFullPlayer.kt:ExpandedTrackInfo": SEVERAL,
    "ui/playback/AndroidNowPlayingBar.kt:NowPlayingBarControls": SEVERAL,
    "ui/playback/AndroidNowPlayingBarContainer.kt:NowPlayingTransportButtons": SEVERAL,
    "ui/playback/CastButton.kt:CastPickerContent": SEVERAL,
    "ui/playback/CastButton.kt:PickerFailures": SEVERAL,
    "ui/settings/AndroidRestoreCode.kt:CodeBox": SEVERAL,
    "ui/settings/AndroidRestoreCode.kt:Notes": SEVERAL,
    "ui/settings/AdminChanges.kt:AdminChangeRows": SEVERAL,
    "ui/settings/AndroidSettingsInvite.kt:InviteChoices": SEVERAL,
    "ui/settings/AndroidSettingsInvite.kt:S3InviteFields": SEVERAL,
    "ui/settings/AndroidInvite.kt:InviteGranting": SEVERAL,
    "ui/settings/AndroidSettingsLibrary.kt:LibraryReadFailures": SEVERAL,
    "ui/settings/PictureRows.kt:PictureRows": SEVERAL,
    "ui/settings/RatingSystemsCard.kt:RatingSystemsCard": SEVERAL,
    "ui/settings/SettingsPlayOn.kt:SettingsPlayOn": SEVERAL,
    "ui/settings/AndroidSettingsPlayback.kt:LoudnessChoices": SEVERAL,
    "ui/settings/AndroidSettingsStorage.kt:BeforeResetSection": SEVERAL,
    "ui/settings/AndroidSettingsStorage.kt:CacheSection": SEVERAL,
    "ui/settings/AndroidSettingsStorage.kt:PinnedSection": SEVERAL,
    "ui/settings/SyncStorageRows.kt:AndroidCloudHome": SEVERAL,
    "ui/settings/SyncStorageRows.kt:CloudFolderRows": SEVERAL,
    "ui/settings/SyncStorageRows.kt:OpenFolderRow": SEVERAL,
    "ui/settings/AndroidSettingsTransfers.kt:WifiOnlyRows": SEVERAL,
    "ui/tracks/AndroidPlaylistsAddToPlaylist.kt:PlaylistAddRows": SEVERAL,
}

# Android's View classes that the app's View classes extend.
FRAMEWORK_VIEWS = {
    "View",
    "ViewGroup",
    "FrameLayout",
    "LinearLayout",
    "TextView",
    "ImageView",
}

POSITION_CALLBACKS = {"onSizeChanged", "onGloballyPositioned", "onPlaced"}

DECLARATION_MODIFIERS = {
    "internal",
    "private",
    "public",
    "protected",
    "inline",
    "override",
    "open",
    "abstract",
}


def skip_annotation(tokens: list[Token], pairs: dict[int, int], index: int) -> int:
    """The index after the annotation whose `@` is at `index`."""
    index += 2
    while index + 1 < len(tokens) and tokens[index].text == ".":
        index += 2
    if index < len(tokens) and tokens[index].text == "(":
        index = pairs[index] + 1
    return index


def composable_functions(
    tokens: list[Token], pairs: dict[int, int]
) -> list[tuple[str, int, int, int]]:
    """Each composable function that emits UI: its name, the index of its
    `fun`, and the first and last index of its body. A composable that
    declares a return type returns a value and emits no UI."""
    found = []
    for index, token in enumerate(tokens[:-1]):
        if token.text != "@" or tokens[index + 1].text != "Composable":
            continue
        at = skip_annotation(tokens, pairs, index)
        while at < len(tokens):
            if tokens[at].text == "@":
                at = skip_annotation(tokens, pairs, at)
            elif tokens[at].text in DECLARATION_MODIFIERS:
                at += 1
            else:
                break
        if at >= len(tokens) or tokens[at].text != "fun":
            continue
        opening = at + 1
        while opening < len(tokens) and tokens[opening].text != "(":
            opening += 1
        name = tokens[opening - 1].text
        after = pairs[opening] + 1
        if after >= len(tokens):
            continue
        if tokens[after].text == "{":
            found.append((name, at, after, pairs[after]))
        elif tokens[after].text == "=" and name[:1].isupper():
            # An expression body returns its expression's value. Compose
            # names a composable that emits UI in PascalCase, and one that
            # returns a value in camelCase.
            end = after + 1
            while end < len(tokens):
                if tokens[end].text in ("(", "[", "{"):
                    end = pairs.get(end, end)
                if end + 1 >= len(tokens) or tokens[end + 1].newline:
                    break
                end += 1
            found.append((name, at, after, min(end, len(tokens) - 1)))
    return found


def counts_layout(lines: list[str], first: int, last: int, name: str) -> bool:
    """Whether lines `first` to `last` (1-based) end a modifier chain with
    `.countsLayout("<name>")`."""
    text = "\n".join(lines[first - 1 : last])
    pattern = rf'\.countsLayout\(\s*"{re.escape(name)}"\s*\)(?!\s*\??\.)'
    return re.search(pattern, text) is not None


def delegates(tokens: list[Token], first: int, last: int, name: str) -> bool:
    """Whether tokens `first` to `last` call `name`: the body of an overload
    that passes its modifier to another overload of the same name."""
    return any(
        tokens[index].text == name
        and tokens[index + 1].text == "("
        and tokens[index - 1].text not in (".", "fun")
        for index in range(first, last)
    )


def view_classes(
    tokens: list[Token], pairs: dict[int, int]
) -> list[tuple[str, int, int, int]]:
    """Each class that extends one of Android's View classes: its name, the
    index of `class`, and the first and last index of its body."""
    found = []
    for index, token in enumerate(tokens[:-1]):
        if token.text != "class" or tokens[index + 1].kind != "id":
            continue
        at = index + 2
        if at < len(tokens) and tokens[at].text == "<":
            depth = 0
            while at < len(tokens):
                depth += {"<": 1, ">": -1}.get(tokens[at].text, 0)
                at += 1
                if depth == 0:
                    break
        while at < len(tokens) and tokens[at].text in DECLARATION_MODIFIERS | {
            "constructor"
        }:
            at += 1
        if at < len(tokens) and tokens[at].text == "@":
            at = skip_annotation(tokens, pairs, at)
        if at < len(tokens) and tokens[at].text == "(":
            at = pairs[at] + 1
        if at >= len(tokens) or tokens[at].text != ":":
            continue
        brace = at
        extends_view = False
        while brace < len(tokens) and tokens[brace].text not in ("{", "class"):
            if (
                tokens[brace].text in FRAMEWORK_VIEWS
                and brace + 1 < len(tokens)
                and tokens[brace + 1].text == "("
            ):
                extends_view = True
            if tokens[brace].text in ("(", "["):
                brace = pairs[brace]
            brace += 1
        if extends_view and brace < len(tokens) and tokens[brace].text == "{":
            found.append((tokens[index + 1].text, index, brace, pairs[brace]))
    return found


def calls(tokens: list[Token], first: int, last: int, name: str) -> bool:
    """Whether tokens `first` to `last` hold `<name>(this)`."""
    wanted = [name, "(", "this", ")"]
    return any(
        [token.text for token in tokens[index : index + 4]] == wanted
        for index in range(first, last)
    )


def problems_in(
    source: str, relative: str
) -> tuple[list[tuple[int, str]], set[str]]:
    """Each problem in `source`, with its line, and the keys of the
    composables it declares."""
    tokens = tokenize(source, "kotlin")
    pairs = bracket_pairs(tokens)
    lines = source.split("\n")
    local = relative.removeprefix(SOURCES)
    found = []
    keys = set()
    glance = any(token.text == "GlanceModifier" for token in tokens)
    for name, fun, first, last in composable_functions(tokens, pairs):
        if glance:
            continue
        key = f"{local}:{name}"
        keys.add(key)
        counted = counts_layout(lines, tokens[first].line, tokens[last].line, name)
        if key in COMPOSITION_ONLY:
            # An overload that passes its arguments to another overload of the
            # name counts nothing, so it is as composition-only as that one.
            if counted:
                found.append(
                    (
                        tokens[fun].line,
                        f"{name} counts its composition alone "
                        "(COMPOSITION_ONLY), so it has no "
                        f'`.countsLayout("{name}")`',
                    )
                )
        elif not counted and not delegates(tokens, first, last, name):
            found.append(
                (
                    tokens[fun].line,
                    f'{name} does not end its root node\'s modifier chain with `.countsLayout("{name}")`',
                )
            )
    for name, start, first, last in view_classes(tokens, pairs):
        for counter, override in (
            ("countsViewMeasure", "onMeasure"),
            ("countsViewLayout", "onLayout"),
        ):
            if not calls(tokens, first, last, counter):
                found.append(
                    (
                        tokens[start].line,
                        f"{name} does not call `{counter}(this)` from its `{override}`",
                    )
                )
    for index, token in enumerate(tokens[1:], start=1):
        before = tokens[index - 1].text
        if (
            token.text in POSITION_CALLBACKS
            and before not in ("fun", "@")
            and not (before == "." and tokens[index - 2].text == "super")
        ):
            counted = "counts" + token.text[0].upper() + token.text[1:]
            found.append(
                (
                    token.line,
                    f"`{token.text}` runs an action that nothing counts; use "
                    f"`{counted}` from fm.bae.app.ui.work, which counts each run",
                )
            )
    return found, keys


def check(
    root: Path, names: list[str] | None = None, package: Package | None = None
) -> list[str]:
    """The problems in the app's tracked Kotlin files, or in `names` alone.
    A check of every file also refuses a COMPOSITION_ONLY entry that names
    no composable."""
    violations = []
    keys: set[str] = set()
    for relative in names if names else listed_files(root, SOURCES):
        if not relative.startswith(SOURCES) or not relative.endswith(".kt"):
            continue
        path = root / relative
        if not path.is_file():
            continue
        found, declared = problems_in(path.read_text(), relative)
        keys |= declared
        for line, problem in found:
            violations.append(
                f"{relative}:{line}: {problem}: the Android app counts the "
                "work of each composable and View class"
            )
    if not names:
        for entry in sorted(set(COMPOSITION_ONLY) - keys):
            if package is not None and not package.holds(SOURCES + entry.rsplit(":", 1)[0]):
                continue
            violations.append(
                "scripts/check-composables-count-work.py: COMPOSITION_ONLY "
                f"names {entry}, which is no composable"
            )
    return violations


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).absolute().parent.parent,
        help="repository root",
    )
    parser.add_argument(
        "files",
        nargs="*",
        help="repo-relative files to check; every tracked file when none",
    )
    add_package_arguments(parser)
    args = parser.parse_args()
    violations = check(args.root, args.files, package_of(args))
    for violation in violations:
        print(violation)
    return 1 if violations else 0


if __name__ == "__main__":
    sys.exit(main())
