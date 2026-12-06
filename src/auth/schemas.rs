use crate::auth::{api::GoogleUserProfileError, crypto::ExchangeTokenError};
use rand::rngs::SysRng;
use rand::TryRng;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Serialize, Deserialize)]
pub struct GoogleOAuthCode {
  pub code: String,
  pub state: String,
}

#[derive(Serialize, Deserialize)]
pub struct OAuthTokenResult {
  pub access_token: String,
  pub expires_in: u64,
  pub refresh_token: String,
  pub refresh_token_expires_in: u64,
}

#[derive(Serialize, Deserialize)]
pub struct OAuthRefreshTokenResult {
  pub access_token: String,
  pub expires_in: u8,
}

#[derive(Serialize, Deserialize)]
pub struct GoogleUserProfileResponse {
  pub emailAddress: String,
  pub messagesTotal: u16,
  pub threadsTotal: u16,
  pub historyId: String,
}

#[derive(Debug, Error)]
pub enum OAuthError {
  #[error("Failed to create TCP listener")]
  TcpListenerError(#[from] std::io::Error),

  #[error("Failed to create OAuth token")]
  TokenCreationError(#[source] <SysRng as TryRng>::Error),

  #[error("Failed to load environment variables")]
  EnvironmentError(#[from] std::env::VarError),

  #[error("Failed to encode URL parameters")]
  UrlEncodingError(#[from] reqwest::Error),

  #[error("Failed to exchange OAuth token with Google")]
  TokenExchangeError(#[from] ExchangeTokenError),

  #[error("Failed to get user account")]
  ProfileError(#[from] GoogleUserProfileError),
}
