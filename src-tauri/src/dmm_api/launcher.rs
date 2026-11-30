use super::*;

impl DmmClient {
    /// DMM client version advertised by *their* update feed.
    ///
    /// This is the protocol version sent as `Client-version` and inside the `User-Agent`, not
    /// this application's own version. Adopting a newer one is an API-compatibility step — the
    /// API answers 912 when it lags — and never a software update.
    pub async fn check_latest_launcher_version(&self) -> Result<Option<String>, String> {
        let resp = self
            .http
            .get("https://olg-prd-dgp5-publish.s3.ap-northeast-1.amazonaws.com/latest.yml")
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let text = resp.text().await.map_err(|e| e.to_string())?;
        for line in text.lines() {
            if line.starts_with("version:") {
                let v = line.trim_start_matches("version:").trim().to_string();
                if v != self.version {
                    return Ok(Some(v));
                }
            }
        }
        Ok(None)
    }

    /// Adopt the published DMM client version.
    ///
    /// Only the spoofed protocol version, the User-Agent and `version.json` change; the running
    /// binary is left alone, so the UI must not describe this as an app update.
    pub fn set_launcher_version(&mut self, new_version: String) {
        self.version = new_version.clone();
        self.user_agent = format!(
            "DMMGamePlayer5-Win/{} Electron/{}",
            new_version, CLIENT_ELECTRON_VERSION
        );
        let version_file = self.config_dir.join("version.json");
        let _ = crate::storage::write_json(
            &version_file,
            &serde_json::json!({ "version": new_version }),
            false,
        );
    }
}
