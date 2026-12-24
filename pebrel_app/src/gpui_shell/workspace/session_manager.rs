//! Left-hand SSH session manager tree for the workspace.
//!
//! The manager renders a cached snapshot of the SSH host library. Disk reads
//! happen when the panel is opened or when SSH settings change; rendering only
//! walks the prepared rows and never touches settings or profile files.

use super::*;
use crate::gpui_shell::widgets::toolbar_button;
use crate::i18n::{Message, UiLanguage};
use crate::ssh_profiles::{SshFolder, SshProfiles};
use gpui::{ClickEvent, FocusHandle};
use gpui_component::scroll::Scrollbar;

pub(super) const DEFAULT_WIDTH: f32 = 240.0;
const MIN_WIDTH: f32 = 176.0;
const MAX_WIDTH: f32 = 420.0;
const MIN_VISIBLE_VIEWPORT: f32 = 640.0;
const HEADER_HEIGHT: f32 = 40.0;
const SEARCH_HEIGHT: f32 = 32.0;
const ROW_HEIGHT: f32 = 32.0;
const EMPTY_HEIGHT: f32 = 96.0;
const RESIZE_HANDLE_WIDTH: f32 = 6.0;

fn maximum_width_for_viewport(viewport: f32) -> f32 {
    ((viewport * 3.0) / 10.0).max(MIN_WIDTH).min(MAX_WIDTH)
}

pub(super) fn width_for_viewport(preferred: f32, viewport: f32) -> f32 {
    if viewport < MIN_VISIBLE_VIEWPORT {
        return 0.0;
    }
    let maximum = maximum_width_for_viewport(viewport);
    preferred.clamp(MIN_WIDTH.min(maximum), maximum)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct SessionManagerResize {
    start_x: f32,
    start_width: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SessionRow {
    Root {
        collapsed: bool,
        count: usize,
    },
    Folder {
        id: String,
        depth: usize,
        name: String,
        path: String,
        count: usize,
        collapsed: bool,
    },
    Host {
        host: String,
        depth: usize,
    },
    Empty {
        searching: bool,
    },
}

pub(super) struct SessionManagerState {
    pub open: bool,
    pub width: f32,
    pub resizing: Option<SessionManagerResize>,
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
            open: true,
            width: DEFAULT_WIDTH,
            resizing: None,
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
        self.rows.iter().position(
            |row| matches!(row, SessionRow::Host { host, .. } if host == selected),
        )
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
    let path = profiles
        .folder_display_path(&folder.id)
        .unwrap_or_else(|| folder.name.clone());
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
        width_for_viewport(
            self.session_manager.width,
            f32::from(window.viewport_size().width),
        )
    }

    pub(super) fn visible_session_manager_width(&self, window: &Window, cx: &App) -> f32 {
        if self.session_manager.open && !self.settings_open && !self.reader_focus_active(cx) {
            self.effective_session_manager_width(window)
        } else {
            0.0
        }
    }

    pub(super) fn toggle_session_manager(&mut self, cx: &mut Context<Self>) {
        self.session_manager.open = !self.session_manager.open;
        self.session_manager.resizing = None;
        if self.session_manager.open {
            let query = self.session_manager.search.read(cx).value().to_string();
            let lists = crate::gpui_shell::ssh_hosts::SshHostLists::load();
            self.session_manager.replace_lists(lists, &query);
        }
        cx.notify();
    }

    pub(super) fn close_session_manager(&mut self, cx: &mut Context<Self>) {
        self.session_manager.open = false;
        self.session_manager.resizing = None;
        cx.notify();
    }

    pub(super) fn refresh_session_manager(&mut self, cx: &mut Context<Self>) {
        if !self.session_manager.open {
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
                self.session_manager.scroll.scroll_to(gpui::ListOffset {
                    item_ix: 0,
                    offset_in_item: px(0.0),
                });
                cx.notify();
            },
            InputEvent::PressEnter { .. } => {
                self.session_manager_connect_selected(window, cx);
            },
            _ => {},
        }
    }

    pub(super) fn render_session_manager_toggle(
        &self,
        disabled: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let language = crate::gpui_shell::config::ui_language(cx);
        let label = language.text(Message::HostsSessionManager);
        let open = self.session_manager.open;
        toolbar_button("toggle-session-manager", IconName::Folder, disabled)
            .debug_selector(|| "toggle-session-manager".into())
            .toggled(open)
            .when(open, |button| crate::gpui_shell::theme::selected_glass(button, cx))
            .aria_label(label)
            .tooltip(label)
            .on_click(cx.listener(|this, _, _, cx| {
                this.toggle_session_manager(cx);
            }))
    }

    pub(super) fn render_session_manager_slot(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        if !self.session_manager.open {
            return div().into_any_element();
        }
        let width = self.effective_session_manager_width(window);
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
        let header = self.render_session_manager_header(cx);
        let search = self.render_session_manager_search(window, cx);
        let body = self.render_session_manager_body(cx);
        let resize_handle = self.render_session_manager_resize_handle(cx);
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
            .child(header)
            .child(search)
            .child(body)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(px(1.0))
                    .bg(crate::gpui_shell::theme::settings_hairline(cx)),
            )
            .child(resize_handle)
            .into_any_element()
    }

    fn render_session_manager_header(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let title = language.text(Message::HostsSessionManager);
        let close_label = language.text(Message::CommonClose);
        let refresh_label = language.text(Message::HostsReload);
        h_flex()
            .debug_selector(|| "session-manager-header".into())
            .h(px(HEADER_HEIGHT))
            .w_full()
            .flex_shrink_0()
            .pl(px(12.0))
            .pr(px(6.0))
            .items_center()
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
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_session_manager(cx))),
            )
            .child(
                Button::new("session-manager-close")
                    .debug_selector(|| "session-manager-close".into())
                    .icon(IconName::Close)
                    .ghost()
                    .small()
                    .size(px(28.0))
                    .tooltip(close_label)
                    .on_click(cx.listener(|this, _, _, cx| this.close_session_manager(cx))),
            )
            .into_any_element()
    }

    fn render_session_manager_search(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let focused = self
            .session_manager
            .search
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        let wrapper = div()
            .id("session-manager-search")
            .debug_selector(|| "session-manager-search".into())
            .w_full()
            .flex_shrink_0()
            .px(px(8.0))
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
                div().absolute().top_0().right(px(0.0)).bottom_0().w(px(10.0)).child(
                    Scrollbar::vertical(&scroll),
                ),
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
                this.session_manager_click_host(click_host.clone(), event.click_count(), window, cx);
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

    fn render_session_empty_row(&self, searching: bool, cx: &mut Context<Self>) -> gpui::AnyElement {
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

    fn render_session_manager_resize_handle(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let resizing = self.session_manager.resizing.is_some();
        let ring = cx.theme().ring;
        div()
            .id("session-manager-resize")
            .debug_selector(|| "session-manager-resize".into())
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(0.0))
            .w(px(RESIZE_HANDLE_WIDTH))
            .occlude()
            .cursor_col_resize()
            .group("session-manager-divider")
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(0.0))
                    .w(px(1.0))
                    .bg(if resizing {
                        ring
                    } else {
                        crate::gpui_shell::theme::settings_hairline(cx)
                    })
                    .group_hover("session-manager-divider", |line| line.bg(ring)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    gpui_component::GlobalState::suppress_text_selection(cx);
                    this.session_manager.resizing = Some(SessionManagerResize {
                        start_x: f32::from(event.position.x),
                        start_width: this.session_manager.width,
                    });
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    pub(super) fn update_session_manager_resize(
        &mut self,
        event: &gpui::MouseMoveEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.session_manager.resizing else { return };
        if !window.is_window_active() {
            self.cancel_session_manager_resize(cx);
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let viewport = f32::from(window.viewport_size().width);
        let raw = drag.start_width + f32::from(event.position.x) - drag.start_x;
        let maximum = maximum_width_for_viewport(viewport);
        self.session_manager.width = raw.clamp(MIN_WIDTH, maximum);
        cx.notify();
    }

    pub(super) fn finish_session_manager_resize(&mut self, cx: &mut Context<Self>) -> bool {
        if self.session_manager.resizing.take().is_none() {
            return false;
        }
        cx.notify();
        true
    }

    pub(super) fn cancel_session_manager_resize(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(drag) = self.session_manager.resizing.take() else { return false };
        self.session_manager.width = drag.start_width;
        cx.notify();
        true
    }

    pub(super) fn render_session_manager_resize_overlay(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        self.session_manager.resizing.map(|_| {
            div()
                .id("session-manager-resize-overlay")
                .absolute()
                .inset_0()
                .occlude()
                .cursor_col_resize()
                .on_mouse_move(cx.listener(|this, event, window, cx| {
                    this.update_session_manager_resize(event, window, cx);
                    cx.stop_propagation();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.finish_session_manager_resize(cx);
                        cx.stop_propagation();
                    }),
                )
                .into_any_element()
        })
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

    fn activate_session_host(
        &mut self,
        host: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
