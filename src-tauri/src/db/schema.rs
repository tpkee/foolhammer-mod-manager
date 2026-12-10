// @generated automatically by Diesel CLI.

diesel::table! {
    games (id) {
        id -> Text,
        game_path -> Text,
        saves_path -> Nullable<Text>,
        mods_path -> Text,
    }
}

diesel::table! {
    group_mods (group_id, mod_id) {
        group_id -> Text,
        mod_id -> Integer,
        seq -> Integer,
    }
}

diesel::table! {
    groups (id) {
        id -> Text,
        game_id -> Text,
        name -> Text,
        seq -> Integer,
    }
}

diesel::table! {
    mods (id) {
        id -> Integer,
        game_id -> Text,
        name -> Text,
        custom_name -> Nullable<Text>,
    }
}

diesel::table! {
    profile_groups (profile_id, group_id) {
        profile_id -> Text,
        group_id -> Text,
        seq -> Integer,
    }
}

diesel::table! {
    profile_mods (profile_id, mod_id) {
        profile_id -> Text,
        mod_id -> Integer,
        enabled -> Bool,
        load_order -> Integer,
        added_by_user -> Bool,
    }
}

diesel::table! {
    profiles (id) {
        id -> Text,
        game_id -> Text,
        name -> Text,
        manual_mode -> Bool,
        is_default -> Bool,
        seq -> Integer,
    }
}

diesel::joinable!(group_mods -> groups (group_id));
diesel::joinable!(group_mods -> mods (mod_id));
diesel::joinable!(groups -> games (game_id));
diesel::joinable!(mods -> games (game_id));
diesel::joinable!(profile_groups -> groups (group_id));
diesel::joinable!(profile_groups -> profiles (profile_id));
diesel::joinable!(profile_mods -> mods (mod_id));
diesel::joinable!(profile_mods -> profiles (profile_id));
diesel::joinable!(profiles -> games (game_id));

diesel::allow_tables_to_appear_in_same_query!(
    games,
    group_mods,
    groups,
    mods,
    profile_groups,
    profile_mods,
    profiles,
);
