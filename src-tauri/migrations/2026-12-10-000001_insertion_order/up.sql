-- Lists the user can't reorder keep insertion order in a real column: VACUUM may
-- renumber the implicit rowid of tables without an INTEGER PRIMARY KEY.

ALTER TABLE profiles ADD COLUMN seq INTEGER NOT NULL DEFAULT 0;
UPDATE profiles SET seq = rowid;
CREATE TRIGGER profiles_seq AFTER INSERT ON profiles BEGIN
  UPDATE profiles SET seq = (SELECT COALESCE(MAX(seq), 0) + 1 FROM profiles) WHERE rowid = NEW.rowid;
END;

ALTER TABLE "groups" ADD COLUMN seq INTEGER NOT NULL DEFAULT 0;
UPDATE "groups" SET seq = rowid;
CREATE TRIGGER groups_seq AFTER INSERT ON "groups" BEGIN
  UPDATE "groups" SET seq = (SELECT COALESCE(MAX(seq), 0) + 1 FROM "groups") WHERE rowid = NEW.rowid;
END;

ALTER TABLE group_mods ADD COLUMN seq INTEGER NOT NULL DEFAULT 0;
UPDATE group_mods SET seq = rowid;
CREATE TRIGGER group_mods_seq AFTER INSERT ON group_mods BEGIN
  UPDATE group_mods SET seq = (SELECT COALESCE(MAX(seq), 0) + 1 FROM group_mods) WHERE rowid = NEW.rowid;
END;

ALTER TABLE profile_groups ADD COLUMN seq INTEGER NOT NULL DEFAULT 0;
UPDATE profile_groups SET seq = rowid;
CREATE TRIGGER profile_groups_seq AFTER INSERT ON profile_groups BEGIN
  UPDATE profile_groups SET seq = (SELECT COALESCE(MAX(seq), 0) + 1 FROM profile_groups) WHERE rowid = NEW.rowid;
END;
