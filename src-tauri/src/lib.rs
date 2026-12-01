mod command_error;
mod commands;
mod dock_icon;
mod jobs;
mod launch;
mod mouse_nav;
mod off_main;
mod publish;
mod reread;
mod settings;
mod settings_file;
mod state;
mod watch;
mod worktree_before;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let launch = launch::LaunchArgs::from_env();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .manage(launch::Launch(std::sync::Mutex::new(Some(launch))))
        .setup(|app| {
            use tauri::Manager;
            app.state::<AppState>().settings.load(app.handle());
            commands::activity::forward_to(app.handle().clone());
            dock_icon::set_dock_icon();
            mouse_nav::forward_to(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::session::open_session,
            commands::session::get_session,
            commands::session::refresh,
            commands::session::list_refs,
            commands::pull_request::prepare_pull_request,
            commands::pull_request::sync_pull_request_comments,
            commands::pull_request::post_to_pull_request,
            commands::pull_request::pull_request_hand_back_info,
            commands::pull_request::hand_back_pull_request,
            commands::pull_request::suggest_review_commit_message,
            commands::session::file_texts,
            commands::session::read_file,
            commands::session::reset_review,
            commands::session::save_file,
            commands::files::rename_file,
            commands::files::duplicate_file,
            commands::files::delete_file,
            commands::marks::set_marks,
            commands::marks::undo,
            commands::plan::plan_ai,
            commands::plan::replan_ai,
            commands::discussions::create_discussion,
            commands::discussions::send_message,
            commands::discussions::set_discussion_status,
            commands::discussions::delete_discussion,
            commands::review::answer_comments,
            commands::review::export_review,
            commands::review::ai_review,
            commands::review::apply_suggestion,
            commands::review::set_findings_status,
            commands::review::fix_findings,
            commands::intent::set_intent,
            commands::intent::check_intent,
            commands::intent::set_requirement_status,
            commands::intent::implement_requirements,
            commands::git_ops::suggest_commit_message,
            commands::finish::stage_accepted,
            commands::finish::last_commit_message,
            commands::finish::finish_review,
            commands::finish::quit_app,
            commands::tools::run_tool,
            commands::project_commands::run_project_command,
            commands::session::set_diff_options,
            commands::session::write_text_file,
            commands::session::set_stage_mode,
            commands::session::plan_by_files,
            commands::session::set_last_chunk,
            commands::lsp::lsp_symbols,
            commands::lsp::lsp_prepare_rename,
            commands::lsp::lsp_rename,
            commands::launch::launch_args,
            commands::chat::chat_send,
            commands::chat::summarize,
            commands::chat::clear_chat,
            commands::settings::get_app_settings,
            commands::settings::save_app_settings,
            commands::jobs::list_jobs,
            commands::jobs::cancel_job,
            commands::jobs::set_backend,
            commands::jobs::ai_tools,
            commands::jobs::ai_models,
            commands::changes::change_diff,
            commands::changes::accept_change,
            commands::changes::reject_change,
            commands::changes::dismiss_change,
            commands::lsp::lsp_status,
            commands::lsp::lsp_install,
            commands::lsp::lsp_restart,
            commands::lsp::lsp_hover,
            commands::lsp::lsp_definition,
            commands::lsp::lsp_references,
            commands::search::search_project,
            commands::repo_files::repo_files,
            commands::activity::activity_log,
            commands::activity::clear_activity_log,
            commands::stored::list_stored,
            commands::stored::delete_stored,
            commands::stored::pull_request_states,
            commands::kept::kept_reviews,
            commands::kept::discard_kept_reviews,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
