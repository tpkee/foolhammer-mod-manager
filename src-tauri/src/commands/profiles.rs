use crate::{
    dto::{mods::ModRequestDto, profiles::ProfileRequestDto},
    mods::sort::compare_mod_names,
    stores::games::{GameStore, Profile, ProfileModInfo, Store},
    supported_games::SupportedGames,
    utils::AppError,
};

#[tauri::command]
pub async fn create_profile(
    app_handle: tauri::AppHandle,
    payload: ProfileRequestDto,
) -> Result<Profile, AppError> {
    let game_id = payload.game_id;

    GameStore::get(&app_handle, game_id, move |game| {
        if game.profiles.iter().any(|p| p.name == payload.name) {
            return Err(AppError::conflict(format!(
                "A profile named '{}' already exists",
                payload.name
            )));
        }

        let make_default = payload.default.unwrap_or(false);
        let profile: Profile = Profile::from(payload);
        if make_default {
            game.default_profile = Some(profile.id);
        }
        game.profiles.push(profile.clone());

        Ok(profile)
    })
    .await
}

#[tauri::command]
pub async fn update_profile(
    app_handle: tauri::AppHandle,
    profile_id: uuid::Uuid,
    mut payload: ProfileRequestDto,
) -> Result<Profile, AppError> {
    let game_id = payload.game_id;

    Profile::get(&app_handle, game_id, profile_id, move |profile| {
        payload.id = Some(profile_id);

        *profile = Profile::from(payload);

        Ok(profile.clone())
    })
    .await
}

#[tauri::command]
pub async fn rename_profile(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
    new_name: String,
) -> Result<Profile, AppError> {
    Profile::get_all(&app_handle, game_id, move |profiles| {
        if profiles
            .iter()
            .any(|p| p.name == new_name && p.id != profile_id)
        {
            return Err(AppError::conflict(format!(
                "A profile named '{new_name}' already exists"
            )));
        }

        let profile = profiles
            .iter_mut()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| AppError::not_found(format!("Profile {profile_id} not found")))?;

        profile.name = new_name;

        Ok(profile.clone())
    })
    .await
}

#[tauri::command]
pub async fn rename_mod(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    name: String,
    custom_name: Option<String>,
) -> Result<Option<String>, AppError> {
    GameStore::get(&app_handle, game_id, move |game| {
        // a blank custom name clears it back to the pack name
        let normalized = custom_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        match normalized {
            Some(custom_name) => {
                game.mod_custom_names.insert(name.clone(), custom_name);
            }
            None => {
                game.mod_custom_names.remove(&name);
            }
        }

        Ok(game.mod_custom_names.get(&name).cloned())
    })
    .await
}

#[tauri::command]
pub async fn delete_profile(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    GameStore::get(&app_handle, game_id, move |game| {
        if let Some(default_id) = game.default_profile
            && default_id == profile_id
        {
            game.default_profile = None;
        }

        game.profiles.retain(|p| p.id != profile_id);

        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn toggle_manual_mode(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    Profile::get(&app_handle, game_id, profile_id, |profile| {
        if !profile.manual_mode {
            // Switching to manual: start from the automatic (alphabetical) order the user
            // was looking at, as stored orders aren't kept up to date in automatic mode.
            freeze_automatic_order(profile);
        }
        profile.manual_mode = !profile.manual_mode;

        Ok(())
    })
    .await
}

/// Store the automatic load order (1-based, by mod name) in each mod's `order`, without
/// reordering the list itself.
fn freeze_automatic_order(profile: &mut Profile) {
    let mut by_name: Vec<usize> = (0..profile.mods.len()).collect();
    by_name.sort_by(|&a, &b| compare_mod_names(&profile.mods[a].name, &profile.mods[b].name));

    for (position, index) in by_name.into_iter().enumerate() {
        profile.mods[index].order =
            u32::try_from(position + 1).expect("u32 overflow, too many mods in the profile");
    }
}

#[tauri::command]
pub async fn set_profile_mods(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
    mods: Vec<ModRequestDto>,
) -> Result<Vec<ProfileModInfo>, AppError> {
    Profile::get(&app_handle, game_id, profile_id, move |profile| {
        profile.mods = mods.into_iter().map(ProfileModInfo::from).collect();
        Ok(profile.mods.clone())
    })
    .await
}

#[tauri::command]
pub async fn add_profile_mods(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
    mods: Vec<ModRequestDto>,
) -> Result<Vec<ProfileModInfo>, AppError> {
    Profile::get(&app_handle, game_id, profile_id, move |profile| {
        if profile.manual_mode {
            let old_len = profile.mods.len();
            let new_mods: Vec<ProfileModInfo> = mods
                .into_iter()
                .enumerate()
                .map(|(i, m)| ProfileModInfo {
                    name: m.name,
                    enabled: m.enabled,
                    groups: m.groups,
                    order: m.order.unwrap_or(u32::try_from(old_len + i).unwrap_or(0)),
                })
                .collect();

            profile.mods.extend(new_mods);
        } else {
            profile
                .mods
                .extend(mods.into_iter().map(ProfileModInfo::from));
        }
        Ok(profile.mods.clone())
    })
    .await
}

#[tauri::command]
pub async fn remove_profile_mods(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
    mods: Vec<String>,
) -> Result<Vec<ProfileModInfo>, AppError> {
    Profile::get(&app_handle, game_id, profile_id, move |profile| {
        profile.mods.retain(|m| !mods.contains(&m.name));
        Ok(profile.mods.clone())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(names: &[&str]) -> Profile {
        Profile {
            id: uuid::Uuid::new_v4(),
            name: "p".into(),
            manual_mode: false,
            groups: vec![],
            mods: names
                .iter()
                .map(|n| ProfileModInfo {
                    name: n.to_string(),
                    enabled: true,
                    groups: None,
                    order: 0,
                })
                .collect(),
        }
    }

    #[test]
    fn freezing_matches_the_automatic_order_and_keeps_the_list() {
        let mut p = profile(&["b", "!a", "C", "a"]);
        freeze_automatic_order(&mut p);

        let names: Vec<_> = p.mods.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["b", "!a", "C", "a"]);
        let orders: Vec<_> = p.mods.iter().map(|m| m.order).collect();
        assert_eq!(orders, [3, 1, 4, 2]);
    }
}
