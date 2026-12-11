# Module map discord-phoenix (static)

Method: binary is stripped (no `.symtab`), therefore reconstruction from panic-location paths (`external/+desktop_crates+ld_desktop_src/.../*.rs`), `type_name` strings (`crate::mod::Typ`) and `.rodata`. 5631 first-party source files, top `type_name` namespaces: `gpui`(2562), `rive`(1687), `discord_desktop_voice`(628), `libdiscord*`(584), `discord_desktop_shared`(544), `leyline`(483).

## Layering (fact from paths, interpretation marked)

```
discord-desktop (main.rs, boot.rs, app.rs, session.rs, workspace/, nav/, ui/, platform/test_control/)
 ├─ discord-desktop-<feature> + <feature>-view     (chat, voice, premium, shop, quests, conjure, devtools, ...)
 ├─ discord-desktop-{platform, workspace, kit, shared, base, features-ui, app-api, cef, updater, overlay}
 ├─ Design system: mana-gpui, mana-foundation, mana-gpui-tokens, mana-image, mana-rive, mana-stories, leyline
 ├─ UI framework (vendored): gpui-pre, gpui-pre-linux, gpui-pre-wgpu, gpui-pre-scheduler, gpui-pre-http-client, gpui-base, cosmic-text, accesskit_*
 └─ libdiscord shared core: crates/{client, api, http, gateway, net, ws, tls, proto, state-core, voice, media, ops-*, *-model, intl, markup, ...}
      └─ media_engine/{foundation, engine, components, sys}  (+ separate libdiscord_media_core.so, see imports.md)
```

## Shared core desktop vs. mobile/web (indications)

- Naming convention: `crates/*` without platform prefix, `desktop/*` explicitly `discord-desktop-*` -> core is intended for multiple frontends (ASSUMPTION, strongly supported).
- Mobile code compiled into the desktop binary: `crates/client/src/ops/mobile_game_communities.rs`, `user_offers_mobile.rs`, `ops-premium/src/nitro_home_mobile.rs`, `premium_gift_mobile.rs`, `ops-quests/src/quests/{ios_attribution,mobile_rewards,mobile_video}.rs`, `ops-shop/src/game_shop_pdp_mobile.rs`, `push/src/mobile_text.rs`.
- `crates/rn-strings` (React Native string hashes), strings `rn_*` setting keys, `res://rn_default_avatar_`, `res://rn_bot_avatar_` -> shared resources/keys with the RN mobile app.
- `crates/ws/src/native.rs` implies a non-native (WASM) variant; crash classification list in `.rodata` names host binaries: `com.discord.native_fault`, `anr`, `discord-desktop.exe`, `discord-tui`, `liblibdiscord_wasm_host.so`, `libapp.so`, `LibdiscordHost`, `PhoenixHost` -> libdiscord presumably also runs as Android lib, WASM host, Windows exe and TUI.
- `crates/client/src/data_root/windows_split.rs`, `types-foundation/src/tz/windows.rs` -> Windows target in the same code.
- `crates/proto/src/gen/discord_protos.discord_users.v1.rs` -> generated protobufs (Discord protos, shared).
- `crates/conjure-model`, `ops-conjure`, `discord-desktop-conjure` (146 files: agent_activity, remix, publish, project, worker) -> ASSUMPTION: AI/app builder feature "Conjure".

## First-party crates -> top modules (file count, top modules by frequency)

| Crate | Files | Top modules |
|---|---|---|
| `clips/compose` | 3 | import_linux, plan, wgpu_compositor |
| `crates/analytics` | 7 | perf, client_uuid, financial, lib, queue, telemetry |
| `crates/annotate` | 1 | lib |
| `crates/api` | 39 | overlay_friends, views, member_safety, selectors, activity_entry_point, app_directory, appearance_randomizer, audit_log_rows, calls, devtools_overlay, event_notices, forwarding, info, linked_roles, list_hub, list, menus, message_preview, overlay_bug_report, overlay, overlay_text_chat, page_selectors, push, recent_channels, roles (+5) |
| `crates/app-chrome` | 3 | changelog, client_switch |
| `crates/app-state` | 1 | lib |
| `crates/apps-model` | 13 | app_channel, application_command, command_permissions, command_query, embedded_activity, frame_health, frame_launch_timing, game_console, interaction, oauth2_token, rpc, rpc_socket, spotify |
| `crates/asset-pack` | 1 | read |
| `crates/assets` | 1 | lib |
| `crates/async-state` | 1 | lib |
| `crates/auth` | 5 | phone_verification, qr_session, remote_auth, webauthn_ctap, webauthn |
| `crates/boosting-model` | 1 | guild_powerups |
| `crates/channels` | 13 | favorites_layout, guild_rooms, guild_room_view, invite_share, lib, new_message, onboarding_default_channels, opt_in_sections, reorder, sidebar_selectors, thread_tracker, unread_bars, user_search |
| `crates/chat-model` | 2 | poll_draft, raging_demon |
| `crates/chrono-node` | 3 | common, moment, regex |
| `crates/client` | 402 | ops, rpc, telemetry, client, diagnostics, data_root, errmon, net_throttle, conjure_hook, dispatch_batch, applications, batch_gate, build_expiry, cache_lock, client_selectors, clip_owner, clock, conn_analytics, connectivity, content_card_reads, dcf_claims, device, dispatch_watch, domains, event_filter (+17) |
| `crates/clips` | 17 | signals, montage, ranking, decider, embed, library, lib, metadata_box, multi_video, ntp, speaker_volume |
| `crates/conjure` | 3 | chat_toasts, debug_time, default_app_icon |
| `crates/conjure-model` | 43 | chat, preview, cards, debug, agent_activity, annotate, background, browser, connection, design_feedback, devtools_snapshots, home, linked_apps, local_clips, move_settling, notify, overlay, project, protocol, publish, remix, server_widget, settings_asks, streaming, worker |
| `crates/crash` | 5 | sdk |
| `crates/crash-outbox` | 2 | grouping, scrub |
| `crates/crash-reporter` | 18 | minidump, reporter, breadcrumb_ring, child, config, engine_log, errmon, injected, last_feature, last_user, memory_guard, offline, panic, scrub, signal_context, wer |
| `crates/dcf` | 1 | fatigue |
| `crates/dev` | 1 | lib |
| `crates/devtools-model` | 1 | phoenix_bugs |
| `crates/disk` | 14 | budget, sqlite, account_files, channel_restore, hydrate, kv, persist, push, request_rows, requote, secret_policy, secrets |
| `crates/emoji-data` | 1 | lib |
| `crates/errmon` | 10 | fingerprint, aggregator, config, example, k2, redact |
| `crates/exediff` | 10 | analysis, apply, codesign, derive, filters, fixes, lib, map, predict, streams |
| `crates/experiments` | 8 | legacy, apex, def, interim_defs, registry |
| `crates/expressions` | 13 | emoji_picker, autocomplete, channel_query, compose, composer_shortcodes, content_warning, emoji_context, mention_names, plain_mentions, search_replace, select_search, sticker_picker |
| `crates/feature-registry` | 1 | ordered |
| `crates/games` | 7 | executable_fingerprint, index, lib, overlay_usage, perf, stores, tdigest |
| `crates/games-scan` | 1 | lib |
| `crates/gateway` | 7 | transport, commands, compression, send_budget, session, voice_diag |
| `crates/guild-admin` | 5 | automod, guild_tag_raster, sticker_tiers, welcome_screen |
| `crates/guild-discovery-model` | 4 | discovery_landing_page, guild_directory, guild_space, student_hub |
| `crates/guild-settings-model` | 5 | creator_earnings, role_connections, role_subscriptions, role_subscription_templates, webhook |
| `crates/hash` | 1 | lib |
| `crates/hdr` | 4 | gain_map, isobmff, jpeg, webp |
| `crates/heartbeat-session` | 2 | qos, time_spent |
| `crates/highlight` | 4 | asm, lib, shell |
| `crates/html-text` | 3 | htmlparser, lib, text_links |
| `crates/http` | 130 | routes, access, client, cookies, discovery, endpoints, error, lane, response_cache, route_stats, stripe, test_routes, transport |
| `crates/identity` | 6 | chromium_locale, client_versions, endpoints, lib, platform, startup |
| `crates/inbox-model` | 2 | icymi, notification_index |
| `crates/intl` | 23 | message, catalog, collate, compact_long, compact, currency, dates, flat_json, intl_text, lib, match_sorter, moment, number, os_formats, phrases, relative, remove_accents, similarity, text |
| `crates/log` | 15 | log, media, redact, identifiers, pseudonymize |
| `crates/lottie` | 6 | blur, expressions, lib, model, raw, render |
| `crates/markup` | 23 | emoji, native, app_description, ast, changelog, coded_links, dev_links, discord_urls, display, dollar_math, editor, file_markdown, intl, links, masked_link, parser, search, share_url, suspicious_download, system, timestamp_editor |
| `crates/matching` | 3 | confusables, fold, lib |
| `crates/media` | 31 | loader, mezzanine, animating, audio_unsupported, browser_jpeg, cdn, classify, cloud_upload, collectibles, compress, decode, disk, emoji_studio, fetch, file_extension, gif_compress, host, iframe, image_crop, lib, media_pip, placeholder, range_cache, resize, upload_draft (+4) |
| `crates/members` | 3 | layout, lib, subscriptions |
| `crates/messaging` | 2 | announcement_composer, slowmode |
| `crates/motion-math` | 1 | keyframes |
| `crates/mux-data` | 2 | queue, util |
| `crates/net` | 20 | dial, capture, stack, pool, bad, bypass, dns, os, request_log, resolver, server, url_shape |
| `crates/net-seam` | 3 | context, lib, response |
| `crates/net-trace` | 5 | display, engine, packet, sys, trace |
| `crates/nexus-hub` | 2 | channel, lib |
| `crates/nexus-notify` | 2 | barrier, notified |
| `crates/nexus-router` | 1 | lib |
| `crates/onboarding-model` | 1 | onboarding |
| `crates/ops-activity-frame` | 6 | activity_frame, external_links |
| `crates/ops-analytics` | 13 | app_launcher_analytics, call_button_analytics, chat_input_analytics, chrome_analytics, desktop_perf_analytics, first_visible, forward_analytics, keyboard_explainer, member_list_analytics, message_request_analytics, updater_analytics, updater_module_stats, video_qoe_analytics |
| `crates/ops-app-channels` | 1 | app_channels |
| `crates/ops-apps` | 15 | account_linking_campaigns, activity_instance_embed, app_directory_analytics, app_directory_upsell, app_launcher_onboarding, app_launcher_session, app_launcher_view, app_page_entry_point, apps, app_storefront_embed, app_storefront, frame_trace_grant, linked_lobby_authorization, manage_app_items, my_guild_applications |
| `crates/ops-auth` | 4 | invite_page, mfa_prompt, passkey_ceremony, register_web |
| `crates/ops-boosting` | 5 | boost_checkout_copy, boost_marketing_video, guild_applied_boosts, guild_boost_sidebar, guild_header_tooltips |
| `crates/ops-chat` | 10 | channel_links, channel_notices, chat_host, conversations, emoji_details, guild_entitlements, invite_embed_analytics, masked_links, message_emoji_popout, submit |
| `crates/ops-clips` | 18 | clips, autoclips, clip_feedback, clips_analytics |
| `crates/ops-conjure` | 67 | conjure, experiments, gate_exposure |
| `crates/ops-devtools` | 1 | storefront_preview |
| `crates/ops-discovery` | 5 | discovery_page, discovery, games_tab_coachmark, guild_directory_page, user_flow |
| `crates/ops-expressions` | 4 | emoji_picker, expression_picker_analytics, favorite_gif_categories, sticker_picker |
| `crates/ops-external-reports` | 5 | crash_report, fields, hooks, logs, ops |
| `crates/ops-family-center` | 5 | family_center, family_controls, page, restricted_hours, reviewed_writes |
| `crates/ops-feedback` | 2 | ops, send |
| `crates/ops-forums` | 11 | forum_analytics, forum_composer, forum_post_landed, forum_post_media, forum_posts, forums, forum_upsell, forum_view, game_invite_post, media_channel_education, media_post_share_prompt |
| `crates/ops-friends` | 4 | active_now, diagnostics, dm_invite_analytics, friends_analytics |
| `crates/ops-game-profile` | 15 | game_server_setup, analytics, because_you_played, commerce, communities, feed, game_invite, game_invite_tags, game_profile, game_search, jump_back_in, lookups, shop, trending |
| `crates/ops-guild-events` | 1 | lib |
| `crates/ops-guild-settings` | 15 | channel_arrival, community, expressions, guild_admin, guild_profile, guild_progress, guild_role_connections, integrations_overview, join_request_analytics, linked_game_organization, member_bulk_actions, moderation, onboarding, role_style_new_badge, setup_progress |
| `crates/ops-guild-space` | 3 | guild_space, selectors, server_hub_analytics |
| `crates/ops-in-app-feedback` | 2 | in_app_feedback |
| `crates/ops-inbox` | 6 | home_recent_messages, icymi, inbox_unreads_analytics, inbox_unreads, notifications_inbox_analytics, notifications_inbox_auto_load |
| `crates/ops-interactions` | 3 | command_literal_keys, command_recall, interactions |
| `crates/ops-invites` | 1 | invites |
| `crates/ops-onboarding` | 1 | onboarding_flow |
| `crates/ops-overlay` | 4 | overlay_activity, overlay_analytics, overlay_notifications, overlay_widget_analytics |
| `crates/ops-pinot` | 2 | pinot, summaries |
| `crates/ops-premium` | 24 | app_subscriptions, billing_history, boost_past_due_cancel, campaign_devtools, contextual_referral_dismissals, discord_labs, game_server_checkout, gift_expiration, gift_selection, inbound_promotion, marketing_moment, nitro_eligibility, nitro_home_campaign, nitro_home_mobile, nitro_upload_badge, norbs, payment_authentication, payment_entry, premium_gift_mobile, premium_gift, premium_group, reverse_trial, saved_source_purchase, settings_marketing |
| `crates/ops-profile` | 14 | amp_up_your_profile, application_widgets, content_inventory_cards, custom_typing_indicator_saving, display_name_styles_flywheel, edit_profile_badge, guild_tag_upsell, profile_activity_analytics, profile_copy_links, profile_edit_analytics, profile_views, profile_widgets, profile_widget_suggested_games, recent_avatars |
| `crates/ops-quests` | 37 | quests, surveys, hexagon_campaign_font, hexagon_campaign, hooks |
| `crates/ops-safety` | 10 | reporting_host, age_verification, age_verification_store, guild_report, messaging_permissions, underage_registration |
| `crates/ops-search` | 6 | smart_search, search_analytics, search_header, search |
| `crates/ops-shop` | 32 | devtools_billing, boost_slot_cancel, collected_modal, collectibles_shop_view, creator_admin, game_item_gift, game_shop_config, game_shop_embed, game_shop_page, game_shop_pdp_mobile, game_shop_resources, game_shop_row, game_shop, gift_cards_marketing, guild_product_checkout, guild_shop, launch_announcement, off_platform_perks, orbs_arcade, orb_void, orb_wallet_analytics, premium_checkout, premium_upsell_core, premium_upsell, shop_pdp_category (+6) |
| `crates/ops-spotify` | 3 | spotify, connect_spotify_notice |
| `crates/ops-store` | 3 | member_restore, store, writer |
| `crates/ops-surfaces` | 79 | checkpoint, dispatch, activity_invite_education, activity_launcher, admin_server, build_override, client_access, communication_disabled, console_connection_coachmark, creator_monetization, custom_themes, devtools_affinity, devtools_collectibles, devtools_commerce, devtools_gradient_contrast, devtools_messaging, devtools_panels, devtools_profile_effect_editor, devtools_quick_switcher, devtools_settings, discovery_health, display_name_styles, download_apps, email_opt_out, email_settings (+46) |
| `crates/ops-uploads` | 2 | eclair_announcement, uploads |
| `crates/ops-user-settings` | 3 | changelog, client_themes_coachmark, dm_settings_upsell |
| `crates/ops-voice` | 47 | pass_the_controller, stream_drawing, webtransport_datagrams, call_video_mute, capture_picker, connected_devices, device_frecency, go_live_start, guild_afk_timeout, guild_rooms, guild_rooms_sync, hangout_window, input_mode_analytics, nitro_premium_sounds, oop_media, replay_connection, rtc_regions, soundboard_coachmark, soundboard_new_sounds, soundboard_quick_access, soundboard_wheel, soundshare_report, stage_raise_hand, stage, stream_drawing_flag (+11) |
| `crates/overlay-model` | 10 | overlay |
| `crates/perf` | 4 | children, lib, native, run |
| `crates/phoenix-access` | 2 | credentials, login |
| `crates/phoenix-welcome` | 1 | shader |
| `crates/premium-model` | 11 | payment_entry, gift_code_page, nitro_home, nitro_orbs_footer, premium_tier_cards, saved_source_token, subscriber_checkout, try_it_out_presets |
| `crates/process` | 2 | file_url, user_folder |
| `crates/profile-model` | 7 | badges, profile_clips, profile, profile_widget_board, profile_widget_suggested_games, recent_avatars, sample_cycler |
| `crates/proto` | 5 | gen, lib, ordered_maps, premium_marketing, unknown_fields |
| `crates/push` | 4 | desktop, mobile_text, safe_embeds, shared |
| `crates/qr` | 1 | mask |
| `crates/quests-model` | 6 | bounties, layout, native_survey, qualtrics, surfaces, video_quality |
| `crates/reducers` | 1 | moderation |
| `crates/reporting` | 4 | email_verification, lib, phoenix_report, report_target |
| `crates/rive-files` | 1 | lib |
| `crates/rn-strings` | 1 | hash |
| `crates/runtime-modules` | 5 | abi, fetch, load, manager, manifest |
| `crates/safety-model` | 4 | age_verification_incode_capture, age_verification_incode, moderation_options, safety_flows |
| `crates/search` | 7 | smart, filters, parse, query_edit, suggest |
| `crates/search-query` | 1 | query |
| `crates/shop-asset-preview` | 1 | frames |
| `crates/shop-model` | 21 | orb_void, billing_address, boost_checkout, css_gradient, game_server_shop, gift_inventory_codes, guild_shop, inbound_promotion, nitro_subscriber_home, premium_gift, referral_trial, shop_browse, shop_catalog, shop_home_sort, storefront_nav, storefront_promotions, storefront_title, subscription_settings, wishlist_recommendations, wishlist_reorder |
| `crates/spellcheck` | 1 | lib |
| `crates/state` | 1 | domains |
| `crates/state-core` | 56 | domains, activity_privacy, archived_threads, badge_stamps, builtin_commands, cache, campaign_devtools, change_set, channel_details, channel_map, collectibles_shop, dm_order, emoji_packs, favorite_gif_categories, favorites_sort, folders, frecency, go_live, guild_memo, guild_shop, history_driver, history, legacy_command_suggestions, locale, member_list (+11) |
| `crates/state-model` | 1 | quests |
| `crates/task` | 3 | poll_timing, rt, work |
| `crates/timeline` | 1 | automod_card |
| `crates/tls` | 1 | lib |
| `crates/types` | 2 | js_number, shared_generics |
| `crates/types-foundation` | 21 | json, base64url, build_expiry, build_stamp, card_number, channel_tabs, conjure_link, creator_eligibility, creator_marketing, dismissible_content, fast_hash, keyboard_layout, layout_system, quests, spotify, summaries, telemetry_ring, text_case, tz, url_decode |
| `crates/types-models` | 11 | app_link, billing, channel_overrides, checkout, component, content_inventory, external_streaming, message, premium_discount, premium_upsell, user |
| `crates/ui-state-contract` | 1 | retained |
| `crates/user-settings` | 2 | frecency, lib |
| `crates/view-rules` | 10 | audit_log, channel_overwrites, event_schedule, family_controls, forum_post_bar, forum_posts, guild_acronym, message_limit, topical_navigation, try_it_out |
| `crates/views` | 19 | views, menus, audit_log_changes, ban_pages, channel_permissions, clock_text, command_permission_candidates, generic_search, inbox, info, keybind_hotkey, keybind_portal, keybinds, settings_search |
| `crates/voice` | 38 | call, media_stats, av_overrides, capture_settings, codec, connected_devices, desktop_parity, device_policy, engine_experiments, env, krisp_paths, latest, local_preview, media, noise, privacy_code, protocol, rtc_graph, rtc_region, sink_wants, slider_text, soundshare, spatial, video_policy, video_probe (+2) |
| `crates/voice-device` | 1 | hardware_id |
| `crates/ws` | 1 | native |
| `crates/xxh64` | 1 | lib |
| `desktop/discord-desktop` | 89 | nav, workspace, ui, platform, app, feature_hooks, a11y, activities, assets, boot, crash, i18n, main, modal, ops, session, voice, windows |
| `desktop/discord-desktop-app-api` | 119 | nav, chat, ui, voice, feature_hooks, clips, kit, media_viewer, overlay, platform, app_actions, assets, chunk, client_task, conjure, features_ui, forwarding, lazy, menu, mfa, modal, ops, registry, services, workspace |
| `desktop/discord-desktop-apps` | 84 | nav, ui, activities, chat, features_ui, launchable_games, lib, routes, rows |
| `desktop/discord-desktop-apps-view` | 1 | interaction_modal |
| `desktop/discord-desktop-auth` | 24 | login, nav, auth_art, lib, mfa_flow, mfa, playground |
| `desktop/discord-desktop-auth-view` | 18 | account_edit, account_removal, change_email, change_phone, claim_account, gift, link_page, login, manage_accounts, mfa, password_confirm, phone, phone_verification, register, reset_password, shared, signed_in_mfa, verification_email |
| `desktop/discord-desktop-base` | 21 | features_ui, activity_status_parts, clips_gallery, collectible_play, feature, gift_option, nameplate_style, parity_nodes, perk_card_spec |
| `desktop/discord-desktop-boosting` | 57 | nav, ui, chat, features_ui, lib |
| `desktop/discord-desktop-boosting-view` | 5 | marketing, add_boosts, apply, upsell |
| `desktop/discord-desktop-call-model` | 1 | call_models |
| `desktop/discord-desktop-cef` | 18 | capture, cookies, first_frame, gpu_linux, host_crash, host, ipc, keys, media, module, page, paint, process_name, rc, remote, runtime, video_stream, view |
| `desktop/discord-desktop-channel-list` | 30 | features_ui, channel_menu, action_menus, autocomplete, background_menu, banner_blur, banner_ink, banner, boost_goal, channel_dnd, channel_keyboard_dnd, channel_prefetch, channel_row_view, channels, channel_unread, favorites, guild_rows, header, lib, mana_list, mana_row_host, notices, placeholder_list, rows, server_menu (+2) |
| `desktop/discord-desktop-channel-list-view` | 27 | server_menu, channel_add_access, channel_integrations, channel_menu, channel_overview, channel_overwrite_add, channel_overwrite_editor, channel_permission_dialogs, channel_webhooks, create_channel, delete_channel, dialogs, dnd, entries, favorites_add, forum_upsell, guild_lockdown, guild_menu, linked_lobby_edit, raid_followups, report_raid, settings_invites, view_rows |
| `desktop/discord-desktop-channel-members` | 6 | autocomplete, hosted_row, lib, list, mana_member_list, model |
| `desktop/discord-desktop-channel-members-view` | 5 | activity_popouts, activity, dom_list, member_looks, view_rows |
| `desktop/discord-desktop-chat` | 196 | chat, nav, ui, feature_hooks, features_ui, voice_messages, app_api_rows, bio_markup, card_chat_hooks, gates, lib, menu, message_preview_hooks, row_openers, session_events, simple_rich_text_area, summaries, workspace_keybinds, workspace_message_menu |
| `desktop/discord-desktop-chat-attachments` | 4 | attachments, row_attachments, tiles, visual_placeholder |
| `desktop/discord-desktop-chat-cards` | 1 | chat_hooks |
| `desktop/discord-desktop-chat-composer-view` | 13 | uploads, autocomplete_popup, autocomplete_rows, autocomplete, command_field, eclair, launcher_run, markdown, metrics, schedule, typing, voice_status |
| `desktop/discord-desktop-chat-embeds` | 2 | embeds, field_grid |
| `desktop/discord-desktop-chat-model` | 12 | markup, bio, divider, highlight, perf, prepare, reveal_scope, row_cx, row_holds, system_row |
| `desktop/discord-desktop-chat-timeline-view` | 13 | automod_card, dm_welcome, executed_command_popout, hover_bar, jump_bar, message_menu, publish, reactions, text_preview_card, text_preview, text, text_whole, topic_modal |
| `desktop/discord-desktop-chat-uploads` | 2 | drag_log, files |
| `desktop/discord-desktop-checkpoint` | 18 | nav, lib |
| `desktop/discord-desktop-clips` | 45 | clips, features_ui, lib |
| `desktop/discord-desktop-commerce` | 74 | features_ui, ui, checkout_gift_card_balance, checkout_payment, game_shop, guild_shop, shop_collected, shop_collectibles_shared |
| `desktop/discord-desktop-conjure` | 146 | conjure, features_ui, lib, project_about, routes, ui |
| `desktop/discord-desktop-devtools` | 156 | ui, features_ui, nav, platform, chat, kit, lib |
| `desktop/discord-desktop-expressions` | 59 | chat, expression_picker_refresh, nav, features_ui, ui, lib |
| `desktop/discord-desktop-features` | 1 | lib |
| `desktop/discord-desktop-features-ui` | 171 | features_ui, checkout, app_shelf, call_rings, clip_drag, clips_capture_mode_cards, default_app_icon, dm_list_rows, float, game_icon, game_server_instructions_asset, gift_gradient, gift_icon, gift_reminder_nagbar, heading_pill, inbox_bell, panel_button, picker_pointer, plan_select_card_banner, premium_churn_offer, premium_pill, quest_copy_text, quest_tile_art, quest_video_notice, shop_card_art (+5) |
| `desktop/discord-desktop-forums` | 38 | nav, ui, chat, lib |
| `desktop/discord-desktop-forwarding` | 3 | dialog_preview, dialog, lib |
| `desktop/discord-desktop-forwarding-view` | 3 | activity_share, gates, ui |
| `desktop/discord-desktop-friends` | 33 | ui, nav, features_ui, lib |
| `desktop/discord-desktop-guild-discovery` | 40 | nav, ui, channel_link_card, invite_join_settings, lib, pinot_notice |
| `desktop/discord-desktop-guild-discovery-view` | 4 | accept_invite, create_invite, game_org_invite, invite_share |
| `desktop/discord-desktop-guild-events` | 6 | nav, lib |
| `desktop/discord-desktop-guild-events-view` | 5 | card, create, lib, markup, menu |
| `desktop/discord-desktop-guild-rail` | 16 | rail, lib, rail_unread |
| `desktop/discord-desktop-guild-rail-view` | 2 | discodo, native |
| `desktop/discord-desktop-guild-settings` | 79 | nav, features_ui, ui, autocomplete, community, insights, lib, routes |
| `desktop/discord-desktop-guild-settings-view` | 24 | emoji, linked_role_connect, member_verification, badge_grid, boost_perks, confirm, draft, engagement, guild_card, official_messages, rejected, server_tag, soundboard, sticker_boosters, sticker_progress, stickers, stickers_tiers, tier_close_hint, withdraw |
| `desktop/discord-desktop-inbox` | 22 | nav, ui, features_ui, lib, message_reminders, notification_sounds, reaction_notifications |
| `desktop/discord-desktop-inbox-view` | 2 | for_later_coachmark, notification_settings |
| `desktop/discord-desktop-kit` | 89 | settings, expression_picker_refresh, chat, ui, text_layout, activity_card, activity_status, app_embed, attachment_intake, block_confirm, burst_colors, channel_list_parts, clip_comments, connect_app_button, content_image, cosmetics, dialog_tools, discover, discovery_header, emoji_button, emoji_popout_shared, event_status, feedback, file_icons, files (+38) |
| `desktop/discord-desktop-markup` | 7 | chat, nav |
| `desktop/discord-desktop-media-viewer` | 19 | video, video_player, viewer, actions, audio, author, cursors, embed_player, features_ui, lib, view |
| `desktop/discord-desktop-media-viewer-view` | 1 | preload |
| `desktop/discord-desktop-message-preview` | 2 | preview_row_view, preview |
| `desktop/discord-desktop-message-row` | 8 | chat, lib |
| `desktop/discord-desktop-nitro-home-view` | 10 | hero, bento, backdrop, model, plan_cards, reads, sections |
| `desktop/discord-desktop-onboarding` | 27 | nav, ui, dm_welcome, lib, new_member_badge |
| `desktop/discord-desktop-onboarding-view` | 3 | channel_browser, nux, page |
| `desktop/discord-desktop-overlay` | 39 | overlay, lib |
| `desktop/discord-desktop-platform` | 172 | electron_sync, activities, webview, lifecycle, fps, os_notifications, tray, drag_out, global_keys, browser, eye_dropper, proxy, window_capture, activity_presses, annotate, appearance, app_icon, app_theme, app_title, app_updates, attention, autostart, badge, boot_state, bug_bundle (+87) |
| `desktop/discord-desktop-premium` | 111 | nav, features_ui, app_openers, composer_gift_button, lib, purchase_follow_up |
| `desktop/discord-desktop-premium-view` | 6 | features_ui |
| `desktop/discord-desktop-private-channels` | 3 | ui, lib |
| `desktop/discord-desktop-private-channels-view` | 4 | clean_up_gdms, edit_group, leave_group, new_message |
| `desktop/discord-desktop-profile` | 83 | nav, features_ui, ui, lib |
| `desktop/discord-desktop-profile-view` | 17 | editor, card, checkpoint, menus, model, provisional, status_bubble, view |
| `desktop/discord-desktop-quests` | 70 | nav, features_ui, ui, hexagon_perk_restore, lib |
| `desktop/discord-desktop-quests-view` | 2 | lib, survey_card |
| `desktop/discord-desktop-quickswitcher` | 3 | nav, lib |
| `desktop/discord-desktop-quickswitcher-view` | 2 | nav |
| `desktop/discord-desktop-safety` | 71 | nav, chat, features_ui, age_verification, captcha, lib, restricted_hours, ui |
| `desktop/discord-desktop-safety-view` | 3 | banners, dm_verification, lib |
| `desktop/discord-desktop-search` | 14 | nav, lib |
| `desktop/discord-desktop-search-view` | 2 | popout, rules |
| `desktop/discord-desktop-shared` | 38 | spellcheck, shared, logging, account_slot, binding, bridge, checkout_link, client_op, client_task, clips_overlay, coalesce, events, fixture_images, gift_animation, hdr_policy, held_single_use, instance, intl_text, locale, lottie_sticker, media, open_place, qr, result_ext, runtime_libs (+7) |
| `desktop/discord-desktop-shop` | 58 | nav, features_ui, ui, chat, game_shop, lib, routes, surfaces |
| `desktop/discord-desktop-shop-view` | 2 | browse, bundle_art |
| `desktop/discord-desktop-updater` | 22 | install, access, apply_record, app_updates, bug_reports, build, delta, download, electron_state, engine_analytics, engine, launcher_settings, linux_launcher, phoenix, session, signature, testers, tokens, updater |
| `desktop/discord-desktop-user-panel-view` | 3 | device_menu, ops, panel |
| `desktop/discord-desktop-user-settings` | 71 | nav, platform, features_ui, ui, lib |
| `desktop/discord-desktop-user-settings-view` | 20 | appearance, voice, account, connections_link, hexagon, settings_menu_quick, settings_menu, standing |
| `desktop/discord-desktop-video` | 25 | alpha_loop, backend, dri_watch, element, frame_lane, gst_aac, gst_decode, gst_fetch, gst, gst_vulkan_probe, header_probe, hw, lib, linux, owned_audio, owned, pipeline_calls, player, poster, stall_watch, video, vp9_alpha, vp9_loop, webm, zero_copy |
| `desktop/discord-desktop-video-api` | 1 | stage |
| `desktop/discord-desktop-voice` | 192 | voice, features_ui, chat, rows, ui, lib, nav |
| `desktop/discord-desktop-voice-view` | 4 | activity_card, console, join, rtc_panel |
| `desktop/discord-desktop-workspace` | 155 | nav, ui, area_rows, chat, voice, a11y, channel_list, custom_keybinds, right_dock, window_visibility, account_runs, account_windows, actions, app_calls, channel_list_calls, channel_list_hooks, channel_list_state, deep_links, feature_slots, feedback, game_mode, host, launchable_games, lazy, lib (+16) |
| `desktop/discord-gpui-support` | 3 | file_transfer, frame_pacing, touchpad_fling |
| `desktop/leyline` | 147 | hosted, stories, ai, charts, slider, avatar, badge, baseline_slot, bidi_row, bidi_text, box_pool, button_group, choice, clamp, color_picker, combo_box, components, context_menu, countdown, css, date_picker, diagonal_facepile, eased_paint, ellipsis_row, el_rare (+62) |
| `desktop/mana-foundation` | 28 | components, cache, frames, bidi, external_url, frame_source, ids, interval, layer_probe, leaf, motion, perf, redraw, text_scale, visibility, web_assets, wheel_stats, window_state, zoom |
| `desktop/mana-gpui` | 135 | components, a11y_tree, i18n, media, a11y_check, assets, field_state, fonts, frame_watch, full_rate, gpu_poll, gpu_texture, gradient_theme, haptics, heavy, inline_box, motion_preference, native_window, palette, press_drops, spoiler_box, text_runs, theme_mix, theme, viewport_probe (+1) |
| `desktop/mana-gpui-tokens` | 5 | tokens, icon_name, icons, zoom |
| `desktop/mana-image` | 20 | media, lottie, images, placeholder, svg_compat |
| `desktop/mana-rive` | 3 | display_list, gpu, runtime |
| `desktop/mana-stories` | 57 | drawn, view_tree, void, controls, dates, gallery, global_banner, guild_icons, live, nitro, popover, rive_filter, rive, select_family, shell, stories, tooltips, web_rows |
| `desktop/nexus-gpui` | 1 | lib |
| `desktop/orb-void-stage` | 10 | director, egg, frame, overflow, plate, render, rock_field, sprites, still, surface |
| `desktop/vendor/accesskit_atspi_common` | 4 | adapter, context, node, rect |
| `desktop/vendor/accesskit_consumer` | 3 | node, text, tree |
| `desktop/vendor/cosmic-text` | 4 | font, shape |
| `desktop/vendor/gpui-base` | 8 | auto_scroll, focus_trap, reduce_motion, root, scrollbar, text_boundary, text, text_selection |
| `desktop/vendor/gpui-pre` | 99 | window, elements, text_system, app, hdr, platform, keymap, profiler, rect_cull, scene, asset_cache, damage, element, render_effects, svg_renderer, taffy, view, action, arena, debug_overlay, discord_bounds_tree, discord_scene_sort, gestures, gpu_texture, key_dispatch (+7) |
| `desktop/vendor/gpui-pre-http-client` | 1 | http_client |
| `desktop/vendor/gpui-pre-linux` | 46 | linux |
| `desktop/vendor/gpui-pre-scheduler` | 2 | executor, scheduler |
| `desktop/vendor/gpui-pre-wgpu` | 25 | wgpu_renderer, cosmic_text_system, wgpu_context, discord_colr, discord_locked_queue, discord_uploads, wgpu_atlas, wgpu_dmabuf, wgpu_vulkan_decode, wgpu_vulkan_opaque_timeline |
| `discord_client_release_health/errmon_redact/src` | 2 | lib, matcher |
| `discord_common/rust/delta_update` | 4 | apply, lib, mt_brotli_decode, verify |
| `discord_common/rust/discord_webp` | 53 | enc, dsp, dec, sharpyuv, alloc, container, mux |
| `discord_common/rust/endsley_bsdiff` | 1 | lib |
| `discord_common/rust/fs_utils` | 1 | lib |
| `discord_updater/updater_client/src` | 6 | api, db, install, lib, query, repair |
| `discord_updater/updater_shared/src` | 2 | install_state, lib |
| `media_engine/components/audio` | 11 | playback-audio, common-audio-device |
| `media_engine/components/ipc` | 3 | ipc-transport |
| `media_engine/components/video` | 60 | third_party, coding, video-render, util, video-codec |
| `media_engine/engine/library-codecs` | 1 | lib |
| `media_engine/engine/media-host` | 3 | host_gpu_priority, lib, openh264 |
| `media_engine/engine/media-playback` | 3 | audio, output, reorder |
| `media_engine/engine/media-surfaces` | 1 | lib |
| `media_engine/engine/oop-media` | 13 | activity_textures, client, desktop, direct, library, link, playback, shared_audio, sounds, streams, supervisor, video, wire |
| `media_engine/foundation/hw-caps` | 1 | lib |
| `media_engine/foundation/media-demux` | 3 | codec, mp4, webm |
| `media_engine/foundation/media-observe` | 1 | queue_report |
| `media_engine/foundation/media-perf-stream` | 1 | lib |
| `media_engine/foundation/media-rt` | 2 | gpu_boost |
| `media_engine/foundation/media-source` | 1 | memory |
| `media_engine/foundation/pixel-convert` | 16 | scale, area, box_filter, plane_ops, plane, premultiply, rotate, scaled, swizzle, yuv |
| `media_engine/foundation/video-frame` | 4 | cpu, pool, rgba_pool, surface |
| `media_engine/sys/cuda` | 2 | cuda-incubator |
| `media_engine/sys/dav1d` | 1 | dav1d |
| `media_engine/sys/libva` | 1 | libva-sys |
| `media_engine/sys/vpx` | 1 | vpx |
| `media_engine/third_party/zune-jpeg-0.5.15` | 14 | color_convert, idct, upsampler, bitstream, decoder, headers, huffman, mcu_prog, mcu, misc, worker |
| `third_party/discord-markdown` | 23 | markdown, confusables |
| `third_party/minidumper` | 2 | minidumper-0.10.1 |
| `third_party/ruzstd` | 12 | decoding, bit_io, blocks, fse, huff0 |

## GPUI constructs (vs. public Zed/GPUI)

Fork `gpui-pre` (Zed GPUI, upstream URL `github.com/zed-industries/zed` in the binary). Found `type_name` paths and mapping:

| In binary | Zed/GPUI term | Note |
|---|---|---|
| `gpui::app::entity_map::Entity<T>` (1000x), `EntityId` | `Entity<T>` (formerly `Model`/`View`) | new GPUI API (Zed ≥ 2025, `Entity` instead of `Model/View`) |
| `gpui::view::ViewElement` (1318x), `gpui::view::AnyView` | `AnyView`/view element | – |
| `gpui::element::Render`, `RenderOnce`, `IntoElement`, `AnyElement` | Traits `Render`, `RenderOnce`, `IntoElement` | identical |
| `gpui::app::App`, `Context<`(1) | `App`, `Context<T>` (replaces `AppContext/ViewContext/WindowContext`) | no `WindowContext/ViewContext` strings -> new API |
| `gpui::window::{Window, FocusHandle, Hitbox, ElementId}` | same | – |
| `gpui::elements::{div::Div, div::Stateful, canvas::Canvas}` | `div()`, `Stateful<Div>`, `canvas()` | – |
| `gpui::geometry::{Pixels, Bounds, Size, Point}` | same | – |
| `gpui::subscription::Subscription` | same | – |
| `gpui-pre/src/{scene, taffy, text_system, keymap, action, key_dispatch, arena, asset_cache, svg_renderer, platform}` | Zed `crates/gpui/src/*` | layout via `taffy-0.15.1` |
| `gpui-pre-scheduler` | Zed `scheduler` crate / executor | `ForegroundExecutor/BackgroundExecutor` strings missing (inlined) |
| `gpui-pre-linux` (x11/, wayland/, headless/) | Zed `gpui/src/platform/linux` | split out as separate crate + many `discord_*.rs` patches |
| `gpui-pre-wgpu` (`wgpu_renderer`, `wgpu_atlas`, `wgpu_context`) | Zed `gpui_wgpu` / formerly `blade` renderer | **no Blade**: `blade_graphics` 0 hits; renderer = wgpu 30 (Vulkan first: `discord_vulkan_first.rs`, GLES fallback) |
| `gpui_shared_string`, `gpui_backend`, `gpui_fields`, `gpui_tokens`, `gpui_base` | Zed `SharedString` etc. | partly Discord-specific |

Discord extensions to the fork (not in upstream Zed, fact from paths): `gpui::hdr::{tone_map, gain_map, rwtmo, HdrStorage::ExtendedSrgb}`, `gpui::Nv12Image`, `VideoColorSpace`, `ycbcr_to_rgb_matrix`, `surface_sampling::lanczos2_taps`, `rect_cull`, `discord_bounds_tree`, `discord_scene_sort`, `damage`, `render_effects`, `gpui::components::{motion, a11y_state, line_clamp, smooth_scroll, wheel_glide, tab_slot}`, `gpui::i18n`, Wayland: `discord_hdr_layers`, `discord_text_input_v3`, `discord_pointer_lock`, `discord_layer_shell_connection`, X11: `discord_steam_deck`, `discord_refresh_park`; wgpu: `wgpu_dmabuf`, `discord_linux_dmabuf_nv12/nvidia_plain_device`, `wgpu_vulkan_decode`, `wgpu_vulkan_opaque_timeline` (video zero-copy).

WGSL shader entry points (GPUI standard + Discord): `vs/fs_quad`, `_shadow`, `_underline`, `_mono_sprite`, `_poly_sprite`, `_subpixel_sprite`, `_path_tile`, `_surface` (Zed set) plus `*_layered`, `fs_opaque_quad`, `fs_discord_surface(_color)`, `fs_discord_hdr_tile`, `fs_discord_gain_map_tile`, `fs_gaussian`, `fs_halve`, `fs_compose`, `fs_effect`, `fs_texture_sprite`, `fs_clear`.

## Embedded Assets (`raw/assets_counts.txt`, `raw/zstd_classes.txt`)

Sections: `.text` 223 MB, `.rodata` 86 MB, `.eh_frame` 47 MB, `.data.rel.ro` 10 MB.

| Type | Count | Classification |
|---|---|---|
| SPIR-V (0x07230203, 4-aligned, valid version) | 95 (96 raw) | ASSUMPTION: Rive Vulkan renderer pipelines (`rive::gpu::DrawPipelineVulkan`) |
| WGSL (`@vertex`/`@fragment`/`@compute`) | 55 / 69 / 8 | GPUI wgpu shaders + Discord effects (see above) |
| GLSL `#version` | 3 | GLES fallback (ASSUMPTION) |
| Metal (`metal_stdlib`) | 0 | no macOS code in the Linux build |
| zstd frames | 1688 magic, 977 decodable (57.4 MB decompressed) | 743 SVG, 220 JSON, 11 ICO (`00000100`), 2 text, 1 Rive; 711 = false positives/truncated |
| PNG | 189 | UI images (e.g. `orbs/reward_tile_v3.png`) |
| SVG (`<svg` raw) | 173 | icons (in addition to 743 in zstd) |
| WebP (RIFF/WEBP) | 44 | – |
| JPEG / GIF89a | 19 / 2 | – |
| TTF (0x00010000) / OTF (`OTTO`) / WOFF2 | ~44 (heuristic) / 3 / 0 | font URLs in the binary: Noto (symbols, math), MuseoModerno, Playpen-Sans, Orbitron, CherryBomb, Pixelify-Sans (profile/nameplate fonts) |
| MP3 (ID3) | 74 | sounds (e.g. `orb_void/orb_void_*.mp3`) |
| Rive (`RIVE`) | 2 (+1 in zstd) | Rive animations (`mana-rive`, `rive-files`) |
| gzip | 3 | – |
| ZIP (PK0304) | 2 | – |
| SQLite header | 2 | presumably strings from SQLite itself, no DB |
| WASM | 0 | – |
| Lottie JSON | 0 raw | Lottie data presumably in the 220 zstd JSONs (`crates/lottie`) |
