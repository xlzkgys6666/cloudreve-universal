//! Cloudreve 核心库
//!
//! 提供 Cloudreve API 封装、传输管理、备份同步、多服务器选路等功能。
//! 设计为无 UI 依赖，可被 Tauri 桌面端、Android 端、CLI 共享使用。

pub mod api;
pub mod auth;
pub mod backup;
pub mod crypto;
pub mod db;
pub mod endpoint;
pub mod error;
pub mod fs;
pub mod model;
pub mod transfer;
pub mod utils;

pub use error::{CoreError, Result};
pub use model::*;
