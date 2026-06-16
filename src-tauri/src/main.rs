#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod a2l;
mod database;
mod elf;
mod export;
mod log;
mod parser;
mod types;
mod writer;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use database::schema::{A2lElementType, SymbolRecord};
use database::store::{import_symbols, DbState};
use log::AppLogger;
use tauri::Emitter;

// ---------------------------------------------------------------------------
// Application state
// ---------------------------------------------------------------------------

struct AppState {
    db: DbState,
    projects: Mutex<HashMap<String, String>>,
    logger: AppLogger,
}

#[derive(serde::Serialize)]
struct SymbolPage {
    rows: Vec<SymbolRecord>,
    total: usize,
    offset: usize,
    limit: usize,
}

type ElfImportStats = elf::pipeline::ElfImportStats;

#[derive(Clone, serde::Serialize)]
struct TaskProgress {
    task: String,
    percent: u8,
    message: String,
}

#[derive(Clone, serde::Serialize)]
struct A2lFileResult {
    preview: String,
    full_size: usize,
    saved_path: String,
    check_messages: Vec<String>,
}

impl AppState {
    fn new(logger: AppLogger) -> Self {
        AppState {
            db: DbState::default(),
            projects: Mutex::new(HashMap::new()),
            logger,
        }
    }

    fn log_info(&self, message: impl AsRef<str>) {
        self.logger.info(message);
    }

    fn log_error(&self, message: impl AsRef<str>) {
        self.logger.error(message);
    }
}

#[cfg(feature = "gui")]
fn emit_progress(window: &tauri::Window, task: &str, percent: u8, message: impl Into<String>) {
    let _ = window.emit(
        "task-progress",
        TaskProgress {
            task: task.to_string(),
            percent,
            message: message.into(),
        },
    );
}

fn import_elf_result(
    result: elf::pipeline::ElfImportResult,
    state: &AppState,
) -> Result<ElfImportStats, String> {
    let stats = result.stats;
    database::commands::clear_database(&state.db);
    import_symbols(&state.db, result.symbols);
    state.log_info(format!(
        "imported elf symbols: imported={}, raw={}, dwarf_typed={}, filtered_zero_address={}, filtered_zero_size={}, filtered_non_data_section={}",
        stats.imported,
        stats.raw_symbols,
        stats.dwarf_typed,
        stats.filtered_zero_address,
        stats.filtered_zero_size,
        stats.filtered_non_data_section
    ));
    state.log_info(format!(
        "elf symbol section counts: {}",
        elf::pipeline::format_top_sections(result.section_counts)
    ));
    state.log_info(format!(
        "elf data-like sections: {}",
        elf::pipeline::format_data_like_sections(&result.data_like_sections)
    ));
    Ok(stats)
}

// ---------------------------------------------------------------------------
// Tauri entry point (only compiled with `gui` feature)
// ---------------------------------------------------------------------------

#[cfg(feature = "gui")]
fn main() {
    use tauri::Manager;

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let log_dir = app.path().app_log_dir()?;
            let logger = AppLogger::new(log_dir.join("rust-a2l.log"))?;
            logger.info(format!(
                "application started, log={}",
                logger.path().display()
            ));
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.maximize();
            }
            app.manage(AppState::new(logger));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cmd_load_elf,
            cmd_load_elf_bytes,
            cmd_get_log_path,
            cmd_log_frontend_event,
            cmd_query_symbols_page,
            cmd_get_symbols,
            cmd_get_all_symbols,
            cmd_select_symbol,
            cmd_deselect_symbol,
            cmd_get_selected,
            cmd_update_symbol,
            cmd_clear_database,
            cmd_generate_a2l,
            cmd_generate_a2l_to_file,
            cmd_save_a2l,
            cmd_save_a2l_to_path,
            cmd_copy_a2l_file,
            cmd_parse_a2l,
            cmd_merge_a2l,
            cmd_merge_a2l_to_file,
            cmd_merge_a2l_files_to_file,
            cmd_export_canape,
            cmd_export_inca,
            cmd_list_projects,
            cmd_get_project,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ---------------------------------------------------------------------------
// Tauri commands (only compiled with `gui` feature)
// ---------------------------------------------------------------------------

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_load_elf(
    path: PathBuf,
    window: tauri::Window,
    state: tauri::State<'_, AppState>,
) -> Result<ElfImportStats, String> {
    let started_at = Instant::now();
    emit_progress(&window, "elf", 5, "开始读取 ELF 文件");
    state.log_info(format!("load elf from path: {}", path.display()));
    let worker_window = window.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        emit_progress(&worker_window, "elf", 15, "读取 ELF 文件");
        let parser = elf::parser::ElfParser::load(&path).map_err(|error| error.to_string())?;
        emit_progress(&worker_window, "elf", 45, "解析 ELF 符号表");
        Ok::<_, String>(elf::pipeline::extract_importable_symbols(&parser))
    })
    .await
    .map_err(|err| format!("ELF load task failed: {err}"))?
    .map_err(|error| {
        state.log_error(format!("load elf failed: {error}"));
        error
    })?;
    let parsed_at = Instant::now();
    emit_progress(&window, "elf", 80, "ELF 解析完成，导入符号数据库");
    let stats = import_elf_result(result, &state)?;
    let imported_at = Instant::now();
    state.log_info(format!(
        "load elf timings: parse_ms={}, import_ms={}, total_ms={}",
        parsed_at.duration_since(started_at).as_millis(),
        imported_at.duration_since(parsed_at).as_millis(),
        imported_at.duration_since(started_at).as_millis()
    ));
    emit_progress(&window, "elf", 100, "ELF 导入完成");
    Ok(stats)
}

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_load_elf_bytes(
    file_name: String,
    bytes: Vec<u8>,
    window: tauri::Window,
    state: tauri::State<'_, AppState>,
) -> Result<ElfImportStats, String> {
    let started_at = Instant::now();
    emit_progress(&window, "elf", 5, "开始解析 ELF bytes");
    state.log_info(format!(
        "load elf from bytes: file={file_name}, size={} bytes",
        bytes.len()
    ));
    let worker_window = window.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        emit_progress(&worker_window, "elf", 20, "解析 ELF bytes");
        let parser =
            elf::parser::ElfParser::from_bytes(bytes).map_err(|error| error.to_string())?;
        emit_progress(&worker_window, "elf", 45, "解析 ELF 符号表");
        Ok::<_, String>(elf::pipeline::extract_importable_symbols(&parser))
    })
    .await
    .map_err(|err| format!("ELF bytes load task failed: {err}"))?
    .map_err(|error| {
        state.log_error(format!(
            "load elf bytes failed: file={file_name}, error={error}"
        ));
        error
    })?;
    let parsed_at = Instant::now();
    emit_progress(&window, "elf", 80, "ELF bytes 解析完成，导入符号数据库");
    let stats = import_elf_result(result, &state)?;
    let imported_at = Instant::now();
    state.log_info(format!(
        "load elf bytes timings: parse_ms={}, import_ms={}, total_ms={}",
        parsed_at.duration_since(started_at).as_millis(),
        imported_at.duration_since(parsed_at).as_millis(),
        imported_at.duration_since(started_at).as_millis()
    ));
    emit_progress(&window, "elf", 100, "ELF 导入完成");
    Ok(stats)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_get_log_path(state: tauri::State<'_, AppState>) -> Result<String, String> {
    Ok(state.logger.path().display().to_string())
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_log_frontend_event(
    level: String,
    message: String,
    context: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let payload = match context {
        Some(context) if !context.trim().is_empty() => {
            format!("frontend: {message}; context={context}")
        }
        _ => format!("frontend: {message}"),
    };
    if level.eq_ignore_ascii_case("error") {
        state.log_error(payload);
    } else {
        state.log_info(payload);
    }
    Ok(())
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_get_symbols(
    name_filter: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SymbolRecord>, String> {
    state.log_info(format!("query symbols: name_filter={name_filter:?}"));
    database::commands::query_symbols(name_filter, &state.db)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_query_symbols_page(
    query: Option<String>,
    section: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    state: tauri::State<'_, AppState>,
) -> Result<SymbolPage, String> {
    let query = query.unwrap_or_default().trim().to_lowercase();
    let section = section.unwrap_or_default();
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(200).clamp(25, 1000);

    state.log_info(format!(
        "query symbols page: query={query:?}, section={section:?}, offset={offset}, limit={limit}"
    ));

    let symbols = state.db.symbols.lock().unwrap();
    let mut rows = symbols
        .values()
        .filter(|symbol| {
            let section_matches = section.is_empty() || symbol.section == section;
            let query_matches = if query.is_empty() {
                true
            } else {
                let address_hex = format!("{:X}", symbol.address);
                symbol.name.to_lowercase().contains(&query)
                    || symbol.type_name.to_lowercase().contains(&query)
                    || symbol.section.to_lowercase().contains(&query)
                    || address_hex.to_lowercase().contains(&query)
            };
            section_matches && query_matches
        })
        .cloned()
        .collect::<Vec<_>>();
    rows.sort_by_key(|symbol| symbol.address);
    let total = rows.len();
    let rows = rows.into_iter().skip(offset).take(limit).collect();

    Ok(SymbolPage {
        rows,
        total,
        offset,
        limit,
    })
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_get_all_symbols(state: tauri::State<'_, AppState>) -> Result<Vec<SymbolRecord>, String> {
    state.log_info("query all symbols");
    database::commands::query_symbols(None, &state.db)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_select_symbol(
    id: i64,
    element_type: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    state.log_info(format!(
        "select symbol: id={id}, element_type={element_type}"
    ));
    let etype = match element_type.as_str() {
        "Measurement" => A2lElementType::Measurement,
        "Characteristic" => A2lElementType::Characteristic,
        "AxisPts" => A2lElementType::AxisPts,
        _ => return Err(format!("Unknown element type: {}", element_type)),
    };
    database::commands::select_symbol(id, etype, &state.db)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_deselect_symbol(id: i64, state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.log_info(format!("deselect symbol: id={id}"));
    database::commands::deselect_symbol(id, &state.db)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_get_selected(state: tauri::State<'_, AppState>) -> Result<Vec<SymbolRecord>, String> {
    state.log_info("query selected symbols");
    database::commands::get_selected(&state.db)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_update_symbol(
    id: i64,
    conversion_method: Option<String>,
    lower_limit: Option<f64>,
    upper_limit: Option<f64>,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    state.log_info(format!(
        "update symbol: id={id}, conversion_method={conversion_method:?}, lower_limit={lower_limit:?}, upper_limit={upper_limit:?}"
    ));
    let mut symbols = state.db.symbols.lock().unwrap();
    if let Some(record) = symbols.get_mut(&id) {
        if let Some(cm) = conversion_method {
            record.conversion_method = Some(cm);
        }
        if let Some(ll) = lower_limit {
            record.lower_limit = Some(ll);
        }
        if let Some(ul) = upper_limit {
            record.upper_limit = Some(ul);
        }
        Ok(())
    } else {
        Err(format!("Symbol id {} not found", id))
    }
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_clear_database(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.log_info("clear database");
    database::commands::clear_database(&state.db);
    Ok(())
}

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_generate_a2l(
    project_name: String,
    module_name: String,
    window: tauri::Window,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    state.log_info(format!(
        "generate a2l: project_name={project_name}, module_name={module_name}"
    ));
    emit_progress(&window, "a2l-generate", 5, "收集已选择的标定/观测量");
    let selected: Vec<SymbolRecord> = {
        let symbols = state.db.symbols.lock().unwrap();
        symbols
            .values()
            .filter(|symbol| symbol.selected)
            .cloned()
            .collect()
    };
    if selected.is_empty() {
        emit_progress(&window, "a2l-generate", 100, "没有选择符号");
        return Err("No symbols selected".to_string());
    }

    let selected_count = selected.len();
    state.log_info(format!("generate a2l snapshot: selected={selected_count}"));
    emit_progress(
        &window,
        "a2l-generate",
        35,
        format!("后台生成 A2L: {selected_count} 个符号"),
    );
    let project_key = project_name.clone();
    let generated = tauri::async_runtime::spawn_blocking(move || {
        a2l::commands::generate_a2l_from_symbols_checked(project_name, module_name, &selected)
    })
    .await
    .map_err(|err| format!("A2L generation task failed: {err}"))??;
    let output = generated.content;

    emit_progress(&window, "a2l-generate", 85, "写入内存项目缓存");
    {
        let mut projects = state.projects.lock().unwrap();
        projects.insert(project_key, output.clone());
    }
    emit_progress(&window, "a2l-generate", 100, "A2L 生成完成");
    state.log_info(format!(
        "generated a2l: size={} chars, check_messages={}",
        output.len(),
        generated.check_messages.len()
    ));
    for message in generated.check_messages.iter().take(20) {
        state.log_error(format!("generated a2l check: {message}"));
    }
    Ok(output)
}

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_generate_a2l_to_file(
    project_name: String,
    module_name: String,
    file_name: Option<String>,
    window: tauri::Window,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<A2lFileResult, String> {
    state.log_info(format!(
        "generate a2l to file: project_name={project_name}, module_name={module_name}, file_name={file_name:?}"
    ));
    emit_progress(&window, "a2l-generate", 5, "收集已选择的标定/观测量");
    let selected: Vec<SymbolRecord> = {
        let symbols = state.db.symbols.lock().unwrap();
        symbols
            .values()
            .filter(|symbol| symbol.selected)
            .cloned()
            .collect()
    };
    if selected.is_empty() {
        emit_progress(&window, "a2l-generate", 100, "没有选择符号");
        return Err("No symbols selected".to_string());
    }

    let selected_count = selected.len();
    let project_key = project_name.clone();
    emit_progress(
        &window,
        "a2l-generate",
        35,
        format!("后台生成并校验 A2L: {selected_count} 个符号"),
    );
    let generated = tauri::async_runtime::spawn_blocking(move || {
        a2l::commands::generate_a2l_from_symbols_checked(project_name, module_name, &selected)
    })
    .await
    .map_err(|err| format!("A2L generation task failed: {err}"))??;

    emit_progress(&window, "a2l-generate", 75, "保存完整 A2L 文件");
    let output_path = resolve_a2l_output_path(&app, file_name.as_deref().unwrap_or(&project_key))?;
    std::fs::write(&output_path, &generated.content)
        .map_err(|err| format!("Failed to save A2L to {}: {err}", output_path.display()))?;

    {
        let mut projects = state.projects.lock().unwrap();
        projects.insert(project_key, generated.content.clone());
    }

    emit_progress(&window, "a2l-generate", 100, "A2L 已保存并校验完成");
    let result = a2l_file_result(output_path, generated.content, generated.check_messages);
    state.log_info(format!(
        "generated a2l to file: path={}, size={} chars, check_messages={}",
        result.saved_path,
        result.full_size,
        result.check_messages.len()
    ));
    for message in result.check_messages.iter().take(20) {
        state.log_error(format!("generated a2l check: {message}"));
    }
    Ok(result)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_save_a2l(
    file_name: String,
    content: String,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    use tauri::Manager;

    if content.trim().is_empty() {
        return Err("No A2L content to save".to_string());
    }

    let safe_file_name = sanitize_a2l_file_name(&file_name);
    let output_dir = app
        .path()
        .download_dir()
        .or_else(|_| std::env::current_dir().map_err(tauri::Error::Io))
        .map_err(|err| format!("Failed to resolve output directory: {err}"))?;
    let output_path = output_dir.join(safe_file_name);

    state.log_info(format!(
        "save a2l: path={}, size={} chars",
        output_path.display(),
        content.len()
    ));

    std::fs::write(&output_path, content)
        .map_err(|err| format!("Failed to save A2L to {}: {err}", output_path.display()))?;

    Ok(output_path.display().to_string())
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_save_a2l_to_path(
    target_path: PathBuf,
    content: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    if content.trim().is_empty() {
        return Err("No A2L content to save".to_string());
    }

    state.log_info(format!(
        "save a2l to path: path={}, size={} chars",
        target_path.display(),
        content.len()
    ));

    std::fs::write(&target_path, content)
        .map_err(|err| format!("Failed to save A2L to {}: {err}", target_path.display()))?;

    Ok(target_path.display().to_string())
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_copy_a2l_file(
    source_path: PathBuf,
    target_path: PathBuf,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    state.log_info(format!(
        "copy a2l file: source={}, target={}",
        source_path.display(),
        target_path.display()
    ));

    std::fs::copy(&source_path, &target_path).map_err(|err| {
        format!(
            "Failed to copy A2L from {} to {}: {err}",
            source_path.display(),
            target_path.display()
        )
    })?;

    Ok(target_path.display().to_string())
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_parse_a2l(content: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    state.log_info(format!("parse a2l: size={} chars", content.len()));
    let mut projects = state.projects.lock().unwrap();
    let output = a2l::commands::parse_a2l_file(content, &mut projects)?;
    state.log_info(format!("parsed a2l: output_size={} chars", output.len()));
    Ok(output)
}

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_merge_a2l(
    a_name: String,
    b_name: String,
    overwrite: bool,
    window: tauri::Window,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    state.log_info(format!(
        "merge a2l: a_name={a_name}, b_name={b_name}, overwrite={overwrite}"
    ));
    emit_progress(&window, "a2l-merge", 10, "读取待合并项目快照");
    let (a_content, b_content) = {
        let projects = state.projects.lock().unwrap();
        let a_content = projects.get(&a_name).ok_or("Project A not found")?.clone();
        let b_content = projects.get(&b_name).ok_or("Project B not found")?.clone();
        (a_content, b_content)
    };

    emit_progress(&window, "a2l-merge", 35, "后台解析并合并 A2L");
    let output = tauri::async_runtime::spawn_blocking(move || {
        let backend = a2l::backend::DanielTA2lBackend;
        a2l::backend::A2lBackend::merge_projects(&backend, &a_content, &b_content, overwrite)
    })
    .await
    .map_err(|err| format!("A2L merge task failed: {err}"))??;

    emit_progress(&window, "a2l-merge", 85, "写入合并结果缓存");
    {
        let mut projects = state.projects.lock().unwrap();
        projects.insert(format!("{a_name}+{b_name}"), output.clone());
    }
    emit_progress(&window, "a2l-merge", 100, "A2L 合并完成");
    state.log_info(format!("merged a2l: output_size={} chars", output.len()));
    Ok(output)
}

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_merge_a2l_to_file(
    a_name: String,
    b_name: String,
    overwrite: bool,
    file_name: Option<String>,
    window: tauri::Window,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<A2lFileResult, String> {
    state.log_info(format!(
        "merge a2l to file: a_name={a_name}, b_name={b_name}, overwrite={overwrite}, file_name={file_name:?}"
    ));
    emit_progress(&window, "a2l-merge", 10, "读取待合并项目快照");
    let (a_content, b_content) = {
        let projects = state.projects.lock().unwrap();
        let a_content = projects.get(&a_name).ok_or("Project A not found")?.clone();
        let b_content = projects.get(&b_name).ok_or("Project B not found")?.clone();
        (a_content, b_content)
    };

    emit_progress(&window, "a2l-merge", 40, "后台合并并校验 A2L");
    let output = tauri::async_runtime::spawn_blocking(move || {
        let backend = a2l::backend::DanielTA2lBackend;
        a2l::backend::A2lBackend::merge_projects(&backend, &a_content, &b_content, overwrite)
    })
    .await
    .map_err(|err| format!("A2L merge task failed: {err}"))??;
    let check_messages = a2ltool::check_string(&output, false)?;

    emit_progress(&window, "a2l-merge", 75, "保存完整合并结果");
    let merged_name = format!("{a_name}+{b_name}");
    let output_path = resolve_a2l_output_path(&app, file_name.as_deref().unwrap_or(&merged_name))?;
    std::fs::write(&output_path, &output).map_err(|err| {
        format!(
            "Failed to save merged A2L to {}: {err}",
            output_path.display()
        )
    })?;

    {
        let mut projects = state.projects.lock().unwrap();
        projects.insert(merged_name, output.clone());
    }

    emit_progress(&window, "a2l-merge", 100, "A2L 合并结果已保存");
    let result = a2l_file_result(output_path, output, check_messages);
    state.log_info(format!(
        "merged a2l to file: path={}, size={} chars, check_messages={}",
        result.saved_path,
        result.full_size,
        result.check_messages.len()
    ));
    Ok(result)
}

#[cfg(feature = "gui")]
#[tauri::command]
async fn cmd_merge_a2l_files_to_file(
    paths: Vec<PathBuf>,
    overwrite: bool,
    file_name: Option<String>,
    window: tauri::Window,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<A2lFileResult, String> {
    if paths.len() < 2 {
        return Err("Select at least two A2L files to merge".to_string());
    }

    state.log_info(format!(
        "merge a2l files to file: count={}, overwrite={overwrite}, file_name={file_name:?}",
        paths.len()
    ));
    emit_progress(&window, "a2l-merge", 10, "读取 A2L 文件列表");

    let contents = paths
        .iter()
        .map(|path| {
            std::fs::read_to_string(path)
                .map_err(|err| format!("Failed to read A2L {}: {err}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;

    emit_progress(&window, "a2l-merge", 40, "后台合并多个 A2L");
    let output = tauri::async_runtime::spawn_blocking(move || {
        a2l::commands::merge_a2l_contents(&contents, overwrite)
    })
    .await
    .map_err(|err| format!("A2L multi-merge task failed: {err}"))??;
    let check_messages = a2ltool::check_string(&output, false)?;

    emit_progress(&window, "a2l-merge", 75, "保存完整合并结果");
    let output_path = resolve_a2l_output_path(
        &app,
        file_name.as_deref().unwrap_or("merged_multi_a2l.a2l"),
    )?;
    std::fs::write(&output_path, &output).map_err(|err| {
        format!(
            "Failed to save merged A2L to {}: {err}",
            output_path.display()
        )
    })?;

    {
        let mut projects = state.projects.lock().unwrap();
        projects.insert("multi-file-merge".to_string(), output.clone());
    }

    emit_progress(&window, "a2l-merge", 100, "多 A2L 合并结果已保存");
    let result = a2l_file_result(output_path, output, check_messages);
    state.log_info(format!(
        "merged a2l files to file: path={}, size={} chars, check_messages={}",
        result.saved_path,
        result.full_size,
        result.check_messages.len()
    ));
    Ok(result)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_export_canape(
    project_name: String,
    module_name: String,
    measurements: Vec<SymbolRecord>,
    characteristics: Vec<SymbolRecord>,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let measurement_count = measurements.len();
    let characteristic_count = characteristics.len();
    state.log_info(format!(
        "export canape: project_name={project_name}, module_name={module_name}, measurements={measurement_count}, characteristics={characteristic_count}"
    ));
    let output =
        export::commands::export_canape(project_name, module_name, measurements, characteristics)?;
    state.log_info(format!(
        "exported canape: output_size={} chars",
        output.len()
    ));
    Ok(output)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_export_inca(
    project_name: String,
    module_name: String,
    measurements: Vec<SymbolRecord>,
    characteristics: Vec<SymbolRecord>,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let measurement_count = measurements.len();
    let characteristic_count = characteristics.len();
    state.log_info(format!(
        "export inca: project_name={project_name}, module_name={module_name}, measurements={measurement_count}, characteristics={characteristic_count}"
    ));
    let output =
        export::commands::export_inca(project_name, module_name, measurements, characteristics)?;
    state.log_info(format!("exported inca: output_size={} chars", output.len()));
    Ok(output)
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_list_projects(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    state.log_info("list projects");
    let projects = state.projects.lock().unwrap();
    Ok(projects.keys().cloned().collect())
}

#[cfg(feature = "gui")]
#[tauri::command]
fn cmd_get_project(name: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    state.log_info(format!("get project: name={name}"));
    let projects = state.projects.lock().unwrap();
    projects
        .get(&name)
        .cloned()
        .ok_or_else(|| format!("Project '{}' not found", name))
}

#[cfg(feature = "gui")]
fn resolve_a2l_output_path(app: &tauri::AppHandle, file_name: &str) -> Result<PathBuf, String> {
    use tauri::Manager;

    let output_dir = app
        .path()
        .download_dir()
        .or_else(|_| std::env::current_dir().map_err(tauri::Error::Io))
        .map_err(|err| format!("Failed to resolve output directory: {err}"))?;
    Ok(output_dir.join(sanitize_a2l_file_name(file_name)))
}

fn a2l_file_result(
    output_path: PathBuf,
    content: String,
    check_messages: Vec<String>,
) -> A2lFileResult {
    let full_size = content.len();
    A2lFileResult {
        preview: preview_content(&content),
        full_size,
        saved_path: output_path.display().to_string(),
        check_messages,
    }
}

fn preview_content(content: &str) -> String {
    const PREVIEW_LIMIT: usize = 200_000;
    if content.len() <= PREVIEW_LIMIT {
        return content.to_string();
    }
    let cutoff = content
        .char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= PREVIEW_LIMIT)
        .last()
        .unwrap_or(0);

    format!(
        "{}\n\n/* Preview truncated at {} characters. Full A2L was saved to file. */",
        &content[..cutoff],
        PREVIEW_LIMIT
    )
}

fn sanitize_a2l_file_name(file_name: &str) -> String {
    let mut sanitized: String = file_name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect();

    if sanitized.trim_matches('_').is_empty() {
        sanitized = "output".to_string();
    }
    if !sanitized.to_lowercase().ends_with(".a2l") {
        sanitized.push_str(".a2l");
    }
    sanitized
}

// ---------------------------------------------------------------------------
// Non-GUI fallback main (for `cargo test --no-default-features`)
// ---------------------------------------------------------------------------

#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!(
        "rust-a2l: compiled without GUI feature. Use `cargo tauri dev` for the full application."
    );
    eprintln!("Library tests can be run with: cargo test --no-default-features");
}
