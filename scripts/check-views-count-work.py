#!/usr/bin/env python3
"""Refuse a View struct of the Mac app, the iOS app or BaeKit that does not
count its SwiftUI work.

Every struct in the Mac app's sources (apps/bae-macos/bae/Modules), the iOS app's
(apps/bae-ios/bae/Modules) and BaeKit's (apps/BaeKit/Sources) that conforms to
`View` declares `@CountsBody(<its name>.self) private var countsBody`, which
in debug builds counts each run of the view's body when the body reads it, and
its body ends with `.countsLayout(countsBody)`, which counts each size,
placement and alignment question SwiftUI asks the views the body builds. A
test then holds a view to a budget of work. Each body reads the property
once.

The views in BODY_ONLY count their body runs only: the layout that counts
wraps each view of a body, and the parent of each of those views reads
something of it that the wrapper hides, or the wrapper changes what the
window builds, or the body is one equatable view, which counts the same
questions itself, or one view that counts its own work. Such a body opens
with `let _ = countsBody`, which swiftlint allows only under its exception
comment for that one line. The check reads the tracked Swift files there, or
the files named as arguments.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from app_folders import BAEKIT, IOS, MAC as APP
from source_tokens import (
    Package,
    Token,
    add_package_arguments,
    listed_files,
    package_of,
    tokenize,
)

SOURCES = (APP, IOS, BAEKIT)

SECTION = "its body is a section, whose header the form or list draws"
GRID_ROW = "its body is a grid row, which its grid places"
OWN_ROW = "its body is a row that places itself in the settings box"
JOINED_ROWS = (
    "its body is a settings row and the row that joins it, whose join the box "
    "reads"
)
MENU_ITEMS = "its body is the items of a menu, which UIKit builds and SwiftUI never lays out"
MOVING_ROW = (
    "its body is a row of a list whose rows move, which the list reads one "
    "row at a time"
)
MOVING_ROWS = (
    "its body is the rows of a list that move, and the counting layout around "
    "them hides their move from the list"
)
ONE_FACE = (
    "its body is one equatable view, whose own count counts the same size, "
    "placement and alignment questions"
)
ONE_COUNTED_VIEW = (
    "its body is one view that counts its own work, so a counting layout "
    "around it adds a layer that only counts"
)
HOSTED_ROOT = (
    "its body is the root of a hosting view, and the counting layout there "
    "could change what the window builds"
)

# Each view, by file and name, that counts its body runs only, with what its
# parent reads of its body.
BODY_ONLY = {
    f"{BAEKIT}BaeKitViews/AppearanceControls.swift:AppearanceControls": OWN_ROW,
    f"{BAEKIT}BaeKitViews/CastTranscodeFormatPicker.swift:CastTranscodeFormatPicker": (
        OWN_ROW
    ),
    f"{BAEKIT}BaeKitViews/CloudProviderConnectedSection.swift:"
    "CloudProviderConnectedSection": OWN_ROW,
    f"{BAEKIT}BaeKitViews/CloudProviderConnectedSection.swift:"
    "OpenFolderInBrowserRow": OWN_ROW,
    f"{BAEKIT}BaeKitViews/KeptListRows.swift:KeptListRows": MOVING_ROWS,
    f"{BAEKIT}BaeKitViews/MacRestoreCode.swift:MacRestoreCode": SECTION,
    f"{BAEKIT}BaeKitViews/MacLayer.swift:ModalHosted": (
        "its body is the root of a hosting view, and the counting layout there "
        "makes the album grid build its cards again on a resize"
    ),
    f"{BAEKIT}BaeKitViews/MacRow.swift:MacRow": OWN_ROW,
    f"{BAEKIT}BaeKitViews/MacSection.swift:MacSection": SECTION,
    f"{BAEKIT}BaeKitViews/PauseBetweenSidesToggle.swift:PauseBetweenSidesToggle": (
        OWN_ROW
    ),
    f"{BAEKIT}BaeKitViews/SidePauseCountdownPicker.swift:SidePauseCountdownPicker": (
        OWN_ROW
    ),
    f"{BAEKIT}BaeKitViews/TransferConcurrencyPicker.swift:TransferConcurrencyPicker": (
        OWN_ROW
    ),
    f"{BAEKIT}BaeKitViews/WelcomeListingsScope.swift:WelcomeListingsScope": (
        ONE_COUNTED_VIEW
    ),
    f"{IOS}IosComponents/IosFullPlayer.swift:IosFullPlayer": HOSTED_ROOT,
    f"{IOS}IosComponents/IosNavBar.swift:IosBarSubjectTitleContent": HOSTED_ROOT,
    f"{IOS}IosComponents/IosTrackMore.swift:IosTrackMenuItems": MENU_ITEMS,
    f"{IOS}IosLibrary/IosLibraryScreenContainer.swift:IosLibraryMoreMenu": MENU_ITEMS,
    f"{IOS}IosLibrary/IosAlbumPageContent.swift:AlbumPageHead": ONE_FACE,
    f"{IOS}IosLibrary/IosAlbumMenu.swift:IosAlbumMenu": ONE_FACE,
    f"{IOS}IosLibrary/IosAlbumPageContent.swift:AlbumPlayButton": ONE_COUNTED_VIEW,
    f"{IOS}IosComponents/IosInviteFields.swift:InviteChoice": ONE_COUNTED_VIEW,
    f"{IOS}IosLibrary/TrackRow.swift:TrackRow": MOVING_ROW,
    f"{IOS}IosComponents/IosTrackRow.swift:IosTrackRow": MOVING_ROW,
    f"{IOS}IosPlayback/IosPlaybackQueue.swift:QueueLaneRows": MOVING_ROWS,
    f"{IOS}IosPlayback/IosPlaybackQueue.swift:QueuedTrack": MOVING_ROW,
    f"{IOS}IosPlayback/IosPlaybackQueue.swift:UpNextHeading": ONE_COUNTED_VIEW,
    f"{IOS}IosPlayback/IosPlaybackQueue.swift:PlayingFromHeading": ONE_COUNTED_VIEW,
    f"{IOS}IosComponents/IosAlbumGrid.swift:IosAlbumGrid": (
        "its lazy grid is nested in the grouped grid's lazy stack, where the "
        "counting layout around it makes it build no tiles past the first artist's"
    ),
    f"{IOS}IosLibrary/IosLibraryAlbums.swift:AlbumTiles": MOVING_ROWS,
    f"{IOS}IosLibrary/IosLibraryAlbums.swift:GroupedSection": (
        "its body is a section whose heading the scroll view pins"
    ),
    f"{IOS}IosSettings/IosSettingsStorage.swift:BeforeResetSection": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}ImportWindow/ImportListSplit.swift:SplitRoot": HOSTED_ROOT,
    f"{APP}bae/MacSearchCardContainer.swift:MacSearchCardContainer": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}ReleaseEditing/MacPeoplePicker.swift:MacFoundPeople": MOVING_ROWS,
    f"{APP}ReleaseEditing/MacReleaseEditor.swift:ReleaseEditorActionControls": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}ReleaseEditing/MacReleaseIdentity.swift:AlbumArtistLine": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}ReleaseEditing/ReleaseTextField.swift:ReleaseTextField": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}SettingsWindow/MacSettingsSubsonic.swift:SubsonicField": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}LibraryKit/PictureGallery/MacPictureViewer.swift:"
    "MacKeepSourcePictureButton": ONE_COUNTED_VIEW,
    f"{APP}MacComponents/MacDisclosure.swift:MacDisclosure": SECTION,
    f"{APP}MacComponents/QueueAddBadge.swift:QueueAddBadge": (
        "its badge pops in and out with an animation of its own"
    ),
    f"{APP}MacComponents/MacFactsGrid.swift:MacFact": GRID_ROW,
    f"{APP}MacComponents/MacRadioRow.swift:MacRadioRow": OWN_ROW,
    f"{APP}MacComponents/MacSheetFooter.swift:MacSheetFooter": (
        "its body is the block footer of the sheet's form"
    ),
    f"{APP}MacComponents/MacTextField.swift:MacTextField": GRID_ROW,
    f"{APP}LibraryBrowse/MacPersonSection.swift:MacPersonSection": SECTION,
    f"{APP}SettingsWindow/PresetBitDepthRow.swift:PresetBitDepthRow": OWN_ROW,
    f"{APP}SettingsWindow/PresetBitrateRow.swift:PresetBitrateRow": OWN_ROW,
    f"{APP}SettingsWindow/AdminChangesSection.swift:AdminChangesSection": (
        SECTION
    ),
    f"{APP}SettingsWindow/FormerDevicesDisclosure.swift:"
    "FormerDevicesDisclosure": SECTION,
    f"{APP}SettingsWindow/MacSettingsSaveAs.swift:FormatsSection": SECTION,
    f"{APP}SettingsWindow/MacSettingsImport.swift:MacImportCatalogs": SECTION,
    f"{APP}SettingsWindow/MacSettingsImport.swift:MacCatalogServerSection": (
        SECTION
    ),
    f"{APP}SettingsWindow/MacSettingsStorage.swift:AskBeforeUnpinningRow": (
        OWN_ROW
    ),
    f"{APP}SettingsWindow/MacSettingsStorage.swift:BeforeResetSection": SECTION,
    f"{APP}SettingsWindow/MacSettingsStorage.swift:PinnedLocalReleasesNote": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}SettingsWindow/MacSettingsTransfers.swift:PauseSwitch": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}SettingsWindow/MacSettingsLibrary.swift:LibraryRestoreCodeSection": (
        SECTION
    ),
    f"{APP}SettingsWindow/MacSettingsLibrary.swift:SyncStateValue": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}SettingsWindow/MacCloudHome.swift:MacCloudHome": (
        "its body is the provider's rows or the section that holds them"
    ),
    f"{APP}SettingsWindow/MacKeptHere.swift:MacKeptHereContainer": SECTION,
    f"{APP}SettingsWindow/MacKeptHere.swift:MacKeptHere": SECTION,
    f"{APP}SettingsWindow/MacKeptOn.swift:MacKeptOn": SECTION,
    f"{APP}SettingsWindow/MacSettingsAutomation.swift:McpStatusNotice": OWN_ROW,
    f"{APP}SettingsWindow/MacSettingsAutomation.swift:McpStatusRow": OWN_ROW,
    f"{APP}SettingsWindow/MacSyncStatus.swift:MacSyncStatus": OWN_ROW,
    f"{APP}SettingsWindow/UndoneSetupLine.swift:UndoneSetupLine": (
        "its body is a notice that the form draws above its box"
    ),
    f"{APP}SettingsWindow/MacFieldRow.swift:MacFieldRow": (
        "its body sets the inset of its row in the settings box"
    ),
    f"{APP}SettingsWindow/MacSettingsPeople.swift:InviteRow": OWN_ROW,
    f"{APP}SettingsWindow/MacSettingsPeople.swift:MembershipFailureSection": (
        SECTION
    ),
    f"{APP}SettingsWindow/MacSettingsPeople.swift:PageLinkRow": OWN_ROW,
    f"{APP}SettingsWindow/MacSettingsPeople.swift:RefusedInviteRow": (
        OWN_ROW
    ),
    f"{APP}SettingsWindow/PictureRow.swift:PictureRow": OWN_ROW,
    f"{APP}SettingsWindow/RatingSystemsSection.swift:RatingSystemsSection": (
        SECTION
    ),
    f"{APP}SettingsWindow/LoudnessSection.swift:LoudnessSection": SECTION,
    f"{APP}SettingsWindow/MacSettingsPlayback.swift:CastReceiversSection": SECTION,
    f"{APP}SettingsWindow/SettingToggleRow.swift:SettingToggleRow": OWN_ROW,
    f"{APP}SettingsWindow/MacSettingsImport.swift:MacImportWhenIdentifiedSection": (
        SECTION
    ),
    f"{APP}SettingsWindow/MacSettingsImport.swift:MacImportWhenIdentifiedRows": (
        JOINED_ROWS
    ),
    f"{APP}WelcomeScreen/BootstrapCodeView.swift:AttemptDetailsSection": SECTION,
    f"{APP}WelcomeScreen/MacWelcomeAddCodeEntering.swift:CodePrimaryAction": (
        ONE_COUNTED_VIEW
    ),
    f"{APP}WelcomeScreen/MacWelcomeUnreachedNotice.swift:"
    "MacWelcomeAttemptFailure": ONE_COUNTED_VIEW,
}

LAYOUT_COUNT = [".", "countsLayout", "(", "countsBody", ")"]
BODY_READ = ["let", "_", "=", "countsBody"]


def skip_generics(tokens: list[Token], index: int) -> int:
    """The index after the generic parameters that open at `index`, or
    `index` when none do."""
    if index >= len(tokens) or tokens[index].text != "<":
        return index
    depth = 0
    while index < len(tokens):
        if tokens[index].text == "<":
            depth += 1
        elif tokens[index].text == ">":
            depth -= 1
            if depth == 0:
                return index + 1
        index += 1
    return index


def conforms_to_view(tokens: list[Token], index: int) -> bool:
    """Whether the struct whose name is at `index` lists `View` among the
    types it conforms to."""
    index = skip_generics(tokens, index + 1)
    if index >= len(tokens) or tokens[index].text != ":":
        return False
    index += 1
    while index < len(tokens) and tokens[index].text not in ("{", "where"):
        if tokens[index].kind == "id" and tokens[index].text == "View":
            return True
        index += 1
    return False


def closing(tokens: list[Token], index: int) -> int:
    """The index of the `}` that closes the `{` at `index`."""
    depth = 0
    while index < len(tokens):
        if tokens[index].text == "{":
            depth += 1
        elif tokens[index].text == "}":
            depth -= 1
            if depth == 0:
                return index
        index += 1
    return index


def members(tokens: list[Token], start: int, end: int) -> list[int]:
    """The indexes of the tokens in the braces from `start` to `end` that
    are outside every nested pair of braces."""
    found = []
    depth = 0
    for index in range(start + 1, end):
        text = tokens[index].text
        if text == "{":
            depth += 1
        elif text == "}":
            depth -= 1
        elif depth == 0:
            found.append(index)
    return found


def texts(tokens: list[Token], index: int, count: int) -> list[str]:
    return [token.text for token in tokens[index : index + count]]


def declares_counts_body(
    tokens: list[Token], indexes: list[int], name: str
) -> bool:
    """Whether the struct members at `indexes` hold
    `@CountsBody(<name>.self) ... var countsBody`."""
    wanted = ["@", "CountsBody", "(", name, ".", "self", ")"]
    for index in indexes:
        if texts(tokens, index, len(wanted)) != wanted:
            continue
        after = index + len(wanted)
        while after < len(tokens) and tokens[after].text in (
            "private",
            "fileprivate",
        ):
            after += 1
        if texts(tokens, after, 2) == ["var", "countsBody"]:
            return True
    return False


def body_span(
    tokens: list[Token], indexes: list[int]
) -> tuple[int, int] | None:
    """The braces of the struct's `var body`, among the members at
    `indexes`."""
    for index in indexes:
        if texts(tokens, index, 2) != ["var", "body"]:
            continue
        brace = index
        while brace < len(tokens) and tokens[brace].text != "{":
            brace += 1
        return brace, closing(tokens, brace)
    return None


def view_problems(tokens: list[Token], name_index: int, relative: str) -> list[str]:
    """What the View struct named at `name_index` lacks."""
    name = tokens[name_index].text
    brace = name_index
    while brace < len(tokens) and tokens[brace].text != "{":
        brace += 1
    end = closing(tokens, brace)
    indexes = members(tokens, brace, end)
    found = []
    if not declares_counts_body(tokens, indexes, name):
        found.append(
            f"{name} lacks `@CountsBody({name}.self) private var countsBody`"
        )
    span = body_span(tokens, indexes)
    if span is None:
        return found
    reads = sum(
        1
        for token in tokens[span[0] : span[1]]
        if token.kind == "id" and token.text == "countsBody"
    )
    if reads != 1:
        found.append(
            f"{name}'s body reads `countsBody` {reads} times: each read "
            "counts a run, so the body reads it once"
        )
    if f"{relative}:{name}" not in BODY_ONLY:
        if texts(tokens, span[1] - 5, 5) != LAYOUT_COUNT:
            found.append(
                f"{name}'s body does not end with `.countsLayout(countsBody)`"
            )
        return found
    if texts(tokens, span[0] + 1, 4) != BODY_READ:
        found.append(
            f"{name} counts its body runs only (BODY_ONLY), so its body opens "
            "with `let _ = countsBody`"
        )
    return found


def problems_in(tokens: list[Token], relative: str) -> list[tuple[int, str]]:
    """Each View struct's problems in `tokens`: its line and the problem."""
    found = []
    for index, token in enumerate(tokens[:-1]):
        if token.kind != "id" or token.text != "struct":
            continue
        name = tokens[index + 1]
        if name.kind != "id" or not conforms_to_view(tokens, index + 1):
            continue
        for problem in view_problems(tokens, index + 1, relative):
            found.append((token.line, problem))
    return found


def view_names(tokens: list[Token]) -> set[str]:
    return {
        tokens[index + 1].text
        for index, token in enumerate(tokens[:-1])
        if token.kind == "id"
        and token.text == "struct"
        and tokens[index + 1].kind == "id"
        and conforms_to_view(tokens, index + 1)
    }


def check(
    root: Path, names: list[str] | None = None, package: Package | None = None
) -> list[str]:
    """The problems of the View structs in the app's tracked Swift files,
    or in `names` alone. A check of every file also refuses a BODY_ONLY
    entry that names no view."""
    violations = []
    views: set[str] = set()
    for relative in names if names else listed_files(root, *SOURCES):
        if not relative.startswith(SOURCES) or not relative.endswith(".swift"):
            continue
        path = root / relative
        if not path.is_file():
            continue
        tokens = tokenize(path.read_text(), "swift")
        views.update(f"{relative}:{name}" for name in view_names(tokens))
        for line, problem in problems_in(tokens, relative):
            violations.append(
                f"{relative}:{line}: {problem}: every view counts its "
                "SwiftUI work"
            )
    if not names:
        for entry in sorted(set(BODY_ONLY) - views):
            if package is not None and not package.holds(entry.rsplit(":", 1)[0]):
                continue
            violations.append(
                f"scripts/check-views-count-work.py: BODY_ONLY names {entry}, "
                "which is no view"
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
