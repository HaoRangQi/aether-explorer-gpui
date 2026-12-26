use super::*;

impl Explorer {
    pub(super) fn sidebar_catalog(&self, all: bool) -> Vec<SidebarGroup> {
        let local = |suffix: &str| Location::Local(self.paths.home.join(suffix));
        let favorites = vec![
            SidebarRow::action(
                "sidebar-home",
                "home",
                self.t("首页", "Home"),
                Destination::Home,
            ),
            SidebarRow::place(
                ("place", 0usize),
                "favorites",
                "star",
                self.t("收藏", "Favorites"),
                Location::Collection(CollectionId::Favorites),
            ),
            SidebarRow::place(
                ("place", 1usize),
                "recent",
                "history",
                self.t("最近使用", "Recents"),
                Location::Collection(CollectionId::Recent),
            ),
            SidebarRow::place(
                ("place", 2usize),
                "home-directory",
                "home",
                self.t("个人目录", "Home"),
                local(""),
            ),
            SidebarRow::place(
                ("place", 3usize),
                "desktop",
                "desktop_windows",
                self.t("桌面", "Desktop"),
                local("Desktop"),
            ),
            SidebarRow::place(
                ("place", 4usize),
                "downloads",
                "download",
                self.t("下载", "Downloads"),
                local("Downloads"),
            ),
            SidebarRow::place(
                ("place", 5usize),
                "documents",
                "description",
                self.t("文稿", "Documents"),
                local("Documents"),
            ),
            SidebarRow::place(
                ("place", 6usize),
                "pictures",
                "image",
                self.t("图片", "Pictures"),
                local("Pictures"),
            ),
            #[cfg(target_os = "macos")]
            SidebarRow::place(
                ("place", 9usize),
                "applications",
                "apps",
                self.t("应用程序", "Applications"),
                Location::Local("/Applications".into()),
            ),
        ];
        let locations = vec![
            #[cfg(target_os = "macos")]
            SidebarRow::place(
                ("place", 7usize),
                "icloud",
                "cloud",
                self.t("iCloud 云盘", "iCloud Drive"),
                local("Library/Mobile Documents/com~apple~CloudDocs"),
            ),
            #[cfg(target_os = "macos")]
            SidebarRow::place(
                ("place", 8usize),
                "trash",
                "delete",
                self.t("废纸篓", "Trash"),
                local(".Trash"),
            ),
            #[cfg(windows)]
            SidebarRow::action(
                "trash",
                "delete",
                self.t("回收站", "Recycle Bin"),
                Destination::RecycleBin,
            ),
        ];
        let mut tags = TAG_COLORS
            .iter()
            .map(|tag| SidebarRow {
                id: SharedString::from(tag.id).into(),
                key: tag.id.to_owned(),
                label: self.t(tag.zh, tag.en),
                mark: Mark::Color(tag),
                destination: Destination::Location(Location::Collection(CollectionId::Tag(TagId(
                    tag.id.into(),
                )))),
            })
            .collect::<Vec<_>>();
        tags.push(SidebarRow {
            id: "tag-all".into(),
            key: "tag-all".into(),
            label: self.t("所有标签…", "All tags…"),
            mark: Mark::AllTags,
            destination: Destination::AllTags,
        });
        if self.sidebar.all_tags_open || all {
            tags.extend(
                model::custom_tags(&self.sidebar.tags)
                    .into_iter()
                    .map(|tag| SidebarRow {
                        id: SharedString::from(format!("custom-tag:{tag}")).into(),
                        key: format!("custom-tag:{tag}"),
                        label: tag.clone(),
                        mark: Mark::Tag,
                        destination: Destination::Location(Location::Collection(
                            CollectionId::Tag(TagId(tag)),
                        )),
                    }),
            );
        }
        let devices = self.sidebar_devices();
        let mut remote = vec![SidebarRow::action(
            "remote",
            "cloud",
            self.t("连接服务器", "Connect to server"),
            Destination::Remote,
        )];
        remote.extend(
            self.remote_connections
                .iter()
                .filter(|c| c.enabled)
                .take(4)
                .enumerate()
                .map(|(index, connection)| {
                    SidebarRow::place(
                        ("saved-remote", index),
                        &format!("remote:{}", connection.id),
                        crate::views::dialogs::protocol_icon(connection.protocol),
                        if self
                            .remote_connections
                            .iter()
                            .any(|other| other.id != connection.id && other.name == connection.name)
                        {
                            format!("{} · {}", connection.name, connection.host)
                        } else {
                            connection.name.clone()
                        },
                        Location::Remote {
                            connection: aether_core::ConnectionId(connection.id.clone()),
                            path: connection.base_path.clone(),
                        },
                    )
                }),
        );
        vec![
            SidebarGroup {
                section: Section::Favorites,
                rows: favorites,
            },
            SidebarGroup {
                section: Section::Types,
                rows: self.category_sidebar_rows(all),
            },
            SidebarGroup {
                section: Section::Locations,
                rows: locations,
            },
            SidebarGroup {
                section: Section::Tags,
                rows: tags,
            },
            SidebarGroup {
                section: Section::Devices,
                rows: devices,
            },
            SidebarGroup {
                section: Section::Remote,
                rows: remote,
            },
        ]
    }

    fn sidebar_devices(&self) -> Vec<SidebarRow> {
        let mut rows = vec![
            #[cfg(target_os = "macos")]
            SidebarRow::place(
                "computer",
                "computer",
                "hard_drive",
                "Macintosh HD".into(),
                Location::Local("/".into()),
            ),
        ];
        #[cfg(windows)]
        rows.extend(self.volumes.iter().map(|volume| {
            let key = format!("drive:{}", volume.name);
            SidebarRow::place(
                key.clone(),
                &key,
                "hard_drive",
                volume.name.clone(),
                Location::Local(volume.path.clone()),
            )
        }));
        rows.push(SidebarRow::action(
            "volumes",
            "usb",
            self.t("外置磁盘", "External volumes"),
            Destination::ExternalVolumes,
        ));
        rows
    }
}
