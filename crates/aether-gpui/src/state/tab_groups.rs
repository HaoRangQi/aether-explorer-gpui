//! 标签组的稳定身份与显示投影；浏览内容仍只由原 Tab 持有。
use super::Tab;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_GROUP: AtomicU64 = AtomicU64::new(1);
pub(crate) type GroupRef = Rc<RefCell<TabGroup>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum GroupColor {
    Grey,
    #[default]
    Blue,
    Green,
    Yellow,
    Orange,
    Red,
    Purple,
}
impl GroupColor {
    pub const ALL: [Self; 7] = [
        Self::Grey,
        Self::Blue,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Purple,
    ];
    pub fn value(self) -> u32 {
        match self {
            Self::Grey => 0x7c8796,
            Self::Blue => 0x487ed1,
            Self::Green => 0x318969,
            Self::Yellow => 0xc99624,
            Self::Orange => 0xd07638,
            Self::Red => 0xcc5555,
            Self::Purple => 0x9261ba,
        }
    }
    pub fn labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Grey => ("灰色", "Grey"),
            Self::Blue => ("蓝色", "Blue"),
            Self::Green => ("绿色", "Green"),
            Self::Yellow => ("黄色", "Yellow"),
            Self::Orange => ("橙色", "Orange"),
            Self::Red => ("红色", "Red"),
            Self::Purple => ("紫色", "Purple"),
        }
    }
}

#[derive(Debug)]
pub(crate) struct TabGroup {
    pub id: u64,
    pub name: String,
    pub color: GroupColor,
}
impl TabGroup {
    pub fn valid_name(name: &str) -> bool {
        !name.trim().is_empty()
            && name.trim().chars().count() <= 80
            && !name.chars().any(char::is_control)
    }
    pub fn new(name: &str, color: GroupColor) -> Option<GroupRef> {
        Self::valid_name(name).then(|| {
            Rc::new(RefCell::new(Self {
                id: NEXT_GROUP.fetch_add(1, Ordering::Relaxed),
                name: name.trim().into(),
                color,
            }))
        })
    }
}

pub(crate) fn group_id(tab: &Tab) -> Option<u64> {
    tab.group.as_ref().map(|group| group.borrow().id)
}

pub(crate) fn groups(tabs: &[Tab]) -> Vec<GroupRef> {
    let mut seen = HashSet::new();
    tabs.iter()
        .filter_map(|tab| tab.group.as_ref())
        .filter(|group| seen.insert(group.borrow().id))
        .cloned()
        .collect()
}

/// 成员连续排列，保持组第一次出现的顺序、成员顺序和活动标签身份。
pub(crate) fn normalize(tabs: &mut [Tab], active: &mut usize) {
    let Some(active_id) = tabs.get(*active).map(|tab| tab.id) else {
        return;
    };
    let mut first = HashMap::new();
    for (index, tab) in tabs.iter().enumerate() {
        if let Some(id) = group_id(tab) {
            first.entry(id).or_insert(index);
        }
    }
    let order: HashMap<_, _> = tabs
        .iter()
        .enumerate()
        .map(|(index, tab)| (tab.id, group_id(tab).map_or(index, |id| first[&id])))
        .collect();
    tabs.sort_by_key(|tab| order[&tab.id]);
    *active = tabs
        .iter()
        .position(|tab| tab.id == active_id)
        .expect("active tab retained");
}

pub(crate) fn assign(
    tabs: &mut [Tab],
    active: &mut usize,
    ids: &[u64],
    group: Option<GroupRef>,
) -> bool {
    let wanted: HashSet<_> = ids.iter().copied().collect();
    if wanted.is_empty()
        || wanted.len() != ids.len()
        || !wanted.iter().all(|id| tabs.iter().any(|tab| tab.id == *id))
    {
        return false;
    }
    for tab in tabs.iter_mut().filter(|tab| wanted.contains(&tab.id)) {
        tab.group = group.clone();
    }
    normalize(tabs, active);
    true
}

pub(crate) fn dissolve(tabs: &mut [Tab], id: u64) {
    for tab in tabs.iter_mut().filter(|tab| group_id(tab) == Some(id)) {
        tab.group = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabRow {
    Group {
        id: u64,
        start: usize,
        end: usize,
        count: usize,
    },
    Tab(usize),
}

pub(crate) fn rows(tabs: &[Tab], collapsed: &HashSet<u64>) -> Vec<TabRow> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < tabs.len() {
        if let Some(id) = group_id(&tabs[index]) {
            let start = index;
            while index < tabs.len() && group_id(&tabs[index]) == Some(id) {
                index += 1;
            }
            result.push(TabRow::Group {
                id,
                start,
                end: index,
                count: index - start,
            });
            if !collapsed.contains(&id) {
                result.extend((start..index).map(TabRow::Tab));
            }
        } else {
            result.push(TabRow::Tab(index));
            index += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests;
