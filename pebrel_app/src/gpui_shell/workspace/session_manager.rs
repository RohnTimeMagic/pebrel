//! Left-hand SSH session manager tree for the workspace.
//!
//! The manager renders a cached snapshot of the SSH host library. Disk reads
//! happen when the panel is opened or when SSH settings change; rendering only
//! walks the prepared rows and never touches settings or profile files.

use super::*;
use crate::i18n::{Message, UiLanguage};
use crate::ssh_profiles::{SshFolder, SshProfiles};
use gpui::{ClickEvent, FocusHandle};
use gpui_component::scroll::Scrollbar;

pub(super) const DEFAULT_WIDTH: f32 = pebrel_settings::DEFAULT_SIDEBAR_WIDTH;
/// 左轨折叠后标题栏最左端展开按钮槽的总宽（8px 左内边距 + 32px 按钮）。
pub(super) const COLLAPSED_TOGGLE_W: f32 = 40.0;
const MIN_VISIBLE_VIEWPORT: f32 = 640.0;
const SEARCH_HEIGHT: f32 = 32.0;
const ROW_HEIGHT: f32 = 32.0;
const EMPTY_HEIGHT: f32 = 96.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SessionRow {
    Root { collapsed: bool, count: usize },
    Folder { id: String, depth: usize, name: String, path: String, count: usize, collapsed: bool },
    Host { host: String, depth: usize },
    Empty { searching: bool },
}

pub(super) struct SessionManagerState {
    pub focus: FocusHandle,
    pub search: Entity<InputState>,
    pub scroll: gpui::ListState,
    pub lists: crate::gpui_shell::ssh_hosts::SshHostLists,
    merged: Vec<String>,
    labels: HashMap<String, String>,
    icons: HashMap<String, String>,
    pub collapsed_folders: std::collections::BTreeSet<String>,
    pub root_collapsed: bool,
    pub selected: Option<String>,
    pub rows: Vec<SessionRow>,
    #[cfg(all(test, feature = "gpui-test-support"))]
    pub connect_log: Option<Vec<String>>,
}

impl SessionManagerState {
    pub(super) fn new(
        window: &mut Window,
        language: UiLanguage,
        cx: &mut Context<NebulaWorkspace>,
    ) -> Self {
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(language.text(Message::HostsSessionManagerSearch))
        });
        let lists = crate::gpui_shell::ssh_hosts::SshHostLists::load();
        let merged = lists.merged();
        let labels = lists.profiles.labels();
        let icons = lists.profiles.icons();
        let mut state = Self {
            focus: cx.focus_handle(),
            search,
            scroll: gpui::ListState::new(0, gpui::ListAlignment::Top, px(240.0)),
            lists,
            merged,
            labels,
            icons,
            collapsed_folders: Default::default(),
            root_collapsed: false,
            selected: None,
            rows: Vec::new(),
            #[cfg(all(test, feature = "gpui-test-support"))]
            connect_log: None,
        };
        state.rebuild_rows("");
        state
    }

    pub(super) fn replace_lists(
        &mut self,
        lists: crate::gpui_shell::ssh_hosts::SshHostLists,
        query: &str,
    ) {
        self.merged = lists.merged();
        self.labels = lists.profiles.labels();
        self.icons = lists.profiles.icons();
        self.lists = lists;
        if let Some(selected) = &self.selected
            && !self.merged.iter().any(|host| host == selected)
        {
            self.selected = None;
        }
        self.rebuild_rows(query);
    }

    pub(super) fn rebuild_rows(&mut self, query: &str) {
        let rows = build_session_rows(
            &self.lists,
            &self.merged,
            &self.collapsed_folders,
            self.root_collapsed,
            query,
        );
        if self.rows.len() != rows.len() {
            self.scroll.reset(rows.len());
        }
        self.rows = rows;
    }

    fn selected_row_index(&self) -> Option<usize> {
        let selected = self.selected.as_deref()?;
        self.rows
            .iter()
            .position(|row| matches!(row, SessionRow::Host { host, .. } if host == selected))
    }

    fn host_label(&self, host: &str) -> String {
        self.labels
            .get(host)
            .cloned()
            .unwrap_or_else(|| self.lists.profiles.connection_destination(host).to_owned())
    }
}

fn build_session_rows(
    lists: &crate::gpui_shell::ssh_hosts::SshHostLists,
    merged: &[String],
    collapsed_folders: &std::collections::BTreeSet<String>,
    root_collapsed: bool,
    query: &str,
) -> Vec<SessionRow> {
    let profiles = &lists.profiles;
    let query = query.trim();
    let search_active = !query.is_empty();
    let hosts = if search_active {
        profiles.filter_hosts(merged.to_vec(), query, false, None)
    } else {
        merged.to_vec()
    };
    let show_empty_folders = !search_active;
    let mut visible_folders = std::collections::HashSet::new();
    let mut counts = HashMap::<String, usize>::new();
    let mut by_folder = HashMap::<Option<String>, Vec<String>>::new();
    for host in &hosts {
        let folder_id = profiles.host_folder_id(host).map(str::to_owned);
        by_folder.entry(folder_id.clone()).or_default().push(host.clone());
        let mut current = folder_id.as_deref();
        while let Some(id) = current {
            visible_folders.insert(id.to_owned());
            *counts.entry(id.to_owned()).or_default() += 1;
            current = profiles.folder(id).and_then(|folder| folder.parent.as_deref());
        }
    }
    if show_empty_folders {
        visible_folders.extend(profiles.folders().iter().map(|folder| folder.id.clone()));
    }
    let collapsed_root = root_collapsed && !search_active;
    let mut rows = vec![SessionRow::Root { collapsed: collapsed_root, count: hosts.len() }];
    if collapsed_root {
        return rows;
    }
    for folder in profiles.folders_under(None) {
        push_folder_rows(
            profiles,
            &mut rows,
            &visible_folders,
            &counts,
            collapsed_folders,
            &by_folder,
            folder,
            0,
            search_active,
        );
    }
    if let Some(root_hosts) = by_folder.get(&None) {
        for host in root_hosts {
            rows.push(SessionRow::Host { host: host.clone(), depth: 0 });
        }
    }
    if rows.len() == 1 {
        rows.push(SessionRow::Empty { searching: search_active });
    }
    rows
}

fn push_folder_rows(
    profiles: &SshProfiles,
    rows: &mut Vec<SessionRow>,
    visible: &std::collections::HashSet<String>,
    counts: &HashMap<String, usize>,
    collapsed: &std::collections::BTreeSet<String>,
    by_folder: &HashMap<Option<String>, Vec<String>>,
    folder: &SshFolder,
    depth: usize,
    search_active: bool,
) {
    if !visible.contains(&folder.id) {
        return;
    }
    let is_collapsed = collapsed.contains(&folder.id) && !search_active;
    let path = profiles.folder_display_path(&folder.id).unwrap_or_else(|| folder.name.clone());
    rows.push(SessionRow::Folder {
        id: folder.id.clone(),
        depth,
        name: folder.name.clone(),
        path,
        count: counts.get(&folder.id).copied().unwrap_or(0),
        collapsed: is_collapsed,
    });
    if is_collapsed {
        return;
    }
    for child in profiles.folders_under(Some(&folder.id)) {
        push_folder_rows(
            profiles,
            rows,
            visible,
            counts,
            collapsed,
            by_folder,
            child,
            depth + 1,
            search_active,
        );
    }
    if let Some(hosts) = by_folder.get(&Some(folder.id.clone())) {
        for host in hosts {
            rows.push(SessionRow::Host { host: host.clone(), depth: depth + 1 });
        }
    }
}

impl NebulaWorkspace {
    pub(super) fn effective_session_manager_width(&self, window: &Window) -> f32 {
        self.effective_sidebar_width(window)
    }

    pub(super) fn visible_session_manager_width(&self, window: &Window, cx: &App) -> f32 {
        if self.sidebar_visible(window, cx) { self.effective_sidebar_width(window) } else { 0.0 }
    }

    /// The left rail is visible unless collapsed, settings open, reader focus active,
    /// or the viewport is too narrow to preserve terminal space.
    pub(super) fn sidebar_visible(&self, window: &Window, cx: &App) -> bool {
        !self.sidebar_collapsed
            && !self.settings_open
            && !self.reader_focus_active(cx)
            && f32::from(window.viewport_size().width) >= MIN_VISIBLE_VIEWPORT
    }

    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        self.sidebar_resizing = None;
        self.sidebar_fold_armed = !tab_reveal_instant(cx);
        if !self.sidebar_collapsed {
            self.refresh_session_manager(cx);
        }
        cx.notify();
    }

    pub(super) fn refresh_session_manager(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_collapsed {
            return;
        }
        let query = self.session_manager.search.read(cx).value().to_string();
        let lists = crate::gpui_shell::ssh_hosts::SshHostLists::load();
        self.session_manager.replace_lists(lists, &query);
        cx.notify();
    }

    pub(super) fn on_session_manager_search_event(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let query = input.read(cx).value().to_string();
                self.session_manager.rebuild_rows(&query);
                self.session_manager
                    .scroll
                    .scroll_to(gpui::ListOffset { item_ix: 0, offset_in_item: px(0.0) });
                cx.notify();
            },
            InputEvent::PressEnter { .. } => {
                self.session_manager_connect_selected(window, cx);
            },
            _ => {},
        }
    }

    /// 折叠/展开左轨的按钮。图标与右侧栏按钮同款：展开时左轨填充，折叠时
    /// 为轮廓。展开状态放在会话管理器标题行，折叠状态放在标题栏最左端。
    pub(super) fn render_session_manager_toggle(
        &self,
        window: &Window,
        disabled: bool,
        button_px: f32,
        icon_px: f32,
        cx: &mut Context<Self>,
    ) -> Button {
        let language = crate::gpui_shell::config::ui_language(cx);
        let label = language.text(Message::ChromeToggleSidebar);
        let open = self.sidebar_visible(window, cx);
        let icon = if open {
            Icon::new(Icon::empty())
                .path(crate::gpui_shell::assets::nav::SIDEBAR_EXPANDED)
                .size(px(icon_px))
        } else {
            Icon::new(IconName::PanelLeft).size(px(icon_px))
        };
        Button::new("toggle-session-manager")
            .debug_selector(|| "toggle-session-manager".into())
            .icon(icon)
            .ghost()
            .size(px(button_px))
            .disabled(disabled)
            .when(!disabled, |button| button.cursor_pointer())
            .aria_label(label)
            .tooltip(label)
            .on_click(cx.listener(|this, _, window, cx| {
                if this.reader_focus_active(cx) {
                    this.clear_reader_focus(cx);
                } else {
                    this.toggle_sidebar(cx);
                }
                let _ = window;
            }))
    }

    pub(super) fn sidebar_fold_widths(&self, window: &Window, cx: &App) -> Option<(f32, f32)> {
        if cx.reduce_motion() || tab_reveal_instant(cx) || !self.sidebar_fold_armed {
            return None;
        }
        let width =
            self.sidebar_closing_width.unwrap_or_else(|| self.effective_sidebar_width(window));
        Some(if self.sidebar_collapsed { (width, 0.0) } else { (0.0, width) })
    }

    pub(super) fn animate_sidebar_width(
        &self,
        element: gpui::Div,
        id: &'static str,
        (from, to): (f32, f32),
        apply_width: impl Fn(gpui::Div, f32) -> gpui::Div + 'static,
    ) -> gpui::AnyElement {
        element
            .with_animation(
                (id, self.sidebar_collapsed as usize),
                Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
                move |element, t| apply_width(element, from + (to - from) * t),
            )
            .into_any_element()
    }

    pub(super) fn render_session_manager_slot(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let width = self.visible_session_manager_width(window, cx);
        if width <= 0.0 {
            return div().into_any_element();
        }
        div()
            .debug_selector(|| "session-manager-slot".into())
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .relative()
            .child(self.render_session_manager(window, cx))
            .into_any_element()
    }

    fn render_session_manager(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let search = self.render_session_manager_search(window, cx);
        let body = self.render_session_manager_body(cx);
        v_flex()
            .id("session-manager-panel")
            .debug_selector(|| "session-manager-panel".into())
            .track_focus(&self.session_manager.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_session_manager_key_down(event, window, cx);
            }))
            .size_full()
            .relative()
            .bg(crate::gpui_shell::theme::tab_bar_background(cx))
            .child(search)
            .child(body)
            .into_any_element()
    }

    /// 左轨折叠时标题栏最左端的展开按钮（32px，8px 左内边距）。
    pub(super) fn render_collapsed_rail_toggle(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let toggle = self.render_session_manager_toggle(window, false, 32.0, 18.0, cx);
        title_bar_panel_controls()
            .debug_selector(|| "collapsed-rail-toggle".into())
            .flex_shrink_0()
            .w(px(COLLAPSED_TOGGLE_W))
            .pl(px(8.0))
            .child(toggle)
            .into_any_element()
    }

    /// 左轨折叠时是否在标题栏最左端显示展开按钮。设置页、阅读专注或视口过窄
    /// 时左轨本就不可用，此时不显示该按钮。
    pub(super) fn rail_collapsed_toggle_visible(&self, window: &Window, cx: &App) -> bool {
        self.sidebar_collapsed
            && !self.settings_open
            && !self.reader_focus_active(cx)
            && f32::from(window.viewport_size().width) >= MIN_VISIBLE_VIEWPORT
    }

    /// 「会话管理器」标题与顶部标签栏同一行、同一高度带：放在标题栏的左轨
    /// 预留区，而不是左侧面板内部。标题栏子元素必须包在 `title_bar_panel_controls`
    /// 里，否则点击会冒泡成窗口拖动起手。
    pub(super) fn render_session_manager_title_bar(
        &self,
        row_height: gpui::Length,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let title = language.text(Message::HostsSessionManager);
        let refresh_label = language.text(Message::HostsReload);
        let toggle = self.render_session_manager_toggle(window, false, 28.0, 16.0, cx);
        h_flex()
            .debug_selector(|| "session-manager-header".into())
            .h_full()
            .w(px(width))
            .flex_shrink_0()
            .items_end()
            .child(
                title_bar_panel_controls()
                    .debug_selector(|| "session-manager-title-row".into())
                    .w_full()
                    .h(row_height)
                    .pl(px(12.0))
                    .pr(px(6.0))
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(px(18.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        Button::new("session-manager-refresh")
                            .debug_selector(|| "session-manager-refresh".into())
                            .icon(
                                Icon::new(Icon::empty())
                                    .path(crate::gpui_shell::assets::nav::REFRESH)
                                    .size(px(14.0)),
                            )
                            .ghost()
                            .small()
                            .size(px(28.0))
                            .tooltip(refresh_label)
                            .on_click(
                                cx.listener(|this, _, _, cx| this.refresh_session_manager(cx)),
                            ),
                    )
                    .child(title_bar_panel_controls().h_auto().child(toggle)),
            )
            .into_any_element()
    }

    fn render_session_manager_search(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let focused = self.session_manager.search.read(cx).focus_handle(cx).is_focused(window);
        let wrapper = div()
            .id("session-manager-search")
            .debug_selector(|| "session-manager-search".into())
            .w_full()
            .flex_shrink_0()
            .px(px(8.0))
            .pt(px(8.0))
            .pb(px(8.0));
        if focused {
            return wrapper
                .child(
                    gpui::Styled::h(
                        Input::new(&self.session_manager.search).small(),
                        px(SEARCH_HEIGHT),
                    )
                    .w_full()
                    .prefix(Icon::new(IconName::Search).size(px(14.0))),
                )
                .into_any_element();
        }
        let query = self.session_manager.search.read(cx).value().to_string();
        let language = crate::gpui_shell::config::ui_language(cx);
        let placeholder = language.text(Message::HostsSessionManagerSearch);
        let has_query = !query.is_empty();
        let text: SharedString = if has_query { query.into() } else { placeholder.into() };
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let foreground = theme.foreground;
        wrapper
            .child(
                h_flex()
                    .id("session-manager-search-display")
                    .debug_selector(|| "session-manager-search-display".into())
                    .h(px(SEARCH_HEIGHT))
                    .w_full()
                    .items_center()
                    .gap(px(4.0))
                    .px(px(6.0))
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(theme.input)
                    .bg(theme.input_background())
                    .cursor_text()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.focus_session_manager_search(window, cx);
                        }),
                    )
                    .child(Icon::new(IconName::Search).size(px(14.0)).text_color(muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(px(18.0))
                            .text_color(if has_query { foreground } else { muted })
                            .child(text),
                    ),
            )
            .into_any_element()
    }

    fn focus_session_manager_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.session_manager.search.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    fn render_session_manager_body(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let scroll = self.session_manager.scroll.clone();
        let owner = cx.entity().downgrade();
        v_flex()
            .debug_selector(|| "session-manager-body".into())
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .overflow_hidden()
            .child(
                gpui::list(scroll.clone(), move |index, _window, cx| {
                    owner
                        .update(cx, |this, cx| this.render_session_manager_row(index, cx))
                        .unwrap_or_else(|_| div().into_any_element())
                })
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right(px(0.0))
                    .bottom_0()
                    .w(px(10.0))
                    .child(Scrollbar::vertical(&scroll)),
            )
            .into_any_element()
    }

    fn render_session_manager_row(&self, index: usize, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Some(row) = self.session_manager.rows.get(index).cloned() else {
            return div().into_any_element();
        };
        match row {
            SessionRow::Root { collapsed, count } => {
                self.render_session_root_row(index, collapsed, count, cx)
            },
            SessionRow::Folder { id, depth, name, path, count, collapsed } => {
                self.render_session_folder_row(index, id, depth, name, path, count, collapsed, cx)
            },
            SessionRow::Host { host, depth } => self.render_session_host_row(host, depth, cx),
            SessionRow::Empty { searching } => self.render_session_empty_row(searching, cx),
        }
    }

    fn render_session_root_row(
        &self,
        ix: usize,
        collapsed: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let hover = theme.list_hover;
        let label = language.text(Message::HostsSessionManagerAll);
        h_flex()
            .id(SharedString::from(format!("session-manager-root-{ix}")))
            .debug_selector(move || format!("session-manager-root-{ix}"))
            .w_full()
            .h(px(ROW_HEIGHT))
            .flex_shrink_0()
            .items_center()
            .gap(px(6.0))
            .pl(px(8.0))
            .pr(px(8.0))
            .cursor_pointer()
            .hover(|row| row.bg(hover))
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.toggle_session_manager_root(window, cx);
            }))
            .child(
                Icon::new(if collapsed { IconName::ChevronRight } else { IconName::ChevronDown })
                    .size(px(12.0))
                    .text_color(muted)
                    .flex_shrink_0(),
            )
            .child(
                Icon::new(if collapsed { IconName::FolderClosed } else { IconName::FolderOpen })
                    .size(px(16.0))
                    .text_color(muted)
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(label),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(11.0))
                    .text_color(muted)
                    .child(count.to_string()),
            )
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_session_folder_row(
        &self,
        ix: usize,
        id: String,
        depth: usize,
        name: String,
        path: String,
        count: usize,
        collapsed: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let hover = theme.list_hover;
        let toggle_id = id;
        h_flex()
            .id(SharedString::from(format!("session-manager-folder-{ix}")))
            .debug_selector(move || format!("session-manager-folder-{ix}"))
            .w_full()
            .h(px(ROW_HEIGHT))
            .flex_shrink_0()
            .items_center()
            .gap(px(6.0))
            .pl(px(10.0 + depth as f32 * 16.0))
            .pr(px(8.0))
            .cursor_pointer()
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(path.clone()).build(window, cx)
            })
            .hover(|row| row.bg(hover))
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.toggle_session_manager_folder(&toggle_id, window, cx);
            }))
            .child(
                Icon::new(if collapsed { IconName::ChevronRight } else { IconName::ChevronDown })
                    .size(px(12.0))
                    .text_color(muted)
                    .flex_shrink_0(),
            )
            .child(
                Icon::new(if collapsed { IconName::FolderClosed } else { IconName::FolderOpen })
                    .size(px(16.0))
                    .text_color(muted)
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(name),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(11.0))
                    .text_color(muted)
                    .child(count.to_string()),
            )
            .into_any_element()
    }

    fn render_session_host_row(
        &self,
        host: String,
        depth: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let hover = theme.list_hover;
        let selected = self.session_manager.selected.as_deref() == Some(host.as_str());
        let selected_bg = theme.tab_active;
        let selected_ring = theme.ring.opacity(0.16);
        let label = self.session_manager.host_label(&host);
        let pinned = self.session_manager.lists.is_pinned(&host);
        let os_icon = crate::display::ui::os_icons::resolve(
            self.session_manager.icons.get(&host).map(String::as_str),
        );
        let hint = language.text(Message::HostsSessionManagerConnectHint).to_owned();
        let tooltip = if label != host { format!("{host}\n{hint}") } else { hint };
        let click_host = host.clone();
        let selector_host = host.clone();
        let row = h_flex()
            .id(SharedString::from(format!("session-manager-host-{selector_host}")))
            .debug_selector(move || format!("session-manager-host-{selector_host}"))
            .w_full()
            .h(px(ROW_HEIGHT))
            .flex_shrink_0()
            .items_center()
            .gap(px(8.0))
            .pl(px(10.0 + depth as f32 * 16.0))
            .pr(px(8.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .cursor_pointer()
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(tooltip.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.session_manager_click_host(
                    click_host.clone(),
                    event.click_count(),
                    window,
                    cx,
                );
            }))
            .child(crate::gpui_shell::widgets::host_icon(os_icon, 18.0, muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .child(label),
            )
            .when(pinned, |row| {
                row.child(
                    Icon::default()
                        .path(crate::gpui_shell::assets::nav::PIN)
                        .size(px(12.0))
                        .text_color(theme.link)
                        .flex_shrink_0(),
                )
            });
        row.when(selected, |row| {
            crate::gpui_shell::theme::selected_glass(
                row.bg(selected_bg).border_color(selected_ring),
                cx,
            )
        })
        .when(!selected, |row| row.hover(|row| row.bg(hover)))
        .into_any_element()
    }

    fn render_session_empty_row(
        &self,
        searching: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let message = if searching {
            Message::HostsSessionManagerNoMatches
        } else {
            Message::HostsSessionManagerEmpty
        };
        div()
            .debug_selector(|| "session-manager-empty".into())
            .w_full()
            .h(px(EMPTY_HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .px(px(16.0))
            .text_size(px(12.5))
            .text_color(cx.theme().muted_foreground)
            .child(language.text(message))
            .into_any_element()
    }

    fn toggle_session_manager_root(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.session_manager.root_collapsed = !self.session_manager.root_collapsed;
        let query = self.session_manager.search.read(cx).value().to_string();
        self.session_manager.rebuild_rows(&query);
        self.session_manager.focus.focus(window, cx);
        cx.notify();
    }

    fn toggle_session_manager_folder(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.session_manager.collapsed_folders.remove(id) {
            self.session_manager.collapsed_folders.insert(id.to_owned());
        }
        let query = self.session_manager.search.read(cx).value().to_string();
        self.session_manager.rebuild_rows(&query);
        self.session_manager.focus.focus(window, cx);
        cx.notify();
    }

    fn session_manager_click_host(
        &mut self,
        host: String,
        click_count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.session_manager.selected = Some(host.clone());
        self.session_manager.focus.focus(window, cx);
        if click_count >= 2 {
            self.activate_session_host(host, window, cx);
        } else {
            cx.notify();
        }
    }

    fn activate_session_host(&mut self, host: String, window: &mut Window, cx: &mut Context<Self>) {
        self.session_manager.selected = Some(host.clone());
        #[cfg(all(test, feature = "gpui-test-support"))]
        {
            if let Some(log) = self.session_manager.connect_log.as_mut() {
                log.push(host);
                cx.notify();
                return;
            }
        }
        self.add_ssh_terminal(host, window, cx);
        self.refresh_session_manager(cx);
    }

    fn session_manager_connect_selected(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(row_index) = self.session_manager.selected_row_index() else {
            return false;
        };
        let Some(SessionRow::Host { host, .. }) = self.session_manager.rows.get(row_index).cloned()
        else {
            return false;
        };
        self.activate_session_host(host, window, cx);
        true
    }

    fn move_session_selection(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let host_rows: Vec<usize> = self
            .session_manager
            .rows
            .iter()
            .enumerate()
            .filter_map(|(ix, row)| matches!(row, SessionRow::Host { .. }).then_some(ix))
            .collect();
        if host_rows.is_empty() {
            return false;
        }
        let current = self.session_manager.selected.as_ref().and_then(|selected| {
            host_rows.iter().position(|&ix| {
                matches!(
                    &self.session_manager.rows[ix],
                    SessionRow::Host { host, .. } if host == selected
                )
            })
        });
        let next = match current {
            Some(position) if delta < 0 => position.saturating_sub(delta.unsigned_abs()),
            Some(position) => (position + delta.unsigned_abs()).min(host_rows.len() - 1),
            None if delta < 0 => host_rows.len() - 1,
            None => 0,
        };
        let row_index = host_rows[next];
        if let Some(SessionRow::Host { host, .. }) = self.session_manager.rows.get(row_index) {
            self.session_manager.selected = Some(host.clone());
        }
        self.session_manager.scroll.scroll_to_reveal_item(row_index);
        cx.notify();
        true
    }

    fn select_session_host_edge(&mut self, first: bool, cx: &mut Context<Self>) -> bool {
        let host_rows: Vec<usize> = self
            .session_manager
            .rows
            .iter()
            .enumerate()
            .filter_map(|(ix, row)| matches!(row, SessionRow::Host { .. }).then_some(ix))
            .collect();
        let row_index = if first { host_rows.first().copied() } else { host_rows.last().copied() };
        let Some(row_index) = row_index else {
            return false;
        };
        if let Some(SessionRow::Host { host, .. }) = self.session_manager.rows.get(row_index) {
            self.session_manager.selected = Some(host.clone());
        }
        self.session_manager.scroll.scroll_to_reveal_item(row_index);
        cx.notify();
        true
    }

    fn handle_session_manager_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let handled = match event.keystroke.key.as_str() {
            "enter" => self.session_manager_connect_selected(window, cx),
            "down" => self.move_session_selection(1, cx),
            "up" => self.move_session_selection(-1, cx),
            "home" => self.select_session_host_edge(true, cx),
            "end" => self.select_session_host_edge(false, cx),
            _ => false,
        };
        if handled {
            cx.stop_propagation();
        }
    }
}

#[cfg(all(test, feature = "gpui-test-support"))]
#[path = "session_manager_tests.rs"]
mod tests;
