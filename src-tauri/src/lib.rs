#[cfg(test)]
mod branding_tests;
mod community;
mod connection_health;
mod discord;
mod engine;
mod health;
mod model;
mod prerequisites;
mod profile_store;
mod voice_proxy;

use community::{CommunitySnapshot, CommunitySource, HealthResult};
use connection_health::{Monitor, Snapshot as ConnectionHealth};
use engine::EngineManager;
use health::ScanControl;
use model::{AppStatus, ProxyProfile};
use prerequisites::{InstallResult, PrerequisiteStatus, SetupControl};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

#[derive(Default)]
struct FailoverPlan {
    remaining: Vec<String>,
    active_id: Option<String>,
    generation: u64,
}

impl FailoverPlan {
    fn clear(&mut self) {
        self.remaining.clear();
        self.active_id = None;
        self.generation = self.generation.wrapping_add(1);
    }

    fn next_candidate(
        &mut self,
        candidates: Vec<community::Candidate>,
        history: &std::collections::HashMap<String, community::CandidateHistory>,
        now: u64,
    ) -> Option<community::Candidate> {
        let active = self.active_id.as_ref()?;
        let mut eligible = health::probe_order(candidates, history, now);
        // Keep ranked backups first, skipping entries removed by a source refresh.
        if let Some((slot, index)) = self.remaining.iter().enumerate().find_map(|(slot, id)| {
            eligible
                .iter()
                .position(|c| c.id == *id)
                .map(|index| (slot, index))
        }) {
            self.remaining.drain(..=slot);
            return Some(eligible.swap_remove(index));
        }
        self.remaining.clear();
        // The shortlist can contain just one working server. Continue with the
        // current source pool, with the monitor's existing retry cooldown.
        eligible.sort_by_key(|c| c.id == *active);
        let mut batch = eligible.into_iter().take(8);
        let next = batch.next()?;
        self.remaining.extend(batch.map(|c| c.id));
        Some(next)
    }
}

#[tauri::command]
fn hide_to_tray(window: tauri::WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn get_status(app: AppHandle, manager: State<'_, Mutex<EngineManager>>) -> AppStatus {
    manager.lock().expect("engine lock poisoned").status(&app)
}

#[tauri::command]
fn get_connection_health(monitor: State<'_, Mutex<Monitor>>) -> Result<ConnectionHealth, String> {
    monitor
        .lock()
        .map(|m| m.snapshot())
        .map_err(|_| "خواندن وضعیت اتصال ممکن نشد.".into())
}

// Caller holds SetupControl so probes cannot overlap connection setup or scanning.
fn probe_active_connection(app: &AppHandle) -> Result<ConnectionHealth, String> {
    let monitor = app.state::<Mutex<Monitor>>();
    let generation = {
        let m = monitor.lock().map_err(|_| "خواندن وضعیت اتصال ممکن نشد.")?;
        if !m.active() {
            return Ok(m.snapshot());
        }
        m.generation()
    };
    let running = app
        .state::<Mutex<EngineManager>>()
        .lock()
        .map_err(|_| "خواندن وضعیت موتور ممکن نشد.")?
        .status(app)
        .status
        == "connected";
    let latency = if running {
        health::active_https_latency().ok()
    } else {
        None
    };
    let mut m = monitor.lock().map_err(|_| "ثبت نتیجهٔ بررسی ممکن نشد.")?;
    m.record(generation, latency, community::now_secs());
    Ok(m.snapshot())
}

#[tauri::command]
async fn check_connection_health(app: AppHandle) -> Result<ConnectionHealth, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let setup = app.state::<SetupControl>();
        let _operation = setup
            .0
            .try_lock()
            .map_err(|_| "عملیات دیگری در حال اجراست؛ کمی بعد دوباره بررسی کنید.")?;
        probe_active_connection(&app)
    })
    .await
    .map_err(|_| "بررسی اتصال متوقف شد.".to_string())?
}

#[tauri::command]
async fn check_prerequisites(app: AppHandle) -> Result<PrerequisiteStatus, String> {
    tauri::async_runtime::spawn_blocking(move || prerequisites::check(&app))
        .await
        .map_err(|_| "بررسی پیش‌نیازها متوقف شد.".to_string())?
}

#[tauri::command]
async fn install_prerequisites(app: AppHandle) -> Result<InstallResult, String> {
    tauri::async_runtime::spawn_blocking(move || prerequisites::install(&app))
        .await
        .map_err(|_| "نصب پیش‌نیازها متوقف شد.".to_string())?
}

#[tauri::command]
fn save_profile(app: AppHandle, profile: ProxyProfile) -> Result<(), String> {
    let data_dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    profile_store::save(&data_dir, &profile)
}

#[tauri::command]
fn load_profile(app: AppHandle) -> Result<Option<ProxyProfile>, String> {
    profile_store::load(&app.path().app_local_data_dir().map_err(|e| e.to_string())?)
}

#[tauri::command]
fn forget_profile(app: AppHandle) -> Result<(), String> {
    profile_store::forget(&app.path().app_local_data_dir().map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn start_tunnel(
    app: AppHandle,
    profile: ProxyProfile,
    manager: State<'_, Mutex<EngineManager>>,
    failover: State<'_, Mutex<FailoverPlan>>,
) -> Result<AppStatus, String> {
    let control = app.state::<SetupControl>();
    let _operation = control
        .0
        .try_lock()
        .map_err(|_| "آماده‌سازی یا آزمایش اتصال در حال اجراست؛ کمی صبر کنید.")?;
    profile.validate()?;
    failover
        .lock()
        .map_err(|_| "failover lock poisoned")?
        .clear();
    let status = manager
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .start(&app, &profile, None)?;
    app.state::<Mutex<Monitor>>()
        .lock()
        .map_err(|_| "monitor lock poisoned")?
        .begin("personal", community::now_secs());
    Ok(status)
}

#[tauri::command]
fn stop_tunnel(
    app: AppHandle,
    manager: State<'_, Mutex<EngineManager>>,
    failover: State<'_, Mutex<FailoverPlan>>,
) -> Result<AppStatus, String> {
    failover
        .lock()
        .map_err(|_| "failover lock poisoned")?
        .clear();
    // Invalidate measurements before stopping; a completed old probe cannot revive UI state.
    app.state::<Mutex<Monitor>>()
        .lock()
        .map_err(|_| "monitor lock poisoned")?
        .stop();
    manager
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .stop(&app)
}

#[tauri::command]
fn restart_discord() -> Result<String, String> {
    discord::restart()
}

fn community_store(app: &AppHandle) -> Result<community::CommunityStore, String> {
    Ok(community::CommunityStore::new(
        app.path()
            .app_local_data_dir()
            .map_err(|e| e.to_string())?
            .join("community"),
    ))
}

#[tauri::command]
fn community_snapshot(app: AppHandle) -> Result<CommunitySnapshot, String> {
    community_store(&app)?.snapshot()
}

#[tauri::command]
fn save_community_sources(
    app: AppHandle,
    sources: Vec<CommunitySource>,
) -> Result<CommunitySnapshot, String> {
    community_store(&app)?.save_sources(sources)
}

#[tauri::command]
fn set_community_preferences(
    app: AppHandle,
    acknowledged_warning: bool,
    automatic_failover: bool,
) -> Result<CommunitySnapshot, String> {
    community_store(&app)?.set_preferences(acknowledged_warning, automatic_failover)
}

#[tauri::command]
async fn refresh_community(app: AppHandle) -> Result<CommunitySnapshot, String> {
    let store = community_store(&app)?;
    tauri::async_runtime::spawn_blocking(move || store.refresh())
        .await
        .map_err(|_| "نوسازی منابع متوقف شد.".to_string())?
}

#[tauri::command]
async fn scan_community(
    app: AppHandle,
    manager: State<'_, Mutex<EngineManager>>,
    scan_control: State<'_, Mutex<ScanControl>>,
) -> Result<Vec<HealthResult>, String> {
    let store = community_store(&app)?;
    let snapshot = store.snapshot()?;
    if !snapshot.acknowledged_warning {
        return Err("ابتدا شرایط اتصال Community را تأیید کنید.".into());
    }
    let history = store.history()?;
    let engine_dir = manager
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .engine_dir(&app)?;
    let sing_box = engine_dir.join("sing-box.exe");
    if !sing_box.is_file() {
        return Err("فایل sing-box.exe پیدا نشد.".into());
    }
    let runtime = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("community-tests");
    let cancelled = scan_control
        .lock()
        .map_err(|_| "scan lock poisoned")?
        .begin();
    tauri::async_runtime::spawn_blocking(move || {
        let control = app.state::<SetupControl>();
        let _operation = control
            .0
            .try_lock()
            .map_err(|_| "آماده‌سازی یا اتصال در حال اجراست؛ کمی صبر کنید.")?;
        let results = health::scan(
            snapshot.candidates,
            sing_box,
            runtime,
            cancelled.clone(),
            history,
        )?;
        store.record_scan(&results)?;
        app.state::<Mutex<ScanControl>>()
            .lock()
            .map_err(|_| "scan lock poisoned")?
            .remember(&cancelled, &results);
        Ok(results)
    })
    .await
    .map_err(|_| "آزمایش منابع متوقف شد.".to_string())?
}

#[tauri::command]
fn cancel_community_scan(scan_control: State<'_, Mutex<ScanControl>>) -> Result<(), String> {
    scan_control
        .lock()
        .map_err(|_| "scan lock poisoned")?
        .cancel();
    Ok(())
}

#[tauri::command]
fn clear_community_data(app: AppHandle) -> Result<CommunitySnapshot, String> {
    community_store(&app)?.clear()
}

#[tauri::command]
async fn connect_community(
    app: AppHandle,
    candidate_ids: Vec<String>,
) -> Result<AppStatus, String> {
    tauri::async_runtime::spawn_blocking(move || connect_community_inner(app, candidate_ids))
        .await
        .map_err(|_| "اتصال Community متوقف شد.".to_string())?
}

fn connect_community_inner(
    app: AppHandle,
    candidate_ids: Vec<String>,
) -> Result<AppStatus, String> {
    let control = app.state::<SetupControl>();
    let _operation = control
        .0
        .try_lock()
        .map_err(|_| "آماده‌سازی یا آزمایش اتصال در حال اجراست؛ کمی صبر کنید.")?;
    if candidate_ids.is_empty() {
        return Err("هیچ اتصال سالمی انتخاب نشده است.".into());
    }
    let store = community_store(&app)?;
    if !store.snapshot()?.acknowledged_warning {
        return Err("ابتدا شرایط اتصال Community را تأیید کنید.".into());
    }
    let manager = app.state::<Mutex<EngineManager>>();
    let failover = app.state::<Mutex<FailoverPlan>>();
    let generation = failover
        .lock()
        .map_err(|_| "failover lock poisoned")?
        .generation;
    let mut last_error = "هیچ اتصال سالمی پیدا نشد.".to_string();
    let candidate_ids: Vec<String> = candidate_ids.into_iter().take(100).collect();
    let mut attempts = 0;
    for (index, id) in candidate_ids.iter().enumerate() {
        if attempts >= 5 {
            break;
        }
        if failover
            .lock()
            .map_err(|_| "failover lock poisoned")?
            .generation
            != generation
        {
            return Err("اتصال لغو شد.".into());
        }
        let Some(candidate) = store.candidate(id)? else {
            continue;
        };
        let history = store.history()?;
        if history
            .get(id)
            .and_then(|h| h.next_retry_at)
            .is_some_and(|until| until > community::now_secs())
        {
            continue;
        }
        attempts += 1;
        let engine_dir = manager
            .lock()
            .map_err(|_| "engine lock poisoned")?
            .engine_dir(&app)?;
        let recent_ip = app
            .state::<Mutex<ScanControl>>()
            .lock()
            .map_err(|_| "scan lock poisoned")?
            .verified_ip(&candidate);
        let ip = match recent_ip {
            Some(ip) => ip,
            None => match health::recheck(
                &candidate,
                &engine_dir.join("sing-box.exe"),
                &app.path()
                    .app_local_data_dir()
                    .map_err(|e| e.to_string())?
                    .join("community-tests"),
            ) {
                Ok(ip) => ip,
                Err(error) => {
                    store.record_result(id, false)?;
                    last_error = error;
                    continue;
                }
            },
        };
        let profile = ProxyProfile {
            name: format!("Community · {}", candidate.source_name),
            config_link: candidate.uri,
        };
        let mut plan = failover.lock().map_err(|_| "failover lock poisoned")?;
        if plan.generation != generation {
            return Err("اتصال Community لغو شد.".into());
        }
        match manager
            .lock()
            .map_err(|_| "engine lock poisoned")?
            .start(&app, &profile, Some(ip))
        {
            Ok(status) => {
                let _ = store.record_result(&id, true);
                plan.clear();
                plan.active_id = Some(id.clone());
                plan.remaining = candidate_ids[index + 1..].to_vec();
                app.state::<Mutex<Monitor>>()
                    .lock()
                    .map_err(|_| "monitor lock poisoned")?
                    .begin("community", community::now_secs());
                return Ok(status);
            }
            Err(error) => {
                let _ = store.record_result(&id, false);
                last_error = community::redact_secrets(&error);
            }
        }
    }
    Err(last_error)
}

fn window_brand_icon() -> tauri::Result<tauri::image::Image<'static>> {
    tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png"))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Mutex::new(EngineManager::default()))
        .manage(Mutex::new(ScanControl::default()))
        .manage(Mutex::new(FailoverPlan::default()))
        .manage(Mutex::new(Monitor::default()))
        .manage(SetupControl::default())
        .setup(|app| {
            use tauri::{
                menu::{Menu, MenuItem},
                tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
            };
            // Fresh native window pixels (taskbar + titlebar), independent
            // of Explorer's cached executable/shortcut icon.
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(icon) = window_brand_icon() {
                    // Cosmetic failures must never prevent the router starting.
                    let _ = window.set_icon(icon);
                }
            }
            let show = MenuItem::with_id(app, "show", "باز کردن DisRoute", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "قطع اتصال و خروج", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let tray = TrayIconBuilder::with_id("disroute-tray")
                .icon(tauri::image::Image::from_bytes(include_bytes!(
                    "../icons/32x32.png"
                ))?)
                .tooltip("DisRoute — برای باز کردن کلیک کنید")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app),
                    "quit" => {
                        let app = app.clone();
                        std::thread::spawn(move || {
                            if let Ok(mut manager) = app.state::<Mutex<EngineManager>>().lock() {
                                let _ = manager.stop(&app);
                            }
                            app.exit(0);
                        });
                    }
                    _ => (),
                })
                .on_tray_icon_event(|tray, event| {
                    if matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    ) {
                        show_main(tray.app_handle());
                    }
                });
            tray.build(app)?;
            let refresh_app = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
                if let Ok(store) = community_store(&refresh_app) {
                    let _ = store.refresh_due();
                }
            });
            let failover_app = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(15));
                let setup = failover_app.state::<SetupControl>();
                let Ok(_operation) = setup.0.try_lock() else {
                    continue;
                };
                let _ = probe_active_connection(&failover_app);
                if !failover_app
                    .state::<Mutex<Monitor>>()
                    .lock()
                    .is_ok_and(|m| m.recovery_due(std::time::Instant::now()))
                {
                    continue;
                }
                let Ok(store) = community_store(&failover_app) else {
                    continue;
                };
                let Ok(snapshot) = store.snapshot() else {
                    continue;
                };
                if !snapshot.automatic_failover || !snapshot.acknowledged_warning {
                    continue;
                }
                let Ok(history) = store.history() else {
                    continue;
                };
                let next = failover_app
                    .state::<Mutex<FailoverPlan>>()
                    .lock()
                    .ok()
                    .and_then(|mut plan| {
                        let candidate = plan.next_candidate(
                            snapshot.candidates,
                            &history,
                            community::now_secs(),
                        )?;
                        Some((candidate, plan.generation))
                    });
                let Some((candidate, generation)) = next else {
                    continue;
                };
                let id = candidate.id.clone();
                let engine_dir = match failover_app.state::<Mutex<EngineManager>>().lock() {
                    Ok(manager) => match manager.engine_dir(&failover_app) {
                        Ok(path) => path,
                        Err(_) => continue,
                    },
                    Err(_) => continue,
                };
                let runtime = match failover_app.path().app_local_data_dir() {
                    Ok(path) => path.join("community-tests"),
                    Err(_) => continue,
                };
                if let Ok(mut m) = failover_app.state::<Mutex<Monitor>>().lock() {
                    m.recovering(std::time::Instant::now());
                }
                if let Ok(ip) =
                    health::recheck(&candidate, &engine_dir.join("sing-box.exe"), &runtime)
                {
                    // Hold the plan until switching completes; a manual disconnect
                    // invalidates an in-flight preflight before it can reconnect.
                    let plan_state = failover_app.state::<Mutex<FailoverPlan>>();
                    let Ok(mut plan) = plan_state.lock() else {
                        continue;
                    };
                    if plan.generation != generation {
                        continue;
                    }
                    if !store.snapshot().is_ok_and(|snapshot| {
                        snapshot.automatic_failover
                            && snapshot.acknowledged_warning
                            && snapshot
                                .candidates
                                .iter()
                                .any(|current| current.id == id && current.uri == candidate.uri)
                    }) {
                        if let Ok(mut m) = failover_app.state::<Mutex<Monitor>>().lock() {
                            m.recovery_failed();
                        }
                        continue;
                    }
                    let profile = ProxyProfile {
                        name: format!("Community · {}", candidate.source_name),
                        config_link: candidate.uri,
                    };
                    if failover_app
                        .state::<Mutex<EngineManager>>()
                        .lock()
                        .ok()
                        .and_then(|mut manager| {
                            manager.start(&failover_app, &profile, Some(ip)).ok()
                        })
                        .is_some()
                    {
                        let _ = store.record_result(&id, true);
                        plan.active_id = Some(id.clone());
                        if let Ok(mut m) = failover_app.state::<Mutex<Monitor>>().lock() {
                            m.recovered();
                        }
                    } else {
                        let _ = store.record_result(&id, false);
                        if let Ok(mut m) = failover_app.state::<Mutex<Monitor>>().lock() {
                            m.recovery_failed();
                        }
                    }
                } else {
                    let _ = store.record_result(&id, false);
                    // A manual disconnect invalidates this background operation.
                    if failover_app
                        .state::<Mutex<FailoverPlan>>()
                        .lock()
                        .is_ok_and(|p| p.generation == generation)
                    {
                        if let Ok(mut m) = failover_app.state::<Mutex<Monitor>>().lock() {
                            m.recovery_failed();
                        }
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.hide().is_ok() {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            hide_to_tray,
            get_status,
            get_connection_health,
            check_connection_health,
            check_prerequisites,
            install_prerequisites,
            save_profile,
            load_profile,
            forget_profile,
            start_tunnel,
            stop_tunnel,
            restart_discord,
            community_snapshot,
            save_community_sources,
            set_community_preferences,
            refresh_community,
            scan_community,
            cancel_community_scan,
            clear_community_data,
            connect_community
        ])
        .run(tauri::generate_context!())
        .expect("error while running DisRoute");
}
