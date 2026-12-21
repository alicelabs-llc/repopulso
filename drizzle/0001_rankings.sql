CREATE TABLE IF NOT EXISTS rank_cache (scope TEXT PRIMARY KEY, body TEXT NOT NULL, updated_at TEXT NOT NULL);
--> statement-breakpoint
CREATE TABLE IF NOT EXISTS star_snapshots (repo_key TEXT NOT NULL, day TEXT NOT NULL, stars INTEGER NOT NULL, PRIMARY KEY (repo_key, day));
