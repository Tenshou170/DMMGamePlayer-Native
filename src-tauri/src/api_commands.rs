use super::*;
use crate::dmm_api::{GameItem, UserSession};

fn clear_auth_webview(app: &tauri::AppHandle) {
    for (label, window) in app.webview_windows() {
        if label == "dmm-login" || label.starts_with("browser-game-") {
            let _ = window.clear_all_browsing_data();
            let _ = window.close();
        }
    }
    let _ = std::fs::remove_dir_all(crate::paths::AppPaths::from_xdg().webview_data_dir());
}

#[tauri::command]
pub(super) async fn get_login_url(state: State<'_, AppState>) -> Result<String, String> {
    let client = state.client.read().await;
    client.get_login_url().await
}

#[tauri::command]
pub(super) async fn issue_token(code: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.issue_token(&code).await.map(|_| ())
}

#[tauri::command]
pub(super) async fn check_login(state: State<'_, AppState>) -> Result<bool, String> {
    let mut client = state.client.write().await;
    Ok(client.check_token().await)
}

#[tauri::command]
pub(super) async fn get_user_session(state: State<'_, AppState>) -> Result<UserSession, String> {
    let client = state.client.read().await;
    Ok(client.session.clone())
}

#[tauri::command]
pub(super) async fn refresh_user_info(state: State<'_, AppState>) -> Result<UserSession, String> {
    let mut client = state.client.write().await;
    client.fetch_user_info().await
}

#[tauri::command]
pub(super) async fn get_home_new_releases(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, String> {
    let client = state.client.read().await;
    client.get_home_new_releases(is_adult).await
}

#[tauri::command]
pub(super) async fn get_home_paid_ranking(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, String> {
    let client = state.client.read().await;
    client.get_home_paid_ranking(is_adult).await
}

#[tauri::command]
pub(super) async fn get_free_popular_ranking(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_free_popular_ranking(is_adult).await
}

#[tauri::command]
pub(super) async fn get_free_start_ranking(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_free_start_ranking(is_adult).await
}

#[tauri::command]
pub(super) async fn get_store_top_banners(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::StoreTopBanners, String> {
    let client = state.client.read().await;
    client.get_store_top_banners(is_adult).await
}

#[tauri::command]
pub(super) async fn get_subscription_pickup_games(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, String> {
    let client = state.client.read().await;
    client.get_subscription_pickup_games(is_adult).await
}

#[tauri::command]
pub(super) async fn get_mission_detail(
    mission_id: String,
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::MissionDetail, String> {
    let client = state.client.read().await;
    client.get_mission_detail(&mission_id, is_adult).await
}

#[tauri::command]
pub(super) async fn get_mission_catalog_detail(
    mission_id: String,
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::MissionDetail, String> {
    let client = state.client.read().await;
    client
        .get_mission_catalog_detail(&mission_id, is_adult)
        .await
}

#[tauri::command]
pub(super) async fn send_mission_user_action(
    action_id: serde_json::Value,
    action_key: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client
        .send_mission_user_action(&action_id, &action_key)
        .await
}

#[tauri::command]
pub(super) async fn claim_mission_reward(
    mission_id: String,
    reward_type: dmm_api::MissionRewardType,
    state: State<'_, AppState>,
) -> Result<dmm_api::MissionClaimReward, String> {
    let client = state.client.read().await;
    client.claim_mission_reward(&mission_id, reward_type).await
}

#[tauri::command]
pub(super) async fn claim_mission_catalog_rewards(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::MissionClaimReward, String> {
    let client = state.client.read().await;
    client.claim_mission_catalog_rewards(is_adult).await
}

#[tauri::command]
pub(super) async fn get_mission_catalog_data(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::MissionCatalogData, String> {
    let client = state.client.read().await;
    client.get_mission_catalog_data(is_adult).await
}

#[tauri::command]
pub(super) async fn get_mission_terms(
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::MissionTermItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_mission_terms().await
}

#[tauri::command]
pub(super) async fn get_rotation_banners(
    floor: String,
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::RotationBanner>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_rotation_banners(&floor, is_adult).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(super) async fn search_store_games(
    keyword: String,
    floor: String,
    sort: u32,
    page: u32,
    maker: Option<String>,
    genre: Option<String>,
    os: Option<String>,
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::StoreSearchResult, String> {
    let client = state.client.read().await;
    let maker = maker.unwrap_or_default();
    let genre = genre.unwrap_or_default();
    // `win` / `mac`; empty means every OS. The endpoint filters on this, so the count and
    // the pager match the filtered shelf.
    let os = os.unwrap_or_default();
    // 30 per page is what the official catalogue requests (5 × 6).
    // The search endpoint honours `limit` up to at least 100 (verified against the live
    // API). The catalogue filters by play type / OS on the client because the API has no
    // parameter for them, so a larger page means a filter sees far more of the shelf.
    const PAGE_SIZE: u32 = 30;
    client
        .search_store(
            &keyword, &floor, sort, page, PAGE_SIZE, &maker, &genre, &os, is_adult,
        )
        .await
}

#[tauri::command]
pub(super) async fn get_genre_list(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, String> {
    let client = state.client.read().await;
    client.get_genre_list(is_adult).await
}

#[tauri::command]
pub(super) async fn get_prerelease_games(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, String> {
    let client = state.client.read().await;
    client.get_prerelease_games(is_adult).await
}

#[tauri::command]
pub(super) async fn pre_register_game(
    product_id: String,
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.pre_register_game(&product_id, is_adult).await
}

#[tauri::command]
pub(super) async fn get_document_agreement_prompt(
    state: State<'_, AppState>,
) -> Result<Option<dmm_api::DocumentAgreementPrompt>, String> {
    let client = state.client.read().await;
    client.get_document_agreement_prompt().await
}

#[tauri::command]
pub(super) async fn submit_document_agreement(
    state: State<'_, AppState>,
) -> Result<dmm_api::UserSession, String> {
    let mut client = state.client.write().await;
    client.submit_document_agreement().await?;
    client.fetch_user_info().await
}

#[tauri::command]
pub(super) async fn check_gameplayer_agreement_required(
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let client = state.client.read().await;
    client.check_gameplayer_agreement_required().await
}

#[tauri::command]
pub(super) async fn agree_document(
    state: State<'_, AppState>,
    document_id: String,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.agree_document(&document_id).await
}

#[tauri::command]
pub(super) async fn get_subscription_ranking(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::HomeGameItem>, String> {
    let client = state.client.read().await;
    client.get_subscription_ranking(is_adult).await
}

#[tauri::command]
pub(super) async fn get_mygame_update_infos(
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::UpdateInfo>, String> {
    let client = state.client.read().await;
    client.get_mygame_update_infos().await
}

#[tauri::command]
pub(super) async fn get_appeal_coupons(
    state: State<'_, AppState>,
    product_id: Option<String>,
    is_adult: bool,
) -> Result<dmm_api::AppealCouponList, String> {
    let client = state.client.read().await;
    client
        .get_appeal_coupons(product_id.as_deref(), is_adult)
        .await
}

#[tauri::command]
pub(super) async fn acquire_coupon(
    state: State<'_, AppState>,
    coupon_id: String,
) -> Result<bool, String> {
    let client = state.client.read().await;
    client.acquire_coupon(&coupon_id).await
}

#[tauri::command]
pub(super) async fn get_special_coupon(
    state: State<'_, AppState>,
    is_adult: bool,
) -> Result<Option<dmm_api::SpecialCoupon>, String> {
    let client = state.client.read().await;
    client.get_special_coupon(is_adult).await
}

#[tauri::command]
pub(super) async fn acquire_special_coupon(
    state: State<'_, AppState>,
    coupon_id: String,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.acquire_special_coupon(&coupon_id).await
}

#[tauri::command]
pub(super) async fn get_new_items(
    state: State<'_, AppState>,
    floor: String,
    is_adult: bool,
) -> Result<Vec<dmm_api::HomeGameItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_new_items(&floor, is_adult).await
}

#[tauri::command]
pub(super) async fn get_recommend_games(
    state: State<'_, AppState>,
    recommend_type: String,
    limit: u32,
    is_adult: bool,
    product_id: Option<String>,
) -> Result<Vec<dmm_api::HomeGameItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client
        .get_recommend_games(&recommend_type, limit, is_adult, product_id.as_deref())
        .await
}

#[tauri::command]
pub(super) async fn get_store_announcements(
    state: State<'_, AppState>,
    is_adult: bool,
    floor: Option<String>,
) -> Result<Vec<dmm_api::StoreAnnounceItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client
        .get_store_announcements(is_adult, floor.as_deref().unwrap_or("home"))
        .await
}

#[tauri::command]
pub(super) async fn get_generic_banners(
    state: State<'_, AppState>,
    placement: String,
    max_display_count: u32,
    is_adult: bool,
) -> Result<Vec<dmm_api::GenericBanner>, api_error::ApiError> {
    let client = state.client.read().await;
    client
        .get_generic_banners(&placement, max_display_count, is_adult)
        .await
}

#[tauri::command]
pub(super) async fn opt_out_generic_banner(
    item_id: String,
    state: State<'_, AppState>,
) -> Result<(), api_error::ApiError> {
    let client = state.client.read().await;
    client.opt_out_generic_banner(&item_id).await
}

#[tauri::command]
pub(super) async fn get_account_startup_page(
    state: State<'_, AppState>,
) -> Result<Option<String>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_account_startup_page().await
}

#[tauri::command]
pub(super) async fn set_account_startup_page(
    page: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.set_account_startup_page(&page).await
}

#[tauri::command]
pub(super) async fn get_product_extras(
    state: State<'_, AppState>,
    product_id: String,
    is_adult: bool,
) -> Result<dmm_api::ProductExtras, String> {
    let client = state.client.read().await;
    client.get_product_extras(&product_id, is_adult).await
}

/// 別タイプ商品 for a product page. A title the store does not sell answers 900 and a title
/// without alternatives answers an empty list; the detail sheet treats both as "no section".
#[tauri::command]
pub(super) async fn get_related_products(
    product_id: String,
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::RelatedProduct>, String> {
    let client = state.client.read().await;
    client.get_related_products(&product_id, is_adult).await
}

#[tauri::command]
pub(super) async fn get_product_detail(
    state: State<'_, AppState>,
    product_id: String,
    is_adult: bool,
) -> Result<dmm_api::ProductDetail, String> {
    let client = state.client.read().await;
    client.get_product_detail(&product_id, is_adult).await
}

#[tauri::command]
pub(super) async fn resolve_product_web_url(
    state: State<'_, AppState>,
    product_id: String,
    title: Option<String>,
    is_adult: bool,
) -> Result<Option<String>, String> {
    let client = state.client.read().await;
    Ok(client
        .resolve_product_web_url(&product_id, title.as_deref(), is_adult)
        .await)
}

#[tauri::command]
pub(super) async fn get_user_rank(
    state: State<'_, AppState>,
) -> Result<dmm_api::UserRankInfo, String> {
    let client = state.client.read().await;
    client.get_user_rank().await
}

#[tauri::command]
pub(super) async fn get_mission_headline(
    state: State<'_, AppState>,
    is_adult: bool,
) -> Result<Option<dmm_api::MissionHeadline>, String> {
    let client = state.client.read().await;
    client.get_mission_headline(is_adult).await
}

#[tauri::command]
pub(super) async fn get_notifications(
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::NotificationItem>, String> {
    let mut client = state.client.write().await;
    client.get_notifications().await
}

#[tauri::command]
pub(super) async fn get_notification_config(
    state: State<'_, AppState>,
) -> Result<dmm_api::NotificationConfig, String> {
    let mut client = state.client.write().await;
    client.get_notification_config().await
}

#[tauri::command]
pub(super) async fn update_notification_config(
    state: State<'_, AppState>,
    genre: String,
    allowed: i64,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.update_notification_config(&genre, allowed).await
}

#[tauri::command]
pub(super) async fn allow_all_notifications(state: State<'_, AppState>) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.allow_all_notifications().await
}

#[tauri::command]
pub(super) async fn get_my_browser_games(
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::BrowserGame>, String> {
    let client = state.client.read().await;
    client.get_my_browser_games().await
}

#[tauri::command]
pub(super) async fn launch_browser_game(
    state: State<'_, AppState>,
    product_id: String,
    game_type: String,
) -> Result<String, String> {
    let client = state.client.read().await;
    client.launch_browser_game(&product_id, &game_type).await
}

#[tauri::command]
pub(super) async fn get_deleted_games(
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::DeletedGame>, String> {
    let client = state.client.read().await;
    client.get_deleted_games().await
}

#[tauri::command]
pub(super) async fn restore_game(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.restore_game(&product_id).await
}

#[tauri::command]
pub(super) async fn get_game_agreements(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::GameAgreement>, String> {
    let client = state.client.read().await;
    client.get_game_agreements(&product_id).await
}

#[tauri::command]
pub(super) async fn confirm_game_agreement(
    product_id: String,
    game_type: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.confirm_game_agreement(&product_id, &game_type).await
}

#[tauri::command]
pub(super) async fn cancel_game_agreement(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.cancel_game_agreement(&product_id).await
}

#[tauri::command]
pub(super) async fn get_hardware_list(
    state: State<'_, AppState>,
) -> Result<dmm_api::HardwareList, String> {
    let client = state.client.read().await;
    client.get_hardware_list().await
}

#[tauri::command]
pub(super) async fn send_hardware_auth_code(state: State<'_, AppState>) -> Result<(), String> {
    let client = state.client.read().await;
    client.send_hardware_auth_code().await
}

#[tauri::command]
pub(super) async fn register_hardware(
    hardware_name: String,
    auth_code: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.register_hardware(&hardware_name, &auth_code).await
}

#[tauri::command]
pub(super) async fn reject_hardware(
    hardware_manage_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.reject_hardware(&hardware_manage_id).await
}

#[tauri::command]
pub(super) async fn update_device_authentication_setting(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.update_device_authentication_setting(enabled).await
}

#[tauri::command]
pub(super) async fn update_store_start_to_adult(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.update_store_start_to_adult(enabled).await
}

#[tauri::command]
pub(super) async fn update_allow_minimize_on_launch(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.update_allow_minimize_on_launch(enabled).await
}

#[tauri::command]
pub(super) async fn update_allow_background_process(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.update_allow_background_process(enabled).await
}

#[tauri::command]
pub(super) async fn get_mission_progressions(
    is_adult: bool,
    state: State<'_, AppState>,
) -> Result<dmm_api::MissionProgressions, String> {
    let client = state.client.read().await;
    client.get_mission_progressions(is_adult).await
}

#[tauri::command]
pub(super) async fn get_startup_info(
    state: State<'_, AppState>,
) -> Result<dmm_api::StartupInfo, String> {
    let client = state.client.read().await;
    client.get_startup_info().await
}

#[tauri::command]
pub(super) async fn get_basket(state: State<'_, AppState>) -> Result<dmm_api::BasketInfo, String> {
    let client = state.client.read().await;
    client.get_basket().await
}

#[tauri::command]
pub(super) fn add_to_basket(
    _product_id: String,
    _is_adult: bool,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    Err("checkout_payment_disabled".to_string())
}

#[tauri::command]
pub(super) fn remove_from_basket(
    _product_id: String,
    _is_adult: bool,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    Err("checkout_payment_disabled".to_string())
}

#[tauri::command]
pub(super) async fn set_game_favorite(
    product_id: String,
    game_type: String,
    is_favorite: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client
        .set_game_favorite(&product_id, &game_type, is_favorite)
        .await
}

#[tauri::command]
pub(super) async fn set_game_visibility(
    product_id: String,
    game_type: String,
    is_view: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client
        .set_game_visibility(&product_id, &game_type, "win", is_view)
        .await
}

#[tauri::command]
pub(super) async fn remove_game_from_mygames(
    product_id: String,
    game_type: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client
        .remove_from_mygames(&product_id, &game_type, "win")
        .await
}

#[tauri::command]
pub(super) async fn resend_serial(
    product_id: String,
    game_type: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.resend_serial(&product_id, &game_type, "win").await
}

/// Desktop notification through `org.freedesktop.portal.Notification`.
/// Step 1 of アクティベーションコード: validate the code and read the products it grants.
#[tauri::command]
pub(super) async fn confirm_activation_code(
    code: String,
    state: State<'_, AppState>,
) -> Result<dmm_api::ActivationConfirm, String> {
    let client = state.client.read().await;
    client.confirm_activation_code(&code).await
}

/// Step 2: register the code confirmed in step 1. Only ever fired by an explicit click.
#[tauri::command]
pub(super) async fn activate_product(
    code: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let client = state.client.read().await;
    client.activate_product(&code).await
}

#[tauri::command]
pub(super) async fn mark_notifications_read(
    ids: Vec<u64>,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    let mut client = state.client.write().await;
    client.mark_notifications_read(&ids).await
}

#[tauri::command]
pub(super) async fn check_launcher_update(
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let client = state.client.read().await;
    client.check_latest_launcher_version().await
}

#[tauri::command]
pub(super) async fn apply_launcher_update(
    new_version: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.set_launcher_version(new_version);
    Ok(())
}

#[tauri::command]
pub(super) async fn get_launcher_version(state: State<'_, AppState>) -> Result<String, String> {
    let client = state.client.read().await;
    Ok(client.version.clone())
}

/// Check the published DMM client version feed and adopt it when a newer one exists.
/// Returns the adopted version, or `None` when the current version is already current.
#[tauri::command]
pub(super) async fn sync_launcher_version(
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let mut client = state.client.write().await;
    match client.refresh_launcher_version().await {
        Ok(Some(version)) => {
            crate::logging::log_line(
                &state.paths,
                &format!("Adopted DMM client compatibility version {version}"),
            );
            Ok(Some(version))
        }
        Ok(None) => Ok(None),
        Err(error) => {
            crate::logging::log_line(
                &state.paths,
                &format!("DMM client version check failed: {error}"),
            );
            Err(error)
        }
    }
}

#[tauri::command]
pub(super) async fn logout(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut client = state.client.write().await;
    client.logout().await?;
    drop(client);
    clear_auth_webview(&app);
    Ok(())
}

#[tauri::command]
pub(super) async fn get_my_games(
    state: State<'_, AppState>,
) -> Result<Vec<GameItem>, api_error::ApiError> {
    let client = state.client.read().await;
    client.get_my_games().await
}
