use gxml_render::{GxmlDocument, GxmlNode, components};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropPosition {
    Inside,
    Before,
    After,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineRow {
    pub uid: u64,
    pub depth: usize,
    pub tag: String,
    pub title: String,
    pub accepts_children: bool,
    pub has_children: bool,
}

pub fn build_outline(root: &GxmlNode) -> Vec<OutlineRow> {
    build_outline_with_collapsed(root, &HashSet::new())
}

pub fn build_outline_with_collapsed(
    root: &GxmlNode,
    collapsed: &HashSet<u64>,
) -> Vec<OutlineRow> {
    let mut rows = Vec::new();
    fn visit(
        node: &GxmlNode,
        depth: usize,
        collapsed: &HashSet<u64>,
        out: &mut Vec<OutlineRow>,
    ) {
        out.push(OutlineRow {
            uid: node.uid,
            depth,
            tag: node.tag.clone(),
            title: node.display_title(),
            accepts_children: components::accepts_children(&node.tag),
            has_children: !node.children.is_empty(),
        });
        if !collapsed.contains(&node.uid) {
            for child in &node.children {
                visit(child, depth + 1, collapsed, out);
            }
        }
    }
    visit(root, 0, collapsed, &mut rows);
    rows
}

pub fn breadcrumbs_for_uid(root: &GxmlNode, target_uid: u64) -> Vec<(u64, String)> {
    fn walk(node: &GxmlNode, target_uid: u64, acc: &mut Vec<(u64, String)>) -> bool {
        acc.push((node.uid, node.display_title()));
        if node.uid == target_uid {
            return true;
        }
        for child in &node.children {
            if walk(child, target_uid, acc) {
                return true;
            }
        }
        acc.pop();
        false
    }
    let mut path = Vec::new();
    walk(root, target_uid, &mut path);
    path
}

pub fn find_parent_uid(root: &GxmlNode, child_uid: u64) -> Option<u64> {
    for child in &root.children {
        if child.uid == child_uid {
            return Some(root.uid);
        }
        if let Some(found) = find_parent_uid(child, child_uid) {
            return Some(found);
        }
    }
    None
}

pub fn is_descendant(root: &GxmlNode, ancestor_uid: u64, candidate_uid: u64) -> bool {
    let Some(ancestor) = root.find_by_uid(ancestor_uid) else {
        return false;
    };
    ancestor.find_by_uid(candidate_uid).is_some()
}

pub fn node_count(root: &GxmlNode) -> usize {
    1 + root.children.iter().map(node_count).sum::<usize>()
}

/// Insert a new node relative to `target_uid`.
/// If `target_uid` accepts children, it is appended inside; otherwise inserted after `target_uid`
/// in its parent container. Returns the inserted node's `uid`.
pub fn insert_near_target(doc: &mut GxmlDocument, target_uid: u64, new_node: GxmlNode) -> u64 {
    let inserted_uid = new_node.uid;
    let accepts = doc
        .find_by_uid(target_uid)
        .is_some_and(|n| components::accepts_children(&n.tag));

    if accepts {
        if let Some(parent) = doc.find_by_uid_mut(target_uid) {
            parent.children.push(new_node);
            return inserted_uid;
        }
    } else if let Some(parent_uid) = find_parent_uid(&doc.root, target_uid)
        && let Some(parent) = doc.find_by_uid_mut(parent_uid)
    {
        let idx = parent
            .children
            .iter()
            .position(|c| c.uid == target_uid)
            .map(|i| i + 1)
            .unwrap_or(parent.children.len());
        parent.children.insert(idx, new_node);
        return inserted_uid;
    }

    doc.root.children.push(new_node);
    inserted_uid
}

pub fn remove_node(root: &mut GxmlNode, uid: u64) -> Option<GxmlNode> {
    if let Some(pos) = root.children.iter().position(|c| c.uid == uid) {
        return Some(root.children.remove(pos));
    }
    for child in &mut root.children {
        if let Some(found) = remove_node(child, uid) {
            return Some(found);
        }
    }
    None
}

/// Delete a non-root node and return a suggested next selection UID (sibling or parent).
pub fn delete_node(doc: &mut GxmlDocument, uid: u64) -> Option<u64> {
    if doc.root.uid == uid {
        return None;
    }
    let parent_uid = find_parent_uid(&doc.root, uid)?;
    let next_uid = doc
        .find_by_uid(parent_uid)
        .and_then(|parent| {
            let pos = parent.children.iter().position(|c| c.uid == uid)?;
            if pos + 1 < parent.children.len() {
                Some(parent.children[pos + 1].uid)
            } else if pos > 0 {
                Some(parent.children[pos - 1].uid)
            } else {
                Some(parent_uid)
            }
        })
        .unwrap_or(doc.root.uid);

    remove_node(&mut doc.root, uid)?;
    Some(next_uid)
}

/// Move an existing node relative to `target_uid`. Prevents moving root or creating cycles.
pub fn move_node(
    doc: &mut GxmlDocument,
    source_uid: u64,
    target_uid: u64,
    position: DropPosition,
) -> bool {
    if source_uid == doc.root.uid
        || source_uid == target_uid
        || is_descendant(&doc.root, source_uid, target_uid)
    {
        return false;
    }

    let effective_pos = if position == DropPosition::Inside
        && !doc
            .find_by_uid(target_uid)
            .is_some_and(|n| components::accepts_children(&n.tag))
    {
        DropPosition::After
    } else {
        position
    };

    let Some(moving) = remove_node(&mut doc.root, source_uid) else {
        return false;
    };

    match effective_pos {
        DropPosition::Inside => {
            if let Some(dest) = doc.find_by_uid_mut(target_uid) {
                dest.children.push(moving);
                return true;
            }
        }
        DropPosition::Before | DropPosition::After => {
            if let Some(parent_uid) = find_parent_uid(&doc.root, target_uid)
                && let Some(parent) = doc.find_by_uid_mut(parent_uid)
            {
                let base_idx = parent
                    .children
                    .iter()
                    .position(|c| c.uid == target_uid)
                    .unwrap_or(parent.children.len());
                let insert_idx = if effective_pos == DropPosition::After {
                    (base_idx + 1).min(parent.children.len())
                } else {
                    base_idx
                };
                parent.children.insert(insert_idx, moving);
                return true;
            }
        }
    }

    doc.root.children.push(moving);
    true
}

/// Duplicate a non-root node immediately after itself with fresh UIDs and unique `id`s.
pub fn duplicate_node(doc: &mut GxmlDocument, uid: u64) -> Option<u64> {
    if uid == doc.root.uid {
        return None;
    }
    let parent_uid = find_parent_uid(&doc.root, uid)?;
    let existing_ids = collect_ids(&doc.root);
    let mut clone = doc.find_by_uid(uid)?.clone();
    clone.reassign_uids();
    deduplicate_ids(&mut clone, &existing_ids);
    let new_uid = clone.uid;

    let parent = doc.find_by_uid_mut(parent_uid)?;
    let pos = parent.children.iter().position(|c| c.uid == uid)?;
    parent.children.insert(pos + 1, clone);
    Some(new_uid)
}

/// Wrap a non-root node in a new container (`VStack`, `HStack`, `Div`, `GroupBox`, `Scrollable`).
pub fn wrap_node(doc: &mut GxmlDocument, uid: u64, wrapper_tag: &str) -> Option<u64> {
    if uid == doc.root.uid {
        return None;
    }
    let parent_uid = find_parent_uid(&doc.root, uid)?;
    let parent = doc.find_by_uid_mut(parent_uid)?;
    let pos = parent.children.iter().position(|c| c.uid == uid)?;
    let inner = parent.children.remove(pos);

    let mut wrapper = GxmlNode::new(wrapper_tag);
    match wrapper_tag {
        "VStack" | "HStack" | "Div" => wrapper.set_attr("gap", "12"),
        "GroupBox" => wrapper.set_attr("title", "Group"),
        _ => {}
    }
    let wrapper_uid = wrapper.uid;
    wrapper.children.push(inner);
    parent.children.insert(pos, wrapper);
    Some(wrapper_uid)
}

/// Shift a node up (`-1`) or down (`+1`) within its parent's children.
pub fn reorder_sibling(doc: &mut GxmlDocument, uid: u64, delta: isize) -> bool {
    if uid == doc.root.uid {
        return false;
    }
    let Some(parent_uid) = find_parent_uid(&doc.root, uid) else {
        return false;
    };
    let Some(parent) = doc.find_by_uid_mut(parent_uid) else {
        return false;
    };
    let Some(pos) = parent.children.iter().position(|c| c.uid == uid) else {
        return false;
    };
    let target = pos as isize + delta;
    if target < 0 || target as usize >= parent.children.len() {
        return false;
    }
    parent.children.swap(pos, target as usize);
    true
}

fn collect_ids(node: &GxmlNode) -> HashSet<String> {
    let mut set = HashSet::new();
    fn visit(n: &GxmlNode, out: &mut HashSet<String>) {
        if let Some(id) = n.id() {
            out.insert(id.to_owned());
        }
        for c in &n.children {
            visit(c, out);
        }
    }
    visit(node, &mut set);
    set
}

fn deduplicate_ids(node: &mut GxmlNode, used: &HashSet<String>) {
    let mut seen = used.clone();
    fn visit(n: &mut GxmlNode, seen: &mut HashSet<String>) {
        if let Some(id) = n.id().map(str::to_owned) {
            let mut candidate = format!("{id}_copy");
            let mut n_idx = 2;
            while seen.contains(&candidate) {
                candidate = format!("{id}_copy_{n_idx}");
                n_idx += 1;
            }
            seen.insert(candidate.clone());
            n.set_attr("id", candidate);
        }
        for c in &mut n.children {
            visit(c, seen);
        }
    }
    visit(node, &mut seen);
}
