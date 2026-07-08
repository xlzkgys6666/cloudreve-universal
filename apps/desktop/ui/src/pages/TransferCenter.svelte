<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { ArrowDown, ArrowUp, CheckCircle, XCircle, Clock, RotateCcw, Trash2 } from 'lucide-svelte'
  import { onMount } from 'svelte'
  import { transferCount } from '../stores/app'

  let tasks: any[] = []
  let activeTab: 'active' | 'completed' = 'active'
  let loading = false

  onMount(() => {
    loadTasks()
  })

  async function loadTasks() {
    loading = true
    try {
      const result: any = await invoke('list_transfer_tasks')
      tasks = result || []
    } catch (e) {
      console.error('Load tasks failed:', e)
    } finally {
      loading = false
    }
  }

  function formatSize(size: number): string {
    if (size < 1024) return `${size} B`
    if (size < 1024 * 1024) return `${(size / 1024).toFixed(1)} KB`
    if (size < 1024 * 1024 * 1024) return `${(size / 1024 / 1024).toFixed(1)} MB`
    return `${(size / 1024 / 1024 / 1024).toFixed(2)} GB`
  }

  function formatSpeed(speed: number): string {
    if (speed < 1024) return `${speed} B/s`
    if (speed < 1024 * 1024) return `${(speed / 1024).toFixed(1)} KB/s`
    return `${(speed / 1024 / 1024).toFixed(1)} MB/s`
  }

  function getProgress(task: any): number {
    if (!task.total_size || task.total_size === 0) return 0
    return Math.round((task.completed_size / task.total_size) * 100)
  }

  function getStatusIcon(status: string) {
    switch (status) {
      case 'completed': return CheckCircle
      case 'failed': return XCircle
      case 'running': return ArrowUp
      case 'queued': return Clock
      default: return Clock
    }
  }

  function getStatusColor(status: string): string {
    switch (status) {
      case 'completed': return '#22c55e'
      case 'failed': return '#ef4444'
      case 'running': return '#3b82f6'
      case 'queued': return '#94a3b8'
      default: return '#94a3b8'
    }
  }

  function getStatusText(status: string): string {
    switch (status) {
      case 'completed': return '已完成'
      case 'failed': return '失败'
      case 'running': return '传输中'
      case 'queued': return '等待中'
      case 'paused': return '已暂停'
      case 'cancelled': return '已取消'
      default: return status
    }
  }

  function isActive(status: string): boolean {
    return status === 'running' || status === 'queued' || status === 'paused'
  }

  function isCompleted(status: string): boolean {
    return status === 'completed' || status === 'failed' || status === 'cancelled'
  }

  $: filteredTasks = activeTab === 'active'
    ? tasks.filter(t => isActive(t.status))
    : tasks.filter(t => isCompleted(t.status))

  $: activeCount = tasks.filter(t => isActive(t.status)).length
  $: transferCount.set(activeCount)
</script>

<div class="transfer-center">
  <div class="transfer-header">
    <h2>传输中心</h2>
    <div class="tabs">
      <button class="tab" class:active={activeTab === 'active'} on:click={() => activeTab = 'active'}>
        活动任务 ({activeCount})
      </button>
      <button class="tab" class:active={activeTab === 'completed'} on:click={() => activeTab = 'completed'}>
        已完成
      </button>
    </div>
  </div>

  {#if loading}
    <div class="loading">加载中...</div>
  {:else if filteredTasks.length === 0}
    <div class="empty">
      <p>暂无{activeTab === 'active' ? '活动' : '已完成'}任务</p>
    </div>
  {:else}
    <div class="task-list">
      {#each filteredTasks as task (task.id)}
        <div class="task-item">
          <div class="task-info">
            <div class="task-icon" style="color: {getStatusColor(task.status)}">
              <svelte:component this={getStatusIcon(task.status)} size={20} />
            </div>
            <div class="task-details">
              <div class="task-name" title={task.file_name}>{task.file_name}</div>
              <div class="task-meta">
                <span class="status" style="color: {getStatusColor(task.status)}">
                  {getStatusText(task.status)}
                </span>
                <span>{formatSize(task.completed_size)} / {formatSize(task.total_size)}</span>
                {#if task.speed_bytes_per_sec > 0}
                  <span>{formatSpeed(task.speed_bytes_per_sec)}</span>
                {/if}
              </div>
            </div>
          </div>
          <div class="task-progress">
            <div class="progress-bar">
              <div class="progress-fill" style="width: {getProgress(task)}%; background: {getStatusColor(task.status)}"></div>
            </div>
            <span class="progress-text">{getProgress(task)}%</span>
          </div>
          <div class="task-actions">
            {#if task.status === 'failed'}
              <button class="icon-btn" title="重试">
                <RotateCcw size={16} />
              </button>
            {/if}
            {#if isActive(task.status)}
              <button class="icon-btn" title="取消">
                <XCircle size={16} />
              </button>
            {:else}
              <button class="icon-btn" title="删除记录">
                <Trash2 size={16} />
              </button>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .transfer-center {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .transfer-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
  }

  .transfer-header h2 {
    font-size: 18px;
    font-weight: 600;
  }

  .tabs {
    display: flex;
    gap: 4px;
    background: var(--color-bg-hover);
    padding: 4px;
    border-radius: 8px;
  }

  .tab {
    padding: 6px 16px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
    font-size: 13px;
    transition: all 0.15s;
  }

  .tab:hover {
    color: var(--color-text);
  }

  .tab.active {
    background: var(--color-bg-elevated);
    color: var(--color-text);
    font-weight: 500;
  }

  .loading, .empty {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--color-text-secondary);
    font-size: 14px;
  }

  .task-list {
    flex: 1;
    overflow: auto;
    padding: 12px 16px;
  }

  .task-item {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 16px;
    border-radius: 8px;
    background: var(--color-bg-elevated);
    border: 1px solid var(--color-border);
    margin-bottom: 8px;
    transition: all 0.15s;
  }

  .task-item:hover {
    border-color: var(--color-primary);
  }

  .task-info {
    display: flex;
    align-items: center;
    gap: 12px;
    flex: 1;
    min-width: 0;
  }

  .task-details {
    flex: 1;
    min-width: 0;
  }

  .task-name {
    font-size: 14px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    margin-bottom: 4px;
  }

  .task-meta {
    display: flex;
    gap: 12px;
    font-size: 12px;
    color: var(--color-text-secondary);
  }

  .status {
    font-weight: 500;
  }

  .task-progress {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 200px;
    flex-shrink: 0;
  }

  .progress-bar {
    flex: 1;
    height: 4px;
    background: var(--color-bg-hover);
    border-radius: 2px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    border-radius: 2px;
    transition: width 0.3s;
  }

  .progress-text {
    font-size: 12px;
    color: var(--color-text-secondary);
    min-width: 36px;
    text-align: right;
  }

  .task-actions {
    display: flex;
    gap: 4px;
    flex-shrink: 0;
  }

  .icon-btn {
    background: none;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    padding: 6px;
    border-radius: 4px;
    transition: all 0.15s;
  }

  .icon-btn:hover {
    color: var(--color-text);
    background: var(--color-bg-hover);
  }
</style>
