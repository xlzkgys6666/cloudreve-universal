use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cloudreve")]
#[command(about = "Cloudreve Universal CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 列出服务器
    ListServers,
    /// 添加服务器
    AddServer {
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        url: String,
    },
    /// 测速
    Ping,
    /// 登录
    Login {
        #[arg(short, long)]
        server: String,
        #[arg(short, long)]
        username: String,
        #[arg(short, long)]
        password: String,
    },
    /// 列出文件
    Ls {
        #[arg(short, long, default_value = "/")]
        path: String,
    },
    /// 上传文件
    Upload {
        #[arg(short, long)]
        local: String,
        #[arg(short, long, default_value = "/")]
        remote: String,
    },
    /// 下载文件
    Download {
        #[arg(short, long)]
        remote: String,
        #[arg(short, long, default_value = ".")]
        local: String,
    },
    /// 备份管理
    Backup {
        #[command(subcommand)]
        command: BackupCommands,
    },
}

#[derive(Subcommand)]
enum BackupCommands {
    /// 列出备份任务
    List,
    /// 创建备份任务
    Create {
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        local: String,
        #[arg(short, long)]
        remote: String,
        #[arg(short, long, default_value = "local-to-remote")]
        mode: String,
    },
    /// 运行备份
    Run {
        #[arg(short, long)]
        id: String,
    },
    /// 删除备份任务
    Delete {
        #[arg(short, long)]
        id: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    
    tracing_subscriber::fmt::init();
    
    match cli.command {
        Commands::ListServers => {
            println!("服务器列表功能（待实现）");
        }
        Commands::AddServer { name, url } => {
            println!("添加服务器: {} -> {}", name, url);
        }
        Commands::Ping => {
            println!("测速功能（待实现）");
        }
        Commands::Login { server, username, password } => {
            println!("登录: {} @ {}", username, server);
        }
        Commands::Ls { path } => {
            println!("列出目录: {}", path);
        }
        Commands::Upload { local, remote } => {
            println!("上传: {} -> {}", local, remote);
        }
        Commands::Download { remote, local } => {
            println!("下载: {} -> {}", remote, local);
        }
        Commands::Backup { command } => match command {
            BackupCommands::List => {
                println!("备份任务列表（待实现）");
            }
            BackupCommands::Create { name, local, remote, mode } => {
                println!("创建备份: {} ({}) -> {} [mode={}]", name, local, remote, mode);
            }
            BackupCommands::Run { id } => {
                println!("运行备份: {}", id);
            }
            BackupCommands::Delete { id } => {
                println!("删除备份: {}", id);
            }
        },
    }
    
    Ok(())
}
