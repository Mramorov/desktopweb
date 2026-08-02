use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

// Общее для save_and_open_file/save_and_print_file: файл уже скачан через
// fetch() на странице "Доки" в том же (авторизованном) контексте wp-admin,
// здесь только запись на диск — в постоянную подпапку "Документы/SvadbaDocs",
// а не во временную, чтобы файл остался у пользователя и после выхода из
// приложения (для варианта "открыть и поправить", см. память про причину
// появления десктоп-клиента).
fn save_generated_file(app: &tauri::AppHandle, filename: &str, bytes: &[u8]) -> Result<std::path::PathBuf, String> {
    let mut dir = app.path().document_dir().map_err(|e| e.to_string())?;
    dir.push("SvadbaDocs");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let safe_name = filename.replace(['/', '\\'], "_");
    let path = dir.join(&safe_name);
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

// Вызывается со страницы "Доки" (wedding-case.js, mode==='download', кнопка
// "Открыть" в десктоп-версии) — сохраняет и сразу открывает ассоциированным
// приложением (Word), чтобы не гонять файл через OneDrive ради локальной копии.
#[tauri::command]
fn save_and_open_file(app: tauri::AppHandle, filename: String, bytes: Vec<u8>) -> Result<String, String> {
    let path = save_generated_file(&app, &filename, &bytes)?;
    let path_str = path.to_string_lossy().to_string();
    app.opener().open_path(path_str.clone(), None::<String>).map_err(|e| e.to_string())?;
    Ok(path_str)
}

// Кнопка "Печать" в десктоп-версии — в отличие от браузера, здесь не через
// серверный PDF-merge, а печать исходных .docx как есть (без конвертации),
// через verb "print" системной ассоциации (ShellExecuteW) — Word получает
// команду печати и не остаётся открытым окном, в отличие от save_and_open_file.
#[cfg(windows)]
#[tauri::command]
fn save_and_print_file(app: tauri::AppHandle, filename: String, bytes: Vec<u8>) -> Result<String, String> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let path = save_generated_file(&app, &filename, &bytes)?;
    let path_str = path.to_string_lossy().to_string();

    let verb = HSTRING::from("print");
    let file = HSTRING::from(path.as_os_str());
    let result = unsafe { ShellExecuteW(Some(HWND::default()), &verb, &file, None, None, SW_SHOWNORMAL) };
    if (result.0 as isize) <= 32 {
        return Err(format!("Не удалось напечатать файл (код {})", result.0 as isize));
    }
    Ok(path_str)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![save_and_open_file, save_and_print_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
