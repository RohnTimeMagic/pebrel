//! Multi-level SSH folders. Folder identities are opaque and stable; the legacy
//! `HostOrganization.group` field remains a slash-joined mirror for old readers.

use super::*;

pub(crate) const MAX_FOLDER_NAME_CHARS: usize = 128;
pub(crate) const MAX_FOLDER_DEPTH: usize = 16;
pub(crate) const MAX_FOLDERS: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SshFolder {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

fn normalized_folder_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A folder name cannot be empty".into());
    }
    if name.chars().count() > MAX_FOLDER_NAME_CHARS {
        return Err("A folder name must contain at most 128 characters".into());
    }
    if name.chars().any(|character| character.is_control() || matches!(character, '/' | '\\')) {
        return Err("A folder name cannot contain slashes or control characters".into());
    }
    Ok(name.to_owned())
}

fn legacy_single_folder_name(group: &str) -> String {
    let sanitized: String = group
        .chars()
        .map(|character| {
            if character == '/' || character == '\\' || character.is_control() {
                '_'
            } else {
                character
            }
        })
        .collect();
    let truncated: String = sanitized.trim().chars().take(MAX_FOLDER_NAME_CHARS).collect();
    let name = truncated.trim();
    if name.is_empty() { "Group".to_owned() } else { name.to_owned() }
}

impl SshProfiles {
    pub(crate) fn folders(&self) -> &[SshFolder] {
        &self.folders
    }

    pub(crate) fn folder(&self, id: &str) -> Option<&SshFolder> {
        self.folders.iter().find(|folder| folder.id == id)
    }

    pub(crate) fn folder_path(&self, id: &str) -> Option<Vec<String>> {
        let mut segments = Vec::new();
        let mut seen = Vec::new();
        let mut current = Some(id);
        while let Some(id) = current {
            if seen.iter().any(|item: &String| item == id) || segments.len() > MAX_FOLDER_DEPTH {
                return None;
            }
            seen.push(id.to_owned());
            let folder = self.folder(id)?;
            segments.push(folder.name.clone());
            current = folder.parent.as_deref();
        }
        segments.reverse();
        Some(segments)
    }

    pub(crate) fn folder_display_path(&self, id: &str) -> Option<String> {
        self.folder_path(id).map(|segments| segments.join(" / "))
    }

    pub(crate) fn folder_slash_path(&self, id: &str) -> Option<String> {
        self.folder_path(id).map(|segments| segments.join("/"))
    }

    pub(crate) fn folders_under(&self, parent: Option<&str>) -> Vec<&SshFolder> {
        self.folders
            .iter()
            .filter(|folder| folder.parent.as_deref() == parent)
            .collect()
    }

    pub(crate) fn host_folder_id(&self, identity: &str) -> Option<&str> {
        self.organization.get(identity).and_then(|value| value.folder_id.as_deref())
    }

    /// Display path (`个人 / 测试`) for sidebar grouping and row chips.
    pub(crate) fn host_folder_path(&self, identity: &str) -> Option<String> {
        self.host_folder_id(identity).and_then(|id| self.folder_display_path(id))
    }

    pub(crate) fn host_folder_slash_path(&self, identity: &str) -> Option<String> {
        self.host_folder_id(identity).and_then(|id| self.folder_slash_path(id))
    }

    pub(crate) fn create_folder(
        &mut self,
        parent: Option<&str>,
        name: &str,
    ) -> Result<String, String> {
        let name = normalized_folder_name(name)?;
        if let Some(parent) = parent
            && !self.folders.iter().any(|folder| folder.id == parent)
        {
            return Err("Parent SSH folder does not exist".into());
        }
        if self.folders.len() >= MAX_FOLDERS {
            return Err("At most 512 SSH folders are allowed".into());
        }
        let parent_depth = match parent {
            Some(parent) => {
                self.folder_path(parent).ok_or("Parent SSH folder is invalid")?.len()
            },
            None => 0,
        };
        if parent_depth >= MAX_FOLDER_DEPTH {
            return Err("SSH folders cannot be nested more than 16 levels".into());
        }
        if self.sibling_name_exists(parent, &name, None) {
            return Err("A folder with this name already exists here".into());
        }
        let id = self.new_folder_id()?;
        self.folders.push(SshFolder {
            id: id.clone(),
            name,
            parent: parent.map(str::to_owned),
        });
        Ok(id)
    }

    pub(crate) fn rename_folder(&mut self, id: &str, name: &str) -> Result<(), String> {
        let name = normalized_folder_name(name)?;
        let parent = self.folder(id).ok_or("SSH folder does not exist")?.parent.clone();
        if self.sibling_name_exists(parent.as_deref(), &name, Some(id)) {
            return Err("A folder with this name already exists here".into());
        }
        if let Some(folder) = self.folders.iter_mut().find(|folder| folder.id == id) {
            folder.name = name;
        }
        self.sync_group_mirrors();
        Ok(())
    }

    pub(crate) fn delete_folder(&mut self, id: &str) -> Result<(), String> {
        let Some(index) = self.folders.iter().position(|folder| folder.id == id) else {
            return Err("SSH folder does not exist".into());
        };
        let parent = self.folders[index].parent.clone();
        let mut occupied: Vec<(Option<String>, String)> = self
            .folders
            .iter()
            .filter(|folder| folder.id != id && folder.parent.as_deref() != Some(id))
            .map(|folder| (folder.parent.clone(), folder.name.to_lowercase()))
            .collect();
        let children: Vec<String> = self
            .folders
            .iter()
            .filter(|folder| folder.parent.as_deref() == Some(id))
            .map(|folder| folder.id.clone())
            .collect();
        for child_id in children {
            let Some(child) = self.folders.iter_mut().find(|folder| folder.id == child_id) else {
                continue;
            };
            let mut name = child.name.clone();
            if occupied
                .iter()
                .any(|(candidate_parent, candidate)| candidate_parent == &parent && *candidate == name.to_lowercase())
            {
                let base = name.clone();
                for suffix_index in 2..=9999 {
                    let suffix = format!(" ({suffix_index})");
                    let base_limit = MAX_FOLDER_NAME_CHARS.saturating_sub(suffix.chars().count());
                    let truncated: String = base.chars().take(base_limit).collect();
                    let candidate = format!("{}{suffix}", truncated.trim_end());
                    if !occupied.iter().any(|(candidate_parent, existing)| {
                        candidate_parent == &parent && *existing == candidate.to_lowercase()
                    }) {
                        name = candidate;
                        break;
                    }
                }
            }
            child.parent = parent.clone();
            child.name = name.clone();
            occupied.push((parent.clone(), name.to_lowercase()));
        }
        let parent_group =
            parent.as_deref().and_then(|parent| self.folder_slash_path(parent)).unwrap_or_default();
        for organization in self.organization.values_mut() {
            if organization.folder_id.as_deref() == Some(id) {
                organization.folder_id = parent.clone();
                organization.group = parent_group.clone();
            }
        }
        self.folders.remove(index);
        self.sync_group_mirrors();
        self.organization.retain(|_, organization| {
            organization.folder_id.is_some()
                || !organization.group.is_empty()
                || !organization.tags.is_empty()
                || !organization.notes.is_empty()
        });
        Ok(())
    }

    pub(crate) fn move_host(
        &mut self,
        identity: &str,
        folder_id: Option<&str>,
    ) -> Result<(), String> {
        if !self.contains(identity) {
            return Err("Save the host before its organization".into());
        }
        if let Some(folder_id) = folder_id
            && !self.folders.iter().any(|folder| folder.id == folder_id)
        {
            return Err("SSH folder does not exist".into());
        }
        let group = folder_id.and_then(|id| self.folder_slash_path(id)).unwrap_or_default();
        let mut organization = self.organization(identity).clone();
        organization.folder_id = folder_id.map(str::to_owned);
        organization.group = group;
        if organization.folder_id.is_none()
            && organization.group.is_empty()
            && organization.tags.is_empty()
            && organization.notes.is_empty()
        {
            self.organization.remove(identity);
        } else {
            self.organization.insert(identity.to_owned(), organization);
        }
        Ok(())
    }

    pub(super) fn ensure_folder_path(&mut self, group: &str) -> Result<String, String> {
        let raw_segments: Vec<&str> = group
            .split('/')
            .map(str::trim)
            .filter(|segment| !segment.is_empty())
            .collect();
        if raw_segments.is_empty() {
            return Err("A folder path cannot be empty".into());
        }
        if raw_segments.len() > MAX_FOLDER_DEPTH {
            return Err("SSH folders cannot be nested more than 16 levels".into());
        }
        let mut names = Vec::with_capacity(raw_segments.len());
        for segment in raw_segments {
            names.push(normalized_folder_name(segment)?);
        }
        if self.folders.len().saturating_add(names.len()) > MAX_FOLDERS {
            return Err("At most 512 SSH folders are allowed".into());
        }
        let mut parent: Option<String> = None;
        for name in names {
            let existing = self
                .folders
                .iter()
                .find(|folder| {
                    folder.parent == parent && folder.name.eq_ignore_ascii_case(&name)
                })
                .map(|folder| folder.id.clone());
            parent = match existing {
                Some(id) => Some(id),
                None => Some(self.create_folder(parent.as_deref(), &name)?),
            };
        }
        parent.ok_or_else(|| "A folder path cannot be empty".into())
    }

    pub(super) fn migrate_legacy_groups(&mut self) -> Result<(), String> {
        let destinations: Vec<String> = self
            .organization
            .iter()
            .filter(|(_, organization)| {
                organization.folder_id.is_none() && !organization.group.trim().is_empty()
            })
            .map(|(destination, _)| destination.clone())
            .collect();
        for destination in destinations {
            let group = self
                .organization
                .get(&destination)
                .map(|organization| organization.group.clone())
                .unwrap_or_default();
            let folder_id = match self.ensure_folder_path(&group) {
                Ok(id) => id,
                Err(_) => {
                    let name = legacy_single_folder_name(&group);
                    let existing = self
                        .folders
                        .iter()
                        .find(|folder| {
                            folder.parent.is_none() && folder.name.eq_ignore_ascii_case(&name)
                        })
                        .map(|folder| folder.id.clone());
                    match existing {
                        Some(id) => id,
                        None => self.create_folder(None, &name)?,
                    }
                },
            };
            if let Some(organization) = self.organization.get_mut(&destination) {
                organization.folder_id = Some(folder_id);
            }
        }
        self.sync_group_mirrors();
        Ok(())
    }

    pub(super) fn validate_folders(&self) -> Result<(), String> {
        if self.folders.len() > MAX_FOLDERS {
            return Err("At most 512 SSH folders are allowed".into());
        }
        let mut ids = std::collections::HashSet::new();
        for folder in &self.folders {
            if folder.id.is_empty()
                || folder.id.chars().any(char::is_control)
                || folder.id.chars().count() > 128
                || !ids.insert(folder.id.as_str())
            {
                return Err("SSH folder identities must be unique and valid".into());
            }
            normalized_folder_name(&folder.name)?;
        }
        let mut siblings = std::collections::HashSet::new();
        for folder in &self.folders {
            if let Some(parent) = folder.parent.as_deref()
                && !ids.contains(parent)
            {
                return Err("SSH folder parent does not exist".into());
            }
            if !siblings.insert((folder.parent.as_deref(), folder.name.to_lowercase())) {
                return Err("SSH folder names must be unique within a parent".into());
            }
        }
        for folder in &self.folders {
            let mut seen = std::collections::HashSet::new();
            let mut current = Some(folder.id.as_str());
            let mut depth = 0;
            while let Some(id) = current {
                if !seen.insert(id) {
                    return Err("SSH folder hierarchy contains a cycle".into());
                }
                let item = self.folder(id).ok_or("SSH folder parent does not exist")?;
                depth += 1;
                if depth > MAX_FOLDER_DEPTH {
                    return Err("SSH folders cannot be nested more than 16 levels".into());
                }
                current = item.parent.as_deref();
            }
        }
        Ok(())
    }

    pub(super) fn validate_folder_memberships(&self) -> Result<(), String> {
        for organization in self.organization.values() {
            if let Some(folder_id) = organization.folder_id.as_deref() {
                if self.folder_slash_path(folder_id).is_none() {
                    return Err("Host organization references a missing SSH folder".into());
                }
            } else if !organization.group.trim().is_empty() {
                return Err("Host organization has a group without a folder".into());
            }
        }
        Ok(())
    }

    pub(super) fn sync_group_mirrors(&mut self) {
        let paths: std::collections::HashMap<String, String> = self
            .folders
            .iter()
            .filter_map(|folder| {
                self.folder_slash_path(&folder.id).map(|path| (folder.id.clone(), path))
            })
            .collect();
        for organization in self.organization.values_mut() {
            match organization.folder_id.as_deref().and_then(|id| paths.get(id)) {
                Some(path) => organization.group = path.clone(),
                None => organization.group.clear(),
            }
        }
    }

    fn sibling_name_exists(&self, parent: Option<&str>, name: &str, exclude: Option<&str>) -> bool {
        let name = name.to_lowercase();
        self.folders.iter().any(|folder| {
            folder.parent.as_deref() == parent
                && Some(folder.id.as_str()) != exclude
                && folder.name.to_lowercase() == name
        })
    }

    fn new_folder_id(&self) -> Result<String, String> {
        for _ in 0..8 {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes)
                .map_err(|error| format!("Could not generate folder identity: {error}"))?;
            let id = format!("pebrel-folder-{:032x}", u128::from_be_bytes(bytes));
            if !self.folders.iter().any(|folder| folder.id == id) {
                return Ok(id);
            }
        }
        Err("Could not generate a unique folder identity".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profiles_with_hosts(hosts: &[&str]) -> SshProfiles {
        let mut profiles = SshProfiles::default();
        for host in hosts {
            profiles.upsert(profiles.for_destination(host));
        }
        profiles
    }

    #[test]
    fn folder_crud_supports_nested_paths_empty_folders_and_host_moves() {
        let mut profiles = profiles_with_hosts(&["root@a", "root@b"]);
        let personal = profiles.create_folder(None, "个人").unwrap();
        let testing = profiles.create_folder(Some(&personal), "测试").unwrap();
        let empty = profiles.create_folder(None, "空文件夹").unwrap();
        assert_eq!(profiles.folder_slash_path(&testing).as_deref(), Some("个人/测试"));
        assert_eq!(profiles.folder_display_path(&testing).as_deref(), Some("个人 / 测试"));
        profiles.move_host("root@a", Some(&testing)).unwrap();
        assert_eq!(profiles.organization("root@a").group, "个人/测试");
        assert_eq!(profiles.host_folder_path("root@a").as_deref(), Some("个人 / 测试"));
        profiles.rename_folder(&testing, "验收").unwrap();
        assert_eq!(profiles.organization("root@a").group, "个人/验收");
        assert_eq!(profiles.folder_display_path(&testing).as_deref(), Some("个人 / 验收"));
        profiles.move_host("root@a", None).unwrap();
        assert!(profiles.organization("root@a").group.is_empty());
        assert!(profiles.folder(&empty).is_some());
        assert!(profiles.move_host("missing@host", Some(&testing)).is_err());
    }

    #[test]
    fn deleting_a_folder_promotes_children_and_hosts_without_deleting_hosts() {
        let mut profiles = profiles_with_hosts(&["root@a", "root@b"]);
        let parent = profiles.create_folder(None, "个人").unwrap();
        let middle = profiles.create_folder(Some(&parent), "测试").unwrap();
        let child = profiles.create_folder(Some(&middle), "子目录").unwrap();
        let sibling = profiles.create_folder(Some(&parent), "子目录").unwrap();
        profiles.move_host("root@a", Some(&middle)).unwrap();
        profiles.move_host("root@b", Some(&child)).unwrap();
        profiles.delete_folder(&middle).unwrap();
        assert!(profiles.folder(&middle).is_none());
        assert_eq!(profiles.folder(&child).unwrap().parent.as_deref(), Some(parent.as_str()));
        assert_eq!(profiles.folder(&sibling).unwrap().parent.as_deref(), Some(parent.as_str()));
        assert_ne!(profiles.folder(&child).unwrap().name, profiles.folder(&sibling).unwrap().name);
        assert_eq!(profiles.organization("root@a").group, "个人");
        assert_eq!(profiles.organization("root@b").group, "个人/子目录 (2)");
        assert!(profiles.contains("root@a"));
        assert!(profiles.contains("root@b"));
    }

    #[test]
    fn validation_rejects_duplicate_siblings_bad_names_cycles_and_depth_limits() {
        let mut profiles = SshProfiles::default();
        let root = profiles.create_folder(None, "A").unwrap();
        assert!(profiles.create_folder(None, "a").is_err());
        assert!(profiles.create_folder(None, "bad/name").is_err());
        assert!(profiles.create_folder(None, "bad\\name").is_err());
        assert!(profiles.create_folder(None, "   ").is_err());
        let mut nested = root;
        for index in 0..MAX_FOLDER_DEPTH - 1 {
            nested = profiles.create_folder(Some(&nested), &format!("L{index}")).unwrap();
        }
        assert!(profiles.create_folder(Some(&nested), "too-deep").is_err());
        assert!(profiles.validate_folders().is_ok());
        let mut cyclic = profiles.clone();
        let first = cyclic.folders[0].id.clone();
        cyclic.folders[0].parent = Some(first.clone());
        assert!(cyclic.validate_folders().is_err());
    }

    #[test]
    fn legacy_groups_migrate_to_folders_and_mirror_slash_paths() {
        let mut profiles = profiles_with_hosts(&["root@a", "root@b", "root@c"]);
        profiles.organization.insert(
            "root@a".into(),
            HostOrganization {
                group: "个人//测试/".into(),
                tags: vec!["prod".into()],
                notes: "note".into(),
                folder_id: None,
            },
        );
        profiles.organization.insert(
            "root@b".into(),
            HostOrganization {
                group: "旧\\分组".into(),
                tags: vec![],
                notes: String::new(),
                folder_id: None,
            },
        );
        profiles.migrate_legacy_groups().unwrap();
        assert_eq!(profiles.organization("root@a").group, "个人/测试");
        assert_eq!(profiles.host_folder_path("root@a").as_deref(), Some("个人 / 测试"));
        assert_eq!(profiles.organization("root@a").tags, vec!["prod"]);
        assert!(profiles.organization("root@b").folder_id.is_some());
        assert_eq!(profiles.organization("root@b").group, "旧_分组");
        assert!(profiles.organization("root@c").folder_id.is_none());
        assert!(profiles.validate_folder_memberships().is_ok());
    }

    #[test]
    fn deeply_nested_folder_paths_roundtrip_beyond_the_legacy_group_length() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ssh_profiles.json");
        let mut profiles = profiles_with_hosts(&["root@long"]);
        let mut parent = None;
        for index in 0..MAX_FOLDER_DEPTH {
            let name = format!("level-{index:02}-{}", "x".repeat(90));
            parent = Some(profiles.create_folder(parent.as_deref(), &name).unwrap());
        }
        profiles.move_host("root@long", parent.as_deref()).unwrap();
        assert!(profiles.organization("root@long").group.chars().count() > 128);
        let expected = profiles.host_folder_path("root@long");
        profiles.save(&path).unwrap();
        let restored = SshProfiles::load(&path).unwrap();
        assert_eq!(restored.host_folder_path("root@long"), expected);
    }
}
