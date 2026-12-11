// RECONSTRUCTION from disassembly, not original source code.
// Binary: bin/discord-phoenix (stripped, PIE, x86-64), build string in the binary:
//   "discord-desktop-phoenix@0.1.0-dev.20261209223016.g5738c3c+integrated", channel "release/phoenix_desktop"
// Method: rizin -n (raw mapping of the PT_LOADs, without aaa), objdump, own xref tools (tools/*.py).
// Function boundaries from .eh_frame_hdr. Names = assigned by me. "ASSUMPTION" = not verified.
// All calls in main go indirectly through GOT slots with R_X86_64_RELATIVE (target in comment).

// ---------------------------------------------------------------- _start @ 0x0a9f5a40 (ELF e_entry)
// endbr64; xor ebp,ebp; ... lea rdi,[0x0a9f81fb]; call [GOT 0x188ed358 = __libc_start_main@GLIBC_2.34]; hlt
extern "C" fn _start() -> ! {
    __libc_start_main(
        main, /*0x0a9f81fb*/
        argc, argv, 0, 0, rtld_fini, stack_end,
    );
}

// ---------------------------------------------------------------- main @ 0x0a9f81fb (C-ABI main, rustc-generated)
// mov rdx,rsi; mov al,[__rust_no_alloc_shim_is_unstable 0x69469e8]; movsxd rsi,edi;
// lea rdi,[0x0aaca2f5]; xor ecx,ecx; jmp 0x0aaca2b9
fn main(argc: i32, argv: *const *const u8) -> isize {
    // 0x0aaca2b9 = std::rt::lang_start::<()>  -> call [0x188ed4a0] = lang_start_internal @0x17ee3cf0
    // closure-vtable @0x17f249a0, sigpipe = 0 (DEFAULT)
    std::rt::lang_start(
        rust_main, /*0x0aaca2f5*/
        argc as isize,
        argv,
        /*sigpipe*/ 0,
    )
}

// ---------------------------------------------------------------- rust_main @ 0x0aaca2f5 .. 0x0aaca49f (426 B)
// This is the actual `fn main()` of the crate discord_desktop (source according to panic strings:
// ".../libdiscord/desktop/.../src/main.rs").
fn rust_main() {
    // 0x0aaca2fc: &str "libdiscord-desktop:integrated:7dc9a3544f48" (len 0x2a) -> build/instance ID
    let build_id: &str = "libdiscord-desktop:integrated:7dc9a3544f48";

    // 0x0aaca313 call [0x188ed4a8] -> 0x11a151e0  (see is_linux_relaunch below)
    if is_linux_relaunch() {
        // 0x0aaca491 call [0x188ed510] -> 0x11a14cd0 : relaunch/exediff prefetch path
        //   (calls 0x11a1c420/0x11a1c660/0x11a1c2e0; details not analyzed)
        linux_relaunch_main();
        // 0x0aaca499 call [0x188ed518] -> 0x17ee5420 : ASSUMPTION std::process::exit
        std::process::exit(0);
    }

    // Process bootstrap, in original order:
    init_0x135936b0(); // 0x0aaca321 -> 0x11195307 (jmp thunk) -> 0x135936b0; purpose unclear (32 B)
    tune_malloc_and_tokio(); // 0x0aaca327 -> 0x11194e2e: strings "glibc malloc tuned", "allocator free pages released",
                             //   "TOKIO_WORKER_THREADS" -> malloc tuning + Tokio worker count from env
    read_launcher_env(); // 0x0aaca32d -> 0x0f2f2502: std::env::var("DISCORD_LAUNCHER_INVOKED_AT_MS") (0x115f9da8),
                         //   then std::env::remove_var (0x15f51d52, panic text "failed to remove environment variable");
                         //   also knows "--print-voice-engine" (same string region)
    init_storage_updater(); // 0x0aaca333 -> 0x111b4f72: "com.discord.libdiscord.storage", "LIBDISCORD_DATA_DIR",
                            //   "integratedupdater: ..." -> data directory + integrated updater
    register_platform_hooks(); // 0x0aaca339 -> 0x0f116290: fills ~14 function pointers from GOT 0x188ed418..0x188ed498
                               //   into a global hook table (dependency injection), ASSUMPTION
    install_app_object(); // 0x0aaca33f -> 0x110eb1f2: builds 0x240-byte object (0x1123c40d), boxes it
                          //   as Box<dyn _> (vtable 0x183c01a0) and passes it to 0x15cd5206 (sets global 0x18d0a940)

    // 0x0aaca345..0x0aaca439: build metadata as &str pairs on the stack:
    //   commit "5738c3cb341ccc1627c2b0a4b3d43728f0d813f7" (40), "env", Sentry DSN
    //   "https://[REDACTED]@o64374.ingest.us.sentry.io/[REDACTED]",
    //   release "discord-desktop-phoenix@0.1.0-dev.20261209223016.g5738c3c+integrated",
    //   build-number "1796856753753", date "20261209", channel "release/phoenix_desktop",
    //   version "0.1.0-dev.20261209223016.g5738c3c", "2901"
    init_crash_reporting(BuildInfo { .. }); // 0x0aaca44c -> 0x0f3288e8: feature list
                                            //   "cef,dave-required,integrated,krisp,linux-video,playground", Sentry/crash handler

    // 0x0aaca452: JSON literal {"ingest":{"desktop-linux":true,"desktop-macos":true,"desktop-windows":true}}
    init_telemetry_ingest(r#"{"ingest":{...}}"#); // 0x0aaca45c -> 0x15d1168d -> 0x0e0d4c49
    install_ui_hooks(); // 0x0aaca462 -> 0x0aade4d2: ~30 function pointers into a table (as above)
                        // 0x0aaca468/0x0aaca46f: (fn 0x0aade870, &"features_session") -> 0x0fd76e68
    register_session("features_session", 0x0aade870 as fn());
    run_app(); // 0x0aaca483 -> 0x0f2f6d67  (see below)
}

// ---------------------------------------------------------------- is_linux_relaunch @ 0x11a151e0
// std::env::args() (0x17ee4780) -> skip(1) -> next(); comparison via SSE on 24 bytes:
//   bytes[0..16] == "--phoenix-linux-" (@0x1756e90) && bytes[16..24] == "relaunch" (@0x1744700)
fn is_linux_relaunch() -> bool {
    let mut args = std::env::args();
    drop(args.next());
    matches!(args.next(), Some(a) if a == "--phoenix-linux-relaunch")
    // Note: .rodata also contains "--phoenix-linux-exediff-prefetch" (shared prefix); this check only uses "relaunch".
}

// ---------------------------------------------------------------- run_app @ 0x0f2f6d67 .. 0x0f2f6e4a
// UI framework = Discord fork of Zed GPUI ("gpui-pre", "gpui-pre-linux", "gpui-pre-wgpu", "mana-gpui").
fn run_app() {
    font_env(); // 0x133575d0: reads ZED_FONTS_GAMMA, ZED_FONTS_GRAYSCALE_ENHANCED_CONTRAST, ZED_FONTS_SUBPIXEL_ENHANCED_CONTRAST
    detect_compositor(); // 0x11192f24: GAMESCOPE_WAYLAND_DISPLAY, XDG_CURRENT_DESKTOP, HYPRLAND_INSTANCE_SIGNATURE,
                         //   DISPLAY, DISABLE_GAMESCOPE_WSI
    select_backend(); // 0x111c65ac: ZED_HEADLESS, GPUI_X11_SCALE_FACTOR, WAYLAND_DISPLAY, DISPLAY, Xft.dpi
                      //   -> choice of Wayland / X11 / headless (like Zed gpui_linux::current_platform)
    tokio_threads(); // 0x11195330: TOKIO_WORKER_THREADS
    if
    /* condition not resolved */
    true {
        return platform_run(); // 0x0f2f6d93: tail-jmp 0x1116db1e  -> ASSUMPTION Application::run(...) (event loop)
    }
    // Error/alternative path: 0x11175a19, 0x0f1be66d, then 0x17ee5420 (ASSUMPTION process::exit)
}
