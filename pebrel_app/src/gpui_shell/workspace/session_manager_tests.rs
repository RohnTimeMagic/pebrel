use super::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext, point};

fn fixture_lists() -> crate::gpui_shell::ssh_hosts::SshHostLists {
    let mut profiles = crate::ssh_profiles::SshProfiles::default();
    for host in ["root@alpha.example", "root@beta.example", "root@gamma.example"] {
        profiles.upsert(profiles.for_destination(host));
    }
    let mut alpha = profiles.for_destination("root@alpha.example");
    alpha.label = Some("Alpha".into());
    profiles.upsert(alpha);
    let mut gamma = profiles.for_destination("root@gamma.example");
    gamma.label = Some("Gamma 服务器".into());
    profiles.upsert(gamma);
    let personal = profiles.create_folder(None, "个人").unwrap();
    let testing = profiles.create_folder(Some(&personal), "测试").unwrap();
    profiles.create_folder(None, "空文件夹").unwrap();
    profiles.move_host("root@beta.example", Some(&testing)).unwrap();
    profiles.move_host("root@gamma.example", Some(&personal)).unwrap();
    crate::gpui_shell::ssh_hosts::SshHostLists {
        saved: vec![
            "root@alpha.example".into(),
            "root@beta.example".into(),
            "root@gamma.example".into(),
        ],
        pinned: vec!["root@alpha.example".into()],
        profiles,
        ..Default::default()
    }
}

fn rows_for(
    lists: &crate::gpui_shell::ssh_hosts::SshHostLists,
    collapsed: &std::collections::BTreeSet<String>,
    root_collapsed: bool,
    query: &str,
) -> Vec<SessionRow> {
    let merged = lists.merged();
    build_session_rows(lists, &merged, collapsed, root_collapsed, query)
}

fn host_row_index(rows: &[SessionRow], host: &str) -> Option<usize> {
    rows.iter()
        .position(|row| matches!(row, SessionRow::Host { host: row_host, .. } if row_host == host))
}

fn host_selector(host: &str) -> String {
    format!("session-manager-host-{host}")
}

#[test]
fn tree_rows_follow_folder_hierarchy_and_root_hosts() {
    let lists = fixture_lists();
    let rows = rows_for(&lists, &Default::default(), false, "");
    assert_eq!(rows[0], SessionRow::Root { collapsed: false, count: 3 });
    let folders: Vec<_> = rows
        .iter()
        .filter_map(|row| match row {
            SessionRow::Folder { name, depth, count, path, collapsed, .. } => {
                Some((name.as_str(), *depth, *count, path.as_str(), *collapsed))
            },
            _ => None,
        })
        .collect();
    assert_eq!(
        folders,
        vec![
            ("个人", 0, 2, "个人", false),
            ("测试", 1, 1, "个人 / 测试", false),
            ("空文件夹", 0, 0, "空文件夹", false),
        ]
    );
    assert_eq!(host_row_index(&rows, "root@beta.example"), Some(3));
    assert!(matches!(&rows[3], SessionRow::Host { depth: 2, .. }));
    assert_eq!(host_row_index(&rows, "root@gamma.example"), Some(4));
    assert!(matches!(&rows[4], SessionRow::Host { depth: 1, .. }));
    assert_eq!(host_row_index(&rows, "root@alpha.example"), Some(6));
    assert!(matches!(&rows[6], SessionRow::Host { depth: 0, .. }));
}

#[test]
fn collapsing_hides_descendants_and_search_auto_expands_them() {
    let lists = fixture_lists();
    let mut collapsed = std::collections::BTreeSet::new();
    let personal = lists.profiles.folders_under(None)[0].id.clone();
    collapsed.insert(personal.clone());
    let rows = rows_for(&lists, &collapsed, false, "");
    assert_eq!(host_row_index(&rows, "root@beta.example"), None);
    assert_eq!(host_row_index(&rows, "root@gamma.example"), None);
    assert_eq!(host_row_index(&rows, "root@alpha.example"), Some(3));
    assert!(matches!(&rows[1], SessionRow::Folder { count: 2, collapsed: true, .. }));

    let root_collapsed = rows_for(&lists, &collapsed, true, "");
    assert_eq!(root_collapsed, vec![SessionRow::Root { collapsed: true, count: 3 }]);

    let searched = rows_for(&lists, &collapsed, true, "beta");
    assert_eq!(searched[0], SessionRow::Root { collapsed: false, count: 1 });
    assert!(searched.iter().any(
        |row| matches!(row, SessionRow::Folder { name, collapsed: false, .. } if name == "个人")
    ));
    assert!(searched.iter().any(
        |row| matches!(row, SessionRow::Folder { name, collapsed: false, .. } if name == "测试")
    ));
    assert!(host_row_index(&searched, "root@beta.example").is_some());
    assert_eq!(host_row_index(&searched, "root@alpha.example"), None);

    let label_search = rows_for(&lists, &collapsed, false, "GAMMA");
    assert!(host_row_index(&label_search, "root@gamma.example").is_some());
    assert_eq!(host_row_index(&label_search, "root@beta.example"), None);
}

#[test]
fn search_filters_by_folder_path_and_exposes_empty_states() {
    let lists = fixture_lists();
    let ungrouped = rows_for(&lists, &Default::default(), false, "alpha");
    assert_eq!(ungrouped[0], SessionRow::Root { collapsed: false, count: 1 });
    assert_eq!(host_row_index(&ungrouped, "root@alpha.example"), Some(1));

    let by_folder = rows_for(&lists, &Default::default(), false, "测试");
    assert_eq!(host_row_index(&by_folder, "root@beta.example"), Some(3));
    assert_eq!(host_row_index(&by_folder, "root@gamma.example"), None);

    let no_matches = rows_for(&lists, &Default::default(), false, "missing-host");
    assert_eq!(
        no_matches,
        vec![
            SessionRow::Root { collapsed: false, count: 0 },
            SessionRow::Empty { searching: true },
        ]
    );

    let empty = crate::gpui_shell::ssh_hosts::SshHostLists::default();
    assert_eq!(
        rows_for(&empty, &Default::default(), false, ""),
        vec![
            SessionRow::Root { collapsed: false, count: 0 },
            SessionRow::Empty { searching: false },
        ]
    );
}

#[test]
fn width_clamps_to_the_viewport_without_changing_the_preferred_width() {
    use crate::gpui_shell::workspace::sidebar_resize::sidebar_width_for_viewport;
    let close = |actual: f32, expected: f32| (actual - expected).abs() < 0.01;
    assert!(close(sidebar_width_for_viewport(240.0, 1280.0), 240.0));
    assert!(close(sidebar_width_for_viewport(420.0, 800.0), 240.0));
    assert!(close(sidebar_width_for_viewport(240.0, 640.0), 192.0));
    assert_eq!(sidebar_width_for_viewport(240.0, 440.0), 0.0);
    assert!(close(sidebar_width_for_viewport(160.0, 1280.0), 170.0));
}

fn open_session_manager_workspace(
    cx: &mut TestAppContext,
) -> (Entity<NebulaWorkspace>, VisualTestContext) {
    cx.update(|cx| {
        crate::gpui_shell::init(cx, Default::default());
        windowing::initialize(cx, crate::runtime_api::RuntimeHub::new());
        cx.set_reduce_motion(true);
    });
    let mut workspace = None;
    let (_, window) = cx.add_window_view(|window, cx| {
        let entity = cx.new(|cx| {
            NebulaWorkspace::new(
                window,
                None,
                None,
                1,
                crate::runtime_api::RuntimeHub::new(),
                windowing::WorkspaceStartup::Empty,
                windowing::WindowRole::Regular,
                cx,
            )
        });
        workspace = Some(entity.clone());
        Root::new(entity, window, cx)
    });
    let mut window = window.clone();
    window.update(|window, _| window.activate_window());
    window.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    let workspace = workspace.unwrap();
    workspace.update(&mut window, |workspace, cx| {
        workspace.sidebar_width = DEFAULT_WIDTH;
        cx.notify();
    });
    (workspace, window)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    cx.run_until_parked();
}

fn selector_bounds(
    window: &mut VisualTestContext,
    selector: &str,
) -> Option<gpui::Bounds<gpui::Pixels>> {
    window.update(|window, _| window.debug_bounds_for_selector(selector))
}

#[gpui::test]
fn session_manager_selects_connects_filters_collapses_and_resizes(cx: &mut TestAppContext) {
    let (workspace, mut window) = open_session_manager_workspace(cx);
    workspace.update(&mut window, |workspace, cx| {
        let lists = fixture_lists();
        workspace.session_manager.replace_lists(lists, "");
        workspace.session_manager.connect_log = Some(Vec::new());
        cx.notify();
    });
    draw(&mut window);

    let panel =
        window.debug_bounds("session-manager-panel").expect("session manager visible by default");
    assert_eq!(panel.size.width, px(DEFAULT_WIDTH));
    assert!(window.debug_bounds("session-manager-search").is_some());
    assert!(window.debug_bounds("session-manager-root-0").is_some());

    let beta_selector = host_selector("root@beta.example");
    let beta = selector_bounds(&mut window, &beta_selector).unwrap();
    window.simulate_click(beta.center(), Modifiers::default());
    draw(&mut window);
    workspace.read_with(&window, |workspace, _| {
        assert_eq!(workspace.session_manager.selected.as_deref(), Some("root@beta.example"));
    });

    window.simulate_event(gpui::MouseDownEvent {
        position: beta.center(),
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 2,
        first_mouse: false,
    });
    window.simulate_event(gpui::MouseUpEvent {
        position: beta.center(),
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 2,
    });
    draw(&mut window);
    workspace.read_with(&window, |workspace, _| {
        assert_eq!(
            workspace.session_manager.connect_log.as_deref(),
            Some(&["root@beta.example".to_owned()][..])
        );
    });

    let alpha_selector = host_selector("root@alpha.example");
    let alpha = selector_bounds(&mut window, &alpha_selector).unwrap();
    window.simulate_click(alpha.center(), Modifiers::default());
    draw(&mut window);
    window.simulate_keystrokes("enter");
    draw(&mut window);
    workspace.read_with(&window, |workspace, _| {
        assert_eq!(
            workspace.session_manager.connect_log.as_deref(),
            Some(&["root@beta.example".to_owned(), "root@alpha.example".to_owned()][..])
        );
    });

    window.simulate_keystrokes("up");
    draw(&mut window);
    workspace.read_with(&window, |workspace, _| {
        assert_eq!(workspace.session_manager.selected.as_deref(), Some("root@gamma.example"));
    });
    window.simulate_keystrokes("home");
    draw(&mut window);
    workspace.read_with(&window, |workspace, _| {
        assert_eq!(workspace.session_manager.selected.as_deref(), Some("root@beta.example"));
    });
    window.simulate_keystrokes("end");
    draw(&mut window);
    workspace.read_with(&window, |workspace, _| {
        assert_eq!(workspace.session_manager.selected.as_deref(), Some("root@alpha.example"));
    });

    let personal = window.debug_bounds("session-manager-folder-1").unwrap();
    window.simulate_click(personal.center(), Modifiers::default());
    draw(&mut window);
    assert!(selector_bounds(&mut window, &beta_selector).is_none());
    window.simulate_click(personal.center(), Modifiers::default());
    draw(&mut window);
    assert!(selector_bounds(&mut window, &beta_selector).is_some());

    let search = window.debug_bounds("session-manager-search").unwrap();
    window.simulate_click(search.center(), Modifiers::default());
    draw(&mut window);
    window.simulate_input("gamma");
    draw(&mut window);
    let gamma_selector = host_selector("root@gamma.example");
    assert!(selector_bounds(&mut window, &gamma_selector).is_some());
    assert_eq!(
        workspace.read_with(&window, |workspace, _| host_row_index(
            &workspace.session_manager.rows,
            "root@beta.example"
        )),
        None
    );
    window.simulate_input(" missing");
    draw(&mut window);
    assert!(window.debug_bounds("session-manager-empty").is_some());

    window.update(|window, cx| {
        workspace.update(cx, |workspace, cx| {
            workspace
                .session_manager
                .search
                .update(cx, |input, cx| input.set_value("", window, cx));
            cx.notify();
        });
    });
    draw(&mut window);

    let resize = window.debug_bounds("sidebar-resize-handle").unwrap().center();
    let target = point(resize.x + px(60.0), resize.y);
    window.simulate_mouse_down(resize, MouseButton::Left, Modifiers::default());
    window.simulate_mouse_move(target, Some(MouseButton::Left), Modifiers::default());
    draw(&mut window);
    let widened = window.debug_bounds("session-manager-panel").unwrap();
    assert_eq!(widened.size.width, px(DEFAULT_WIDTH + 60.0));
    window.simulate_mouse_up(target, MouseButton::Left, Modifiers::default());
    draw(&mut window);
    assert!(workspace.read_with(&window, |workspace, _| workspace.sidebar_resizing.is_none()));

    let collapse = window.debug_bounds("toggle-session-manager").expect("title row toggle");
    window.simulate_click(collapse.center(), Modifiers::default());
    draw(&mut window);
    assert!(window.debug_bounds("session-manager-panel").is_none());
    assert!(workspace.read_with(&window, |workspace, _| workspace.sidebar_collapsed));
    let expand = window
        .debug_bounds("collapsed-rail-toggle")
        .expect("collapsed rail toggle at the far left");
    window.simulate_click(expand.center(), Modifiers::default());
    draw(&mut window);
    assert!(window.debug_bounds("session-manager-panel").is_some());
}

#[gpui::test]
fn rail_toggle_and_settings_buttons_live_in_their_agreed_slots(cx: &mut TestAppContext) {
    let (workspace, mut window) = open_session_manager_workspace(cx);
    draw(&mut window);
    // Expanded: the rail toggle sits in the session manager title row, left of
    // the panel's right edge; the settings gear sits right of the right-sidebar
    // toggle.
    let title = window.debug_bounds("session-manager-header").expect("session manager title");
    let collapse = window.debug_bounds("toggle-session-manager").expect("rail toggle");
    let gear = window.debug_bounds("open-settings").expect("settings button");
    let right_sidebar = window.debug_bounds("toggle-right-sidebar").expect("right sidebar");
    assert!(collapse.left() >= title.left() && collapse.right() <= title.right());
    assert!(
        right_sidebar.right() <= gear.left(),
        "settings button must sit right of the right-sidebar toggle"
    );
    assert!(window.debug_bounds("session-manager-close").is_none(), "close button was removed");

    // Collapsed: the expand button sits at the far left of the title bar
    // content area, after any native window-control inset (macOS traffic lights).
    workspace.update(&mut window, |workspace, cx| workspace.toggle_sidebar(cx));
    draw(&mut window);
    let titlebar = window.debug_bounds("workspace-titlebar").expect("title bar");
    let native_left = window.update(|window, _| {
        crate::platform::window_chrome::layout(window).map_or(0.0, |layout| layout.left_inset)
    });
    let expand = window.debug_bounds("collapsed-rail-toggle").expect("collapsed rail toggle");
    assert_eq!(expand.left(), titlebar.left() + px(native_left));
    assert!(window.debug_bounds("session-manager-header").is_none());
    assert!(window.debug_bounds("open-settings").is_some(), "settings stays reachable");
}

#[gpui::test]
fn session_manager_title_shares_the_tab_row_in_the_title_bar(cx: &mut TestAppContext) {
    let (_workspace, mut window) = open_session_manager_workspace(cx);
    draw(&mut window);
    // The session manager title lives in the title bar's left rail reservation,
    // not inside the panel: same left/width as the rail slot and on the title
    // bar row.
    let title = window.debug_bounds("session-manager-header").expect("session manager title");
    let row = window.debug_bounds("session-manager-title-row").expect("session manager title row");
    let slot = window.debug_bounds("session-manager-slot").expect("session manager slot");
    let titlebar = window.debug_bounds("workspace-titlebar").expect("title bar");
    let native_left = window.update(|window, _| {
        crate::platform::window_chrome::layout(window).map_or(0.0, |layout| layout.left_inset)
    });
    assert_eq!(title.left(), slot.left() + px(native_left));
    assert_eq!(title.size.width, slot.size.width);
    assert_eq!(row.bottom(), titlebar.bottom(), "title row sits on the title bar");
    assert!(
        title.top() >= titlebar.top() && title.bottom() <= titlebar.bottom(),
        "session manager title must stay within the title bar"
    );
}
