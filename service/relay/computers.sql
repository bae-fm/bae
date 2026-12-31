-- The computers that the relay carried bytes for since the day ?1, or that are
-- blocked, with what each used, the one that moved the most bytes first.
-- `shared` counts the other computers that a phone of this one vouched for, with
-- vouches that were valid since that day.
WITH used AS (
  SELECT computer, count(*) AS days, sum(opened) AS opened, max(opened) AS most_opened,
    max(most_open) AS most_open, sum(to_computer + to_devices) AS bytes,
    max(to_computer + to_devices) AS most_bytes
  FROM computer_day WHERE day >= ?1 GROUP BY computer
), named AS (
  SELECT computer FROM used UNION SELECT computer FROM block
)
SELECT named.computer, coalesce(days, 0) AS days, coalesce(opened, 0) AS opened,
  coalesce(most_opened, 0) AS most_opened, coalesce(most_open, 0) AS most_open,
  coalesce(bytes, 0) AS bytes, coalesce(most_bytes, 0) AS most_bytes,
  (SELECT count(DISTINCT other.computer) FROM vouch AS own
   JOIN vouch AS other ON other.phone = own.phone AND other.computer <> own.computer
   WHERE own.computer = named.computer
     AND own.ends > unixepoch(?1) AND other.ends > unixepoch(?1)) AS shared,
  block.since AS blocked
FROM named
LEFT JOIN used ON used.computer = named.computer
LEFT JOIN block ON block.computer = named.computer
ORDER BY bytes DESC, named.computer
