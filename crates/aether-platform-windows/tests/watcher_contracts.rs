#![cfg(not(windows))]
// Windows 下由平台 crate 的 unit tests 执行；其他主机复用同一源码验证锁合同。
#[allow(dead_code)]
#[path = "../src/watcher.rs"]
mod watcher;
