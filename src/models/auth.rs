//! Login configuration and session-token types.

use serde::{Deserialize, Serialize};

/// Options controlling [`Client::login`](crate::Client::login).
///
/// Build with [`LoginOptions::new`] (username + password) and tweak via the
/// builder setters. Defaults mirror `robin_stocks`: `expires_in = 86400`,
/// `scope = "internal"`, session persistence enabled.
#[derive(Debug, Clone)]
pub struct LoginOptions {
    pub username: String,
    pub password: String,
    /// Token lifetime in seconds (default 86400).
    pub expires_in: u64,
    /// OAuth scope (default `"internal"`).
    pub scope: String,
    /// Persist/restore the session token to disk between runs (default `true`).
    pub store_session: bool,
    /// Pre-supplied one-time MFA code. Takes precedence over [`totp_secret`](Self::totp_secret).
    pub mfa_code: Option<String>,
    /// Base32 TOTP secret for an authenticator app; the current code is derived
    /// from it at login time (see [`crate::generate_totp`]).
    pub totp_secret: Option<String>,
    /// Directory for the persisted token file (default `~/.tokens`).
    pub pickle_path: Option<String>,
    /// Suffix for the token filename, allowing multiple stored accounts.
    pub pickle_name: String,
}

impl LoginOptions {
    /// Creates login options from a username and password with upstream defaults.
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        LoginOptions {
            username: username.into(),
            password: password.into(),
            expires_in: 86400,
            scope: "internal".to_string(),
            store_session: true,
            mfa_code: None,
            totp_secret: None,
            pickle_path: None,
            pickle_name: String::new(),
        }
    }

    /// Sets the token lifetime in seconds.
    pub fn expires_in(mut self, seconds: u64) -> Self {
        self.expires_in = seconds;
        self
    }

    /// Sets the OAuth scope.
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Enables/disables on-disk session persistence.
    pub fn store_session(mut self, store: bool) -> Self {
        self.store_session = store;
        self
    }

    /// Supplies a one-time MFA code up-front.
    pub fn mfa_code(mut self, code: impl Into<String>) -> Self {
        self.mfa_code = Some(code.into());
        self
    }

    /// Supplies a base32 TOTP secret; the current code is generated at login.
    pub fn totp_secret(mut self, secret: impl Into<String>) -> Self {
        self.totp_secret = Some(secret.into());
        self
    }

    /// Overrides the directory used to store the session token file.
    pub fn pickle_path(mut self, path: impl Into<String>) -> Self {
        self.pickle_path = Some(path.into());
        self
    }

    /// Sets a suffix for the token filename (`robinhood{suffix}.json`).
    pub fn pickle_name(mut self, name: impl Into<String>) -> Self {
        self.pickle_name = name.into();
        self
    }
}

/// The persisted session token (`~/.tokens/robinhood.json`).
///
/// Replaces robin_stocks' Python `pickle` file with a portable JSON document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSession {
    pub token_type: String,
    pub access_token: String,
    pub refresh_token: String,
    pub device_token: String,
}

/// The result of a successful [`Client::login`](crate::Client::login).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub detail: Option<String>,
}
