ALTER TABLE sites ADD COLUMN backlog_recorded INTEGER NOT NULL DEFAULT 1;
UPDATE sites SET backlog_recorded = 0;
