// RECONSTRUCTION from disassembly, not original source code.
// Crate according to panic locations: libdiscord/crates/gateway/src/{transport.rs, transport/ws.rs, compression.rs,
// session.rs, commands.rs, send_budget.rs, voice_diag.rs}; WebSocket stack: tokio-tungstenite 0.30 / tungstenite 0.30,
// rustls 0.23 ("no rustls crypto provider is installed (the host installs one first)"). zlib: flate2 1.1.11;
// zstd: Discord's own ruzstd (third_party/ruzstd) + zstd-safe 8.2.
// Addresses = virtual addresses in bin/discord-phoenix. ASSUMPTION = not verified.

// ---------------------------------------------------------------- Constants / endpoints
// fn @0x16d98c87 (via slot 0x18bb5c30, 5 callers) fills an endpoint table:
const GATEWAY_URL: &str = "wss://gateway.discord.gg"; // @0x66e6b86
const REMOTE_AUTH_GATEWAY: &str = "wss://remote-auth-gateway.discord.gg/?v=2"; // @0x66e6b9e (QR login)
const LATENCY_URL: &str = "https://latency.discord.media/rtc"; // @0x66e6bc7
const ROUTER_URL: &str = "https://router.discordapp.net"; // @0x66e6be8
                                                          // Staging variant exists: "wss://staging-gateway.discord.co" @0x191dfc0.

#[repr(u8)]
enum Encoding {
    Json = 0,
    Etf = 1,
} // byte cfg+0x1b2
#[repr(u8)]
enum Compress {
    None = 0,
    Zlib = 1,
    Zstd = 2,
    ZstdAlt = 3,
} // byte cfg+0x1b4; 3 -> also "zstd-stream" (meaning ASSUMPTION)
  // cfg+0x1b5: u8 API version (Display via 0x17f14c50 = <u8 as Display>::fmt)

// Op names (debug strings @0x66173ae, order as in the binary):
// HEARTBEAT, VOICE_SERVER_PING, REQUEST_GUILD_MEMBERS, INVALID_SESSION, HELLO, HEARTBEAT_ACK, CALL_CONNECT,
// GUILD_SUBSCRIPTIONS, STREAM_WATCH, STREAM_PING, STREAM_SET_PAUSED, REQUEST_FORUM_UNREADS, REMOTE_COMMAND,
// REQUEST_SOUNDBOARD_SOUNDS, REQUEST_LAST_MESSAGES, SEARCH_RECENT_MEMBERS, GUILD_SUBSCRIPTIONS_BULK,
// GUILD_CHANNELS_RESYNC, REQUEST_CHANNEL_MEMBER_COUNT, QOS_HEARTBEAT, UPDATE_TIME_SPENT_SESSION_ID, REQUEST_CHANNEL_INFO
// (IDENTIFY/RESUME/DISPATCH are elsewhere due to linker string dedupe; no separate find.)

// ---------------------------------------------------------------- build_gateway_url @ 0x16293be0 .. 0x16293d40
// Exactly reconstructed. Format template (new rustc fmt encoding) @0x18330e6:
//   "{}" "/?encoding=" "{}" "&v=" "{}"
fn build_gateway_url(out: &mut String, base: &str, cfg: &GatewayConfig) {
    let base = base.trim_end_matches('/'); // 0x16293bf8 call 0x17e7f989(base, '/' = 0x2f)
    let enc = if cfg.encoding /*+0x1b2*/ != 0 {
        "etf"
    } else {
        "json"
    }; // cmovne, len = 4 - enc
    *out = format!(
        "{}/?encoding={}&v={}",
        base, enc, cfg.version /*+0x1b5 u8*/
    ); // 0x16293c83 call 0x17f06f30 (alloc::fmt::format)
    let c = match cfg.compress /*+0x1b4*/ {
        2 | 3 => Some("zstd-stream"),                      // 0x16293c99  (lea ecx,[rax-2]; cmp ecx,2; jae)
        0     => None,                                     // 0x16293ca4  je -> no parameter
        _     => Some("zlib-stream"),                      // 0x16293ca6
    };
    if let Some(c) = c {
        out.reserve(10);
        out.push_str("&compress="); // movabs 0x736572706d6f6326 "&compres" + word 0x3d73 "s="
        out.reserve(11);
        out.push_str(c); // 11 bytes, both names have the same length
    }
}
// Result e.g.: wss://gateway.discord.gg/?encoding=etf&v=<N>&compress=zstd-stream
// (Separate find: "v=1&encoding=json" @0x1c68a96 in fn 0x0f399405 – different context, ASSUMPTION RPC/overlay socket.)

// ---------------------------------------------------------------- gateway_dial_target @ 0x16287990 .. 0x16287b70
// Chooses the base URL (resume before default) and reports the dial to an observer (Arc<dyn _> @self+0x1a0/+0x1a8).
fn gateway_dial_target(self_: &Transport) -> DialTarget {
    let Some(observer) = self_.observer.clone()
    /*+0x1a0, Arc strong++ (lock inc)*/
    else {
        return DialTarget {
            tag: -1,
            observer: None,
        };
    };
    // +0x438 Option<RwLock<SessionState>>; on contention -> 0x1626032e (lock_slow)
    let base: Option<&str> =
        if let Some(sess) = self_.session.as_ref().filter(|s| !s.poisoned /*+0x448*/) {
            sess.resume_gateway_url
                .as_deref()
                .map(|u| u.trim_end_matches('/')) // sess+0x18..0x28
        } else {
            self_
                .cached_url /*+0x380, Option<String>*/
                .as_deref()
        };
    let base = base.unwrap_or(&self_.default_gateway_url /*+0xd8/+0xe0*/);
    let mut url = String::new();
    build_gateway_url(&mut url, base, &self_.cfg);
    let compress_label = COMPRESS_LABELS[self_.cfg.compress as usize]; // table @0x186c3c50, 11 bytes each
    let enc = if self_.cfg.encoding != 0 {
        "etf"
    } else {
        "json"
    };
    observer.vtable.on_dial /*[vtable+0x20]*/(observer.data, &url, enc, compress_label);
    drop(url);
    DialTarget {
        tag: -1,
        observer: Some(observer),
    } // ASSUMPTION: return layout
}
// Other callers of build_gateway_url: 0x16288955 (fn 0x16288940, wrapper), 0x1628aa5a (fn 0x1628a9d0).

// ---------------------------------------------------------------- WebSocket layer (transport/ws.rs)
// 0x16279b50  preconnect(): ws.rs:250/255, crates/net/src/dial/mod.rs:140 (dial helper)
//             Logs: "gateway preconnect: warm socket", "gateway preconnect failed", "gateway preconnect timed out"
// 0x1627c3d0  early_socket(): ws.rs:313-344; "gateway early socket open|failed|timed out", "warm gateway socket unusable"
// 0x1627af90  connect(): ws.rs:363-377, tokio::select! ("all branches are disabled and there is no else branch")
//             calls 0x16295cf0 adopt_early_socket(): "gateway connect adopted the early socket",
//             "gateway early socket closed before its connect"
// Tracing field "dial_ms" (ws.rs:279).
async fn connect(self_: &mut Transport) -> Result<Ws, GwError> {
    let target = gateway_dial_target(self_);
    if let Some(sock) = self_.early_socket.take() {
        // Preconnect ran in parallel with app start
        match adopt_early_socket(sock, &target).await {
            // 0x16295cf0
            Ok(ws) => {
                log!("gateway connect adopted the early socket");
                return Ok(ws);
            }
            Err(_) => log!("gateway early socket closed before its connect"),
        }
    }
    let ws = tokio::select! {                              // 0x1627af90
        r = tokio_tungstenite::connect_async_tls_with_config(target.url, ..) => r?,  // ASSUMPTION concrete API
        _ = sleep(dial_timeout) => return Err(GwError::Timeout),
    };
    Ok(ws)
}

// ---------------------------------------------------------------- Transport main loop @ 0x15246440 .. 0x15255c60 (63 KB)
// async state machine (poll function), transport.rs:1274-1987. Rough structure from string/call order:
async fn transport_run(self_: &mut Transport) {
    loop {
        trace_phase("gateway connect"); // phase strings: "gateway connect", "gateway hello",
                                        //   "ready supplemental", "messages loaded", "fully loaded"
        if self_.reset_window_active() {
            log!("gateway: connect now deferred to the reset window's end"); // rate limit/reset window
            sleep_until(self_.reset_window_end).await;
        }
        log!("gateway: dial waits for the gate"); // global dial gate (semaphore) ASSUMPTION
        let ws = match connect(self_).await {
            Ok(ws) => ws,
            Err(e) => {
                log!("gateway connect failed");
                backoff_and_continue!("redialling");
            }
        };
        // Read/write loop (tokio::select!, transport.rs:1823):
        loop {
            tokio::select! {
                frame = ws.next() => match frame {
                    Ok(f) => {
                        let msg = self_.inflate.decode(f)?;        // compression.rs 0x162853e0 (zlib/zstd stream inflate),
                                                                   //   errors: "zstd frame checksum mismatch",
                                                                   //   "zstd frame header sets its reserved bit",
                                                                   //   "no memory to grow an inflated gateway ..."
                        if self_.client_behind() {                 // backpressure:
                            log!("gateway: client behind, reading paused");
                            /* ... */ log!("gateway: client still behind, resuming later");
                        }
                        self_.session.handle(msg);                 // session.rs 0x1628ec00 / 0x16290490
                        // HELLO: Deserialize "struct Hello with 1 element" { heartbeat_interval } @0x16272420
                        // READY: Deserialize ReadyHead (5 fields: user, session_id, auth_token, resume_gateway_url, qos_token)
                        //        @0x162712b0 -> resume_gateway_url is stored for gateway_dial_target
                    }
                    Err(FrameTooLarge) => log!("message too large"),
                    Err(e) => { log!("gateway frame error" / "gateway socket error"); break; }
                },
                cmd = self_.outbox.recv() => {
                    let budget_ok = self_.send_budget.take();      // send_budget.rs:43 (0x1627f970) send rate limit
                    let frame = encode_command(cmd);               // commands.rs 0x16282bd0 -> 0x162808a0
                                                                   //   (fields incl. "preferred_region", "nonce")
                    capture_outgoing(&frame);                      // 0x16294020 -> token_handling.pseudo.rs
                    ws.send(frame).await?;
                }
                _ = heartbeat_tick() => { /* op HEARTBEAT, QOS_HEARTBEAT */ }
            }
        }
        // Reconnect decision: strings "reconnect", "onReconnect", "reidentify", "identifying again",
        //   "CONNECTED_ACCOUNT_REVOKED" -> resume if resume_gateway_url+session_id present, otherwise new IDENTIFY.
    }
}

// ---------------------------------------------------------------- zstd -> zlib fallback @ 0x1628da30
fn on_inflate_error(self_: &mut Transport, err: InflateError, n: usize) {
    self_.bytes_in = self_.bytes_in.saturating_add(n); // +0x428
    if let Err(e) = self_
        .decoder /*+0x338*/
        .poll(..)
    /*0x16280610*/
    {
        if self_.cfg.compress == 2
        /*Zstd*/
        {
            // tracing::warn! callsite @0x186c36a0
            warn!("gateway: zstd-stream failed; reconnecting with zlib-stream"); // len 0x75 incl. field
                                                                                 // further string: "gateway: the host's zstd-stream inflate failed; reconnecting with zlib-stream"
            self_.cfg.compress = 1; /* Zlib */
            self_.request_reconnect(); // ASSUMPTION assignment site
        }
    }
}
// Env debug: "LIBDISCORD_FRAME_LOG" (fn 0x16275350) enables frame logging.
