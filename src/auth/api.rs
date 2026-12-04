use crate::auth::schemas::GoogleUserProfileResponse;
use reqwest::Client;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GoogleUserProfileError {
  #[error("Request failed")]
  RequestError(#[from] reqwest::Error),

  #[error("Response validation failed")]
  ValidationError(#[from] serde_json::Error),
}

pub async fn get_google_user_profile(
  oauth_token: &str,
) -> Result<GoogleUserProfileResponse, GoogleUserProfileError> {
  let client = Client::new();

  let response = client
    .get("https://gmail.googleapis.com/gmail/v1/users/me/profile")
    .header("Authorization", format!("Bearer {oauth_token}"))
    .send()
    .await?
    .text()
    .await?;

  let valid: GoogleUserProfileResponse = serde_json::from_str(response.as_str())?;
  Ok(valid)
}
