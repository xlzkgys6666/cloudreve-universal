use thiserror::Error;

pub type Result<T> = std::result::Result<T, CoreError>;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("网络请求失败: {0}")]
    Network(#[from] reqwest::Error),

    #[error("HTTP 错误: {status} - {body}")]
    Http { status: u16, body: String },

    #[error("API 错误: {code} - {message}")]
    Api { code: u16, message: String },

    #[error("序列化/反序列化失败: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("加密/解密失败: {0}")]
    Crypto(String),

    #[error("认证失败: {0}")]
    Auth(String),

    #[error("文件未找到: {0}")]
    FileNotFound(String),

    #[error("路径无效: {0}")]
    InvalidPath(String),

    #[error("传输失败: {0}")]
    Transfer(String),

    #[error("备份任务错误: {0}")]
    Backup(String),

    #[error("服务器未响应: {0}")]
    ServerUnreachable(String),

    #[error("所有服务器均不可用")]
    AllServersDown,

    #[error("用户取消操作")]
    UserCancelled,

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("参数错误: {0}")]
    InvalidArgument(String),

    #[error("未知错误: {0}")]
    Unknown(String),
}

impl CoreError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            CoreError::Network(_)
                | CoreError::ServerUnreachable(_)
                | CoreError::Http { status, .. } if *status >= 500 || *status == 429
                | CoreError::AllServersDown
        )
    }
}
