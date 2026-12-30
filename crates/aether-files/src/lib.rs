//! 文件与目录能力。窗口和命令行都依赖这里，反向依赖禁止。
pub mod domain;
pub mod fs;
pub mod os;
pub use domain::*;
