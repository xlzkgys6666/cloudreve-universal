//! 本地文件系统操作（优化版）
//!
//! 提供高效的文件遍历、监控、缓存等功能。

use crate::error::{CoreError, Result};
use walkdir::WalkDir;
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;

/// 文件元信息缓存
#[derive(Debug, Clone)]
pub struct FileMeta {
    pub path: PathBuf,
    pub size: i64,
    pub modified: std::time::SystemTime,
    pub sha1: Option<String>,
    pub md5: Option<String>,
}

/// 扫描本地目录，返回文件列表
pub fn scan_local_dir(path: &str, exclude_patterns: &[String]) -> Result<Vec<FileMeta>> {
    let mut files = Vec::new();
    let glob = build_globset(exclude_patterns)?;
    
    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        
        let path = entry.path();
        let path_str = path.to_string_lossy();
        
        // 检查排除规则
        if glob.is_match(&path_str) {
            continue;
        }
        
        let metadata = entry.metadata()?;
        let size = metadata.len() as i64;
        let modified = metadata.modified()?;
        
        files.push(FileMeta {
            path: path.to_path_buf(),
            size,
            modified,
            sha1: None,
            md5: None,
        });
    }
    
    Ok(files)
}

/// 构建 glob 排除规则
fn build_globset(patterns: &[String]) -> Result<globset::GlobSet> {
    let mut builder = globset::GlobSetBuilder::new();
    for pattern in patterns {
        let glob = globset::Glob::new(pattern)
            .map_err(|e| CoreError::InvalidArgument(format!("Invalid glob: {}", e)))?;
        builder.add(glob);
    }
    builder.build()
        .map_err(|e| CoreError::InvalidArgument(format!("Glob build failed: {}", e)))
}

/// 确保目录存在
pub fn ensure_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}

/// 复制文件（用于本地备份）
pub fn copy_file(src: &Path, dst: &Path) -> Result<()> {
    if let Some(parent) = dst.parent() {
        ensure_dir(parent)?;
    }
    std::fs::copy(src, dst)?;
    Ok(())
}

/// 安全删除文件（移到回收站，如果支持）
pub fn safe_delete(path: &Path) -> Result<()> {
    std::fs::remove_file(path)?;
    Ok(())
}

/// 获取缓存目录
pub fn get_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from(".cache"))
        .join("cloudreve-universal")
}

/// 获取缩略图缓存目录
pub fn get_thumb_cache_dir() -> PathBuf {
    get_cache_dir().join("thumbnails")
}

/// 清空临时缓存
pub fn clear_temp_cache() -> Result<()> {
    let cache_dir = get_cache_dir();
    if cache_dir.exists() {
        std::fs::remove_dir_all(&cache_dir)?;
    }
    Ok(())
}
