use tauri::webview::DownloadEvent;
use tauri::{Manager, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_http::init())
    .plugin(tauri_plugin_opener::init())
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      // The main window is made here rather than at startup from the config
      // ("create": false in every tauri*.conf.json) so that it carries a
      // download handler. Without one, wry cancels every download the page
      // starts (a link with a download attribute, a "save image" button).
      // Returning true keeps wry's own destination: ~/Downloads/<suggested
      // name>, with " (1)", " (2)", ... added when the name is taken.
      let main = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .expect("tauri config: no window labelled \"main\"")
        .clone();
      assert!(!main.create, "tauri config: the main window must have \"create\": false");
      WebviewWindowBuilder::from_config(app.handle(), &main)?
        .on_download(|_webview, event| {
          match event {
            DownloadEvent::Requested { url, destination } => {
              log::info!("download {} -> {}", url, destination.display());
            }
            DownloadEvent::Finished { url, success, .. } => {
              log::info!("download {} finished, success: {}", url, success);
            }
            _ => {}
          }
          true
        })
        .build()?;
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
