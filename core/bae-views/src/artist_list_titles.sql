-- The title sort key (§2.1) of each album and work of the catalogs' lists
-- (bae-records' `artist_list_items`), which a person page's lists order by.
-- This device's own.
CREATE TABLE IF NOT EXISTS artist_list_title (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    item_key TEXT NOT NULL,
    title_sort_key BLOB NOT NULL,
    PRIMARY KEY (list_key, artist_key, item_key)
) STRICT, WITHOUT ROWID;

CREATE TRIGGER IF NOT EXISTS artist_list_title_added AFTER INSERT ON artist_list_items
BEGIN
    INSERT INTO artist_list_title (list_key, artist_key, item_key, title_sort_key)
    VALUES (NEW.list_key, NEW.artist_key, NEW.item_key,
            bae_name_key(NEW.title, (SELECT language FROM name_sort)));
END;

CREATE TRIGGER IF NOT EXISTS artist_list_title_changed AFTER UPDATE OF title ON artist_list_items
BEGIN
    UPDATE artist_list_title
    SET title_sort_key = bae_name_key(NEW.title, (SELECT language FROM name_sort))
    WHERE list_key = NEW.list_key AND artist_key = NEW.artist_key AND item_key = NEW.item_key;
END;

CREATE TRIGGER IF NOT EXISTS artist_list_title_removed AFTER DELETE ON artist_list_items
BEGIN
    DELETE FROM artist_list_title
    WHERE list_key = OLD.list_key AND artist_key = OLD.artist_key AND item_key = OLD.item_key;
END;
