use super::objects::ObjectInfo;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ObjectBrowser {
    pub prefix: String,
    pub parent_prefix: Option<String>,
    pub entries: Vec<ObjectBrowserEntry>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ObjectBrowserEntry {
    pub kind: BrowserEntryKind,
    pub name: String,
    pub key: String,
    pub size: i64,
    pub e_tag: String,
    pub last_modified: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BrowserEntryKind {
    Folder,
    File,
}

pub fn build_browser_view(prefix: &str, objects: Vec<ObjectInfo>) -> ObjectBrowser {
    let prefix = normalize_directory_prefix(prefix);
    let mut folders = BTreeSet::new();
    let mut files = Vec::new();

    for object in objects {
        let Some(rest) = object.key.strip_prefix(&prefix) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        if let Some((folder, _)) = rest.split_once('/') {
            folders.insert(folder.to_string());
        } else {
            let name = rest.to_string();
            files.push(file_entry(&name, object));
        }
    }

    let mut entries = folders
        .into_iter()
        .map(|name| folder_entry(&prefix, &name))
        .collect::<Vec<_>>();
    files.sort_by(|left, right| left.name.cmp(&right.name));
    entries.extend(files);

    ObjectBrowser {
        parent_prefix: parent_prefix(&prefix),
        prefix,
        entries,
    }
}

pub fn normalize_directory_prefix(prefix: &str) -> String {
    let prefix = prefix.trim_start_matches('/');
    if prefix.is_empty() || prefix.ends_with('/') {
        prefix.to_string()
    } else {
        format!("{prefix}/")
    }
}

fn folder_entry(prefix: &str, name: &str) -> ObjectBrowserEntry {
    ObjectBrowserEntry {
        kind: BrowserEntryKind::Folder,
        name: name.to_string(),
        key: format!("{prefix}{name}/"),
        size: 0,
        e_tag: String::new(),
        last_modified: String::new(),
    }
}

fn file_entry(name: &str, object: ObjectInfo) -> ObjectBrowserEntry {
    ObjectBrowserEntry {
        kind: BrowserEntryKind::File,
        name: name.to_string(),
        key: object.key,
        size: object.size,
        e_tag: object.e_tag,
        last_modified: object.last_modified,
    }
}

fn parent_prefix(prefix: &str) -> Option<String> {
    let trimmed = prefix.trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    Some(
        trimmed
            .rsplit_once('/')
            .map(|(parent, _)| format!("{parent}/"))
            .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::{BrowserEntryKind, build_browser_view};
    use crate::services::objects::ObjectInfo;

    #[test]
    fn browser_view_groups_objects_into_current_level_entries() {
        let objects = vec![
            ObjectInfo::new("dir/large.zip", 10, Some("\"a\""), None, None),
            ObjectInfo::new("dir/nested/a.txt", 20, Some("\"b\""), None, None),
            ObjectInfo::new("plain.txt", 30, Some("\"c\""), None, None),
        ];

        let browser = build_browser_view("", objects);

        assert_eq!("", browser.prefix);
        assert_eq!(None, browser.parent_prefix);
        assert_eq!(2, browser.entries.len());
        assert_eq!(BrowserEntryKind::Folder, browser.entries[0].kind);
        assert_eq!("dir", browser.entries[0].name);
        assert_eq!("dir/", browser.entries[0].key);
        assert_eq!(BrowserEntryKind::File, browser.entries[1].kind);
        assert_eq!("plain.txt", browser.entries[1].name);
    }

    #[test]
    fn browser_view_enters_nested_prefix() {
        let objects = vec![
            ObjectInfo::new("dir/large.zip", 10, Some("\"a\""), None, None),
            ObjectInfo::new("dir/nested/a.txt", 20, Some("\"b\""), None, None),
        ];

        let browser = build_browser_view("dir/", objects);

        assert_eq!("dir/", browser.prefix);
        assert_eq!(Some("".to_string()), browser.parent_prefix);
        assert_eq!(2, browser.entries.len());
        assert_eq!("dir/nested/", browser.entries[0].key);
        assert_eq!("large.zip", browser.entries[1].name);
    }
}
