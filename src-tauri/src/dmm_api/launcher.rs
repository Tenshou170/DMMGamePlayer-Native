use super::*;

const LAUNCHER_FEED_URL: &str =
    "https://olg-prd-dgp5-publish.s3.ap-northeast-1.amazonaws.com/latest.yml";

impl DmmClient {
    /// DMM client version advertised by *their* update feed.
    ///
    /// This is the protocol version sent as `Client-version` and inside the `User-Agent`, not
    /// this application's own version. Adopting a newer one is an API-compatibility step — the
    /// API answers 912 when it lags — and never a software update.
    pub async fn check_latest_launcher_version(&self) -> Result<Option<String>, String> {
        let resp = self
            .http
            .get(LAUNCHER_FEED_URL)
            .timeout(Duration::from_secs(15))
            .send()
            .await
            .map_err(|e| format!("Could not reach the DMM client version feed: {e}"))?;

        let status = resp.status();
        if !status.is_success() {
            return Err(format!(
                "The DMM client version feed returned HTTP {}",
                status.as_u16()
            ));
        }

        let text = resp
            .text()
            .await
            .map_err(|e| format!("Could not read the DMM client version feed: {e}"))?;
        let Some(version) = parse_latest_version(&text) else {
            return Err("The DMM client version feed did not contain a valid version".to_string());
        };
        if version != self.version {
            return Ok(Some(version));
        }
        Ok(None)
    }

    /// Check the feed and adopt a newer DMM client version when one is published.
    ///
    /// Returns the adopted version, or `None` when the current version is already current.
    pub async fn refresh_launcher_version(&mut self) -> Result<Option<String>, String> {
        if let Some(version) = self.check_latest_launcher_version().await? {
            self.set_launcher_version(version.clone());
            return Ok(Some(version));
        }
        Ok(None)
    }

    /// Adopt the published DMM client version.
    ///
    /// Only the spoofed protocol version, the User-Agent and `version.json` change; the running
    /// binary is left alone, so the UI must not describe this as an app update.
    pub fn set_launcher_version(&mut self, new_version: String) {
        self.version = new_version.clone();
        self.user_agent = build_user_agent(&new_version);
        self.rebuild_http_client();
        let version_file = self.config_dir.join("version.json");
        let _ = crate::storage::write_json(
            &version_file,
            &serde_json::json!({ "version": new_version }),
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_published_version_from_latest_yml() {
        let feed = "version: 5.5.30\nfiles:\n  - url: DMMGamePlayer-Setup-5.5.30.exe\npath: DMMGamePlayer-Setup-5.5.30.exe\n";
        assert_eq!(parse_latest_version(feed), Some("5.5.30".to_string()));
    }

    #[test]
    fn rejects_malformed_versions_and_missing_lines() {
        assert_eq!(parse_latest_version("files:\n  - url: x\n"), None);
        assert_eq!(parse_latest_version("version:\n"), None);
        assert_eq!(parse_latest_version("version: latest\n"), None);
        assert_eq!(parse_latest_version("version: 5.5.30-beta\n"), None);
    }
}
