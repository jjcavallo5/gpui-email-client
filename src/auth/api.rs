use crate::auth::schemas::GoogleUserProfileResponse;

pub fn get_google_user_profile(oauth_token: &str) -> GoogleUserProfileResponse {
  GoogleUserProfileResponse {
    emailAddress: "test@gmail.com".into(),
    messagesTotal: 10,
    threadsTotal: 10,
    historyId: "123".into(),
  }
}
