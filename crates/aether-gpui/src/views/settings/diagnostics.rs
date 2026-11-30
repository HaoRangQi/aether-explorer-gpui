use super::*;

impl Explorer {
    pub(super) fn render_diagnostics(&self, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_col().gap_4()
            .child(self.section_title("文件访问权限", "File access"))
            .child(div().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(tr("macOS 会保护部分目录。仅在需要访问这些目录时授予完整磁盘访问权限。")))
            .child(div().flex().flex_wrap().gap_2()
                .child(MaterialButton::new("check-permission").variant(ButtonVariant::Tonal).child(tr("检查权限状态"))
                    .on_click(cx.listener(|this,_,_,cx| {
                        let home=this.paths.home.clone();
                        this.job(move||Ok(aether_platform_macos::permissions::full_disk_access(&home)),|this,result,cx|match result {
                            Ok(status)=>{
                                use aether_platform_macos::permissions::FullDiskAccessStatus;
                                this.show_notice(tr(match status.status {FullDiskAccessStatus::Granted=>"完整磁盘访问：已授权",FullDiskAccessStatus::Denied=>"完整磁盘访问：未授权",FullDiskAccessStatus::Unknown=>"完整磁盘访问：无法确定"}), cx);
                            },Err(error)=>this.error=Some(error)
                        },cx);
                    })))
                .child(MaterialButton::new("open-privacy").variant(ButtonVariant::Outlined).child(tr("打开系统隐私设置"))
                    .on_click(cx.listener(|this,_,_,cx|this.job(||aether_platform_macos::permissions::open_full_disk_access_settings().map_err(|e|e.to_string()),|this,result,_|if let Err(error)=result{this.error=Some(error)},cx)))))
            .child(self.section_title("诊断", "Diagnostics"))
            .child(self.setting_switch("enableDevTools","显示性能诊断","在状态栏显示当前目录、任务和窗口诊断数据。",cx))
            .child(MaterialButton::new("open-logs").variant(ButtonVariant::Text).icon(icon("folder_open")).child(tr("打开日志目录"))
                .on_click(cx.listener(|this,_,_,cx| {
                    let path=this.paths.logs.clone();
                    this.job(move||aether_platform_macos::workspace::open(&path).map_err(|e|e.to_string()),|this,result,_|if let Err(error)=result{this.error=Some(error)},cx);
                })))
            .child(MaterialButton::new("copy-diagnostics").variant(ButtonVariant::Text).icon(icon("content_copy")).child(tr("复制诊断信息"))
                .on_click(cx.listener(|this,_,_,cx| {
                    let text=format!("Aether Explorer GPUI {}\nOS: macOS\nArch: {}\nGPUI Kit: 0.11.0\nMaterial: 0.3.0\nProfile schema: 1\nTasks: {}\nWindows: {}\nMode: {}\nLocale: {}",
                        env!("CARGO_PKG_VERSION"),std::env::consts::ARCH,this.services.tasks.snapshot().len(),cx.windows().len(),this.settings.string("mode"),this.settings.string("language"));
                    if let Err(error)=this.native_clipboard.borrow_mut().write_text(&text){this.error=Some(error.to_string())}else{this.show_notice(tr("诊断信息已复制"), cx)}cx.notify();
                })))
            .child(MaterialButton::new("clear-thumbnails").variant(ButtonVariant::Outlined).icon(icon("cleaning_services")).child(tr("清理缩略图缓存"))
                .on_click(cx.listener(|this,_,_,cx| {
                    let thumbnails=this.services.thumbnails.clone();
                    this.job(move||thumbnails.clear_cache().map_err(|e|e.to_string()),|this,result,cx|match result {
                        Ok(_)=>{this.show_notice(tr("缩略图缓存已清理"), cx); this.clear_visual_cache(cx);},Err(error)=>this.error=Some(error)
                    },cx);
                })))
            .into_any_element()
    }
}
