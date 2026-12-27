package fm.bae.app.ui.work

/** An interaction that a work budget counts, one entry of [Interaction] or [QueueInteraction]. */
sealed interface BudgetedInteraction {
    val countsWork: Boolean get() = true
}

/**
 * An interaction the person has with the app, which one interaction test performs. Its test checks what the screen
 * shows and, when [countsWork] holds, the work the interaction took against its budget.
 *
 * A play's interaction that a test on the real core performs counts no work: playback writes that the track loads
 * and then that it plays, and whether core reads the library between those two writes depends on the machine, so the
 * same play composes the transport two or three times. On a fake core a play counts work like any interaction.
 */
enum class Interaction(
    override val countsWork: Boolean = true,
) : BudgetedInteraction {
    /** A click on an album's card in the library opens the album's detail. */
    OPEN_ALBUM_DETAIL,

    /** The person's menu in the library's header opens Settings. */
    OPEN_SETTINGS,

    /** The Appearance row in Settings opens the Appearance page. */
    OPEN_APPEARANCE,

    /** The Playback row in Settings opens the Playback page. */
    OPEN_PLAYBACK,

    /** The About row in Settings opens the About page. */
    OPEN_ABOUT,

    /** The Transfers row in Settings opens the Transfers screen. */
    OPEN_TRANSFERS,

    /** Back from a Settings page shows the Settings list. */
    BACK_FROM_SETTINGS_PAGE,

    /** The Theme row's dialog sets the theme. */
    SET_THEME,

    /** The Tone row's dialog sets the surface tone. */
    SET_TONE,

    /** A swatch sets the accent. */
    SET_ACCENT,

    /** The switch turns pausing between sides and discs on or off. */
    TOGGLE_PAUSE_BETWEEN_SIDES,

    /** The Resume automatically row's menu sets the length of the pause. */
    SET_RESUME_COUNTDOWN,

    /** The switch turns restoring playback on launch on or off. */
    TOGGLE_RESTORE_ON_LAUNCH,

    /** A loudness choice is selected. */
    SET_LOUDNESS,

    /** The switch turns Play on other devices on and shows the receivers. */
    TOGGLE_PLAY_ON,

    /** The switch turns Play on other devices off and hides the receivers. */
    TOGGLE_PLAY_OFF,

    /** The Convert to row's menu sets the format for tracks a receiver can't play. */
    SET_CAST_CONVERSION,

    /** Pair with a PIN, after which the AirPlay receiver asks for a password. */
    PAIR_AIRPLAY_PIN_THEN_PASSWORD,

    /** Pair with a PIN that the AirPlay receiver refuses. */
    PAIR_AIRPLAY_REFUSED_PIN,

    /** The switch turns pinning over Wi-Fi only on or off. */
    TOGGLE_WIFI_ONLY,

    /** The Pins at once row's dialog sets how many pins run at once. */
    SET_PINS_AT_ONCE,

    /** The Storage row in Settings opens the Storage screen. */
    OPEN_STORAGE,

    /** The Keep up to row's dialog sets how much audio the cache keeps. */
    SET_CACHE_LIMIT,

    /** The switch turns the question before unpinning on or off. */
    TOGGLE_ASK_BEFORE_UNPINNING,

    /** The Releases row on the Storage screen opens the list of releases. */
    OPEN_RELEASES,

    /** A sync adds a release above the releases on screen, and the list keeps its top release where it is. */
    SYNC_ROW_ABOVE_THE_RELEASES,

    /** A filter on the releases list changes which releases it lists. */
    FILTER_RELEASES,

    /** The Library row in Settings opens the Library page. */
    OPEN_LIBRARY_SETTINGS,

    /** The name row on the Library page renames the library. */
    RENAME_LIBRARY,

    /** A rating row on the Library page sets how the library rates. */
    SET_RATING_SYSTEM,

    /** The Sync row on the Library page opens the Sync page. */
    OPEN_SYNC_FROM_LIBRARY,

    /** The People and devices row on the Library page opens People and devices. */
    OPEN_PEOPLE,

    /** Dismiss on a finished change removes it from the changes box. */
    DISMISS_ADMIN_CHANGE,

    /** The Name row on People and devices renames the person. */
    RENAME_PERSON,

    /** The Listening history row sets who sees the person's plays. */
    SET_LISTENING_HISTORY,

    /** The Devices row opens the person's devices. */
    OPEN_DEVICES,

    /** The Add device row opens the dialog that shows the code to scan. */
    ADD_DEVICE,

    /** Done closes the Add device dialog. */
    CLOSE_ADD_DEVICE,

    /** The Invite row opens the invite form. */
    OPEN_INVITE,

    /** Cancel closes the invite form. */
    CANCEL_INVITE_FORM,

    /** A role on the invite form sets the role the invited person joins in. */
    SET_INVITE_ROLE,

    /** A length on the invite form sets how long the invite stays open. */
    SET_INVITE_LIFETIME,

    /** Use my key instead on the invite form of an S3 library invites with this device's own key. */
    USE_OWN_INVITE_KEY,

    /** Create invite on the invite form makes the invite and shows its code. */
    CREATE_INVITE,

    /** Done closes the invite's dialog and leaves the invite's row on People. */
    CLOSE_INVITE,

    /** A tap on an open invite's row shows its dialog again. */
    REOPEN_INVITE,

    /** Cancel invite on the invite's dialog asks before it ends the invite. */
    ASK_TO_CANCEL_INVITE,

    /** Confirming asks core to end the invite and takes its row from People. */
    CONFIRM_INVITE_CANCEL,

    /** Details on a held invite's dialog opens the error behind its reason. */
    SHOW_HELD_INVITE_DETAILS,

    /** A tap on the row of an invite that can't be read shows its dialog, which says why. */
    OPEN_UNREAD_INVITE,

    /** Show code on the Sync page reveals the restore code. */
    SHOW_RESTORE_CODE,

    /** Hide on the Sync page masks the restore code again. */
    HIDE_RESTORE_CODE,

    /** Replace key on the Sync page opens the S3 key dialog. */
    OPEN_S3_KEY_REPLACEMENT,

    /** Cancel closes the S3 key dialog on the Sync page. */
    CANCEL_S3_KEY_REPLACEMENT,

    /** Save on the S3 key dialog of the Sync page uses the new key and says so. */
    SAVE_S3_KEY,

    /** Dismiss on the saved key's line removes it from the Sync page. */
    DISMISS_S3_KEY_LINE,

    /** Cancel closes the Keep up to dialog. */
    CANCEL_CACHE_LIMIT,

    /** The Pinned filter lists the releases this phone keeps whole. */
    FILTER_PINNED_RELEASES,

    /** The All filter lists every release again. */
    FILTER_ALL_RELEASES,

    /** The Pinning line of the Activity sheet opens the Pinning screen. */
    OPEN_PINNING,

    /** Resume on the Pinning screen lets the queued pins run. */
    RESUME_PINNING,

    /** The close button on a queued row takes the pin out of the queue. */
    CANCEL_PIN,

    /** A count under Pins at once on the Pinning screen sets how many pins run at once. */
    SET_PINS_AT_ONCE_ON_PINNING,

    /** Back from the Pinning screen shows the library screen. */
    BACK_FROM_PINNING,

    /** Choosing Libraries in the library screen's ⋮ menu opens the Libraries screen. */
    OPEN_LIBRARIES,

    /** A tap on another library on the Libraries screen opens it in place of the open one. */
    SWITCH_LIBRARY,

    /** Tapping a library on the welcome opens it. */
    OPEN_WELCOME_LIBRARY,

    /** Choosing Remove… on the open library's row of the Libraries screen closes it, and the welcome asks. */
    LEAVE_OPEN_LIBRARY,

    /** Choosing Remove… on the open library, when its close fails, still reaches the welcome, which shows the failure. */
    FAIL_TO_CLOSE_LEFT_LIBRARY,

    /** Enter restore code on the Sync page, when the close fails, still reaches the restore, which shows the failure. */
    FAIL_TO_CLOSE_BEFORE_RESTORE,

    /** Reset on the Sync page's warning, when the close fails, still resets and opens the library, and shows the failure. */
    FAIL_TO_CLOSE_BEFORE_RESET,

    /** Choosing Remove… on the welcome asks what removing the library would lose. */
    ASK_TO_REMOVE_WELCOME_LIBRARY,

    /** Confirming the welcome's question removes the library from the device. */
    CONFIRM_LIBRARY_REMOVAL,

    /** Choosing Details… on a library's row opens a sheet with its status and storage. */
    OPEN_LIBRARY_DETAILS,

    /** Choosing Remove… on a library that is not open, on the Libraries screen, asks before removing it. */
    ASK_TO_REMOVE_OTHER_LIBRARY,

    /** Confirming the removal of a library that is not open takes its row from the Libraries screen. */
    CONFIRM_OTHER_LIBRARY_REMOVAL,

    /** Removing a busy library shows why the removal failed. */
    FAIL_OTHER_LIBRARY_REMOVAL,

    /** Cancel dismisses the removal failure and leaves the library in the list. */
    DISMISS_OTHER_LIBRARY_REMOVAL_FAILURE,

    /** Back from the Libraries screen shows the library screen. */
    BACK_FROM_LIBRARIES,

    /** A tap on Add library on the welcome that lists a library opens the sheet of ways to add one. */
    OPEN_ADD_LIBRARY,

    /** A tap on Enter code on the welcome with no library opens the dialog that takes a code. */
    OPEN_CODE_ENTRY,

    /** Continuing with text that is no restore code or invite shows the welcome's error. */
    ENTER_UNREADABLE_CODE,

    /** Continuing with another device's invite on a new phone's welcome asks for the person's name. */
    ENTER_INVITE,

    /** Asking to join with an invite shows the join waiting for the other device's approval. */
    JOIN_WITH_INVITE,

    /** Continuing with the restore code of an S3 library on a new phone's welcome asks for the storage's key. */
    ENTER_RESTORE_CODE,

    /** Typing or pasting into a restore code field groups the characters around the caret. */
    TYPE_RESTORE_CODE,

    /** Cancel on the S3 key dialog goes back to the welcome's code buttons. */
    CANCEL_S3_KEY,

    /** Add on the S3 key dialog restores the library and opens it on this phone. */
    ADD_DEVICE_WITH_RESTORE_CODE,

    /** Delete… in a saved restore code's menu asks before it deletes the code. */
    DELETE_SAVED_CODE_ASKED,

    /** Confirming the delete removes the saved restore code from the welcome. */
    DELETE_SAVED_CODE,

    /** Cancel on the delete question leaves the saved restore code listed. */
    CANCEL_SAVED_CODE_DELETE,

    /** A tap on a saved restore code that has its S3 key restores the library and opens it. */
    RESTORE_SAVED_CODE,

    /** Back on the step that asks a joining person's name returns to the welcome. */
    LEAVE_JOIN_NAME,

    /** OK on the step that says the invite ended returns to the welcome. */
    ACKNOWLEDGE_ENDED_JOIN,

    /** The heading's menu shows the artists. */
    SHOW_ARTISTS,

    /** The heading's menu shows the composers. */
    SHOW_COMPOSERS,

    /** A scroll of the artists list past the rows it has read shows the artists there. */
    SCROLL_ARTISTS,

    /** A sync adds rows above the artists on screen, and the list keeps its top row where it is. */
    SYNC_ROWS_ABOVE_THE_ARTISTS,

    /** A sync adds albums above the cards on screen, and the grid keeps its top line where it is. */
    SYNC_ALBUMS_ABOVE_THE_GRID,

    /** The heading's menu shows the albums again. */
    SHOW_ALBUMS,

    /** The library's search button opens the search field. */
    OPEN_SEARCH,

    /** The launcher's Search shortcut returns to the library with search open. */
    OPEN_SEARCH_SHORTCUT,

    /** A sort choice in the ⋮ menu sorts the albums. */
    SORT_ALBUMS,

    /** The direction item in the ⋮ menu reverses the albums' sort. */
    REVERSE_ALBUM_SORT,

    /** Group by artist in the ⋮ menu groups the albums. */
    GROUP_BY_ARTIST,

    /** A sort choice in the ⋮ menu sorts the artists. */
    SORT_ARTISTS,

    /** The direction item in the ⋮ menu reverses the artists' sort. */
    REVERSE_ARTIST_SORT,

    /** A sort choice in the ⋮ menu sorts the composers. */
    SORT_COMPOSERS,

    /** The direction item in the ⋮ menu reverses the composers' sort. */
    REVERSE_COMPOSER_SORT,

    /** Shuffle library in the ⋮ menu plays the library. */
    SHUFFLE_LIBRARY,

    /** A swipe scrolls the album grid and shrinks the heading. */
    SCROLL_ALBUMS,

    /** A tap on an artist's heading in the grouped grid opens the artist. */
    OPEN_GROUP_ARTIST,

    /** A tap on the pinned artist strip opens the artist. */
    OPEN_PINNED_ARTIST,

    /** A pull on the grid retries sync. */
    PULL_TO_RETRY_SYNC,

    /** Typing in the search field shows the results. */
    TYPE_SEARCH,

    /** Typing what nothing matches shows that there are no results. */
    TYPE_SEARCH_WITHOUT_RESULTS,

    /** Clear empties the search field. */
    CLEAR_SEARCH,

    /** The search bar's arrow closes search. */
    CLOSE_SEARCH,

    /** Back closes search. */
    BACK_FROM_SEARCH,

    /** Typing in the search field again, back from a result, adds to the query. */
    TYPE_SEARCH_AFTER_A_RESULT,

    /** A tap on an album's result opens the album. */
    OPEN_SEARCH_ALBUM,

    /** A tap on an artist's result opens the artist. */
    OPEN_SEARCH_ARTIST,

    /** Retry on a failed merge preview reads it again and shows the preview. */
    RETRY_MERGE_PREVIEW,

    /** A tap on an artist's row in the artists list opens the artist's page. */
    OPEN_ARTIST,

    /** Back on an artist's page returns to the artists list. */
    CLOSE_ARTIST,

    /** A swipe scrolls a person's page and shows the person in the bar. */
    SCROLL_PERSON,

    /** More under a person's bio shows the whole bio. */
    SHOW_MORE_BIO,

    /** A tap on the Discogs data notice under a person's bio opens its page. */
    OPEN_PERSON_DISCOGS_NOTICE,

    /** A tap on a Wikipedia link opens it at once. */
    OPEN_SITE_LINK,

    /** A tap on a link to another site asks whether to open it. */
    ASK_TO_OPEN_LINK,

    /** Cancel on the question leaves the link closed. */
    CANCEL_OPEN_LINK,

    /** Open on the question opens the link. */
    OPEN_ASKED_LINK,

    /** A tap on a Wikipedia link that no app can open says so under its row. */
    OPEN_SITE_LINK_WITH_NO_APP,

    /** Open on the question, when no app can open the link, says so under the link's row. */
    OPEN_ASKED_LINK_WITH_NO_APP,

    /** See all on a section of a person's page opens the whole section. */
    OPEN_SECTION,

    /** Back on a whole section returns to the person's page. */
    CLOSE_SECTION,

    /** A tap on an album of a whole section opens the album. */
    OPEN_ALBUM_FROM_SECTION,

    /** A tap on an album on a person's page opens the album. */
    OPEN_ALBUM_FROM_PERSON,

    /** A tap on a work on a person's page opens the work. */
    OPEN_WORK_FROM_PERSON,

    /** A sync adds a part under a work above the row on top of a person's page, which keeps that row where it is. */
    SYNC_PART_ON_A_PERSON_PAGE,

    /** A sync adds a member above the member on top of a person's page, which keeps that row where it is. */
    SYNC_MEMBER_ON_A_PERSON_PAGE,

    /** The ⋮ button of a person's page opens its menu. */
    OPEN_PERSON_OPTIONS,

    /** Edit… in a person's menu opens the editor. */
    OPEN_PERSON_EDIT,

    /** Close on the editor returns to the person's page. */
    CLOSE_PERSON_EDIT,

    /** + Add in the editor puts the typed name among the other names. */
    ADD_OTHER_NAME,

    /** Typing over another name in the editor renames it. */
    RENAME_OTHER_NAME,

    /** Remove beside another name in the editor takes it out of the list. */
    REMOVE_OTHER_NAME,

    /** Save in the editor writes the changes and returns to the page. */
    SAVE_PERSON_EDIT,

    /** A language in the editor shows that language's bio and links. */
    SWITCH_EDIT_LANGUAGE,

    /** Browse sources… in the editor opens the pictures screen. */
    OPEN_PERSON_PICTURES,

    /** Close on the pictures screen returns to the editor. */
    CLOSE_PERSON_PICTURES,

    /** Add picture… with a picked image keeps the image. */
    ADD_PERSON_PICTURE,

    /** A tap on a kept picture opens it with its actions. */
    OPEN_PERSON_PICTURE,

    /** Close on an opened picture returns to the pictures screen. */
    CLOSE_PERSON_PICTURE,

    /** Use as main makes the opened picture the main one. */
    USE_PICTURE_AS_MAIN,

    /** Remove takes the opened picture out of the kept ones. */
    REMOVE_PERSON_PICTURE,

    /** Link <catalog>… in the editor opens the screen that searches the catalog. */
    OPEN_PERSON_LINK,

    /** Typing a name on the link screen lists what the catalog finds for it. */
    SEARCH_PERSON_LINK,

    /** A tap on a match on the link screen links it and returns to the editor. */
    PICK_PERSON_LINK,

    /** Back on the link screen returns to the editor. */
    CLOSE_PERSON_LINK,

    /** A tap on a linked record's chip in the editor opens the catalog's page. */
    OPEN_LINKED_RECORD,

    /** A tap on a linked record's chip that no app can open says so under the chips. */
    OPEN_LINKED_RECORD_WITH_NO_APP,

    /** The name's source button opens its menu. */
    OPEN_NAME_MENU,

    /** The bio's source button opens its menu. */
    OPEN_BIO_MENU,

    /** The links' source button opens its menu. */
    OPEN_LINKS_MENU,

    /** A source's row in the name's menu takes its name. */
    PICK_SOURCE_NAME,

    /** A source's row in the bio's menu takes its bio. */
    PICK_SOURCE_BIO,

    /** A source's row in the links' menu takes its links. */
    PICK_SOURCE_LINKS,

    /** A tap on a source's picture opens it with Keep. */
    OPEN_SOURCE_PICTURE,

    /** Keep on a source's picture keeps it. */
    KEEP_SOURCE_PICTURE,

    /** A tap on the Discogs data notice on the pictures screen opens its page. */
    OPEN_PICTURES_DISCOGS_NOTICE,

    /** A tap on a member's row on a band's page opens the member's page. */
    OPEN_MEMBER_FROM_BAND,

    /** A tap on a band's row on a member's page opens the band's page. */
    OPEN_BAND_FROM_MEMBER,

    /** Merge… in a person's menu opens the screen that finds the other person. */
    OPEN_MERGE,

    /** Typing a name on the merge screen narrows the people it lists. */
    TYPE_MERGE_NAME,

    /** Back on the merge screen returns to the person's page. */
    CLOSE_MERGE,

    /** A tap on a person on the merge screen asks which name the merged page keeps. */
    PICK_MERGE_PERSON,

    /** A name in the merge dialog chooses the name the page keeps. */
    CHOOSE_MERGE_NAME,

    /** Cancel on the merge dialog keeps the two people apart. */
    CANCEL_MERGE,

    /** Merge on the merge dialog joins the two people's pages. */
    CONFIRM_MERGE,

    /** A tap on the person's picture in the library's header opens their menu. */
    OPEN_PERSON_MENU,

    /** Add device in the person's menu shows the code a new device scans. */
    ADD_DEVICE_FROM_MENU,

    /** Invite someone in the person's menu opens the invite form. */
    OPEN_INVITE_FROM_MENU,

    /** A tap on a composer's result opens the composer. */
    OPEN_SEARCH_COMPOSER,

    /** A tap on a work's result opens the work. */
    OPEN_SEARCH_WORK,

    /** A tap on a track's result opens its album. */
    OPEN_SEARCH_TRACK,

    /** A long press on a track's result opens its menu. */
    OPEN_SEARCH_TRACK_MENU,

    /** Play in a track result's menu plays it. */
    PLAY_SEARCH_TRACK,

    /** Go to album in a track result's menu opens its album. */
    GO_TO_SEARCH_TRACK_ALBUM,

    /** A tap on a track on an album's page plays the album from it. */
    PLAY_ALBUM_TRACK,

    /** A tap on Pause in the now-playing bar pauses the playback. */
    PAUSE_PLAYBACK,

    /** A tap on Play in the now-playing bar resumes the playback. */
    RESUME_PLAYBACK,

    /** Choosing Playlists in the person's menu opens the list of playlists. */
    OPEN_PLAYLISTS,

    /** A tap on a playlist's row in the list opens the playlist's page. */
    OPEN_PLAYLIST,

    /** A tap on Play on a playlist's page plays the playlist from its first entry. */
    PLAY_PLAYLIST,

    /** Shuffle in a playlist's options menu plays the playlist shuffled. */
    SHUFFLE_PLAYLIST,

    /** A tap on a playlist's entry plays the playlist from it. */
    PLAY_PLAYLIST_ENTRY,

    /** Remove from playlist in an entry's menu takes the entry out of the playlist. */
    REMOVE_PLAYLIST_ENTRY,

    /** Move down, a screen reader's action on an entry, moves the entry one place down. */
    MOVE_PLAYLIST_ENTRY_DOWN,

    /** Move up, a screen reader's action on an entry, moves the entry one place up. */
    MOVE_PLAYLIST_ENTRY_UP,

    /** A held playlist entry moves where the finger drags it. */
    DRAG_PLAYLIST_ENTRY,

    /** Delete playlist… in a playlist's options menu asks whether to delete the playlist. */
    ASK_DELETE_PLAYLIST,

    /** A tap on Cancel in the delete question keeps the playlist. */
    CANCEL_DELETE_PLAYLIST,

    /** A tap on Delete in the delete question deletes the playlist and returns to the list. */
    DELETE_PLAYLIST,

    /** New playlist in the Playlists list opens the dialog that makes a playlist. */
    OPEN_NEW_PLAYLIST,

    /** A tap on Everyone in the New playlist dialog chooses who sees the playlist. */
    CHOOSE_PLAYLIST_SHARING,

    /** Cancel closes the New playlist dialog and makes no playlist. */
    CANCEL_NEW_PLAYLIST,

    /** Create in the New playlist dialog makes the playlist and opens its page. */
    CREATE_PLAYLIST,

    /** Edit playlist… in a playlist's options menu opens the dialog of its name and who sees it. */
    OPEN_EDIT_PLAYLIST,

    /** Cancel closes the Edit playlist dialog and writes nothing. */
    CANCEL_EDIT_PLAYLIST,

    /** Save in the Edit playlist dialog writes the playlist's name and who sees it. */
    SAVE_PLAYLIST_EDIT,

    /** New playlist… in the Add to playlist sheet opens the dialog that makes a playlist with the track. */
    OPEN_NEW_PLAYLIST_FROM_SHEET,

    /** Add to playlist… in a track's menu opens the sheet of the person's playlists. */
    OPEN_ADD_TO_PLAYLIST,

    /** A tap on a playlist in the Add to playlist sheet adds the track to its end. */
    ADD_TRACK_TO_PLAYLIST,

    /** Choosing History in the person's menu opens History, which holds no play. */
    OPEN_HISTORY,

    /** A tap on History's choice of whose plays opens the menu of people. */
    OPEN_WHOSE_MENU,

    /** A tap on Everyone in the menu of people chooses everyone's plays. */
    CHOOSE_WHOSE_PLAYS,

    /** Choosing History in the person's menu opens History, which holds a play. */
    OPEN_HISTORY_WITH_A_PLAY,

    /** The calendar day changes while History is open, and History words its day headings again. */
    CHANGE_DAY_UNDER_HISTORY,

    /** The time zone changes while History is open, and History words its times and day headings again. */
    CHANGE_TIME_ZONE_UNDER_HISTORY,

    /** A tap on a play opens the album of its track. */
    OPEN_PLAY_ALBUM,

    /** Go to album in a play's menu opens the album of its track. */
    OPEN_PLAY_ALBUM_FROM_MENU,

    /** A tap on Next plays the next track. */
    NEXT_TRACK,

    /** A tap on Previous, soon after a track began, plays the track before it. */
    PREVIOUS_TRACK,

    /** A tap on the playing track in the bar opens the full player. */
    OPEN_FULL_PLAYER,

    /** A tap on Collapse closes the full player. */
    COLLAPSE_FULL_PLAYER,

    /** Play on an album's page plays the album. */
    PLAY_ALBUM,

    /** A tap on the playing track's row pauses it. */
    PAUSE_ON_TRACK_ROW,

    /** A tap on the paused track's row plays it on. */
    RESUME_ON_TRACK_ROW,

    /** The ⋮ on an album's page opens the album's menu. */
    OPEN_ALBUM_OPTIONS,

    /** Shuffle in the album's menu plays the album shuffled. */
    SHUFFLE_ALBUM,

    /** Play next in the album's menu queues the album. */
    PLAY_ALBUM_NEXT,

    /** Add to queue in the album's menu queues the album. */
    ADD_ALBUM_TO_QUEUE,

    /** Back on an album's page returns to the library. */
    CLOSE_ALBUM_DETAIL,

    /** A long press on a track of an album opens its menu. */
    OPEN_TRACK_MENU,

    /** Play in an album track's menu plays it. */
    PLAY_TRACK_FROM_MENU,

    /** Play next in an album track's menu queues it. */
    PLAY_TRACK_NEXT,

    /** Add to queue in an album track's menu queues it. */
    ADD_TRACK_TO_QUEUE,

    /** Credits in an album track's menu opens its credits. */
    OPEN_TRACK_CREDITS,

    /** Rate in the album's menu opens the sheet of stars. */
    OPEN_RATING_SHEET,

    /** A choice of stars in the sheet rates the album. */
    RATE_ALBUM,

    /** Clear rating in the sheet takes the album's stars off. */
    CLEAR_ALBUM_RATING,

    /** Add heart in the album's menu hearts the album. */
    HEART_ALBUM,

    /** Remove heart in the album's menu takes the heart off. */
    UNHEART_ALBUM,

    /** Delete album… in the album's menu asks before it deletes. */
    ASK_TO_DELETE_ALBUM,

    /** Cancel on the delete question keeps the album. */
    CANCEL_DELETE_ALBUM,

    /** Delete on the delete question deletes the album and closes its page. */
    DELETE_ALBUM,

    /** Pin in the album's menu queues the release to be pinned. */
    PIN_ALBUM,

    /** Cancel on the album's page takes the queued pin off. */
    CANCEL_ALBUM_PIN,

    /** Retry on a failed pin queues the release to be pinned again. */
    RETRY_ALBUM_PIN,

    /** Cancel on a failed pin takes the pin off. */
    CANCEL_FAILED_ALBUM_PIN,

    /** Unpin in the album's menu asks before it unpins. */
    ASK_TO_UNPIN,

    /** The box on the unpin question ticks to stop the asking. */
    TICK_STOP_ASKING_TO_UNPIN,

    /** Cancel on the unpin question keeps the release pinned. */
    CANCEL_UNPIN,

    /** Unpin on the unpin question unpins the release. */
    UNPIN_ALBUM,

    /** Unpin in the album's menu unpins at once while the person is not asked. */
    UNPIN_ALBUM_WITHOUT_ASKING,

    /** The release button on an album's page opens the sheet of its releases. */
    OPEN_RELEASE_SHEET,

    /** A release in the sheet shows that release on the page. */
    PICK_RELEASE,

    /** Set as primary release in the album's menu makes the shown release the primary one. */
    SET_PRIMARY_RELEASE,

    /** A tap on the cover opens the gallery. */
    OPEN_GALLERY,

    /** Close on the gallery closes it. */
    CLOSE_GALLERY,

    /** A tap off the gallery's picture closes the gallery. */
    TAP_OFF_GALLERY_PICTURE,

    /** A swipe down closes the gallery. */
    SWIPE_GALLERY_CLOSED,

    /** A swipe across the gallery shows the next picture. */
    SWIPE_GALLERY_PICTURE,

    /** A tap on a thumbnail shows its picture. */
    PICK_GALLERY_THUMBNAIL,

    /** A double tap zooms the gallery's picture. */
    ZOOM_GALLERY_PICTURE,

    /** A tap on the gallery's Discogs data notice. */
    OPEN_GALLERY_DISCOGS_NOTICE,

    /** A tap on a composer's row in the composers list opens the composer's page. */
    OPEN_COMPOSER,

    /** Back on a composer's page returns to the composers list. */
    CLOSE_COMPOSER,

    /** A swipe scrolls the composers list and shrinks the heading. */
    SCROLL_COMPOSERS,

    /** A pull on the composers list retries sync. */
    PULL_TO_RETRY_SYNC_ON_COMPOSERS,

    /** A tap on a part on a person's page opens the work it is part of. */
    OPEN_PART_FROM_PERSON,

    /** A tap on a part in an album's details opens the work it is part of. */
    OPEN_PART_FROM_DETAILS,

    /** A tap on a catalog link in an album's details that no app can open says so under its row. */
    OPEN_CATALOG_LINK_WITH_NO_APP,

    /** A tap on the Discogs data notice in an album's details opens the Discogs page. */
    OPEN_DISCOGS_NOTICE,

    /** A tap on the Discogs data notice that no app can open says so under the notice. */
    OPEN_DISCOGS_NOTICE_WITH_NO_APP,

    /** See all on the Works section of a person's page lists every work. */
    OPEN_WORKS_SECTION,

    /** Back on a work's page returns to the page before it. */
    CLOSE_WORK,

    /** A swipe scrolls a work's page and shows the work in the bar. */
    SCROLL_WORK,

    /** A tap on a part on a work's page opens the part's page. */
    OPEN_WORK_PART,

    /** A tap on a release on a work's page opens its album. */
    OPEN_ALBUM_FROM_WORK,

    /** A tap on a recording on a work's page opens its album. */
    OPEN_RECORDING,

    /** A long press on a recording opens its menu. */
    OPEN_RECORDING_MENU,

    /** Play in a recording's menu plays it. It counts no work, as a play. */
    PLAY_RECORDING,

    /** Play next in a recording's menu puts it at the front of Up next. */
    PLAY_RECORDING_NEXT,

    /** Add to queue in a recording's menu puts it at the end of Up next. */
    QUEUE_RECORDING,

    /** Add to playlist… in a recording's menu opens the sheet of the person's playlists. */
    OPEN_ADD_RECORDING_TO_PLAYLIST,

    /** Credits in a recording's menu shows the track's credits. */
    OPEN_RECORDING_CREDITS,

    /** Go to album in a recording's menu opens its album. */
    GO_TO_RECORDING_ALBUM,

    /** Reset from cloud on the screen that offers it shows the reset's warning. */
    OPEN_RESET_WARNING,

    /** Cancel on the reset's warning leaves the reset offered. */
    CANCEL_RESET,

    /** Reset on the warning loads the library from storage again and opens it. */
    CONFIRM_RESET,

    /** Details on the screen that offers a reset shows why the library did not open. */
    SHOW_OPEN_FAILURE_DETAILS,

    /** Back on the screen that offers a reset returns to the open library. */
    LEAVE_RESET_OFFERED,

    /** Finish reset from cloud on a reset that stopped partway finishes it and opens the library. */
    FINISH_RESET,

    /** Back on a reset that stopped partway returns to the open library. */
    LEAVE_RESET_UNFINISHED,

    /** Finish removing on a removal that stopped partway removes the library. */
    FINISH_REMOVAL,

    /** Cancel on a removal that stopped partway returns to the open library. */
    CANCEL_FINISH_REMOVAL,

    /** Back on a removal that stopped partway returns to the open library. */
    LEAVE_DELETION_UNFINISHED,

    /** Details on the screen of a library that did not open shows why. */
    SHOW_FAILED_SCREEN_DETAILS,

    /** Back on a restore that stopped partway leaves the library waiting for it. */
    LEAVE_RESTORE_UNFINISHED,

    /** Restore with the person's code on a restore that stopped partway finishes it. */
    FINISH_RESTORE_WITH_CODE,

    /** Retry after a library did not open opens it. */
    RETRY_OPEN,

    /** Retry on the screen for a removal's remaining files deletes them and opens another library. */
    RETRY_REMAINING_FILES,

    /** Retry on the screen of a failed library listing lists again and opens a library. */
    RETRY_LIBRARY_LISTING,

    /** Retry on a reset that failed resets again, without the warning, and opens the library. */
    RETRY_RESET,

    /** Sign in again on a refused reset signs in, resets without the warning and opens the library. */
    SIGN_IN_AGAIN_RESET,

    /** Sign in again on a reset that stopped partway signs in, finishes it and opens the library. */
    SIGN_IN_AGAIN_UNFINISHED_RESET,

    /** A tap on a person's row on People opens their page. */
    OPEN_MEMBER_PAGE,

    /** Make admin on a member's page makes them an admin. */
    MAKE_ADMIN,

    /** Make member on an admin's page makes them a member. */
    MAKE_MEMBER,

    /** Remove from library on a person's page asks first. */
    ASK_TO_REMOVE_PERSON,

    /** Cancel closes the question about removing a person. */
    CANCEL_PERSON_REMOVAL,

    /** Remove on the question removes the person and returns to People. */
    CONFIRM_PERSON_REMOVAL,

    /** Remove… in a device's menu asks first. */
    ASK_TO_REMOVE_DEVICE,

    /** Cancel closes the question about removing a device. */
    CANCEL_DEVICE_REMOVAL,

    /** Remove on the question removes the device from Your devices. */
    CONFIRM_DEVICE_REMOVAL,

    /** Not yet closes a removed device's step at the provider. */
    PUT_OFF_CUT_OFF,

    /** I cut off this device confirms the cut-off and closes the step. */
    CONFIRM_CUT_OFF,

    /** I cut off this device, before the removal has synced, asks to retry. */
    CONFIRM_CUT_OFF_TOO_EARLY,

    /** Retry, after the removal has synced, confirms the cut-off. */
    RETRY_CUT_OFF,

    /** Not yet closes the question about retrying a cut-off. */
    PUT_OFF_CUT_OFF_RETRY,

    /** Close closes the step at the provider of another person's device. */
    CLOSE_PROVIDER_STEP,

    /** Approve on a join request lets the person in. */
    APPROVE_JOIN_REQUEST,

    /** Decline on a join request ends the invite. */
    DECLINE_JOIN_REQUEST,

    /** Back on a join request closes its dialog and keeps the request. */
    CLOSE_JOIN_REQUEST,

    /** A tap on the row of an invite with a request opens the request again. */
    REOPEN_JOIN_REQUEST,

    /** Picture opens the photo picker, and the picture picked becomes the person's. */
    SET_PICTURE,

    /** Remove picture clears the person's picture. */
    REMOVE_PICTURE,
}
