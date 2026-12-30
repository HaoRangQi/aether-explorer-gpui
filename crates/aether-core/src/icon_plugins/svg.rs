//! 与皮肤共用静态几何校验，错误沿用插件宿主的分类。
pub(crate) use aether_skin::svg::hex_color;
pub(crate) fn validate(source: &str) -> crate::Result<()> {
    aether_skin::svg::validate(source).map_err(crate::plugins::invalid)
}
