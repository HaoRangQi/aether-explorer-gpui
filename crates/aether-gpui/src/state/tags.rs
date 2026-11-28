//! Shared built-in tag identities and display metadata; custom IDs remain verbatim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TagColor {
    pub id: &'static str,
    pub zh: &'static str,
    pub en: &'static str,
    pub rgb: u32,
}

pub const TAG_COLORS: [TagColor; 7] = [
    TagColor {
        id: "tag-red",
        zh: "红色",
        en: "Red",
        rgb: 0xff5f56,
    },
    TagColor {
        id: "tag-orange",
        zh: "橙色",
        en: "Orange",
        rgb: 0xffbd2e,
    },
    TagColor {
        id: "tag-yellow",
        zh: "黄色",
        en: "Yellow",
        rgb: 0xfcd430,
    },
    TagColor {
        id: "tag-green",
        zh: "绿色",
        en: "Green",
        rgb: 0x27c93f,
    },
    TagColor {
        id: "tag-blue",
        zh: "蓝色",
        en: "Blue",
        rgb: 0x007aff,
    },
    TagColor {
        id: "tag-purple",
        zh: "紫色",
        en: "Purple",
        rgb: 0xbf5af2,
    },
    TagColor {
        id: "tag-gray",
        zh: "灰色",
        en: "Gray",
        rgb: 0x8e8e93,
    },
];
