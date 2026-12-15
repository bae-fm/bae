-- What a test reads of the order in which a release's arrival writes its
-- listing: the table each write inserted into first, and how often the
-- listing's refresh view was asked to refresh each release.
CREATE TABLE watched_insert (id INTEGER PRIMARY KEY, step TEXT NOT NULL);

CREATE TRIGGER watched_insert_album_listing AFTER INSERT ON album_listing
BEGIN
    INSERT INTO watched_insert (step) VALUES ('album_listing');
END;

CREATE TRIGGER watched_insert_release_storage AFTER INSERT ON release_storage
BEGIN
    INSERT INTO watched_insert (step) VALUES ('release_storage');
END;

CREATE TABLE release_listing_refresh_counted (id INTEGER PRIMARY KEY, key TEXT NOT NULL);

CREATE TRIGGER release_listing_refresh_counted INSTEAD OF INSERT ON release_listing_refresh
BEGIN
    INSERT INTO release_listing_refresh_counted (key) VALUES (NEW.release_id);
END;
