use super::*;

impl DmmClient {
    pub async fn get_document_agreement_prompt(
        &self,
    ) -> Result<Option<DocumentAgreementPrompt>, String> {
        if !self.session.is_profile_registered {
            let data = self
                .get_document_agreement_data("/v5/games-terms-of-use")
                .await?;
            let terms = data["terms_of_use"]
                .as_str()
                .or_else(|| data["termsOfUse"].as_str())
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| local_error("could_not_read_the_dmm_games_terms", &[]))?;
            return Ok(Some(DocumentAgreementPrompt {
                profile_registration_required: true,
                terms_of_use_html: Some(terms.to_string()),
                documents: Vec::new(),
            }));
        }

        let verification = self
            .post_document_agreement_data("/v5/r2/documentagreement/verify", serde_json::json!({}))
            .await?;
        let agreement_required = verification["agreement_required"]
            .as_bool()
            .or_else(|| verification["agreementRequired"].as_bool())
            .ok_or_else(|| local_error("could_not_check_dmm_games_agreement", &[]))?;
        if !agreement_required {
            return Ok(None);
        }

        let data = self
            .get_document_agreement_data("/v5/documentagreement/get-revised")
            .await?;
        let raw_documents = data["reagreement_documents"]
            .as_array()
            .or_else(|| data["reagreementDocuments"].as_array())
            .ok_or_else(|| local_error("could_not_read_the_revised_dmm_games_terms", &[]))?;
        let mut documents = parse_revised_documents(raw_documents)?;
        if documents.is_empty() {
            return Err(local_error(
                "could_not_read_the_revised_dmm_games_terms",
                &[],
            ));
        }
        documents.sort_by_key(|document| document.sort);

        Ok(Some(DocumentAgreementPrompt {
            profile_registration_required: false,
            terms_of_use_html: None,
            documents,
        }))
    }

    pub async fn submit_document_agreement(&self) -> Result<(), String> {
        if !self.session.is_profile_registered {
            self.post_document_agreement_data("/v5/user", serde_json::json!({}))
                .await?;
        }
        self.post_document_agreement_data("/v5/documentagreement/agree-all", serde_json::json!({}))
            .await?;
        Ok(())
    }

    pub async fn check_gameplayer_agreement_required(&self) -> Result<bool, String> {
        let data = self
            .post_document_agreement_data("/v5/gameplayer/agreement/check", serde_json::json!({}))
            .await?;
        Ok(data["is_required"].as_bool().unwrap_or(false))
    }

    pub async fn agree_document(&self, document_id: &str) -> Result<(), String> {
        self.post_document_agreement_data(
            "/v5/documentagreement/agree",
            serde_json::json!({ "id": document_id }),
        )
        .await?;
        Ok(())
    }

    async fn get_document_agreement_data(
        &self,
        endpoint: &str,
    ) -> Result<serde_json::Value, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let response = self
            .http
            .get(format!("{API_BASE}{endpoint}"))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let result: serde_json::Value = response.json().await.map_err(|error| error.to_string())?;
        if !(200..300).contains(&status) || result["result_code"].as_i64() != Some(100) {
            return Err(ApiError::classify(endpoint, status, &result).into());
        }
        Ok(result["data"].clone())
    }

    async fn post_document_agreement_data(
        &self,
        endpoint: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let response = self
            .http
            .post(format!("{API_BASE}{endpoint}"))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let result: serde_json::Value = response.json().await.map_err(|error| error.to_string())?;
        if !(200..300).contains(&status) || result["result_code"].as_i64() != Some(100) {
            return Err(ApiError::classify(endpoint, status, &result).into());
        }
        Ok(result["data"].clone())
    }
}

fn parse_revised_documents(
    documents: &[serde_json::Value],
) -> Result<Vec<DocumentAgreementDocument>, String> {
    documents
        .iter()
        .enumerate()
        .map(|(index, document)| {
            let id = document["id"]
                .as_str()
                .map(String::from)
                .or_else(|| document["id"].as_i64().map(|value| value.to_string()))
                .ok_or_else(|| local_error("could_not_read_the_revised_dmm_games_terms", &[]))?;
            let title = document["title"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| local_error("could_not_read_the_revised_dmm_games_terms", &[]))?
                .to_string();
            let terms_html = document["revision"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| local_error("could_not_read_the_revised_dmm_games_terms", &[]))?
                .to_string();
            Ok(DocumentAgreementDocument {
                sort: document["id"].as_i64().unwrap_or(index as i64),
                id,
                title,
                description: document["description"].as_str().map(String::from),
                terms_html,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revised_documents_are_parsed_and_sorted_by_id() {
        let docs = serde_json::json!([
            {"id": 12, "title": "Later", "revision": "<p>Later</p>"},
            {"id": 3, "title": "Earlier", "revision": "<p>Earlier</p>"}
        ]);
        let mut parsed = parse_revised_documents(docs.as_array().unwrap()).unwrap();
        parsed.sort_by_key(|document| document.sort);
        assert_eq!(parsed[0].title, "Earlier");
        assert_eq!(parsed[0].terms_html, "<p>Earlier</p>");
        assert_eq!(parsed[1].title, "Later");
    }

    #[test]
    fn revised_documents_reject_missing_terms_html() {
        let docs = serde_json::json!([{"id": 12, "title": "Terms update"}]);
        assert!(parse_revised_documents(docs.as_array().unwrap()).is_err());
    }
}
