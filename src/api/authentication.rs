//! `authentication.py` — device tokens, login (with the "sheriff" verification
//! workflow and on-disk session persistence), and logout.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use rand::Rng;
use serde_json::{Value, json};
use tokio::time::sleep;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{LoginOptions, LoginResponse, StoredSession};
use crate::urls::{challenge_url, login_url, positions_url};

/// The Robinhood web client OAuth client id (matches the web app).
const CLIENT_ID: &str = "c82SH0WZOsabOXGP2sxqcj34FxkvfnWRZBKlBjFS";
/// Overall budget for the verification workflow.
const VERIFICATION_TIMEOUT: Duration = Duration::from_secs(120);
/// Delay between verification polls.
const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Generates a cryptographically secure device token (UUID-shaped).
pub fn generate_device_token() -> String {
    let mut rng = rand::thread_rng();
    let mut token = String::with_capacity(36);
    for i in 0..16u8 {
        let byte: u8 = rng.r#gen();
        token.push_str(&format!("{byte:02x}"));
        if matches!(i, 3 | 5 | 7 | 9) {
            token.push('-');
        }
    }
    token
}

/// Reads a verification code from stdin (used for SMS/email challenges).
async fn read_user_code(prompt: String) -> Result<String> {
    let joined = tokio::task::spawn_blocking(move || -> std::io::Result<String> {
        use std::io::Write;
        eprint!("{prompt}");
        std::io::stderr().flush()?;
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        Ok(line.trim().to_string())
    })
    .await
    .map_err(|e| Error::Auth(format!("failed to read verification code: {e}")))?;
    Ok(joined?)
}

impl Client {
    /// Logs in to Robinhood, handling MFA/device verification and (optionally)
    /// persisting the session token so subsequent runs skip the login server.
    pub async fn login(&self, options: LoginOptions) -> Result<LoginResponse> {
        let device_token = generate_device_token();

        let data_dir = match &options.pickle_path {
            Some(path) => {
                let pb = PathBuf::from(path);
                if pb.is_absolute() {
                    pb
                } else {
                    std::env::current_dir()?.join(pb)
                }
            }
            None => dirs::home_dir()
                .ok_or_else(|| Error::Session("could not determine home directory".into()))?
                .join(".tokens"),
        };
        std::fs::create_dir_all(&data_dir)?;
        let creds_file = format!("robinhood{}.json", options.pickle_name);
        let pickle_path = data_dir.join(&creds_file);

        let mut payload: Vec<(&str, String)> = vec![
            ("client_id", CLIENT_ID.to_string()),
            ("expires_in", options.expires_in.to_string()),
            ("grant_type", "password".to_string()),
            ("password", options.password.clone()),
            ("scope", options.scope.clone()),
            ("username", options.username.clone()),
            ("device_token", device_token.clone()),
            ("try_passkeys", "False".to_string()),
            ("token_request_path", "/login".to_string()),
            ("create_read_only_secondary_token", "True".to_string()),
        ];
        // An explicit `mfa_code` wins; otherwise derive the current code from a
        // configured TOTP secret. (App-based MFA is verified here in the login
        // payload, not via the SMS/email sheriff flow.)
        if let Some(mfa) = &options.mfa_code {
            payload.push(("mfa_code", mfa.clone()));
        } else if let Some(secret) = options.totp_secret.as_deref().filter(|s| !s.trim().is_empty()) {
            payload.push(("mfa_code", crate::totp::generate_totp(secret)?));
        }

        // Try a cached session first.
        if pickle_path.is_file() {
            if options.store_session {
                if let Some(response) = self.try_cached_session(&pickle_path, &options, &creds_file).await {
                    return Ok(response);
                }
            } else {
                let _ = std::fs::remove_file(&pickle_path);
            }
        }

        // Normal login.
        let mut data = self.post_form_permissive(&login_url(), &payload).await?;

        if let Some(workflow_id) = data
            .get("verification_workflow")
            .and_then(|w| w.get("id"))
            .and_then(|v| v.as_str())
        {
            log::info!("verification required, handling challenge...");
            self.validate_sherrif_id(&device_token, workflow_id, &options.mfa_code).await?;
            data = self.post_form_permissive(&login_url(), &payload).await?;
        }

        let access_token = match data.get("access_token").and_then(|v| v.as_str()) {
            Some(token) => token.to_string(),
            None => {
                log::warn!("login response without access_token: {data}");
                let detail = data
                    .get("detail")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .unwrap_or_else(|| "no access_token in response".to_string());
                let mfa = data
                    .get("mfa_required")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                return Err(Error::Auth(format!(
                    "login failed: {detail}{}",
                    if mfa { " (MFA required)" } else { "" }
                )));
            }
        };
        let token_type = data
            .get("token_type")
            .and_then(|v| v.as_str())
            .unwrap_or("Bearer")
            .to_string();

        self.set_authorization(Some(format!("{token_type} {access_token}"))).await;
        self.set_login_state(true).await;
        self.set_device_token(Some(device_token.clone())).await;

        if options.store_session {
            let refresh_token = data
                .get("refresh_token")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let stored = StoredSession {
                token_type: token_type.clone(),
                access_token: access_token.clone(),
                refresh_token,
                device_token,
            };
            if let Ok(json) = serde_json::to_string_pretty(&stored) {
                std::fs::write(&pickle_path, json)?;
            }
        }

        Ok(self.login_response_from(&data, &options, access_token, token_type, None))
    }

    /// Logs out by clearing the in-memory session state.
    pub async fn logout(&self) -> Result<()> {
        require_login!(self);
        self.set_login_state(false).await;
        self.set_authorization(None).await;
        log::info!("logged out successfully");
        Ok(())
    }

    /// Attempts to restore and validate a persisted session. Returns `Some` on
    /// success; on failure clears the auth state and returns `None`.
    async fn try_cached_session(
        &self,
        pickle_path: &std::path::Path,
        options: &LoginOptions,
        creds_file: &str,
    ) -> Option<LoginResponse> {
        let contents = std::fs::read_to_string(pickle_path).ok()?;
        let stored: StoredSession = serde_json::from_str(&contents).ok()?;

        self.set_login_state(true).await;
        self.set_authorization(Some(format!("{} {}", stored.token_type, stored.access_token)))
            .await;
        self.set_device_token(Some(stored.device_token.clone())).await;

        // Validate the token by hitting an authenticated endpoint.
        match self.get_value(&positions_url(None), &[("nonzero", "true")]).await {
            Ok(_) => Some(LoginResponse {
                access_token: stored.access_token,
                token_type: stored.token_type,
                expires_in: options.expires_in,
                scope: Some(options.scope.clone()),
                refresh_token: Some(stored.refresh_token),
                detail: Some(format!("logged in using authentication in {creds_file}")),
            }),
            Err(_) => {
                log::warn!("cached session invalid or expired; logging in normally");
                self.set_login_state(false).await;
                self.set_authorization(None).await;
                None
            }
        }
    }

    fn login_response_from(
        &self,
        data: &Value,
        options: &LoginOptions,
        access_token: String,
        token_type: String,
        detail: Option<String>,
    ) -> LoginResponse {
        LoginResponse {
            access_token,
            token_type,
            expires_in: data
                .get("expires_in")
                .and_then(|v| v.as_u64())
                .unwrap_or(options.expires_in),
            scope: data
                .get("scope")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .or_else(|| Some(options.scope.clone())),
            refresh_token: data
                .get("refresh_token")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            detail,
        }
    }

    /// Drives Robinhood's verification ("sheriff") workflow: email, SMS, and
    /// app-approval challenges.
    async fn validate_sherrif_id(
        &self,
        device_token: &str,
        workflow_id: &str,
        mfa_code: &Option<String>,
    ) -> Result<()> {
        log::info!("starting verification process...");
        let pathfinder_url = "https://api.robinhood.com/pathfinder/user_machine/";
        let machine = self
            .post_json_permissive(
                pathfinder_url,
                &json!({"device_id": device_token, "flow": "suv", "input": {"workflow_id": workflow_id}}),
            )
            .await?;
        let machine_id = machine
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::Auth("no verification id returned".into()))?
            .to_string();
        let inquiries_url =
            format!("https://api.robinhood.com/pathfinder/inquiries/{machine_id}/user_view/");

        let start = Instant::now();

        // Phase 1: respond to the active challenge.
        while start.elapsed() < VERIFICATION_TIMEOUT {
            sleep(POLL_INTERVAL).await;
            let Ok(resp) = self.get_value(&inquiries_url, &[]).await else {
                continue;
            };
            let Some(challenge) = resp.pointer("/context/sheriff_challenge") else {
                continue;
            };
            let ctype = challenge.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let cstatus = challenge.get("status").and_then(|v| v.as_str()).unwrap_or("");
            let cid = challenge.get("id").and_then(|v| v.as_str()).unwrap_or("");
            log::info!("verification challenge: type={ctype}, status={cstatus}");

            if ctype == "prompt" {
                log::info!("approve this device in your Robinhood app to continue...");
                let prompt_url =
                    format!("https://api.robinhood.com/push/{cid}/get_prompts_status/");
                while start.elapsed() < VERIFICATION_TIMEOUT {
                    sleep(POLL_INTERVAL).await;
                    if let Ok(status) = self.get_value(&prompt_url, &[]).await
                        && status.get("challenge_status").and_then(|v| v.as_str())
                            == Some("validated")
                        {
                            break;
                        }
                }
                break;
            }

            if cstatus == "validated" {
                log::info!("verification successful");
                break;
            }

            if (ctype == "sms" || ctype == "email") && cstatus == "issued" {
                let code = match mfa_code {
                    Some(c) => c.clone(),
                    None => {
                        read_user_code(format!("Enter the {ctype} verification code: ")).await?
                    }
                };
                let cr = self
                    .post_form_permissive(&challenge_url(cid), &[("response", code.as_str())])
                    .await?;
                if cr.get("status").and_then(|v| v.as_str()) == Some("validated") {
                    break;
                }
            }
        }

        // Phase 2: confirm final workflow approval.
        let mut retries = 5;
        while start.elapsed() < VERIFICATION_TIMEOUT {
            let resp = match self
                .post_json_permissive(
                    &inquiries_url,
                    &json!({"sequence": 0, "user_input": {"status": "continue"}}),
                )
                .await
            {
                Ok(resp) => resp,
                Err(_) => {
                    sleep(POLL_INTERVAL).await;
                    retries -= 1;
                    if retries == 0 {
                        return Err(Error::Auth("max retries reached during verification".into()));
                    }
                    continue;
                }
            };

            if resp.pointer("/type_context/result").and_then(|v| v.as_str())
                == Some("workflow_status_approved")
            {
                log::info!("verification successful");
                return Ok(());
            }

            match resp
                .pointer("/verification_workflow/workflow_status")
                .and_then(|v| v.as_str())
            {
                Some("workflow_status_approved") => return Ok(()),
                Some("workflow_status_internal_pending") => {
                    log::info!("waiting for Robinhood to finalize login approval...");
                    sleep(POLL_INTERVAL).await;
                }
                _ => {
                    retries -= 1;
                    if retries == 0 {
                        return Err(Error::Auth("max retries reached during verification".into()));
                    }
                    sleep(POLL_INTERVAL).await;
                }
            }
        }

        Err(Error::Auth("verification timed out".into()))
    }
}
