// RECONSTRUCTION from disassembly, not original source code.
// Structure/key names only. NO token/session values were read or copied.
// Relevant source paths (panic locations): crates/disk/src/{secrets.rs, secret_policy.rs, account_files.rs},
// crates/client/src/client/token_life.rs, crates/client/src/rpc/identify_tokens.rs, crates/gateway/src/transport.rs,
// desktop/discord-desktop-platform/src/electron_sync/pending_tokens.rs, crates/phoenix-access/src/credentials.rs.
// Secret Service client: oo7 0.6.0 + zbus 5.19.0 (pure Rust, no libsecret).

// ---------------------------------------------------------------- 1. Persistence: secret store
// secrets.rs:473 (fns 0x15eeb2c0 / 0x15eeb3e0 / 0x15eeb5f0) – list of named secrets:
enum SecretName {
    Token,           /*"token"*/
    RpcTokens,       /*"rpc_tokens"*/
    ExternalReports, /*"external_reports"*/ /* possibly more */
}

// Storage policy (secret_policy.rs:327-516), log strings @0x65ecaxx:
//   "secrets: keeping them in plaintext (dev build)"   -> file "secrets.json" (dev build only)
//   "secrets: keeping them, sealed to this user"       -> "sealed_secrets_file" (hkdf 0.12 "sealed.rs": user-bound encryption)
//   "secrets: keeping them in memory for this ..."     -> fallback without persistence
//   Tracing fields: "sealed_secrets_file", "secrets_file"
fn choose_secret_backend() -> SecretBackend {
    if cfg!(dev_build) {
        return SecretBackend::PlainFile("secrets.json");
    }
    match secret_service_available() {
        // org.freedesktop.secrets over D-Bus
        true => SecretBackend::SecretService,
        false => match sealed_file_usable() {
            true => SecretBackend::SealedFile, // ASSUMPTION: key via HKDF from user/machine characteristics
            false => SecretBackend::Memory,
        },
    }
}

// Secret Service access (0x15e3ea40, secrets.rs:380; 0x15e42260, secrets.rs:412; 0x15d519c0 / 0x15d54a30 = Get/Delete):
// D-Bus names: "org.freedesktop.secrets", "org.freedesktop.Secret.Collection", "org.freedesktop.Secret.Item";
// Methods: "SearchItems", "CreateItem", "CreateCollection", "GetSecret", "SetSecret", "Delete", "OpenSession", "ReadAlias".
// Item attributes (keyring-rs compatible): "service", "username", "target"="default", "application";
//   service name ASSUMPTION "com.discord.libdiscord.storage" (string in storage init 0x111b4f72).
// Reset marker "rust-keyring-clean-reset" + "store reset mark not written".
fn secret_get(name: SecretName) -> Option<String> {
    let coll = default_collection()?; // ReadAlias("default") / CreateCollection
    let items = coll.search_items(&[
        ("service", SERVICE),
        ("username", name.as_str()),
        ("target", "default"),
    ])?;
    let s = items.first()?.get_secret()?; // GetSecret
    String::from_utf8(s)
        .map_err(|_| log!("secret service: the secret isn't UTF-8"))
        .ok()
}
fn secret_set(name: SecretName, v: &str) { /* CreateItem(attrs, v, replace=true) */
}
fn secret_delete(name: SecretName) { /* Delete */
}

// Observation of local data directory (keys only, checked read-only):
//   phoenix/session.json  -> { qos: { derived, user_id }, user_id }       (no plaintext token on disk)
//   phoenix/accounts.json -> [ { id, username, global_name, discriminator, avatar } ]
//   phoenix/device_prefs.json contains among others "libdiscord.http_cookies" (value not read)

// ---------------------------------------------------------------- 2. Gateway session persistence
// 0x15012af0: Deserialize "struct StoredSession with 5 elements".
// 0x162712b0: Deserialize "ReadyHead" (READY head, string "struct ReadyHead with 5 elements").
// Both reference the field names: "session_id", "resume_gateway_url", "auth_token", "user", "qos_token".
struct StoredSession {
    session_id: String,
    resume_gateway_url: String,
    auth_token: Option<String>, // READY can deliver a renewed token -> gets adopted (ASSUMPTION: token rotation)
    user: UserStub,
    qos_token: Option<String>,
}

// ---------------------------------------------------------------- 3. Token lifecycle (token_life.rs)
// 0x15464de0: spawns task (token_life.rs:318:18 = tokio::spawn #[track_caller]);
// 0x1518e790 / 0x1518e860: future poll parts (token_life.rs:318:24, :364:100);
// Tracing callsites token_life.rs:338 / :342. Logic not resolved further -> ASSUMPTION:
async fn token_life(client: Arc<Client>) {
    // watches token changes (READY.auth_token, login, logout, 401) and writes via secret_set/secret_delete
}

// ---------------------------------------------------------------- 4. RPC/app tokens (identify_tokens.rs) @0x157b1550
// Secret "rpc_tokens"; errors: "rpc: couldn't read the saved app tokens", "rpc: couldn't save the app tokens".
// identify_tokens.rs:125:21. Comparison via bcmp (token lookup per app/client ID, ASSUMPTION).

// ---------------------------------------------------------------- 5. Redaction of the IDENTIFY token in the frame capture @0x16294020
// Called before EVERY outgoing gateway frame (28 call sites in transport_run 0x15246440, slot 0x18bc1a70).
fn capture_outgoing(self_: &mut Capture, frame: &OutFrame) {
    if self_.disabled /*0x18d12a30*/ != 0 || self_.state /*0x18d12a20*/ != 1 {
        return;
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH); // 0x17ecffd0 / 0x17ecff90
    let t_ms: u128 = now.as_secs() as u128 * 1000 + (now.subsec_nanos() / 1_000_000) as u128; // mul 0x3e8, imul 0x431bde83 >> 50
    let mut v: serde_json::Value = match serde_json::from_slice(&frame.bytes) {
        // 0x17e6d630
        Ok(v) => v,
        Err(_) => serde_json::Value::String(String::from_utf8_lossy(&frame.bytes).into()), // 0x17e77710
    };
    // JSON pointer "/d/token" (len 8, @0x18fdf70) -> pointer_mut (0x17e72ea0)
    if let Some(serde_json::Value::String(_)) = v.pointer_mut("/d/token") {
        // tag check 0x8000000000000003 = Value::String
        *v.pointer_mut("/d/token").unwrap() = serde_json::Value::String("<token>".into());
        // @0x66176d6, len 7
    }
    let mut entry = serde_json::Map::new();
    entry.insert("t".into(), t_ms.into()); // key "t" (byte 0x74), 0x17e78850
                                           /* + direction/event name, further fields; unwrap @transport.rs:2057 */
    self_.push(entry, v);
}
// => The token is in the IDENTIFY payload under d.token (plaintext in the frame, TLS-protected); only the capture/log is redacted.

// ---------------------------------------------------------------- 6. HTTP: default headers + log redaction
// 0x16d9e2a0 (only caller 0x16d9ee05) builds default headers:
//   "User-Agent", "X-Super-Properties" (ASSUMPTION base64(JSON) via 0x16d9797b), "Accept-Language",
//   "X-Discord-Locale", "X-Discord-Timezone", "X-Debug-Options", "X-Routing-Key", "X-Discord-TC".
// The Authorization header is NOT referenced there as a string -> ASSUMPTION: set via http::header::AUTHORIZATION
//   (StandardHeader constant, no string) per request with the token from secret_get(Token).
// 0x1703af22: list of sensitive keys for log/crash redaction (errmon/redact):
//   authorization, proxy-authorization, cookie, set-cookie, x-api-key, api_key, apikey, password, secret, client_secret,
//   token, access_token, refresh_token, cf-access-*, cf_authorization, cf-authorization, captcha_*, x-captcha-*,
//   x-super-properties, x-discord-mfa-authorization, x-fingerprint, fingerprint, content, message, body, text, query,
//   email, phone, ... ; regex fragment "bearer|bot|basic" @0x17819c0.
