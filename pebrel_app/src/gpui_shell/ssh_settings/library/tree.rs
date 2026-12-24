//! Multi-level folder rows, dialogs and host movement for the SSH library.

use super::*;
use crate::ssh_profiles::SshFolder;
use gpui_component::dialog::CancelDialog;

pub(super) const FOLDER_ROW_HEIGHT: f32 = 34.0;

#[derive(Clone)]
pub(super) enum LibraryRow {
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
}

impl SettingsPane {
    pub(super) fn library_tree_rows(&self, cx: &gpui::App) -> Vec<LibraryRow> {
        let hosts = self.filtered_library_hosts(cx);
        let profiles = &self.ssh_hosts.profiles;
        let query = self.ssh_library.search.read(cx).value();
        let search_active = !query.trim().is_empty();
        let show_empty = !search_active && self.ssh_library.scope == HostScope::All;
        let mut visible_folders = std::collections::HashSet::new();
        let mut counts = std::collections::HashMap::<String, usize>::new();
        let mut by_folder: std::collections::HashMap<Option<String>, Vec<String>> =
            std::collections::HashMap::new();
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
        if show_empty {
            visible_folders.extend(profiles.folders().iter().map(|folder| folder.id.clone()));
        }
        let mut rows = Vec::new();
        for folder in profiles.folders_under(None) {
            push_folder_rows(
                profiles,
                &mut rows,
                &visible_folders,
                &counts,
                &self.ssh_library.collapsed_folders,
                &by_folder,
                folder,
                0,
                search_active,
            );
        }
        if let Some(root_hosts) = by_folder.get(&None) {
            for host in root_hosts {
                rows.push(LibraryRow::Host { host: host.clone(), depth: 0 });
            }
        }
        rows
    }

    pub(super) fn refresh_library_rows(&mut self, cx: &gpui::App) -> Vec<LibraryRow> {
        let rows = self.library_tree_rows(cx);
        if self.ssh_library.rows.len() != rows.len() {
            self.ssh_library.scroll.reset(rows.len());
        }
        self.ssh_library.rows = rows.clone();
        rows
    }

    pub(super) fn scroll_to_library_host(&mut self, host: &str, cx: &gpui::App) {
        let rows = self.library_tree_rows(cx);
        if let Some(index) = rows.iter().position(|row| {
            matches!(row, LibraryRow::Host { host: row_host, .. } if row_host == host)
        }) {
            self.ssh_library
                .scroll
                .scroll_to(gpui::ListOffset { item_ix: index, offset_in_item: px(0.0) });
        }
    }

    pub(super) fn render_library_row(
        &mut self,
        index: usize,
        labels: &std::collections::HashMap<String, String>,
        icons: &std::collections::HashMap<String, String>,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let Some(row) = self.ssh_library.rows.get(index).cloned() else {
            return div().into_any_element();
        };
        let row_count = self.ssh_library.rows.len();
        match row {
            LibraryRow::Folder { id, depth, name, path, count, collapsed } => {
                self.render_library_folder(id, depth, name, path, count, collapsed, index, cx)
            },
            LibraryRow::Host { host, depth } => {
                self.render_library_host(host, index, depth, row_count, labels, icons, cx)
            },
        }
    }

    fn render_library_folder(
        &self,
        id: String,
        depth: usize,
        name: String,
        path: String,
        count: usize,
        collapsed: bool,
        ix: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let hairline = crate::gpui_shell::theme::settings_hairline(cx);
        let owner = cx.entity().downgrade();
        let context_owner = owner.clone();
        let toggle_id = id.clone();
        let menu_id = id.clone();
        let context_id = id;
        let hover_group: SharedString = format!("ssh-folder-actions-{ix}").into();
        let indent = px(14.0 + depth as f32 * 18.0);
        let path_tooltip = path.clone();
        let toggle = div()
            .id(SharedString::from(format!("ssh-folder-toggle-{ix}")))
            .debug_selector(move || format!("ssh-folder-toggle-{ix}"))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(path_tooltip.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_folder_collapsed(&toggle_id, cx);
            }))
            .child(
                Icon::new(if collapsed { IconName::ChevronRight } else { IconName::ChevronDown })
                    .size(px(12.0))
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
            );
        h_flex()
            .id(SharedString::from(format!("ssh-folder-row-{ix}")))
            .debug_selector(move || format!("ssh-folder-row-{ix}"))
            .group(hover_group.clone())
            .h(px(FOLDER_ROW_HEIGHT))
            .w_full()
            .pl(indent)
            .pr(px(10.0))
            .items_center()
            .gap(px(6.0))
            .border_b_1()
            .border_color(hairline)
            .hover(|row| row.bg(crate::gpui_shell::theme::settings_hover_bg(cx, false)))
            .context_menu(move |menu, _, _| {
                folder_actions(menu, context_owner.clone(), context_id.clone(), language)
            })
            .child(toggle)
            .child(
                Button::new(SharedString::from(format!("ssh-folder-more-{ix}")))
                    .debug_selector(move || format!("ssh-folder-more-{ix}"))
                    .icon(IconName::Ellipsis)
                    .ghost()
                    .small()
                    .size(px(28.0))
                    .tooltip(language.text(Message::HostsMore))
                    .dropdown_menu(move |menu, _, _| {
                        folder_actions(menu, owner.clone(), menu_id.clone(), language)
                    }),
            )
            .into_any_element()
    }

    pub(super) fn toggle_folder_collapsed(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.ssh_library.collapsed_folders.remove(id) {
            self.ssh_library.collapsed_folders.insert(id.to_owned());
        }
        cx.notify();
    }

    pub(super) fn open_folder_name_dialog(
        &mut self,
        parent: Option<String>,
        rename_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let language = crate::gpui_shell::config::ui_language(cx);
        let initial = rename_id
            .as_deref()
            .and_then(|id| self.ssh_hosts.profiles.folder(id))
            .map(|folder| folder.name.clone())
            .unwrap_or_default();
        let title = match (&parent, &rename_id) {
            (_, Some(_)) => language.text(Message::HostsRenameFolder),
            (Some(_), None) => language.text(Message::HostsNewSubfolder),
            (None, None) => language.text(Message::CommonNewFolder),
        };
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(language.text(Message::CommonName))
        });
        input.update(cx, |input, cx| input.set_value(initial, window, cx));
        let dialog_input = input.clone();
        let pane = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, window, _| {
            let save_input = dialog_input.clone();
            let save_pane = pane.clone();
            let parent = parent.clone();
            let rename_id = rename_id.clone();
            center_modal_dialog(dialog, window, 220.0)
                .close_button(false)
                .title(title)
                .child(
                    Input::new(&dialog_input)
                        .w_full()
                        .accessibility_id("ssh-folder-name"),
                )
                .footer(
                    DialogFooter::new()
                        .child(div().flex_1())
                        .child(
                            DialogClose::new().child(
                                Button::new("ssh-folder-cancel")
                                    .debug_selector(|| "ssh-folder-cancel".into())
                                    .label(language.text(Message::CommonCancel)),
                            ),
                        )
                        .child(
                            DialogAction::new().child(
                                Button::new("ssh-folder-save")
                                    .debug_selector(|| "ssh-folder-save".into())
                                    .primary()
                                    .label(language.text(Message::CommonSave)),
                            ),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    let name = save_input.read(cx).value().to_string();
                    let Some(pane) = save_pane.upgrade() else { return true };
                    pane.update(cx, |this, cx| {
                        this.apply_folder_name(
                            parent.clone(),
                            rename_id.clone(),
                            name,
                            window,
                            cx,
                        )
                    })
                })
        });
        input.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    fn apply_folder_name(
        &mut self,
        parent: Option<String>,
        rename_id: Option<String>,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.ssh_library.busy {
            return false;
        }
        self.commit_pending_ssh_delete();
        let path = crate::ssh_profiles::profiles_path();
        let mut profiles = match crate::ssh_profiles::SshProfiles::load(&path) {
            Ok(profiles) => profiles,
            Err(error) => {
                self.ssh_status = Some(SshStatus::ProfileLoadFailed(error.to_string()));
                cx.notify();
                return false;
            },
        };
        let result = match rename_id.as_deref() {
            Some(id) => profiles.rename_folder(id, &name),
            None => profiles.create_folder(parent.as_deref(), &name).map(|_| ()),
        };
        match result.and_then(|()| profiles.save(&path).map_err(|error| error.to_string())) {
            Ok(()) => {
                self.ssh_hosts.profiles = profiles;
                self.ssh_hosts.load_error = None;
                self.ssh_status = None;
                cx.emit(SettingsPaneEvent::Changed);
                cx.notify();
                true
            },
            Err(error) => {
                let language = crate::gpui_shell::config::ui_language(cx);
                let message = language.format(Message::HostsInvalid, &[("error", &error)]);
                self.ssh_status = Some(SshStatus::Error(message.clone()));
                crate::gpui_shell::toast::toast(
                    window,
                    cx,
                    crate::display::ToastKind::Warning,
                    message,
                );
                cx.notify();
                false
            },
        }
    }

    pub(super) fn confirm_delete_folder(
        &mut self,
        folder_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let language = crate::gpui_shell::config::ui_language(cx);
        let name = self
            .ssh_hosts
            .profiles
            .folder_display_path(&folder_id)
            .unwrap_or_else(|| folder_id.clone());
        let pane = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, window, _| {
            let pane = pane.clone();
            let folder_id = folder_id.clone();
            confirm_dialog(
                dialog,
                window,
                language.text(Message::HostsDeleteFolder),
                language.format(Message::HostsDeleteFolderDescription, &[("name", &name)]),
                language.text(Message::HostsDeleteFolder),
                language.text(Message::CommonCancel),
                ButtonVariant::Danger,
            )
            .on_ok(move |_, _, cx| {
                let _ = pane.update(cx, |this, cx| this.delete_folder(&folder_id, cx));
                true
            })
        });
    }

    fn delete_folder(&mut self, folder_id: &str, cx: &mut Context<Self>) {
        if self.ssh_library.busy {
            return;
        }
        self.commit_pending_ssh_delete();
        let path = crate::ssh_profiles::profiles_path();
        let mut profiles = match crate::ssh_profiles::SshProfiles::load(&path) {
            Ok(profiles) => profiles,
            Err(error) => {
                self.ssh_status = Some(SshStatus::ProfileLoadFailed(error.to_string()));
                cx.notify();
                return;
            },
        };
        let result = profiles
            .delete_folder(folder_id)
            .and_then(|()| profiles.save(&path).map_err(|error| error.to_string()));
        match result {
            Ok(()) => {
                self.ssh_hosts.profiles = profiles;
                self.ssh_hosts.load_error = None;
                self.ssh_status = None;
                cx.emit(SettingsPaneEvent::Changed);
            },
            Err(error) => self.ssh_status = Some(SshStatus::Error(error)),
        }
        cx.notify();
    }

    pub(super) fn open_move_host_dialog(
        &mut self,
        host: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.ssh_hosts.profiles.contains(host) {
            self.ssh_status = Some(SshStatus::Error("Save the host before its organization".into()));
            cx.notify();
            return;
        }
        let language = crate::gpui_shell::config::ui_language(cx);
        let selected = self.ssh_hosts.profiles.host_folder_id(host).map(str::to_owned);
        let choices = folder_choices(&self.ssh_hosts.profiles, language);
        let pane = cx.entity().downgrade();
        let host = host.to_owned();
        window.open_dialog(cx, move |dialog, window, _| {
            let mut list = v_flex().w_full().gap_1().max_h(px(360.0)).overflow_y_scrollbar();
            for (index, (choice, label)) in choices.iter().enumerate() {
                let owner = pane.clone();
                let host = host.clone();
                let choice = choice.clone();
                let checked = choice == selected;
                list = list.child(
                    Button::new(SharedString::from(format!("ssh-move-folder-{index}")))
                        .debug_selector(move || format!("ssh-move-folder-{index}"))
                        .label(label.clone())
                        .ghost()
                        .w_full()
                        .when(checked, |button| button.primary())
                        .on_click(move |_, window, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                this.move_host_to_folder(&host, choice.as_deref(), window, cx)
                            });
                            window.dispatch_action(Box::new(CancelDialog), cx);
                        }),
                );
            }
            center_modal_dialog(dialog, window, 420.0)
                .close_button(false)
                .title(language.text(Message::HostsMoveToFolder))
                .child(list)
                .footer(
                    DialogFooter::new().child(div().flex_1()).child(
                        DialogClose::new().child(
                            Button::new("ssh-move-cancel")
                                .label(language.text(Message::CommonCancel)),
                        ),
                    ),
                )
        });
        cx.notify();
    }

    fn move_host_to_folder(
        &mut self,
        host: &str,
        folder_id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.ssh_library.busy {
            return false;
        }
        self.commit_pending_ssh_delete();
        let path = crate::ssh_profiles::profiles_path();
        let mut profiles = match crate::ssh_profiles::SshProfiles::load(&path) {
            Ok(profiles) => profiles,
            Err(error) => {
                self.ssh_status = Some(SshStatus::ProfileLoadFailed(error.to_string()));
                cx.notify();
                return false;
            },
        };
        let result = profiles
            .move_host(host, folder_id)
            .and_then(|()| profiles.save(&path).map_err(|error| error.to_string()));
        match result {
            Ok(()) => {
                self.ssh_hosts.profiles = profiles;
                self.ssh_hosts.load_error = None;
                self.ssh_status = None;
                cx.emit(SettingsPaneEvent::Changed);
                cx.notify();
                true
            },
            Err(error) => {
                self.ssh_status = Some(SshStatus::Error(error.clone()));
                crate::gpui_shell::toast::toast(
                    window,
                    cx,
                    crate::display::ToastKind::Warning,
                    error,
                );
                cx.notify();
                false
            },
        }
    }
}

fn push_folder_rows(
    profiles: &crate::ssh_profiles::SshProfiles,
    rows: &mut Vec<LibraryRow>,
    visible: &std::collections::HashSet<String>,
    counts: &std::collections::HashMap<String, usize>,
    collapsed: &std::collections::BTreeSet<String>,
    by_folder: &std::collections::HashMap<Option<String>, Vec<String>>,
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
    rows.push(LibraryRow::Folder {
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
            rows.push(LibraryRow::Host { host: host.clone(), depth: depth + 1 });
        }
    }
}

fn folder_choices(
    profiles: &crate::ssh_profiles::SshProfiles,
    language: crate::display::UiLanguage,
) -> Vec<(Option<String>, String)> {
    std::iter::once((None, language.text(Message::HostsUngrouped).to_owned()))
        .chain(profiles.folders().iter().map(|folder| {
            (
                Some(folder.id.clone()),
                profiles
                    .folder_display_path(&folder.id)
                    .unwrap_or_else(|| folder.name.clone()),
            )
        }))
        .collect()
}

pub(super) fn folder_choices_for_editor(
    profiles: &crate::ssh_profiles::SshProfiles,
    language: crate::display::UiLanguage,
) -> Vec<(Option<String>, String)> {
    folder_choices(profiles, language)
}

fn folder_actions(
    menu: PopupMenu,
    owner: gpui::WeakEntity<SettingsPane>,
    folder_id: String,
    language: crate::display::UiLanguage,
) -> PopupMenu {
    let child_owner = owner.clone();
    let rename_owner = owner.clone();
    let delete_owner = owner;
    let child_id = folder_id.clone();
    let rename_id = folder_id.clone();
    let delete_id = folder_id;
    menu.item(
        PopupMenuItem::new(language.text(Message::HostsNewSubfolder)).on_click(
            move |_, window, cx| {
                let _ = child_owner.update(cx, |this, cx| {
                    this.open_folder_name_dialog(Some(child_id.clone()), None, window, cx)
                });
            },
        ),
    )
    .item(
        PopupMenuItem::new(language.text(Message::HostsRenameFolder)).on_click(
            move |_, window, cx| {
                let _ = rename_owner.update(cx, |this, cx| {
                    this.open_folder_name_dialog(None, Some(rename_id.clone()), window, cx)
                });
            },
        ),
    )
    .separator()
    .item(
        PopupMenuItem::new(language.text(Message::HostsDeleteFolder)).on_click(
            move |_, window, cx| {
                let _ = delete_owner.update(cx, |this, cx| {
                    this.confirm_delete_folder(delete_id.clone(), window, cx)
                });
            },
        ),
    )
}
