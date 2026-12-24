//! SSH session storage location row and directory switching flow.

use super::*;
use std::path::PathBuf;

impl SettingsPane {
    pub(super) fn ssh_storage_row(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let language = crate::gpui_shell::config::ui_language(cx);
        let theme = cx.theme();
        let current = self.ssh_library.profiles_dir.clone();
        let default = crate::ssh_profiles::storage::default_profiles_dir();
        let is_default = current == default;
        let path = current.display().to_string();
        let path_tooltip = path.clone();
        let busy = self.ssh_library.busy;
        h_flex()
            .id("ssh-storage-row")
            .debug_selector(|| "ssh-storage-row".into())
            .w_full()
            .gap_3()
            .items_center()
            .px(px(14.0))
            .py(px(10.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(crate::gpui_shell::theme::settings_hairline(cx))
            .bg(theme.foreground.opacity(0.028))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(language.text(Message::HostsStorageTitle)),
                    )
                    .child(
                        div()
                            .id("ssh-storage-path")
                            .debug_selector(|| "ssh-storage-path".into())
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(px(19.0))
                            .font_family(theme.mono_font_family.clone())
                            .tooltip(move |window, cx| {
                                gpui_component::tooltip::Tooltip::new(path_tooltip.clone())
                                    .build(window, cx)
                            })
                            .child(path),
                    ),
            )
            .child(
                Button::new("ssh-storage-choose")
                    .debug_selector(|| "ssh-storage-choose".into())
                    .label(language.text(Message::HostsStorageChoose))
                    .small()
                    .h(px(32.0))
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.choose_ssh_profiles_dir(window, cx)
                    })),
            )
            .child(
                Button::new("ssh-storage-reset")
                    .debug_selector(|| "ssh-storage-reset".into())
                    .label(language.text(Message::HostsStorageResetDefault))
                    .ghost()
                    .small()
                    .h(px(32.0))
                    .disabled(busy || is_default)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.restore_default_ssh_profiles_dir(window, cx)
                    })),
            )
            .into_any_element()
    }

    pub(super) fn choose_ssh_profiles_dir(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.ssh_library.busy {
            return;
        }
        let language = crate::gpui_shell::config::ui_language(cx);
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(language.text(Message::HostsStoragePrompt).into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            match picked.await {
                Ok(Ok(Some(paths))) => {
                    let Some(path) = paths.into_iter().next() else { return };
                    let _ = this.update_in(cx, |this, window, cx| {
                        this.review_ssh_profiles_dir(path, window, cx)
                    });
                },
                Ok(Err(error)) => {
                    let _ = this.update(cx, |this, cx| {
                        this.ssh_status = Some(SshStatus::Error(error.to_string()));
                        cx.notify();
                    });
                },
                _ => {},
            }
        })
        .detach();
    }

    pub(super) fn restore_default_ssh_profiles_dir(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.ssh_library.busy {
            return;
        }
        let target = crate::ssh_profiles::storage::default_profiles_dir();
        self.review_ssh_profiles_dir(target, window, cx);
    }

    fn review_ssh_profiles_dir(
        &mut self,
        target: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target_file = target.join(crate::ssh_profiles::storage::PROFILES_FILE);
        if crate::ssh_profiles::storage::target_has_profiles(&target) {
            if let Err(error) = crate::ssh_profiles::SshProfiles::load(&target_file) {
                self.ssh_status =
                    Some(SshStatus::Error(format!("Existing SSH profiles are invalid: {error}")));
                cx.notify();
                return;
            }
            self.confirm_use_existing_profiles(target, window, cx);
        } else {
            self.apply_ssh_profiles_dir_switch(&target, false, window, cx);
        }
    }

    fn confirm_use_existing_profiles(
        &mut self,
        target: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let language = crate::gpui_shell::config::ui_language(cx);
        let path = target.display().to_string();
        let pane = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, window, _| {
            let pane = pane.clone();
            let target = target.clone();
            confirm_dialog(
                dialog,
                window,
                language.text(Message::HostsStorageConflictTitle),
                language.format(Message::HostsStorageConflictDescription, &[("path", &path)]),
                language.text(Message::HostsStorageUseExisting),
                language.text(Message::CommonCancel),
                ButtonVariant::Primary,
            )
            .on_ok(move |_, window, cx| {
                let _ = pane.update(cx, |this, cx| {
                    this.apply_ssh_profiles_dir_switch(&target, true, window, cx)
                });
                true
            })
        });
        cx.notify();
    }

    fn apply_ssh_profiles_dir_switch(
        &mut self,
        target: &std::path::Path,
        use_existing: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.ssh_library.busy {
            return false;
        }
        self.ssh_library.busy = true;
        self.ssh_status = Some(SshStatus::LibraryProcessing);
        cx.notify();
        let result = crate::ssh_profiles::storage::switch_to_dir(target, use_existing);
        self.ssh_library.busy = false;
        match result {
            Ok(_) => {
                self.ssh_hosts = crate::gpui_shell::ssh_hosts::SshHostLists::load();
                self.ssh_test_task = None;
                self.ssh_editor = None;
                self.ssh_delete_undo = None;
                self.ssh_delete_confirm = None;
                self.ssh_library.collapsed_folders.clear();
                self.ssh_library.reset_scroll();
                let current = crate::ssh_profiles::storage::current_profiles_dir();
                self.ssh_library.profiles_dir = current.clone();
                self.ssh_status = Some(
                    if current == crate::ssh_profiles::storage::default_profiles_dir() {
                        SshStatus::StorageReset
                    } else {
                        SshStatus::StorageUpdated(current.display().to_string())
                    },
                );
                cx.emit(SettingsPaneEvent::Changed);
                cx.notify();
                true
            },
            Err(error) => {
                self.ssh_status = Some(SshStatus::Error(error));
                cx.notify();
                false
            },
        }
    }
}
