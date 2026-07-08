<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { Moon, Sun, Monitor, Globe, Save, RotateCcw } from 'lucide-svelte'
  import { theme } from '../stores/app'

  let settings = {
    theme: 'system',
    language: 'zh-CN',
    maxConcurrentUploads: 3,
    maxConcurrentDownloads: 5,
    chunkSizeMb: 4,
    autoPingIntervalSec: 300,
    autoSwitchServer: true,
    notificationsEnabled: true,
    backupDefaultKeepVersions: 3,
    defaultSyncMode: 'local_to_remote'
  }

  let saved = false

  onMount(() => {
    loadSettings()
    theme.subscribe(t => {
      document.documentElement.setAttribute('data-theme', t === 'system' ? 'dark' : t)
    })
  })

  async function loadSettings() {
    try {
      const result: any = await invoke('get_settings')
      if (result) {
        settings = { ...settings, ...result }
      }
    } catch (e) {
      console.error('Load settings failed:', e)
    }
  }

  async function saveSettings() {
    try {
      await invoke('save_settings', { settings })
      saved = true
      setTimeout(() => saved = false, 2000)
    } catch (e) {
      console.error('Save settings failed:', e)
    }
  }

  function resetSettings() {
    settings = {
      theme: 'system',
      language: 'zh-CN',
      maxConcurrentUploads: 3,
      maxConcurrentDownloads: 5,
      chunkSizeMb: 4,
      autoPingIntervalSec: 300,
      autoSwitchServer: true,
      notificationsEnabled: true,
      backupDefaultKeepVersions: 3,
      defaultSyncMode: 'local_to_remote'
    }
    saveSettings()
  }
</script>

<div class="settings">
  <div class="settings-header">
    <h2>设置</h2>
    <div class="header-actions">
      <button class="btn btn-secondary" on:click={resetSettings}>
        <RotateCcw size={16} />
        重置
      </button>
      <button class="btn" on:click={saveSettings}>
        <Save size={16} />
        {saved ? '已保存' : '保存'}
      </button>
    </div>
  </div>

  <div class="settings-content">
    <section class="setting-section">
      <h3>外观</h3>
      <div class="setting-item">
        <label>主题</label>
        <div class="theme-selector">
          <button class="theme-btn" class:active={settings.theme === 'light'} on:click={() => settings.theme = 'light'}>
            <Sun size={16} />
            明亮
          </button>
          <button class="theme-btn" class:active={settings.theme === 'dark'} on:click={() => settings.theme = 'dark'}>
            <Moon size={16} />
            暗黑
          </button>
          <button class="theme-btn" class:active={settings.theme === 'system'} on:click={() => settings.theme = 'system'}>
            <Monitor size={16} />
            跟随系统
          </button>
        </div>
      </div>
      <div class="setting-item">
        <label>语言</label>
        <select class="input" bind:value={settings.language}>
          <option value="zh-CN">简体中文</option>
          <option value="zh-TW">繁體中文</option>
          <option value="en">English</option>
        </select>
      </div>
    </section>

    <section class="setting-section">
      <h3>传输</h3>
      <div class="setting-item">
        <label>同时上传任务数</label>
        <input class="input" type="number" bind:value={settings.maxConcurrentUploads} min="1" max="10" />
      </div>
      <div class="setting-item">
        <label>同时下载任务数</label>
        <input class="input" type="number" bind:value={settings.maxConcurrentDownloads} min="1" max="10" />
      </div>
      <div class="setting-item">
        <label>分片大小（MB）</label>
        <input class="input" type="number" bind:value={settings.chunkSizeMb} min="1" max="100" />
      </div>
    </section>

    <section class="setting-section">
      <h3>服务器</h3>
      <div class="setting-item">
        <label>自动测速间隔（秒）</label>
        <input class="input" type="number" bind:value={settings.autoPingIntervalSec} min="60" max="3600" />
      </div>
      <div class="setting-item">
        <label class="checkbox-label">
          <input type="checkbox" bind:checked={settings.autoSwitchServer} />
          <span>自动切换到最优服务器</span>
        </label>
      </div>
    </section>

    <section class="setting-section">
      <h3>备份</h3>
      <div class="setting-item">
        <label>默认保留版本数</label>
        <input class="input" type="number" bind:value={settings.backupDefaultKeepVersions} min="0" max="10" />
      </div>
      <div class="setting-item">
        <label>默认同步模式</label>
        <select class="input" bind:value={settings.defaultSyncMode}>
          <option value="local_to_remote">上传到网盘</option>
          <option value="remote_to_local">下载到本地</option>
          <option value="bidirectional">双向同步</option>
        </select>
      </div>
    </section>

    <section class="setting-section">
      <h3>通知</h3>
      <div class="setting-item">
        <label class="checkbox-label">
          <input type="checkbox" bind:checked={settings.notificationsEnabled} />
          <span>启用传输完成通知</span>
        </label>
      </div>
    </section>
  </div>
</div>

<style>
  .settings {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .settings-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
  }

  .settings-header h2 {
    font-size: 18px;
    font-weight: 600;
  }

  .header-actions {
    display: flex;
    gap: 8px;
  }

  .settings-content {
    flex: 1;
    overflow: auto;
    padding: 20px;
  }

  .setting-section {
    margin-bottom: 32px;
  }

  .setting-section h3 {
    font-size: 14px;
    font-weight: 600;
    color: var(--color-text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 16px;
  }

  .setting-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 0;
    border-bottom: 1px solid var(--color-border);
  }

  .setting-item label {
    font-size: 14px;
  }

  .setting-item .input {
    width: 200px;
  }

  .theme-selector {
    display: flex;
    gap: 8px;
  }

  .theme-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border-radius: 6px;
    border: 1px solid var(--color-border);
    background: var(--color-bg-elevated);
    color: var(--color-text-secondary);
    cursor: pointer;
    font-size: 13px;
    transition: all 0.15s;
  }

  .theme-btn:hover {
    border-color: var(--color-primary);
    color: var(--color-text);
  }

  .theme-btn.active {
    border-color: var(--color-primary);
    color: var(--color-primary);
    background: rgba(59, 130, 246, 0.1);
  }

  .checkbox-label {
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }

  .checkbox-label input {
    width: 18px;
    height: 18px;
    accent-color: var(--color-primary);
  }

  .checkbox-label span {
    font-size: 14px;
  }
</style>
