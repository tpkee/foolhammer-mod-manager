DROP TRIGGER profiles_seq;
ALTER TABLE profiles DROP COLUMN seq;
DROP TRIGGER groups_seq;
ALTER TABLE "groups" DROP COLUMN seq;
DROP TRIGGER group_mods_seq;
ALTER TABLE group_mods DROP COLUMN seq;
DROP TRIGGER profile_groups_seq;
ALTER TABLE profile_groups DROP COLUMN seq;
