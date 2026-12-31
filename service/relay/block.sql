-- Block the computer ?1 from the time ?2. The relay's object of the computer
-- reads the block when it is told, or at the next connection.
INSERT INTO block (computer, since) VALUES (?1, ?2) ON CONFLICT (computer) DO NOTHING
