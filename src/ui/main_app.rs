use windows_reactor::*;

use crate::features::{installation_feature, main_feature, other_feature, uninstallation_feature};
use crate::translator::Translator;
use crate::utils::{admin, system};

fn nav_items(t: &Translator) -> Vec<NavViewItem> {
    vec![
        NavViewItem::new(t.translate("home_page"))
            .tag("home")
            .icon(SymbolGlyph::Home),
        NavViewItem::new(t.translate("main_project"))
            .tag("main")
            .icon(SymbolGlyph::Setting),
        NavViewItem::new(t.translate("install_project"))
            .tag("install")
            .icon(SymbolGlyph::Download),
        NavViewItem::new(t.translate("uninstall_project"))
            .tag("uninstall")
            .icon(SymbolGlyph::Delete),
        NavViewItem::new(t.translate("other_project"))
            .tag("other")
            .icon(SymbolGlyph::More),
    ]
}

pub fn app(cx: &mut RenderCx) -> Element {
    let (translator, _) = cx.use_state(Translator::new("zh-cn"));
    let (nav_tag_val, set_nav_tag) = cx.use_state("home".to_string());
    let (output_text, set_output_text) = cx.use_state(String::new());
    let (main_idx, set_main_idx) = cx.use_state(0i32);
    let (install_idx, set_install_idx) = cx.use_state(0i32);
    let (uninstall_idx, set_uninstall_idx) = cx.use_state(0i32);
    let (other_idx, set_other_idx) = cx.use_state(0i32);
    let (is_pane_open, set_pane_open) = cx.use_state(true);

    let version_text = {
        let v = system::get_pc_manager_version();
        let bv = system::get_pc_manager_beta_version();
        match (v, bv) {
            (Some(v), Some(bv)) => format!(
                "{}: {} (Beta: {})",
                translator.translate("current_pc_manager_version"),
                v,
                bv
            ),
            (Some(v), None) => format!(
                "{}: {}",
                translator.translate("current_pc_manager_version"),
                v
            ),
            (None, Some(bv)) => format!(
                "{}: {}",
                translator.translate("current_pc_manager_beta_version"),
                bv
            ),
            (None, None) => translator.translate("cannot_read_pc_manager_version"),
        }
    };

    let system_req = system::check_system_requirements(&translator);
    let is_admin = admin::is_administrator();

    let nav_items = nav_items(&translator);

    let content = match nav_tag_val.as_str() {
        "main" => main_page(
            &translator,
            &set_output_text,
            &output_text,
            main_idx,
            &set_main_idx,
        ),
        "install" => install_page(
            &translator,
            &set_output_text,
            &output_text,
            install_idx,
            &set_install_idx,
        ),
        "uninstall" => uninstall_page(
            &translator,
            &set_output_text,
            &output_text,
            uninstall_idx,
            &set_uninstall_idx,
        ),
        "other" => other_page(
            &translator,
            &set_output_text,
            &output_text,
            other_idx,
            &set_other_idx,
        ),
        _ => home_page(
            &translator,
            &version_text,
            &system_req,
            is_admin,
            &output_text,
        ),
    };

    let title_bar = TitleBar::new(format!(
        "MSPCManagerHelper Beta v0.3.0{}",
        if is_admin { " (Administrator)" } else { "" }
    ))
    .pane_toggle_button_visible(true)
    .back_button_visible(false)
    .on_pane_toggle_requested({
        let set = set_pane_open;
        move || set.call(!is_pane_open)
    })
    .tall(true);

    let nav_view = NavigationView::new(nav_items, content)
        .selected_tag(&*nav_tag_val)
        .on_selection_changed({
            let set = set_nav_tag;
            move |tag: String| set.call(tag)
        })
        .pane_display_mode(NavViewPaneDisplayMode::Left)
        .pane_open(is_pane_open)
        .pane_toggle_button_visible(false)
        .back_button_visible(false)
        .settings_visible(false)
        .font_family("Segoe UI Variable");

    grid((title_bar.grid_row(0), nav_view.grid_row(1)))
        .rows([GridLength::Auto, GridLength::Star(1.0)])
        .columns([GridLength::Star(1.0)])
        .into()
}

fn home_page(
    t: &Translator,
    version_text: &str,
    system_req: &str,
    is_admin: bool,
    output_text: &str,
) -> Element {
    let admin_button = if !is_admin {
        vstack((
            button(t.translate("run_as_administrator")).on_click({
                move || {
                    use std::env;
                    use crate::utils::admin;

                    let exe_path = env::current_exe()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();

                    admin::run_as_administrator(&exe_path);
                    std::process::exit(0);
                }
            }),
        ))
            .spacing(8.0)
            .grid_row(1)
    } else {
        vstack(()).grid_row(1)
    };

    let root = grid((
        vstack((
            text_block(t.translate("home_page")).font_size(28.0).bold(),
            text_block(version_text)
                .horizontal_alignment(HorizontalAlignment::Left)
                .max_width(600.0)
                .opacity(0.7)
                .wrap(),
        ))
            .spacing(8.0)
            .grid_row(0),
        text_block(system_req).grid_row(1),
        admin_button.grid_row(2),
        if !output_text.is_empty() {
            grid((
                scroll_viewer(text_block(output_text).font_family("Consolas"))
                    .height(200.0)
                    .grid_row(1),
            ))
                .rows([GridLength::Auto, GridLength::Star(1.0)])
                .columns([GridLength::Star(1.0)])
                .row_spacing(8.0)
                .grid_row(3)
        } else {
            grid(()).grid_row(3)
        },
    ))
        .rows([
            GridLength::Auto,      // 标题区
            GridLength::Auto,      // 管理员按钮区
            GridLength::Auto,      // 系统信息区
            GridLength::Star(1.0), // 输出区
        ])
        .columns([GridLength::Star(1.0)])
        .row_spacing(32.0);

    border(root)
        .padding(Thickness {
            left: 36.0,
            top: 40.0,
            right: 36.0,
            bottom: 36.0,
        })
        .into()
}

fn main_page(
    t: &Translator,
    set_output: &SetState<String>,
    output_text: &str,
    selected_idx: i32,
    set_idx: &SetState<i32>,
) -> Element {
    let features = vec![
        t.translate("repair_pc_manager"),
        t.translate("get_pc_manager_logs"),
    ];

    let combo = ComboBox::new(features.clone())
        .selected_index(selected_idx)
        .on_selection_changed({
            let set = set_idx.clone();
            move |i: i32| set.call(i)
        });

    let root = grid((
        vstack((
            text_block(t.translate("main_project"))
                .font_size(28.0)
                .bold(),
        ))
            .spacing(8.0)
            .grid_row(0),
        vstack((
            combo,
            button(t.translate("main_execute_button")).on_click({
                let t = t.clone();
                let set = set_output.clone();
                let idx = selected_idx;
                let features = features;
                move || {
                    let result = if idx >= 0 && (idx as usize) < features.len() {
                        let sel = &features[idx as usize];
                        if *sel == t.translate("repair_pc_manager") {
                            main_feature::repair_pc_manager(&t)
                        } else if *sel == t.translate("get_pc_manager_logs") {
                            main_feature::get_pc_manager_logs(&t)
                        } else {
                            t.translate("select_function")
                        }
                    } else {
                        t.translate("select_function")
                    };
                    set.call(result);
                }
            }),
        ))
            .spacing(8.0)
            .grid_row(1),
        if !output_text.is_empty() {
            grid((
                scroll_viewer(text_block(output_text).font_family("Consolas"))
                    .height(200.0)
                    .grid_row(1),
            ))
                .rows([GridLength::Auto, GridLength::Star(1.0)])
                .columns([GridLength::Star(1.0)])
                .grid_row(2)
        } else {
            grid(()).grid_row(2)
        },
    ))
        .rows([GridLength::Auto, GridLength::Auto, GridLength::Star(1.0)])
        .columns([GridLength::Star(1.0)])
        .row_spacing(32.0);

    border(root)
        .padding(Thickness {
            left: 36.0,
            top: 40.0,
            right: 36.0,
            bottom: 36.0,
        })
        .into()
}

fn install_page(
    t: &Translator,
    set_output: &SetState<String>,
    output_text: &str,
    selected_idx: i32,
    set_idx: &SetState<i32>,
) -> Element {
    let features = vec![
        t.translate("download_from_winget"),
        t.translate("download_from_msstore"),
        t.translate("install_for_all_users"),
        t.translate("install_for_current_user"),
        t.translate("reinstall_pc_manager"),
        t.translate("update_from_application_package"),
        t.translate("install_wv2_runtime"),
    ];

    let combo = ComboBox::new(features.clone())
        .selected_index(selected_idx)
        .on_selection_changed({
            let set = set_idx.clone();
            move |i: i32| set.call(i)
        });

    let root = grid((
        vstack((
            text_block(t.translate("install_project"))
                .font_size(28.0)
                .bold(),
        ))
            .spacing(8.0)
            .grid_row(0),
        vstack((
            combo,
            button(t.translate("main_execute_button")).on_click({
                let t = t.clone();
                let set = set_output.clone();
                let idx = selected_idx;
                let features = features;
                move || {
                    let result = if idx >= 0 && (idx as usize) < features.len() {
                        let sel = &features[idx as usize];
                        if *sel == t.translate("download_from_winget") {
                            installation_feature::download_from_winget(&t)
                        } else if *sel == t.translate("download_from_msstore") {
                            installation_feature::download_from_msstore(&t)
                        } else if *sel == t.translate("install_for_all_users") {
                            installation_feature::install_for_all_users(&t)
                        } else if *sel == t.translate("install_for_current_user") {
                            installation_feature::install_for_current_user(&t)
                        } else if *sel == t.translate("reinstall_pc_manager") {
                            installation_feature::reinstall_pc_manager(&t)
                        } else if *sel == t.translate("update_from_application_package") {
                            installation_feature::update_from_application_package(&t)
                        } else if *sel == t.translate("install_wv2_runtime") {
                            installation_feature::install_wv2_runtime(&t)
                        } else {
                            t.translate("select_function")
                        }
                    } else {
                        t.translate("select_function")
                    };
                    set.call(result);
                }
            }),
        ))
            .spacing(8.0)
            .grid_row(1),
        if !output_text.is_empty() {
            grid((
                scroll_viewer(text_block(output_text).font_family("Consolas"))
                    .height(200.0)
                    .grid_row(1),
            ))
                .rows([GridLength::Auto, GridLength::Star(1.0)])
                .columns([GridLength::Star(1.0)])
                .grid_row(2)
        } else {
            grid(()).grid_row(2)
        },
    ))
        .rows([GridLength::Auto, GridLength::Auto, GridLength::Star(1.0)])
        .columns([GridLength::Star(1.0)])
        .row_spacing(32.0);

    border(root)
        .padding(Thickness {
            left: 36.0,
            top: 40.0,
            right: 36.0,
            bottom: 36.0,
        })
        .into()
}

fn uninstall_page(
    t: &Translator,
    set_output: &SetState<String>,
    output_text: &str,
    selected_idx: i32,
    set_idx: &SetState<i32>,
) -> Element {
    let features = vec![
        t.translate("uninstall_for_all_users_in_dism"),
        t.translate("uninstall_for_all_users"),
        t.translate("uninstall_for_current_user"),
        t.translate("uninstall_pc_manager_beta"),
        t.translate("remove_microsoft_edge_webview2_folder"),
    ];

    let combo = ComboBox::new(features.clone())
        .selected_index(selected_idx)
        .on_selection_changed({
            let set = set_idx.clone();
            move |i: i32| set.call(i)
        });

    let root = grid((
        vstack((
            text_block(t.translate("uninstall_project"))
                .font_size(28.0)
                .bold(),
        ))
            .spacing(8.0)
            .grid_row(0),
        vstack((
            combo,
            button(t.translate("main_execute_button")).on_click({
                let t = t.clone();
                let set = set_output.clone();
                let idx = selected_idx;
                let features = features;
                move || {
                    let result = if idx >= 0 && (idx as usize) < features.len() {
                        let sel = &features[idx as usize];
                        if *sel == t.translate("uninstall_for_all_users_in_dism") {
                            uninstallation_feature::uninstall_for_all_users_in_dism(&t)
                        } else if *sel == t.translate("uninstall_for_all_users") {
                            uninstallation_feature::uninstall_for_all_users(&t)
                        } else if *sel == t.translate("uninstall_for_current_user") {
                            uninstallation_feature::uninstall_for_current_user(&t)
                        } else if *sel == t.translate("uninstall_pc_manager_beta") {
                            uninstallation_feature::uninstall_pc_manager_beta(&t)
                        } else if *sel == t.translate("remove_microsoft_edge_webview2_folder") {
                            uninstallation_feature::remove_edge_webview2_folder(&t)
                        } else {
                            t.translate("select_function")
                        }
                    } else {
                        t.translate("select_function")
                    };
                    set.call(result);
                }
            }),
        ))
            .spacing(8.0)
            .grid_row(1),
        if !output_text.is_empty() {
            grid((
                scroll_viewer(text_block(output_text).font_family("Consolas"))
                    .height(200.0)
                    .grid_row(1),
            ))
                .rows([GridLength::Auto, GridLength::Star(1.0)])
                .columns([GridLength::Star(1.0)])
                .grid_row(2)
        } else {
            grid(()).grid_row(2)
        },
    ))
        .rows([GridLength::Auto, GridLength::Auto, GridLength::Star(1.0)])
        .columns([GridLength::Star(1.0)])
        .row_spacing(32.0);

    border(root)
        .padding(Thickness {
            left: 36.0,
            top: 40.0,
            right: 36.0,
            bottom: 36.0,
        })
        .into()
}

fn other_page(
    t: &Translator,
    set_output: &SetState<String>,
    output_text: &str,
    selected_idx: i32,
    set_idx: &SetState<i32>,
) -> Element {
    let features = vec![
        t.translate("view_installed_antivirus"),
        t.translate("developer_options"),
        t.translate("repair_edge_wv2_setup"),
        t.translate("pc_manager_docs"),
        t.translate("restart_pc_manager_service"),
        t.translate("switch_pc_manager_region"),
        t.translate("compute_files_hash"),
        t.translate("get_pc_manager_dependencies_version"),
    ];

    let combo = ComboBox::new(features.clone())
        .selected_index(selected_idx)
        .on_selection_changed({
            let set = set_idx.clone();
            move |i: i32| set.call(i)
        });

    let root = grid((
        vstack((
            text_block(t.translate("other_project"))
                .font_size(28.0)
                .bold(),
        ))
            .spacing(8.0)
            .grid_row(0),
        vstack((
            combo,
            button(t.translate("main_execute_button")).on_click({
                let t = t.clone();
                let set = set_output.clone();
                let idx = selected_idx;
                let features = features;
                move || {
                    let result = if idx >= 0 && (idx as usize) < features.len() {
                        let sel = &features[idx as usize];
                        if *sel == t.translate("view_installed_antivirus") {
                            other_feature::view_installed_antivirus(&t)
                        } else if *sel == t.translate("developer_options") {
                            other_feature::developer_options(&t)
                        } else if *sel == t.translate("repair_edge_wv2_setup") {
                            other_feature::repair_edge_wv2_setup(&t)
                        } else if *sel == t.translate("pc_manager_docs") {
                            other_feature::pc_manager_docs(&t)
                        } else if *sel == t.translate("restart_pc_manager_service") {
                            other_feature::restart_pc_manager_service(&t)
                        } else if *sel == t.translate("switch_pc_manager_region") {
                            other_feature::switch_pc_manager_region(&t)
                        } else if *sel == t.translate("compute_files_hash") {
                            other_feature::compute_files_hash(&t)
                        } else if *sel == t.translate("get_pc_manager_dependencies_version") {
                            other_feature::get_pc_manager_dependencies_version(&t)
                        } else {
                            t.translate("select_function")
                        }
                    } else {
                        t.translate("select_function")
                    };
                    set.call(result);
                }
            }),
        ))
            .spacing(8.0)
            .grid_row(1),
        if !output_text.is_empty() {
            grid((
                scroll_viewer(text_block(output_text).font_family("Consolas"))
                    .height(200.0)
                    .grid_row(1),
            ))
                .rows([GridLength::Auto, GridLength::Star(1.0)])
                .columns([GridLength::Star(1.0)])
                .grid_row(2)
        } else {
            grid(()).grid_row(2)
        },
    ))
        .rows([GridLength::Auto, GridLength::Auto, GridLength::Star(1.0)])
        .columns([GridLength::Star(1.0)])
        .row_spacing(32.0);

    border(root)
        .padding(Thickness {
            left: 36.0,
            top: 40.0,
            right: 36.0,
            bottom: 36.0,
        })
        .into()
}

