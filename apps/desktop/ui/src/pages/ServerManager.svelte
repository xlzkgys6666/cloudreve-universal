<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { Plus, Trash2, Wifi, CheckCircle, XCircle, AlertCircle, Activity } from 'lucide-svelte'
  import { currentPage } from '../stores/app'

  let servers: any[] = []
  let showAddModal = false
  let newServer = { name: '', url: '' }
  let pinging = false

  onMount(() => {
    loadServers()
  })

  async function loadServers() {
    try {
      const result: any = await invoke('list_servers')
      servers = result || []
    } catch (e) {
      console.error('Load servers failed:', e)
    }
  }

  async function addServer() {
    if (!newServer.name || !newServer.url) return
    try {
      await invoke('add_server', { name: newServer.name, url: newServer.url })
      showAddModal = false
      newServer = { name: '', url: '' }
      loadServers()
    } catch (e) {
      console.error('Add server failed:', e)
    }
  }

  async function pingAll() {
    pinging = true
    try {
      const result: any = await invoke('ping_all_servers')
      servers = result || []
    } catch (e) {
      console.error('Ping failed:', e)
    } finally {
      pinging = false
    }
  }

  function getStatusIcon(status: string) {
    switch (status) {
      case 'online': return CheckCircle
      case 'offline': return XCircle
      case 'slow': return AlertCircle
      default: return Activity
    }
  }

  function getStatusColor(status: string): string {
    switch (status) {
      case 'online': return '#22c55e'
      case 'offline': return '#ef4444'
      case 'slow': return '#f59e0b'
      default: return '#94a3b8'
    }
  }

  function getStatusText(status: string): string {
    switch (status) {
      case 'online': return '在线'
      case 'offline': return '离线'
      case 'slow': return '缓慢'
      default: return '未知'
    }
  }
</script>

<div class="server-manager">
  <div class="server-header">
    <h2>服务器管理</h2>
    <div class="header-actions">
      <button class="btn btn-secondary" on:click={pingAll} disabled={pinging}>
        <Wifi size={16} />
        {pinging ? '测速中...' : '全部测速'}
      </button>
      <button class="btn" on:click={() => showAddModal = true}>
        <Plus size={18} />
        添加服务器
      </button>
    </div>
  </div>

  <div class="server-list">
    {#each servers as server (server.id)}
      <div class="server-card" class:default={server.is_default}>
        <div class="server-info">
          <div class="server-status" style="color: {getStatusColor(server.status)}">
            <svelte:component this={getStatusIcon(server.status)} size={20} />
          </div>
          <div class="server-details">
            <div class="server-name">{server.name}</div>
            <div class="server-url">{server.url}</div>
            <div class="server-meta">
              <span>{getStatusText(server.status)}</span>
              {#if server.ping_ms !== null}
                <span>{server.ping_ms}ms</span>
              {/if}
              {#if server.version}
                <span>v{server.version}</span>
              {/if}
            </div>
          </div>
        </div>
        <div class="server-actions">
          {#if !server.is_default}
            <button class="btn btn-sm btn-secondary" on:click={() => {}}>
              设为默认
            </button>
          {/if}
          <button class="icon-btn" on:click={() => {}}>
            <Trash2 size={16} />
          </button>
        </div>
      </div>
    {:else}
      <div class="empty">
        <p>未配置服务器</p>
        <p class="hint">添加 Cloudreve 服务器地址，自动测速选择最优节点</p>
      </div>
    {/each}
  </div>
</div>

{#if showAddModal}
  <div class="modal-overlay" on:click|self={() => showAddModal = false}>
    <div class="modal">
      <div class="modal-header">
        <h3>添加服务器</h3>
      </div>
      <div class="modal-body">
        <div class="form-group">
          <label>服务器名称</label>
          <input class="input" bind:value={newServer.name} placeholder="例如：我的网盘" />
        </div>
        <div class="form-group">
          <label>服务器地址</label>
          <input class="input" bind:value={newServer.url} placeholder="https://cloud.example.com" />
        </div>
      </div>
      <div class="modal-footer">
        <button class="btn btn-secondary" on:click={() => showAddModal = false}>取消</button>
        <button class="btn" on:click={addServer} disabled={!newServer.name || !newServer.url}>
          添加
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .server-manager {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .server-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
  }

  .server-header h2 {
    font-size: 18px;
    font-weight: 600;
  }

  .header-actions {
    display: flex;
    gap: 8px;
  }

  .server-list {
    flex: 1;
    overflow: auto;
    padding: 16px;
  }

  .server-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px;
    background: var(--color-bg-elevated);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    margin-bottom: 12px;
    transition: all 0.15s;
  }

  .server-card:hover {
    border-color: var(--color-primary);
  }

  .server-card.default {
    border-color: var(--color-primary);
    background: rgba(59, 130, 246, 0.05);
  }

  .server-info {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    flex: 1;
  }

  .server-details {
    flex: 1;
  }

  .server-name {
    font-size: 15px;
    font-weight: 600;
    margin-bottom: 4px;
  }

  .server-url {
    font-size: 13px;
    color: var(--color-text-secondary);
    margin-bottom: 6px;
  }

  .server-meta {
    display: flex;
    gap: 12px;
    font-size: 12px;
    color: var(--color-text-secondary);
  }

  .server-meta span {
    padding: 2px 8px;
    background: var(--color-bg-hover);
    border-radius: 4px;
  }

  .server-actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .empty {
    padding: 40px;
    text-align: center;
    color: var(--color-text-secondary);
  }

  .empty .hint {
    font-size: 13px;
    margin-top: 8px;
  }
</style>
