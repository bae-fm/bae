package fm.bae.app.ui.work

/** An interaction with pinning an album's release from its page, performed and checked as an [Interaction] is. */
enum class AlbumPinInteraction : BudgetedInteraction {
    /** Pin in the album's menu queues the release to be pinned. */
    PIN_ALBUM,

    /** Cancel on the album's page takes the queued pin off. */
    CANCEL_ALBUM_PIN,

    /** Details on a failed pin's notice shows why it failed. */
    SHOW_ALBUM_PIN_FAILURE_DETAILS,

    /** Retry on a failed pin queues the release to be pinned again. */
    RETRY_ALBUM_PIN,

    /** Retry on a pin that waits for an original queues the release to be pinned again. */
    RETRY_WAITING_ALBUM_PIN,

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

    /** Unpin on the unpin question, for a release that no longer offers it, says nothing changed. */
    UNPIN_ALBUM_THAT_RAN_ON_NOTHING,
}
