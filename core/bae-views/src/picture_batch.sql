-- The picture batch: the pictures queued to upload since none was left to
-- store, each with its size and whether storage has its bytes. A picture here
-- is a queued file that no release_files row names: a cover's files, a file
-- preview, an embedded picture, a person's image, an avatar or a catalog
-- cover. The panel's Syncing changes line counts its bar over the batch's
-- bytes. Kept by the triggers below in the write that changes coven's upload
-- queue. Never synced.
CREATE TABLE IF NOT EXISTS picture_batch (
    file TEXT PRIMARY KEY,
    size INTEGER NOT NULL,
    stored INTEGER NOT NULL CHECK (stored IN (0, 1))
) STRICT, WITHOUT ROWID;

-- The pictures storage doesn't have yet, so that asking whether any is left
-- reads none of the stored ones.
CREATE INDEX IF NOT EXISTS idx_picture_batch_to_store ON picture_batch (file) WHERE stored = 0;

-- A queued picture joins the batch, with the size coven records for it. A
-- picture that shares bytes storage already has joins it stored.
CREATE TRIGGER IF NOT EXISTS picture_batch_queued AFTER INSERT ON coven_upload_queue
WHEN NOT EXISTS (SELECT 1 FROM release_files WHERE file = NEW.file)
BEGIN
    INSERT INTO picture_batch (file, size, stored)
    VALUES (NEW.file, (SELECT size FROM coven_files WHERE id = NEW.file), NEW.stored)
    ON CONFLICT (file) DO UPDATE SET size = excluded.size, stored = excluded.stored;
END;

-- Storage has a queued picture's bytes. The batch empties once it has the
-- bytes of each of its pictures, also while a picture's move still waits for
-- its other files.
CREATE TRIGGER IF NOT EXISTS picture_batch_stored AFTER UPDATE OF stored ON coven_upload_queue
BEGIN
    UPDATE picture_batch SET stored = NEW.stored WHERE file = NEW.file;
    DELETE FROM picture_batch
    WHERE NOT EXISTS (SELECT 1 FROM picture_batch WHERE stored = 0);
END;

-- A picture leaving the queue with its bytes not stored leaves the batch. A
-- file whose record stays leaves in coven's own transaction, as when its move
-- fails, which runs no function before its commit: the batch empties here
-- once none is left to store. A write that removes a file's record, as one
-- that replaces a cover, may queue the file's replacement after, so the batch
-- empties before that write commits (`picture_batch.rs`).
CREATE TRIGGER IF NOT EXISTS picture_batch_unqueued AFTER DELETE ON coven_upload_queue
BEGIN
    DELETE FROM picture_batch WHERE file = OLD.file AND stored = 0;
    DELETE FROM picture_batch
    WHERE EXISTS (SELECT 1 FROM coven_files WHERE id = OLD.file)
        AND NOT EXISTS (SELECT 1 FROM picture_batch WHERE stored = 0);
END;
