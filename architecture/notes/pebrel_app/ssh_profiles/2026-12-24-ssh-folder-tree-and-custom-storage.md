# SSH folder tree, custom session directory, sidebar grouping, and session manager

## Status

Implemented on 2026-12-24. The feature is validated by model, storage, backup,
and GPUI tests; native visual acceptance remains a separate manual check.

## Context

`ssh_profiles.json` lived at a fixed data-directory path and host organization
had only a flat `group` string. Users could not save sessions in a chosen
directory, organize hosts in multi-level folders, or group sidebar tabs by SSH
folder. A naive change risks losing legacy host groups, overwriting a target
directory's sessions, moving machine-local paths through backups, or changing
SSH credential identity.

The confirmed scope is: a directory chooser with automatic copy and conflict
confirmation; an Xshell-style multi-level folder tree managed by dialogs and
menus (no drag-and-drop); and a flat sidebar grouping mode whose headings show
full folder paths such as `个人 / 测试`.

## Evidence

- [Path settings](../../../../pebrel_settings/src/paths.rs) and
  [settings reset](../../../../pebrel_settings/src/reset.rs) define the
  `ssh_profiles_dir` override, validation, and default fallback.
- [Folder model](../../../../pebrel_app/src/ssh_profiles/folders.rs) and
  [profile persistence](../../../../pebrel_app/src/ssh_profiles.rs) own folder
  limits, CRUD, migration, mirrors, and round-trip validation.
- [Storage switching](../../../../pebrel_app/src/ssh_profiles/storage.rs) owns
  the copy/use-existing transaction and rollback.
- [Backup boundary](../../../../pebrel_app/src/encrypted_backup.rs) reads and
  restores the active SSH file and strips `ssh_profiles_dir` from settings.
- [Settings tree UI](../../../../pebrel_app/src/gpui_shell/ssh_settings/library/tree.rs),
  [storage UI](../../../../pebrel_app/src/gpui_shell/ssh_settings/library/storage.rs),
  [library list](../../../../pebrel_app/src/gpui_shell/ssh_settings/library.rs),
  and [sidebar grouping](../../../../pebrel_app/src/gpui_shell/workspace/sidebar_groups.rs)
  implement the interaction.
- [Terminal identity cache](../../../../pebrel_app/src/gpui_shell/terminal/view/tab_identity.rs)
  keeps folder paths off the render path and refreshes through existing settings events.
- [Session manager](../../../../pebrel_app/src/gpui_shell/workspace/session_manager.rs)
  and its [GPUI tests](../../../../pebrel_app/src/gpui_shell/workspace/session_manager_tests.rs)
  own the left-hand session tree, keyboard/mouse connection flow, search, and width
  clamping.

## Decision

### Persistent folder tree

`SshProfiles` version 2 stores an ordered `folders` list of opaque stable IDs,
display names, and optional parent IDs. `HostOrganization.folder_id` is the
authoritative host membership; `group` remains a slash-joined mirror for older
readers and CSV exchange. Folder names are trimmed, limited to 128 characters,
and reject slashes and control characters; trees are capped at depth 16, 512
folders, and case-insensitively unique siblings. Load and save validate
identities, parents, cycles, depth, and memberships fail-closed.

Legacy records without `folder_id` migrate their `group` into folders on load
using `/` segments; empty segments are ignored and over-limit values fall back
to a single sanitized top-level folder. Migration is persisted on the next save.
Folder deletion never deletes hosts: direct child folders and hosts move to the
deleted folder's parent, with numeric suffixes resolving name collisions.
Host copy clones the organization including `folder_id`. CSV import creates or
reuses folders by full path and receives local folder IDs; it does not import
IDs from another file. Deep mirror paths are allowed to exceed the legacy
128-character limit because the folder name limit is per segment.

### Custom storage directory

`pebrel_settings` validates `ssh_profiles_dir` as an absolute, bounded path with
no control characters and falls back to the default directory for invalid
persisted values. Every production caller uses `ssh_profiles::profiles_path()`
instead of joining `ssh_profiles.json` itself.

Switching to an empty target atomically copies the current profiles file and
detected-OS sidecar, then persists the setting; a settings failure rolls back
newly created files. A target that already contains `ssh_profiles.json` is
validated and requires explicit confirmation to use existing sessions; it is
never overwritten. Restoring the default directory clears the override key.
Settings reset intentionally preserves the key because quitting or resetting
appearance must not relocate sessions.

Encrypted backups and recovery use the active SSH path. `ssh_profiles_dir` is
filtered from settings backups and rejected in appearance archives, so a backup
restored on another machine writes sessions to that machine's active path and
does not carry a machine-local directory override.

### UI and sidebar

The SSH settings page renders the tree as flat virtual rows in a `gpui::ListState`:
folder rows are compact, host rows keep the existing 61px card height and indent
by depth. Search filters hosts first, keeps ancestor folders, and expands matches;
empty folders appear only when the query is empty and scope is All. Toolbar,
folder-row menu, context menu, move dialog, delete confirmation, and the host
editor folder selector cover folder management without drag-and-drop. Delete
confirmation explains promotion to the parent.

`TerminalView` caches `ssh_folder_path` from the saved profile during
`refresh_ssh_label`; existing `SettingsPaneEvent::Changed` -> settings refresh
recomputes it without disk reads on every frame. `SidebarGrouping::SshGroup`
maps SSH tabs with a folder to `TabGroup::SshFolder(full path)` and SSH tabs
without one (including typed `ssh`) to `TabGroup::SshUngrouped`. Local and
sleeping tabs fall back to their directory group or terminal classification.
`TabGroup::SshFolder` uses the full display path as its flat heading label.

### Independent session manager panel

An Xshell-style session manager sits between the window edge and the tab body
when top tabs are active and below the titlebar in sidebar mode. Its default
width is 240px, clamped to 176–420px and at most 30% of the viewport; below a
640px viewport it is hidden so narrow windows preserve terminal space. The
panel reuses `SshHostLists` and `SshProfiles` as the single source of truth and
caches a flat row projection for `gpui::ListState`; labels, icons, and folder
paths are refreshed only on explicit lifecycle events (settings changed or
backup restored, SSH terminal added), never from a render-path disk read.

Rows mirror the settings tree: root hosts, nested folders with counts, pinned
markers, and an empty/no-match state. Clicking selects, double-clicking or
pressing Enter connects through the existing `add_ssh_terminal` path; Up/Down,
Home/End move selection, folders collapse independently, and search auto-expands
matching ancestors. The search box only materializes a live GPUI `Input` while
focused; the unfocused display remains a clickable placeholder so idle frames do
not schedule input callbacks. Width drag uses the existing global pointer capture
chain and cancels on Escape or window deactivation. The existing sidebar
`SidebarGrouping::SshGroup` remains unchanged and independent of this panel.

## Rejected alternatives

- Storing hierarchy only as a `/`-joined `group` string would lose empty
  folders, make rename/delete ambiguous, and require escaping rules for names.
  `group` is kept only as a compatibility mirror.
- A nested sidebar tree was out of scope; flat full-path headings keep existing
  group collapse, reorder, and drag behavior unchanged.
- Automatically moving or overwriting sessions in a chosen non-empty directory
  could destroy user data. Copy-or-confirm is reversible and explicit.
- Recursive folder deletion of hosts would be destructive; promotion preserves
  every host and credential binding.
- Including `ssh_profiles_dir` in backups or application reset would silently
  move sessions or make a restored backup point at another machine's path.
- Replacing the sidebar tab list with the tree panel was rejected because the
  user asked for an independent left-hand manager while keeping tab grouping.
- Always rendering a live `Input` in the panel was rejected: GPUI's input
  schedules frame callbacks on every paint, breaking idle-frame and spinner
  expectations. The click-to-focus hybrid keeps real editing without idle work.

## Consequences

New files carry `version: 2` with `folders` and `folder_id`; older readers still
see the slash mirror in `group`. Older Pebrel versions will ignore folders and
`folder_id`, so edits there may lose tree structure until reopened by a new
version. Credentials remain keyed by host identity and are not moved when the
profiles directory changes. Folder IDs are local to a profiles file; CSV and
other files re-resolve folders by path. The old flat group filter in settings
is replaced by the folder tree.

## Validation

Covered by `cargo test -p pebrel-settings`, SSH profile model tests in
`pebrel_app/src/ssh_profiles/folders.rs` and `storage.rs`, backup tests in
`pebrel_app/src/encrypted_backup.rs`, sidebar grouping tests in
`sidebar_groups.rs` and `terminal_activity.rs`, SSH library GPUI tests in
`ssh_settings/library/tests.rs`, and session manager tests in
`session_manager_tests.rs`. Run the i18n contract, file-line-budget, and
architecture checks before handoff. Native Windows visual acceptance of the
new dialogs, session manager panel, and sidebar grouping is a manual step.

## Supersedes

None. Earlier SSH profile notes cover independent host copies and automatic
host icons; this note adds folder hierarchy and storage location ownership.

## Revisit when

Sidebar needs nested folder trees, Xshell session-file import, drag-and-drop
movement, portable folder IDs across files, or credentials move with folders.
Reconsider the backup path policy if `ssh_profiles_dir` should be portable
across machines, which would require an explicit restore target decision.
Revisit the panel's in-memory width and refresh hooks if session manager width
or drag reordering should persist across windows.

## Superseded decision

The sidebar tab grouping and "keep the independent session manager while keeping
the sidebar tab list" framing in this note was superseded on 2026-12-24 by
[Top-only tab bar and collapsing session manager rail](../gpui_shell/workspace/2026-12-24-top-only-tabs-and-session-manager-rail.md):
the vertical tab list and sidebar grouping were removed; the session manager is
the left rail and is collapsible.
