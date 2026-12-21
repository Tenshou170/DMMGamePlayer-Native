use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, ActivityType, Assets},
};

const APPLICATION_ID: &str = "1584550463205019680";
// Refresh this URL if the registered Discord application's icon changes.
const APPLICATION_ICON_URL: &str = "https://cdn.discordapp.com/app-icons/1584550463205019680/46962e6715123228cdd78b1000f78403.png?size=128";

fn game_image_url(product_id: &str) -> Option<String> {
    if product_id.is_empty()
        || !product_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return None;
    }

    Some(format!(
        "https://media.games.dmm.com/freegame/client/{product_id}/200.gif"
    ))
}

fn build_activity(product_id: &str, game_title: &str) -> Activity<'static> {
    let title: String = game_title.chars().take(128).collect();
    let mut assets = Assets::new()
        .small_image(APPLICATION_ICON_URL)
        .small_text("DMM Game Player (Native)");
    if let Some(image_url) = game_image_url(product_id) {
        assets = assets.large_image(image_url).large_text(title.clone());
    }

    Activity::new()
        .name(title)
        .activity_type(ActivityType::Playing)
        .assets(assets)
}

pub struct PresenceGuard(DiscordIpcClient);

impl PresenceGuard {
    pub fn start(product_id: &str, game_title: &str) -> Option<Self> {
        let mut client = DiscordIpcClient::new(APPLICATION_ID);
        if let Err(error) = client.connect() {
            log::info!("Discord Rich Presence is unavailable: {error}");
            return None;
        }

        let activity = build_activity(product_id, game_title);
        if let Err(error) = client.set_activity(activity) {
            log::warn!("Could not set Discord Rich Presence: {error}");
            let _ = client.close();
            return None;
        }

        Some(Self(client))
    }
}

impl Drop for PresenceGuard {
    fn drop(&mut self) {
        if let Err(error) = self.0.clear_activity() {
            log::debug!("Could not clear Discord Rich Presence: {error}");
        }
        if let Err(error) = self.0.close() {
            log::debug!("Could not close Discord Rich Presence connection: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_uses_game_and_application_icons() {
        let activity = serde_json::to_value(build_activity("game-123", "Example Game")).unwrap();

        assert_eq!(activity["name"], "Example Game");
        assert!(activity.get("details").is_none());
        assert!(activity.get("state").is_none());
        assert_eq!(activity["type"], 0);
        assert_eq!(
            activity["assets"]["large_image"],
            "https://media.games.dmm.com/freegame/client/game-123/200.gif"
        );
        assert_eq!(activity["assets"]["large_text"], "Example Game");
        assert_eq!(activity["assets"]["small_image"], APPLICATION_ICON_URL);
        assert_eq!(activity["assets"]["small_text"], "DMM Game Player (Native)");
    }

    #[test]
    fn unsafe_product_ids_do_not_become_image_urls() {
        let activity = serde_json::to_value(build_activity("../outside", "Example Game")).unwrap();

        assert!(activity["assets"].get("large_image").is_none());
        assert_eq!(activity["assets"]["small_image"], APPLICATION_ICON_URL);
    }
}
