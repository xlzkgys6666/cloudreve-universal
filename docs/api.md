# Cloudreve API 文档

Cloudreve Universal 客户端使用的 REST API 端点。

## 认证

- `POST /api/v3/user/session` - 登录（获取 Token）
- `DELETE /api/v3/user/session` - 退出
- `GET /api/v3/user` - 获取用户信息

## 文件管理

- `GET /api/v3/directory/{path}` - 列出目录内容
- `POST /api/v3/directory` - 创建文件夹
- `GET /api/v3/file/{id}` - 获取文件信息
- `GET /api/v3/file/download/{id}` - 获取下载链接
- `POST /api/v3/file/upload` - 创建上传会话（分片上传）
- `POST /api/v3/file/upload/{session_id}/{chunk_index}` - 上传分片
- `POST /api/v3/file/upload/{session_id}/confirm` - 确认上传完成
- `POST /api/v3/file/rapid_upload` - 秒传（基于 SHA-1）
- `DELETE /api/v3/object` - 删除文件/文件夹
- `POST /api/v3/object/move` - 移动/重命名
- `POST /api/v3/object/copy` - 复制
- `GET /api/v3/file/search?keywords={kw}&path={path}` - 搜索

## 回收站

- `GET /api/v3/object/trash` - 列出回收站文件
- `POST /api/v3/object/restore` - 恢复文件
- `DELETE /api/v3/object/trash` - 清空回收站

## 分享

- `POST /api/v3/share` - 创建分享链接
- `GET /api/v3/share` - 列出分享
- `DELETE /api/v3/share/{id}` - 删除分享

## 服务器状态

- `GET /api/v3/site/ping` - 检查服务器状态（无需认证）
