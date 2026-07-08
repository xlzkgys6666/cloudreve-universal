<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import {
    Plus, Play, Pause, Trash2, Clock, ArrowUpDown,
    Folder, HardDrive, RefreshCw, CheckCircle2
  } from 'lucide-svelte'

  let tasks: any[] = []
  let showCreateModal = false
  let newTask = {
    name: '',
    localPath: '',
    remotePath: '/backup',
    syncMode: 'local_to_remote',
    scheduleType: 'manual',
    excludePatterns: '',
    keepVersions: 3
  }

  onMount(() => {
    loadTasks()
  })

  async function loadTasks() {
    try {
      const result: any = await invoke('list_backup_tasks')
      tasks = result || []
    } catch (e) {
      console.error('Load backup tasks failed:', e)
    }
  }

  async function createTask() {
    try {
      await invoke('create_backup_task', {
        name: newTask.name,
        localPath: newTask.localPath,
        remotePath: newTask.remotePath,
        syncMode: newTask.syncMode,
        scheduleType: newTask.scheduleType,
        excludePatterns: newTask.excludePatterns.split(',').map(s => s.trim()).filter(Boolean),
        keepVersions: newTask.keepVersions
      })
      showCreateModal = false
      loadTasks()
    } catch (e) {
      console.error('Create task failed:', e)
    }
  }

  async function runTask(id: string) {
    try {
      await invoke('run_backup_task', { taskId: id })
      loadTasks()
    } catch (e) {
      console.error('Run task failed:', e)
    }
  }

  function getModeText(mode: string): string {
    switch (mode) {
      case 'local_to_remote': return '上传到网盘'
      case 'remote_to_local': return '下载到本地'
      case 'bidirectional': return '双向同步'
      default: return mode
    }
  }

  function getScheduleText(type: string): string {
    switch (type) {
      case 'manual': return '手动'
      case 'hourly': return '每小时'
      case 'daily': return '每天'
      case 'weekly': return '每周'
      default: return type
    }
  }

  function getStatusColor(status: string): string {
    switch (status) {
      case 'idle': return '#22c55e'
      case 'running': return '#3b82f6'
      case 'paused': return '#f59e0b'
      case 'error': return '#ef4444'
      default: return '#94a3b8'
    }
  }

  function getStatusText(status: string): string {
    switch (status) {
      case 'idle': return '就绪'
      case 'running': return '运行中'
      case 'paused': return '已暂停'
      case 'error': return '错误'
      default: return status
    }
  }
</script>

<div class="backup-manager">
  <div class="backup-header">
    <h2>备份管理</h2>
    <button class="btn" on:click={() => showCreateModal = true}>
      <Plus size={18} />
      新建备份任务
    </button>
  </div>

  {#if tasks.length === 0}
    <div class="empty">
      <HardDrive size={48} color="#334155" />
      <p>暂无备份任务</p>
      <p class="hint">创建备份任务，自动同步文件夹到网盘</p>
    </div>
  {:else}
    <div class="task-list">
      {#each tasks as task (task.id)}
        <div class="task-card">
          <div class="task-header">
            <div class="task-title">
              <Folder size={18} color="#3b82f6" />
              <span class="task-name">{task.name}</span>
              <span class="task-status" style="color: {getStatusColor(task.status)}">
                {getStatusText(task.status)}
              </span>
            </div>
            <div class="task-actions">
              {#if task.status === 'running'}
                <button class="icon-btn" title="暂停">
                  <Pause size={16} />
                </button>
              {:else}
                <button class="icon-btn" title="运行" on:click={() => runTask(task.id)}>
                  <Play size={16} />
                </button>
              {/if}
              <button class="icon-btn" title="刷新">
                <RefreshCw size={16} />
              </button>
              <button class="icon-btn" title="删除">
                <Trash2 size={16} />
              </button>
            </div>
          </div>
          <div class="task-body">
            <div class="task-info">
              <div class="info-row">
                <HardDrive size={14} />
                <span>{task.local_path}</span>
              </div>
              <div class="info-row">
                <ArrowUpDown size={14} />
                <span>{getModeText(task.sync_mode)}</span>
              </div>
              <div class="info-row">
                <Clock size={14} />
                <span>{getScheduleText(task.schedule?.schedule_type || 'manual')}</span>
              </div>
            </div>
            {#if task.last_run}
              <div class="task-last-run">
                <CheckCircle2 size={14} />
                <span>上次运行: {new Date(task.last_run).toLocaleString('zh-CN')}</span>
              </div>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

{#if showCreateModal}
  <div class="modal-overlay" on:click|self={() => showCreateModal = false}>
    <div class="modal">
      <div class="modal-header">
        <h3>新建备份任务</h3>
      </div>
      <div class="modal-body">
        <div class="form-group">
          <label>任务名称</label>
          <input class="input" bind:value={newTask.name} placeholder="例如：工作文档备份" />
        </div>
        <div class="form-group">
          <label>本地文件夹</label>
          <input class="input" bind:value={newTask.localPath} placeholder="C:\Users\Documents" />
        </div>
        <div class="form-group">
          <label>网盘目标路径</label>
          <input class="input" bind:value={newTask.remotePath} placeholder="/backup" />
        </div>
        <div class="form-group">
          <label>同步模式</label>
          <select class="input" bind:value={newTask.syncMode}>
            <option value="local_to_remote">上传到网盘</option>
            <option value="remote_to_local">下载到本地</option>
            <option value="bidirectional">双向同步</option>
          </select>
        </div>
        <div class="form-group">
          <label>定时计划</label>
          <select class="input" bind:value={newTask.scheduleType}>
            <option value="manual">手动</option>
            <option value="hourly">每小时</option>
            <option value="daily">每天</option>
            <option value="weekly">每周</option>
          </select>
        </div>
        <div class="form-group">
          <label>排除模式（逗号分隔）</label>
          <input class="input" bind:value={newTask.excludePatterns} placeholder="*.tmp, node_modules/, .git/" />
        </div>
        <div class="form-group">
          <label>保留版本数</label>
          <input class="input" type="number" bind:value={newTask.keepVersions} min="0" max="10" />
        </div>
      </div>
      <div class="modal-footer">
        <button class="btn btn-secondary" on:click={() => showCreateModal = false}>取消</button>
        <button class="btn" on:click={createTask} disabled={!newTask.name || !newTask.localPath}>
          创建
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .backup-manager {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .backup-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
  }

  .backup-header h2 {
    font-size: 18px;
    font-weight: 600;
  }

  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    color: var(--color-text-secondary);
  }

  .empty .hint {
    font-size: 13px;
  }

  .task-list {
    flex: 1;
    overflow: auto;
    padding: 16px;
  }

  .task-card {
    background: var(--color-bg-elevated);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 16px;
    margin-bottom: 12px;
    transition: all 0.15s;
  }

  .task-card:hover {
    border-color: var(--color-primary);
  }

  .task-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }

  .task-title {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .task-name {
    font-weight: 600;
    font-size: 15px;
  }

  .task-status {
    font-size: 12px;
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--color-bg-hover);
    font-weight: 500;
  }

  .task-actions {
    display: flex;
    gap: 4px;
  }

  .task-body {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }

  .task-info {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .info-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--color-text-secondary);
  }

  .task-last-run {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--color-success);
  }

  .modal-body {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 20px;
  }
</style>
