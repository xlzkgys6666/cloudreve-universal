//! 工具函数

use std::path::Path;

/// 格式化文件大小（人类可读）
pub fn format_size(size: i64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
    if size < 0 {
        return "-".to_string();
    }
    if size == 0 {
        return "0 B".to_string();
    }
    let mut size = size as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    format!("{:.2} {}", size, UNITS[unit_idx])
}

/// 格式化传输速度
pub fn format_speed(bytes_per_sec: i64) -> String {
    if bytes_per_sec <= 0 {
        return "0 B/s".to_string();
    }
    format_size(bytes_per_sec) + "/s"
}

/// 计算预计剩余时间（秒）
pub fn eta_seconds(total: i64, completed: i64, speed: i64) -> Option<i64> {
    if speed <= 0 {
        return None;
    }
    let remaining = total - completed;
    if remaining <= 0 {
        return Some(0);
    }
    Some(remaining / speed)
}

/// 格式化时间（秒 → HH:MM:SS）
pub fn format_duration(seconds: i64) -> String {
    if seconds < 0 {
        return "--:--".to_string();
    }
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, minutes, secs)
    } else {
        format!("{:02}:{:02}", minutes, secs)
    }
}

/// 从路径获取文件名
pub fn get_filename(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string()
}

/// 拼接路径
pub fn join_path(base: &str, name: &str) -> String {
    let base = base.trim_end_matches('/');
    let name = name.trim_start_matches('/');
    format!("{}/{}", base, name)
}

/// 规范化路径（去除多余斜杠）
pub fn normalize_path(path: &str) -> String {
    let mut result = path.replace("//", "/");
    while result.contains("//") {
        result = result.replace("//", "/");
    }
    if result.len() > 1 {
        result.trim_end_matches('/').to_string()
    } else {
        result
    }
}

/// 检查路径是否在允许的范围内（防止路径遍历）
pub fn is_safe_path(base: &str, path: &str) -> bool {
    let normalized = normalize_path(path);
    !normalized.contains("..")
        && (normalized.starts_with(base) || normalized == base || base == "/")
}

/// 从 MIME 类型判断文件类型图标
pub fn file_type_from_mime(mime: &str) -> &'static str {
    if mime.starts_with("image/") {
        "image"
    } else if mime.starts_with("video/") {
        "video"
    } else if mime.starts_with("audio/") {
        "audio"
    } else if mime.contains("pdf") {
        "pdf"
    } else if mime.contains("zip") || mime.contains("rar") || mime.contains("7z") {
        "archive"
    } else if mime.contains("text/") || mime.contains("json") || mime.contains("xml") || mime.contains("javascript") {
        "text"
    } else if mime.contains("spreadsheet") || mime.contains("excel") || mime.contains("csv") {
        "spreadsheet"
    } else if mime.contains("document") || mime.contains("word") || mime.contains("presentation") || mime.contains("powerpoint") {
        "document"
    } else {
        "file"
    }
}

/// 生成简短 ID（8 字符）
pub fn short_id() -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..8)
        .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1024), "1.00 KB");
        assert_eq!(format_size(1024 * 1024), "1.00 MB");
        assert_eq!(format_size(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path("//a//b//"), "/a/b");
        assert_eq!(normalize_path("/a/b/c"), "/a/b/c");
    }
}
