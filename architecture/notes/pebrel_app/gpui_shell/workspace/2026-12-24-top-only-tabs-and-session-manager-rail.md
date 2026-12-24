# Top-only tab bar and a collapsible session manager rail

## Status

Implemented on 2026-12-24. Model, layout, and GPUI tests were updated; native
visual acceptance of the rail, animations, and wallpaper remains a manual step.

## Context

The GPUI workspace rendered two left-hand panels: the vertical tab list
(`sidebar.rs`) and the SSH session manager (`session_manager.rs`). The default
`tabs_position = sidebar` showed both, taking roughly 470px before the terminal.
The same tabs also had a full top-bar presentation (`top_tabs.rs`), so two
independent renderers, drag axes, and title-bar layouts had to stay consistent.

## Evidence

- [Top tab strip](../../../../pebrel_app/src/gpui_shell/workspace/top_tabs.rs)
  is the complete presentation: activation, close, rename, drag reorder, tear-out,
  cross-window drop, activity badges, overflow paging, and settings tab.
- [Session manager](../../../../pebrel_app/src/gpui_shell/workspace/session_manager.rs)
  owns the SSH host tree search, folder collapse, keyboard selection, and connect
  flow. It now reads the workspace-level `sidebar_collapsed`, `sidebar_width`,
  and `sidebar_resizing` state in `sidebar_resize.rs`.
- [Tab status helpers](../../../../pebrel_app/src/gpui_shell/workspace/tab_status.rs)
  hold the activity badge, spinner, and waiting-hand rendering shared by the top
  strip after `sidebar.rs` and `tab_scroll.rs` were removed.
- [Sidebar resize rules](../../../../pebrel_app/src/gpui_shell/workspace/sidebar_resize.rs)
  clamp the rail to the viewport, keep the 640px minimum visible viewport, and
  persist `sidebar_w`.
- [Pane header](../../../../pebrel_app/src/gpui_shell/workspace/pane_header.rs)
  keeps the 24px header row for split panes and now owns the pane context menu
  that the removed sidebar-mode header used to provide.
- [Tab position setting](../../../../pebrel_settings/src/lib.rs) keeps the
  `sidebar` and `top` values so existing configuration files still parse; the
  default is `top`.

## Decision

The GPUI workspace renders tabs only in the title bar. `tabs_position` is still
parsed and stored but the shell ignores it, so every value displays top tabs.
The left rail is the SSH session manager; it is collapsed by `Ctrl+Shift+B` /
`Cmd+B`, the title-bar toggle, the panel close button, or a release drag, and
its width is `sidebar_w`. The rail has the same folding animation, detents, and
settings/reader-focus visibility rules the tab sidebar had.

Sidebar tab grouping (project/SSH/shell grouping, ordering modes, dividers)
was removed with the vertical list. The pane context menu moved into the split
pane header so rename, zoom, and close remain reachable in top mode; the
sidebar-only pane grip and its menu were deleted.

## Rejected alternatives

- Keeping a second left rail for tabs duplicated every action and drag path and
  consumed terminal width.
- Preserving the `sidebar` value as a real layout would keep the removed renderer
  alive for an option the product no longer offers.
- Building horizontal group headers into the top strip was out of scope; the
  removed grouping menu was designed for a tall vertical list.
- Introducing new persisted keys for the rail width or collapse state would
  split the existing `sidebar_w` and reset behavior across two settings.

## Consequences

Existing configuration files that contain `tabs_position=sidebar` still load and
now show top tabs. `sidebar_w` now sizes the session manager rail. Session files
are unchanged. Sidebar grouping no longer exists; the SSH folder tree in
Settings and the session manager remain the single place to organize hosts.

## Validation

`cargo test -p pebrel-settings` covers default/parse behavior. The workspace
GPUI tests (`settings_navigation`, `rename`, `session_manager`, `terminal_activity`,
`keyboard_bindings`, `pane_header`, `window_titlebar`, `sidebar_resize`) were
updated to top-tab selectors and the rail state. Native visual acceptance of the
rail, animations, and wallpaper is still a manual step.

## Supersedes

Supersedes the sidebar-only framing of
[sidebar tab groups](../../../../../architecture/notes/pebrel_app/gpui_shell/workspace/2026-11-11-sidebar-tab-groups.md)
and
[keep sidebar groups separate from workspace tab positions](../../../../../architecture/notes/pebrel_app/gpui_shell/workspace/2026-12-13-sidebar-groups.md).
The independent session manager decision in
[SSH folder tree](../../../../../architecture/notes/pebrel_app/ssh_profiles/2026-12-24-ssh-folder-tree-and-custom-storage.md)
is kept; its rejection of replacing the tab list with the tree is superseded
by this note.

## Revisit when

The session manager needs live session rows per host, the top tab strip needs
grouping, or the legacy shell is removed and `tabs_position` can be deleted.
