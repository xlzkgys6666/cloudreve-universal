<script lang="ts">
  import { currentPage, isLoggedIn, transferCount, transferSpeed } from '../stores/app'
  import { Folder, ArrowUpDown, Database, Server, Settings, LogOut, User } from 'lucide-svelte'
  import type { Page } from '../stores/app'

  const menuItems: { page: Page; label: string; icon: any }[] = [
    { page: 'files', label: '文件', icon: Folder },
    { page: 'transfer', label: '传输', icon: ArrowUpDown },
    { page: 'backup', label: '备份', icon: Database },
    { page: 'servers', label: '服务器', icon: Server },
    { page: 'settings', label: '设置', icon: Settings },
  ]

  let page = $currentPage
  currentPage.subscribe(v => page = v)

  let loggedIn = $isLoggedIn
  isLoggedIn.subscribe(v => loggedIn = v)

  let tCount = $transferCount
  transferCount.subscribe(v => tCount = v)

  let tSpeed = $transferSpeed
  transferSpeed.subscribe(v => tSpeed = v)

  function navigate(p: Page) {
    currentPage.set(p)
  }

  function logout() {
    isLoggedIn.set(false)
    currentPage.set('files')
  }
</script>

<aside class="sidebar">
  <div class="logo">
    <div class="logo-icon">
      <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M18 10h-1.26A8 8 0 1 0 9 20h9a5 5 0 0 0 0-10z"/>
      </svg>
    </div>
    <span class="logo-text">Cloudreve</span>
  </div>

  <nav class="menu">
    {#each menuItems as item}
      <button
        class="menu-item"
        class:active={page === item.page}
        on:click={() => navigate(item.page)}
      >
        <svelte:component this={item.icon} size={20} />
        <span class="menu-label">{item.label}</span>
        {#if item.page === 'transfer' && tCount > 0}
          <span class="badge">{tCount}</span>
        {/if}
      </button>
    {/each}
  </nav>

  <div class="bottom-section">
    {#if tSpeed > 0}
      <div class="speed-indicator">
        <ArrowUpDown size={14} />
        <span>{formatSpeed(tSpeed)}</span>
      </div>
    {/if}
    
    {#if loggedIn}
      <div class="user-info">
        <User size={16} />
        <span class="user-name">已登录</span>
      </div>
      <button class="menu-item logout" on:click={logout}>
        <LogOut size={18} />
        <span class="menu-label">退出</span>
      </button>
    {/if}
  </div>
</aside>

<style>
  .sidebar {
    width: 200px;
    min-width: 200px;
    background: var(--color-bg-elevated);
    border-right: 1px solid var(--color-border);
    display: flex;
    flex-direction: column;
    padding: 16px 12px;
  }

  .logo {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 4px 20px;
    margin-bottom: 8px;
    border-bottom: 1px solid var(--color-border);
  }

  .logo-icon {
    color: var(--color-primary);
  }

  .logo-text {
    font-size: 18px;
    font-weight: 700;
    color: var(--color-text);
    letter-spacing: -0.5px;
  }

  .menu {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition: all 0.2s;
    font-size: 14px;
    position: relative;
    width: 100%;
  }

  .menu-item:hover {
    background: var(--color-bg-hover);
    color: var(--color-text);
  }

  .menu-item.active {
    background: rgba(59, 130, 246, 0.15);
    color: var(--color-primary);
  }

  .menu-label {
    flex: 1;
    text-align: left;
  }

  .badge {
    background: var(--color-primary);
    color: white;
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 10px;
    min-width: 18px;
    text-align: center;
  }

  .bottom-section {
    margin-top: auto;
    padding-top: 12px;
    border-top: 1px solid var(--color-border);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .speed-indicator {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    font-size: 12px;
    color: var(--color-text-secondary);
    border-radius: 6px;
    background: var(--color-bg-hover);
  }

  .user-info {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    font-size: 13px;
    color: var(--color-text-secondary);
  }

  .user-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .logout {
    color: var(--color-danger);
  }

  .logout:hover {
    background: rgba(239, 68, 68, 0.1);
  }
</style>

<script context="module">
  function formatSpeed(bytes: number): string {
    const units = ['B/s', 'KB/s', 'MB/s', 'GB/s']
    let size = bytes
    let unit = 0
    while (size >= 1024 && unit < units.length - 1) {
      size /= 1024
      unit++
    }
    return `${size.toFixed(1)} ${units[unit]}`
  }
</script>
