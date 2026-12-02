//! Open a link in the device's browser, not inside the webview.
//!
//! A `target="_blank"` anchor inside a Tauri webview navigates the webview
//! itself, which turns "View on GitHub" into GitHub trapped inside the app
//! with no address bar and no way back. The frontend routes external links
//! through here instead: the OS opens its real browser.

use crate::engine::{EngineError, Result};

pub fn open(app: &tauri::AppHandle, url: &str) -> Result<()> {
    // Only web URLs — this is reachable from the webview, and handing an
    // arbitrary string to a shell or an Intent is how injections start.
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(EngineError::msg("Only http(s) links can be opened."));
    }
    imp(app, url)
}

#[cfg(target_os = "macos")]
fn imp(_app: &tauri::AppHandle, url: &str) -> Result<()> {
    spawn("open", &[url])
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "ios"))))]
fn imp(_app: &tauri::AppHandle, url: &str) -> Result<()> {
    spawn("xdg-open", &[url])
}

#[cfg(target_os = "windows")]
fn imp(_app: &tauri::AppHandle, url: &str) -> Result<()> {
    // rundll32 rather than `cmd /c start`: no shell, so no shell metacharacter
    // to worry about in the (already scheme-checked) URL.
    spawn("rundll32", &["url.dll,FileProtocolHandler", url])
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn spawn(program: &str, args: &[&str]) -> Result<()> {
    std::process::Command::new(program)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| EngineError::msg(format!("Could not open the browser: {e}")))
}

#[cfg(target_os = "ios")]
fn imp(_app: &tauri::AppHandle, _url: &str) -> Result<()> {
    // No iOS build ships (docs/MOBILE.md); anyone building one gets links in
    // the webview until this grows a UIApplication openURL: call.
    Err(EngineError::msg("Opening the browser isn't wired up on iOS yet."))
}

/// `Intent(ACTION_VIEW, Uri.parse(url))` from the activity, over the same
/// webview JNI thread the keep-alive service uses.
#[cfg(target_os = "android")]
fn imp(app: &tauri::AppHandle, url: &str) -> Result<()> {
    use tauri::Manager;

    let window = app
        .get_webview_window("main")
        .ok_or_else(|| EngineError::msg("No window to open the browser from."))?;
    let url = url.to_string();
    window
        .with_webview(move |webview| {
            webview.jni_handle().exec(move |env, activity, _webview| {
                let outcome: std::result::Result<(), Box<dyn std::error::Error>> = (|| {
                    let action = env.new_string("android.intent.action.VIEW")?;
                    let uri_text = env.new_string(&url)?;
                    let uri = env
                        .call_static_method(
                            "android/net/Uri",
                            "parse",
                            "(Ljava/lang/String;)Landroid/net/Uri;",
                            &[(&*uri_text).into()],
                        )?
                        .l()?;
                    let intent = env.new_object(
                        "android/content/Intent",
                        "(Ljava/lang/String;Landroid/net/Uri;)V",
                        &[(&*action).into(), (&uri).into()],
                    )?;
                    env.call_method(
                        activity,
                        "startActivity",
                        "(Landroid/content/Intent;)V",
                        &[(&intent).into()],
                    )?;
                    Ok(())
                })();
                if let Err(e) = outcome {
                    let _ = env.exception_clear();
                    crate::logs::warn("android", format!("could not open the browser: {e}"));
                }
            });
        })
        .map_err(|e| EngineError::msg(format!("Could not reach the webview: {e}")))
}
