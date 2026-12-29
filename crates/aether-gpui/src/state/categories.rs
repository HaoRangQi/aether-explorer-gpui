//! 分类字典同时服务普通目录与全局类型结果。
pub(crate) mod scan;
use aether_core::FileEntry;

#[derive(Clone, Debug)]
pub(crate) struct Scope {
    pub return_location: aether_core::Location,
    pub root: std::path::PathBuf,
    pub stats: scan::Stats,
    pub stopped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Media,
    Documents,
    Creative,
    Archives,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Images,
    Video,
    Audio,
    Documents,
    Spreadsheets,
    Presentations,
    Pdf,
    Ebooks,
    Design,
    Models,
    Code,
    Fonts,
    Databases,
    Archives,
    DiskImages,
    Applications,
    Folders,
    Other,
}

pub struct Label {
    pub id: &'static str,
    pub zh: &'static str,
    pub en: &'static str,
    pub icon: &'static str,
    pub rgb: u32,
}

pub struct TypeInfo {
    pub label: Label,
    pub family: Family,
}

pub const FAMILIES: [Family; 5] = [
    Family::Media,
    Family::Documents,
    Family::Creative,
    Family::Archives,
    Family::Other,
];
pub const KINDS: [Kind; 18] = [
    Kind::Images,
    Kind::Video,
    Kind::Audio,
    Kind::Documents,
    Kind::Spreadsheets,
    Kind::Presentations,
    Kind::Pdf,
    Kind::Ebooks,
    Kind::Design,
    Kind::Models,
    Kind::Code,
    Kind::Fonts,
    Kind::Databases,
    Kind::Archives,
    Kind::DiskImages,
    Kind::Applications,
    Kind::Folders,
    Kind::Other,
];

const FAMILY_LABELS: [Label; 5] = [
    Label {
        id: "family-media",
        zh: "多媒体",
        en: "Media",
        icon: "perm_media",
        rgb: 0x80cba0,
    },
    Label {
        id: "family-documents",
        zh: "文档与阅读",
        en: "Documents & reading",
        icon: "description",
        rgb: 0x8dbbea,
    },
    Label {
        id: "family-creative",
        zh: "设计与开发",
        en: "Design & development",
        icon: "code",
        rgb: 0xc1a2e8,
    },
    Label {
        id: "family-archives",
        zh: "归档与应用",
        en: "Archives & apps",
        icon: "inventory_2",
        rgb: 0xe3bb7e,
    },
    Label {
        id: "family-other",
        zh: "文件夹与其他",
        en: "Folders & other",
        icon: "folder",
        rgb: 0xb5bab0,
    },
];

const TYPES: [TypeInfo; 18] = [
    TypeInfo {
        label: Label {
            id: "kind-images",
            zh: "图片",
            en: "Images",
            icon: "image",
            rgb: 0x80cba0,
        },
        family: Family::Media,
    },
    TypeInfo {
        label: Label {
            id: "kind-video",
            zh: "视频",
            en: "Video",
            icon: "movie",
            rgb: 0xf0ad86,
        },
        family: Family::Media,
    },
    TypeInfo {
        label: Label {
            id: "kind-audio",
            zh: "音频",
            en: "Audio",
            icon: "music_note",
            rgb: 0xc1a2e8,
        },
        family: Family::Media,
    },
    TypeInfo {
        label: Label {
            id: "kind-documents",
            zh: "文字文档",
            en: "Text documents",
            icon: "description",
            rgb: 0x8dbbea,
        },
        family: Family::Documents,
    },
    TypeInfo {
        label: Label {
            id: "kind-spreadsheets",
            zh: "电子表格",
            en: "Spreadsheets",
            icon: "table_chart",
            rgb: 0x80cba0,
        },
        family: Family::Documents,
    },
    TypeInfo {
        label: Label {
            id: "kind-presentations",
            zh: "演示文稿",
            en: "Presentations",
            icon: "slideshow",
            rgb: 0xf0ad86,
        },
        family: Family::Documents,
    },
    TypeInfo {
        label: Label {
            id: "kind-pdf",
            zh: "PDF 文档",
            en: "PDF documents",
            icon: "picture_as_pdf",
            rgb: 0xef9b9b,
        },
        family: Family::Documents,
    },
    TypeInfo {
        label: Label {
            id: "kind-ebooks",
            zh: "电子书",
            en: "Ebooks",
            icon: "menu_book",
            rgb: 0xdca1c4,
        },
        family: Family::Documents,
    },
    TypeInfo {
        label: Label {
            id: "kind-design",
            zh: "设计素材",
            en: "Design assets",
            icon: "palette",
            rgb: 0xdca1c4,
        },
        family: Family::Creative,
    },
    TypeInfo {
        label: Label {
            id: "kind-models",
            zh: "三维模型",
            en: "3D models",
            icon: "deployed_code",
            rgb: 0x92cbd0,
        },
        family: Family::Creative,
    },
    TypeInfo {
        label: Label {
            id: "kind-code",
            zh: "源代码",
            en: "Source code",
            icon: "code",
            rgb: 0x92cbd0,
        },
        family: Family::Creative,
    },
    TypeInfo {
        label: Label {
            id: "kind-fonts",
            zh: "字体",
            en: "Fonts",
            icon: "text_fields",
            rgb: 0xc1a2e8,
        },
        family: Family::Creative,
    },
    TypeInfo {
        label: Label {
            id: "kind-databases",
            zh: "数据库",
            en: "Databases",
            icon: "database",
            rgb: 0xc5ad96,
        },
        family: Family::Creative,
    },
    TypeInfo {
        label: Label {
            id: "kind-archives",
            zh: "压缩文件",
            en: "Archives",
            icon: "folder_zip",
            rgb: 0xe3bb7e,
        },
        family: Family::Archives,
    },
    TypeInfo {
        label: Label {
            id: "kind-disk-images",
            zh: "磁盘映像",
            en: "Disk images",
            icon: "hard_drive",
            rgb: 0xaab8ce,
        },
        family: Family::Archives,
    },
    TypeInfo {
        label: Label {
            id: "kind-applications",
            zh: "应用与安装包",
            en: "Apps & installers",
            icon: "apps",
            rgb: 0xc1a2e8,
        },
        family: Family::Archives,
    },
    TypeInfo {
        label: Label {
            id: "kind-folders",
            zh: "文件夹",
            en: "Folders",
            icon: "folder",
            rgb: 0x8dbbea,
        },
        family: Family::Other,
    },
    TypeInfo {
        label: Label {
            id: "kind-other",
            zh: "其他文件",
            en: "Other files",
            icon: "draft",
            rgb: 0xb5bab0,
        },
        family: Family::Other,
    },
];

impl Family {
    pub fn label(self) -> &'static Label {
        &FAMILY_LABELS[self as usize]
    }
}
impl Kind {
    pub fn info(self) -> &'static TypeInfo {
        &TYPES[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Family(Family),
    Kind(Kind),
}

impl Filter {
    pub fn label(self) -> &'static Label {
        match self {
            Self::Family(family) => family.label(),
            Self::Kind(kind) => &kind.info().label,
        }
    }
    pub fn matches_kind(self, kind: Kind) -> bool {
        match self {
            Self::Family(family) => kind.info().family == family,
            Self::Kind(wanted) => wanted == kind,
        }
    }
    pub fn matches(self, entry: &FileEntry) -> bool {
        self.matches_kind(classify(entry))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts([usize; 18]);
impl Counts {
    pub fn add(&mut self, entry: &FileEntry) {
        self.add_kind(classify(entry));
    }
    pub fn add_kind(&mut self, kind: Kind) {
        self.0[kind as usize] += 1;
    }
    pub fn count(&self, filter: Filter) -> usize {
        KINDS
            .iter()
            .filter(|kind| filter.matches_kind(**kind))
            .map(|kind| self.0[*kind as usize])
            .sum()
    }
    pub fn total(&self) -> usize {
        self.0.iter().sum()
    }
    pub fn from_entries(entries: &[FileEntry]) -> Self {
        let mut counts = Self::default();
        for entry in entries {
            counts.add(entry);
        }
        counts
    }
}

pub fn classify(entry: &FileEntry) -> Kind {
    // 常见的小写扩展直接借用。只有包含大写 ASCII 的名称才需要副本。
    fn lowercase(value: &str) -> std::borrow::Cow<'_, str> {
        if value.bytes().any(|b| b.is_ascii_uppercase()) {
            value.to_ascii_lowercase().into()
        } else {
            value.into()
        }
    }
    let extension = lowercase(entry.extension().and_then(|ext| ext.to_str()).unwrap_or(""));
    // Finder treats these directory suffixes as packages, not ordinary folders.
    if matches!(extension.as_ref(), "app" | "pkg") {
        return Kind::Applications;
    }
    if extension == "sparsebundle" {
        return Kind::DiskImages;
    }
    match extension.as_ref() {
        "pages" | "rtfd" => return Kind::Documents,
        "numbers" => return Kind::Spreadsheets,
        "key" => return Kind::Presentations,
        _ => {}
    }
    if entry.is_dir {
        return Kind::Folders;
    }
    match extension.as_ref() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "heif" | "svg" | "svgz" | "avif"
        | "bmp" | "tif" | "tiff" | "ico" | "icns" | "jxl" | "dng" | "raw" | "cr2" | "cr3"
        | "nef" | "arw" | "orf" | "raf" => Kind::Images,
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "mpg" | "mpeg" | "wmv" | "flv" | "mts"
        | "m2ts" | "3gp" => Kind::Video,
        "mp3" | "wav" | "m4a" | "flac" | "aac" | "ogg" | "opus" | "aiff" | "aif" | "alac"
        | "wma" | "mid" | "midi" => Kind::Audio,
        "txt" | "md" | "markdown" | "rst" | "rtf" | "rtfd" | "doc" | "docx" | "odt" | "pages"
        | "tex" | "log" => Kind::Documents,
        "xls" | "xlsx" | "xlsm" | "xlsb" | "ods" | "csv" | "tsv" | "numbers" => Kind::Spreadsheets,
        "ppt" | "pptx" | "pps" | "ppsx" | "odp" | "key" => Kind::Presentations,
        "pdf" => Kind::Pdf,
        "epub" | "mobi" | "azw" | "azw3" | "djvu" | "fb2" | "cbz" | "cbr" => Kind::Ebooks,
        "psd" | "psb" | "ai" | "eps" | "sketch" | "fig" | "xd" | "afdesign" | "afphoto"
        | "afpub" | "indd" | "idml" | "kra" | "procreate" | "ase" | "aseprite" => Kind::Design,
        "blend" | "obj" | "fbx" | "gltf" | "glb" | "stl" | "usdz" | "usd" | "dae" | "3ds"
        | "c4d" | "max" => Kind::Models,
        "rs" | "go" | "py" | "pyw" | "js" | "jsx" | "ts" | "tsx" | "c" | "h" | "cpp" | "cc"
        | "cxx" | "hpp" | "m" | "mm" | "swift" | "java" | "kt" | "kts" | "cs" | "fs" | "rb"
        | "php" | "lua" | "gd" | "html" | "htm" | "css" | "scss" | "sass" | "less" | "vue"
        | "svelte" | "json" | "jsonl" | "yaml" | "yml" | "toml" | "xml" | "ini" | "conf" | "sh"
        | "zsh" | "bash" | "fish" | "ps1" | "bat" | "cmd" | "r" | "sql" | "ipynb" | "ex"
        | "exs" | "erl" | "clj" | "dart" | "lock" | "env" | "gitignore" => Kind::Code,
        "ttf" | "otf" | "ttc" | "woff" | "woff2" | "dfont" => Kind::Fonts,
        "db" | "sqlite" | "sqlite3" | "mdb" | "accdb" | "realm" | "duckdb" => Kind::Databases,
        "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "7z" | "rar" | "zst" | "lz" | "lzma"
        | "tbz2" | "txz" => Kind::Archives,
        "dmg" | "iso" | "img" | "sparseimage" | "vhd" | "vhdx" | "vmdk" | "qcow2" => {
            Kind::DiskImages
        }
        "exe" | "msi" | "deb" | "rpm" | "apk" | "ipa" | "appimage" => Kind::Applications,
        _ => match lowercase(&entry.display_name).as_ref() {
            "dockerfile" | "makefile" | "justfile" | "gemfile" | ".gitignore" | ".env" => {
                Kind::Code
            }
            "readme" | "license" | "changelog" => Kind::Documents,
            _ => Kind::Other,
        },
    }
}
