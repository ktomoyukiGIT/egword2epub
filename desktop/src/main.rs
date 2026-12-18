//! egword2EPUB のデスクトップ版：画面（app/dist）を窓に出し、ファイルの読み書きと選ぶ窓だけを受け持つ。
//! 変換は画面の中の WebAssembly で行うので、ブラウザ版と同じ結果になる。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

/// 作業ファイルの拡張子（app/src/platform.ts の WORK_EXT とそろえる）
const WORK_EXT: &str = "e2eproj";

fn path_string(p: Option<FilePath>) -> Option<String> {
    p.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().into_owned())
}

/// ファイルを選ぶ（kind：text / config）
#[tauri::command]
async fn pick_file(app: tauri::AppHandle, kind: String) -> Option<String> {
    let d = app.dialog().file();
    let d = match kind.as_str() {
        "text" => d.add_filter("テキスト・作業ファイル", &["txt", WORK_EXT]).add_filter("すべて", &["*"]),
        "config" => d.add_filter("設定ファイル", &["toml"]),
        "css" => d.add_filter("CSS", &["css"]).add_filter("すべて", &["*"]),
        _ => d,
    };
    path_string(d.blocking_pick_file())
}

/// フォルダを選ぶ
#[tauri::command]
async fn pick_folder(app: tauri::AppHandle) -> Option<String> {
    path_string(app.dialog().file().blocking_pick_folder())
}

/// 保存先を尋ねる（kind：text / config / epub）
#[tauri::command]
async fn save_dialog(app: tauri::AppHandle, name: String, kind: String) -> Option<String> {
    let d = app.dialog().file().set_file_name(&name);
    let d = match kind.as_str() {
        "text" => d.add_filter("テキスト", &["txt"]),
        "work" => d.add_filter("egword2EPUB の作業ファイル", &[WORK_EXT]),
        "config" => d.add_filter("設定ファイル", &["toml"]),
        "epub" => d.add_filter("EPUB", &["epub"]),
        _ => d,
    };
    path_string(d.blocking_save_file())
}

/// 入っている書体の名前（エディタの書体を選ぶため）。英語の名前と日本語の名前の両方を並べる
#[tauri::command]
async fn list_fonts() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        let mut names: Vec<String> = db.faces()
            .flat_map(|f| f.families.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>())
            .filter(|n| !n.is_empty() && !n.starts_with('.'))
            .collect();
        names.sort();
        names.dedup();
        names
    }).await.unwrap_or_default()
}

/// ファイルを読む（バイト列のまま返す）
#[tauri::command]
fn read_file(path: String) -> Result<tauri::ipc::Response, String> {
    std::fs::read(&path).map(tauri::ipc::Response::new).map_err(|e| format!("{}：{}", path, e))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// ファイルに書く（中身は本体で、場所は path の見出しで受け取る）
#[tauri::command]
fn write_file(request: tauri::ipc::Request) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err("書き込む中身がありません".into());
    };
    let path = request.headers().get("path").and_then(|v| v.to_str().ok()).map(percent_decode)
        .ok_or("書き込む場所がありません")?;
    // いったん別の名前で書いてから置き換える（途中で失敗しても元のファイルが残る）
    let tmp = format!("{}.egword-tmp", path);
    std::fs::write(&tmp, data).map_err(|e| format!("{}：{}", path, e))?;
    std::fs::rename(&tmp, &path).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("{}：{}", path, e) })
}

/// フォルダの中のファイル名
#[tauri::command]
fn list_dir(path: String) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = std::fs::read_dir(&path).map_err(|e| format!("{}：{}", path, e))?
        .filter_map(|e| e.ok())
        .filter(|e| std::fs::metadata(e.path()).map(|m| m.is_file()).unwrap_or(false))   // リンクの先も見る
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    Ok(names)
}

/// 外のリンクを、ふだん使うブラウザなどで開く
#[tauri::command]
fn open_external(url: String) {
    if !(url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:")) { return; }
    // 空白や制御文字の入った URL は開かない（本文の自動リンクからは来ないはずのもの）
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) { return; }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(&url).spawn();
    // cmd /C start は「&」などを命令の区切りとして読むので使わない。rundll32 は URL をそのまま渡す
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
}

/// 起動のときに渡されたテキスト（egword2EPUB 本文.txt）
#[tauri::command]
fn initial_file() -> Option<String> {
    std::env::args().skip(1).find(|a| !a.starts_with('-')).and_then(|a| {
        std::fs::canonicalize(&a).ok().map(|p| p.to_string_lossy().into_owned())
    }).or_else(|| OPENED.lock().ok().and_then(|mut v| if v.is_empty() { None } else { Some(v.remove(0)) }))
}

/// Finder で開いた・アイコンに落とした・二つ目に起動したときのファイル。画面の側が take_opened で受け取る
static OPENED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// 開くよう頼まれたファイルを受け取る（受け取ったものは消す）
#[tauri::command]
fn take_opened() -> Vec<String> {
    OPENED.lock().map(|mut v| std::mem::take(&mut *v)).unwrap_or_default()
}

/// 開くよう頼まれたファイルを覚えて、いまの窓に知らせる（新しい窓は作らない）
fn request_open(app: &AppHandle, paths: Vec<String>) {
    if paths.is_empty() { return; }
    if let Ok(mut v) = OPENED.lock() { v.extend(paths); }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.set_focus();
        let _ = w.emit("open-file", ());
    }
}

/// 画面の側で保存の確認が済んだら呼ばれる（窓の大きさと位置を覚えてから終わる）
#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    let _ = app.save_window_state(StateFlags::all());
    app.exit(0);
}

/// メニューの項目（画面の側で組み立てて渡す）。role があれば決まった項目（切り取り・区切りなど）
#[derive(Deserialize)]
struct MenuSpec {
    #[serde(default)] id: String,
    #[serde(default)] label: String,
    #[serde(default)] accel: Option<String>,
    #[serde(default)] role: Option<String>,
    #[serde(default)] checked: Option<bool>,
    #[serde(default)] items: Option<Vec<MenuSpec>>,
}

fn predefined(app: &AppHandle, role: &str) -> tauri::Result<Option<PredefinedMenuItem<tauri::Wry>>> {
    Ok(Some(match role {
        "sep" => PredefinedMenuItem::separator(app)?,
        "cut" => PredefinedMenuItem::cut(app, Some("切り取り"))?,
        "copy" => PredefinedMenuItem::copy(app, Some("コピー"))?,
        "paste" => PredefinedMenuItem::paste(app, Some("貼り付け"))?,
        "selectAll" => PredefinedMenuItem::select_all(app, Some("すべてを選択"))?,
        "services" => PredefinedMenuItem::services(app, Some("サービス"))?,
        "hide" => PredefinedMenuItem::hide(app, Some("egword2EPUB を隠す"))?,
        "hideOthers" => PredefinedMenuItem::hide_others(app, Some("ほかを隠す"))?,
        "showAll" => PredefinedMenuItem::show_all(app, Some("すべてを表示"))?,
        "quit" => PredefinedMenuItem::quit(app, Some("egword2EPUB を終了"))?,
        "minimize" => PredefinedMenuItem::minimize(app, Some("しまう"))?,
        "fullscreen" => PredefinedMenuItem::fullscreen(app, Some("フルスクリーンにする"))?,
        _ => return Ok(None),
    }))
}

fn fill(app: &AppHandle, sub: &Submenu<tauri::Wry>, items: &[MenuSpec]) -> tauri::Result<()> {
    for it in items {
        if let Some(role) = &it.role {
            if let Some(p) = predefined(app, role)? { sub.append(&p)?; }
        } else if let Some(children) = &it.items {
            let s = Submenu::new(app, &it.label, true)?;
            fill(app, &s, children)?;
            sub.append(&s)?;
        } else {
            // ショートカットは Mac だけメニューに付ける（Windows・Linux では画面の側で受ける。二重に動かないように）
            let accel = if cfg!(target_os = "macos") { it.accel.as_deref() } else { None };
            match it.checked {
                Some(c) => {
                    let m = CheckMenuItem::with_id(app, &it.id, &it.label, true, c, accel)
                        .or_else(|_| CheckMenuItem::with_id(app, &it.id, &it.label, true, c, None::<&str>))?;
                    sub.append(&m)?;
                }
                None => {
                    let m = MenuItem::with_id(app, &it.id, &it.label, true, accel)
                        .or_else(|_| MenuItem::with_id(app, &it.id, &it.label, true, None::<&str>))?;
                    sub.append(&m)?;
                }
            }
        }
    }
    Ok(())
}

/// メニューバーを作り直す（注記の一覧や、チェックの状態が変わったとき）
#[tauri::command]
fn install_menu(app: AppHandle, menus: Vec<MenuSpec>) -> Result<(), String> {
    let build = || -> tauri::Result<Menu<tauri::Wry>> {
        let menu = Menu::new(&app)?;
        for m in &menus {
            let s = Submenu::new(&app, &m.label, true)?;
            fill(&app, &s, m.items.as_deref().unwrap_or(&[]))?;
            menu.append(&s)?;
        }
        Ok(menu)
    };
    let menu = build().map_err(|e| e.to_string())?;
    app.set_menu(menu).map_err(|e| e.to_string())?;
    Ok(())
}

/// Finder（エクスプローラー）でファイルを見せる
#[tauri::command]
fn reveal(path: String) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").args(["-R", &path]).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path)).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

/// プレビューを別の窓に出す（すでにあれば前に出す）
#[tauri::command]
async fn open_preview_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("preview") {
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(&app, "preview", tauri::WebviewUrl::App("preview.html".into()))
        .title("プレビュー — egword2EPUB")
        .inner_size(560.0, 780.0)
        .min_inner_size(320.0, 360.0)
        .build()
        .map(|w| {
            // Windows・Linux では窓ごとにメニューが付くので、プレビューの窓からは外す
            #[cfg(not(target_os = "macos"))]
            let _ = w.remove_menu();
            #[cfg(target_os = "macos")]
            let _ = w;
        })
        .map_err(|e| e.to_string())
}

fn main() {
    let app = tauri::Builder::default()
        // 二つ目を起動したら（Windows・Linux でファイルから開いたときなど）、いまの窓で開く
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            let paths = argv.iter().skip(1).filter(|a| !a.starts_with('-')).filter_map(|a| {
                let p = std::path::Path::new(&cwd).join(a);
                std::fs::canonicalize(p).ok().map(|p| p.to_string_lossy().into_owned())
            }).collect();
            request_open(app, paths);
        }))
        .plugin(tauri_plugin_dialog::init())
        // 窓の大きさと位置を覚えて、次に起動したときに戻す
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![pick_file, pick_folder, save_dialog, read_file, write_file, list_dir,
                                                 open_external, quit_app, initial_file, install_menu, reveal,
                                                 open_preview_window, list_fonts, take_opened])
        // メニューを選んだら、その id を画面に知らせる
        .on_menu_event(|app, event| {
            let _ = app.emit_to("main", "menu", event.id().as_ref().to_string());
        })
        .on_window_event(|window, event| {
            // 窓を閉じる前に、画面の側で保存していない変更を確かめる
            // プレビューの窓が閉じたら、本体の窓のプレビューを戻す
            if let WindowEvent::Destroyed = event {
                if window.label() == "preview" { let _ = window.app_handle().emit_to("main", "pv-back", serde_json::json!({"type": "closed"})); }
                return;
            }
            // （プレビューの窓はそのまま閉じる）
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() != "main" { return; }
                api.prevent_close();
                let _ = window.emit("close-requested", ());
            }
        })
        .build(tauri::generate_context!())
        .expect("起動できませんでした");
    app.run(|handle, event| {
        // Finder でファイルを開いた・Dock のアイコンに落としたとき（Mac）
        #[cfg(target_os = "macos")]
        if let RunEvent::Opened { urls } = &event {
            let paths = urls.iter().filter_map(|u| u.to_file_path().ok()).map(|p| p.to_string_lossy().into_owned()).collect();
            request_open(handle, paths);
        }
        // ⌘Q などで終わろうとしたときも、先に確かめる（quit_app からの終わりは code が付く）
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
                if let Some(w) = handle.get_webview_window("main") {
                    let _ = w.emit("close-requested", ());
                }
            }
        }
    });
}
