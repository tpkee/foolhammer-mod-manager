-- Steam app id -> paths.
CREATE TABLE games (
  id TEXT PRIMARY KEY NOT NULL,
  game_path TEXT NOT NULL,
  saves_path TEXT,
  mods_path TEXT NOT NULL
);

CREATE TABLE profiles (
  id TEXT PRIMARY KEY NOT NULL,
  game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  manual_mode BOOLEAN NOT NULL DEFAULT 0,
  is_default BOOLEAN NOT NULL DEFAULT 0,
  UNIQUE (game_id, name)
);
-- At most one default profile per game.
CREATE UNIQUE INDEX profiles_one_default ON profiles(game_id) WHERE is_default;

CREATE TABLE "groups" (
  id TEXT PRIMARY KEY NOT NULL,
  game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  UNIQUE (game_id, name)
);

-- Every pack a game refers to, with its display name (shared by profiles and groups).
CREATE TABLE mods (
  id INTEGER PRIMARY KEY NOT NULL,
  game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  custom_name TEXT,
  UNIQUE (game_id, name)
);

CREATE TABLE group_mods (
  group_id TEXT NOT NULL REFERENCES "groups"(id) ON DELETE CASCADE,
  mod_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
  PRIMARY KEY (group_id, mod_id)
);

CREATE TABLE profile_groups (
  profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  group_id TEXT NOT NULL REFERENCES "groups"(id) ON DELETE CASCADE,
  PRIMARY KEY (profile_id, group_id)
);

-- A profile's own state per mod: added by the user, or saved for a mod a linked group
-- provides. Provided mods without a row are shown off, after the rest.
CREATE TABLE profile_mods (
  profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  mod_id INTEGER NOT NULL REFERENCES mods(id) ON DELETE CASCADE,
  enabled BOOLEAN NOT NULL,
  load_order INTEGER NOT NULL,
  added_by_user BOOLEAN NOT NULL,
  PRIMARY KEY (profile_id, mod_id)
);
