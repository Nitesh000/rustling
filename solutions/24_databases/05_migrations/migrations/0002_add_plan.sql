-- A new NOT NULL column needs a default: the existing rows must get some value.
ALTER TABLE users ADD COLUMN plan TEXT NOT NULL DEFAULT 'free';

UPDATE users SET plan = 'pro' WHERE projects > 10;
