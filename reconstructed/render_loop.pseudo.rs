// RECONSTRUCTION from disassembly, not original source code.
// Stack: Discord fork of Zed GPUI, vendored under desktop/vendor/{gpui-pre, gpui-pre-linux, gpui-pre-wgpu},
// plus desktop/discord-gpui-support (frame_pacing.rs) and desktop/mana-gpui (frame_watch.rs, native_window.rs).
// GPU: wgpu 30.0.1 / wgpu-core 30.0.1 / wgpu-hal 30.0.1 (Vulkan via ash 0.38, GL/EGL fallback), naga 30.0.1.
// NO blade-graphics. Window: Wayland (wayland-client 0.31) or X11 (x11rb 0.13), headless possible.
// Structure follows Zed gpui (window.rs on_request_frame); Discord patches with prefix "discord_*".

// ---------------------------------------------------------------- 1. Platform: frame clock (Wayland)
// 0x121a5960 (wayland/window.rs:966-1039): handler for wl_surface.frame callback (event "done") – ASSUMPTION
// after Zed: WaylandWindowStatePtr::frame(). Calls frame pacing (0x143d9981 via slot 0x18b34480) and
// then callbacks.request_frame(RequestFrameOptions{..}) -> on_request_frame (section 2).
// X11: x11/window.rs + discord_idle_frames.rs, discord_refresh_park.rs (refresh clock parked when idle).
fn wayland_frame_done(state: &WaylandWindowStatePtr) {
    state.frame_pacing.note_vsync(Instant::now()); // 0x143d9981: Instant + Duration (frame_pacing.rs:508)
    state.request_new_frame_callback(); // request next wl_surface.frame (ASSUMPTION)
    (state.callbacks.request_frame)(RequestFrameOptions {
        force_render: false,
        require_presentation: true,
    });
}

// ---------------------------------------------------------------- 2. Window frame callback @0x1408e570 .. 0x1408f8a0
// Closure from Window::new (gpui-pre/src/window.rs:2121-2319), registered via vtable slot 0x18599d38,
// called directly from 0x1409c58d. Log strings in order:
//   "deferring window draw request while the App is borrowed"  (window.rs:2121)
//   "reading power state for frame request for window "         (2135/2142)
//   "rescheduling throttled frame for window "                  (2200/2209)
//   "running next-frame callbacks for window "                  (2239/2250)
//   "frame duration" (profiler measurement)                      (2288-2296)
//   "scheduling follow-up frame for window "                    (2312)
//   discord_idle_frames.rs:15, profiler/journal.rs:840
fn on_request_frame(handle: &AnyWindowHandle, cx: &AsyncApp, opts: RequestFrameOptions) {
    let Ok(app) = cx.app.try_borrow_mut() else {
        // RefCell check (cell.rs:1436)
        log::debug!("deferring window draw request while the App is borrowed");
        return schedule_retry();
    };
    let power = read_power_state(window_id); // 0x13f951a0; battery/power saving affects pacing
                                             // --- Discord frame_pacing (discord-gpui-support) ---
    let now = Instant::now(); // 0x17ec5ad0
    let pacing = &mut window.frame_pacing;
    let fps_cap = pacing.interval_for(power, window.is_focused, ..); // 0x143d9693 / 0x143d99bd
    if !pacing.is_due(now) {
        // 0x143d95a9 (see section 3)
        log::trace!("rescheduling throttled frame for window {id}");
        executor.spawn_after(pacing.next_deadline - now, request_frame_again); // 0x13f95e40 / 0x1410fd30
        return;
    }
    // --- Zed standard part ---
    let next_frame_callbacks = take(&mut window.next_frame_callbacks);
    if !next_frame_callbacks.is_empty() {
        log::trace!("running next-frame callbacks for window {id}");
        for cb in next_frame_callbacks {
            cb(window, app);
        }
    }
    let invalidated = window.invalidator.is_dirty();
    if invalidated || opts.force_render || window.discord_idle_frames.pending() {
        pacing.advance(now, interval); // 0x143d9546 -> 0x143d95f3 (section 3)
        pacing.update_fps_estimate(..); // 0x143d9a81: fps = 1.0 / (secs + nanos/1e9) -> +0x48 (f32)
        profiler::measure("frame duration", || {
            // 0x13f5e8d0
            handle.update(app, |_, window, cx| {
                window.draw(cx); // layout + paint -> scene (scene.rs, discord_scene_sort.rs)
                window.present(); // -> PlatformWindow::draw(&scene) (section 4)
            });
        });
    } else if window.needs_present {
        window.present();
    }
    if window.wants_follow_up_frame() {
        // animations/video active
        log::trace!("scheduling follow-up frame for window {id}");
        platform_window.request_frame(); // 0x1410fd30
    }
}

// ---------------------------------------------------------------- 3. Frame pacing (discord-gpui-support/src/frame_pacing.rs)
// Exact from disassembly; Option<Instant> with niche tag nanos == 0xFFFF_FFFF for None.
const SLACK: Duration = Duration::from_nanos(2_000_000); // 0x1e8480 = 2 ms tolerance
struct FramePacer {
    next_deadline: Option<Instant>, /*+0x0/+0x8*/
    /*...*/ fps_estimate: f32, /*+0x48*/
}

// 0x143d95a9 (frame_pacing.rs:91)
fn is_due(p: &FramePacer, now: Instant) -> bool {
    match p.next_deadline {
        None => true,
        Some(d) => now + SLACK >= d,
    } // 0x17ef5080 = Instant+Duration (panics on overflow)
}
// 0x143d95f3 (frame_pacing.rs:101): advance deadline along the target grid without accumulating drift
fn advance(p: &mut FramePacer, now: Instant, interval: Duration) {
    let base = match p.next_deadline {
        Some(d) if !(now - d /*0x17ec5a50 saturating*/ >= interval) => d, // within one interval: keep grid
        _ => now, // too far behind: restart from now
    };
    p.next_deadline = Some(base + interval);
}
// 0x143d9546 (frame_pacing.rs:114)
fn schedule(p: &mut FramePacer, now: Instant, interval: Duration) {
    if is_due(p, now) {
        advance(p, now, interval)
    } else {
        p.next_deadline = Some(now + interval)
    }
}
// 0x143d9a81
fn update_fps_estimate(p: &mut FramePacer, frame_time: Option<Duration>) {
    p.fps_estimate = match frame_time {
        None | Some(Duration::ZERO) => 0.0,
        Some(d) => 1.0 / (d.as_secs() as f32 + d.subsec_nanos() as f32 / 1e9),
    }; // constants @0x1905108=1.0, @0x1914848=1e9
}

// ---------------------------------------------------------------- 4. Platform draw -> renderer
// Wayland: 0x12241fe0 (wayland/window.rs:2214-2221, 896), X11: 0x1223c950 (x11/window.rs:1921-1939)
fn platform_window_draw(&self, scene: &Scene) {
    let mut st = self.state.borrow_mut();
    if st.renderer.needs_recovery() {
        if let Err(e) = st.renderer.recover() {
            log::warn!("GPU recovery failed, will retry on next frame: {e}");
            return;
        }
    }
    st.renderer.draw(scene); // via slot 0x18b34e20 -> 0x13550080
}

// ---------------------------------------------------------------- 5. WgpuRenderer::draw @0x13550080 .. 0x13550c40 (wgpu_renderer.rs:1251-1302)
fn wgpu_renderer_draw(&mut self, scene: &Scene) {
    if self.gpu_errors > 0 {
        log::warn!(" GPU error during frame (failure {n})"); // wgpu_renderer.rs:1251
        if self.gpu_errors > MAX {
            panic!("Too many consecutive GPU errors. Last error: {e}");
        } // :1258
    }
    self.update_surface_size_if_needed(); // 0x13548470 / discord_surface_config.rs (0x13591590)
    let frame = match self.surface.get_current_texture() {   // 0x13617070 = wgpu::Surface::get_current_texture
        // ("This surface has not been configured yet." surface.rs:164)
        Ok(t) /*Suboptimal -> reconfigure*/ => t,
        Err(Outdated | Lost) => { self.surface.configure(&self.device, &self.config); return; }  // 0x13617560
        Err(Timeout) => return,
        Err(e) => { self.note_gpu_error(e); return; }       // "Surface texture validation error"
    };
    if self.hdr.requested && !surface_has_hdr_format() {
        log::info!("hdr: the window's surface offers no HDR format; drawing SDR");
        // discord_hdr.rs:174
    }
    self.draw_with_damage(scene, &frame); // 0x13553b00: damage tracking ("damage_fill",
                                          //   "damage_verify", "damage_kept", "damage_copy", "hdr_compose")
                                          //   -> 0x13556e20 main passes
    self.queue_submit_guarded(); // 0x13531a40 ("the renderer's queue locked again on the
                                 //   thread holding it (a wgpu callback inside a guarded submit?)")
    frame.present(); // 0x1361aff0 = wgpu::SurfaceTexture::present
                     //   -> 0x13627cd0 -> 0x136a57a0 -> wgpu-core surface_present 0x136809f0
}

// ---------------------------------------------------------------- 6. Pass setup @0x13556e20 .. 0x1355d2e0 (25 KB)
// Labels in order: "gpu_prepass_encoder" -> "main_encoder" -> "main_pass" -> bind groups
// "path_tiles_bind_group", "instance_buffer", "atlas_texture_bind_group", "atlas_sampler", "globals_buffer",
// "globals_bind_group", "surface_params", "gpui_effect_shaders" ("// Discord local patch (render-effect...")
// Pipelines (WGSL, naga): quads(_layered), opaque_quads, shadows, underlines, paths/path_tiles, mono/subpixel/poly sprites,
// texture_sprite, surfaces_color / surfaces_hdr (vs/fs_discord_surface*), effect_blur; NV12 DMABUF import
// ("nv12_dmabuf_targets", wgpu_dmabuf.rs, wgpu_vulkan_decode.rs) for video without CPU copy.
fn draw_passes(&mut self, scene: &Scene, target: &TextureView) {
    let mut pre = self
        .device
        .create_command_encoder(&desc("gpu_prepass_encoder")); // 0x13616d10
                                                               /* offscreen/effect pre-passes */
    let mut enc = self.device.create_command_encoder(&desc("main_encoder"));
    {
        let mut pass = enc.begin_render_pass(&desc("main_pass", target)); // 0x13616280
        for batch in scene.batches() {
            // discord_scene_sort.rs
            match batch {
                Quads(q) => self.draw_quads(&mut pass, q),
                Shadows(s) => { /* ... */ }
                Paths(p) => { /* ... */ }
                Underlines(u) => { /* ... */ }
                MonochromeSprites(..) | SubpixelSprites(..) | PolychromeSprites(..) => { /* ... */ }
                Surfaces(s) => self.draw_surfaces(&mut pass, s), // video/CEF layer (dmabuf/NV12)
            }
            // per batch: queue.write_buffer(instance_buffer) 0x1361acd0, set_pipeline/set_bind_group/draw (0x13615eb0..0x136160a0)
        }
    }
    self.queue.submit([pre.finish(), enc.finish()]); // 0x13616540
}

// ---------------------------------------------------------------- 7. Watchdog @0x13477c10 (mana-gpui/src/frame_watch.rs:67-68)
// vtable entry (slot 0x184e5cf8). Fields: "windows", "frame_path", "drains", "display_link", "displays".
fn frame_watch_tick(cx: &mut App) {
    for w in key_windows() {
        if w.had_input_since_last_frame() && w.frame_overdue() {
            w.restart_frame_source(); // re-create display link/frame callback
            log::warn!("frames: no frame after input in a key window; frame source restarted");
        }
    }
}
// GPU device lost recovery (0x12043fd0 / 0x12044a60, wgpu_renderer.rs:2330-2404):
//   "GPU device lost, recreating context..." -> new WgpuContext ("recover requires gpu_context") -> "GPU recovery complete".
