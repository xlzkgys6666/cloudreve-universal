<script lang="ts">
  import { createEventDispatcher } from 'svelte'
  import { X, Server, User, Lock, Eye, EyeOff } from 'lucide-svelte'
  import { invoke } from '@tauri-apps/api/core'

  export let onLogin: () => void

  let servers: any[] = []
  let serverUrl = ''
  let serverName = ''
  let username = ''
  let password = ''
  let showPassword = false
  let error = ''
  let loading = false
  let activeStep: 'server' | 'login' = 'server'

  async function addServer() {
    if (!serverUrl || !serverName) return
    try {
      const server = await invoke('add_server', { name: serverName, url: serverUrl })
      servers = [...servers, server]
      activeStep = 'login'
    } catch (e) {
      error = e as string
    }
  }

  async function doLogin() {
    if (!username || !password) {
      error = '请输入用户名和密码'
      return
    }
    loading = true
    error = ''
    try {
      // 获取第一个服务器或默认服务器
      const server = servers[0]
      const result = await invoke('login', {
        serverId: server?.id || '',
        username,
        password
      })
      console.log('Login result:', result)
      onLogin()
    } catch (e) {
      error = e as string
    } finally {
      loading = false
    }
  }
</script>

<div class="modal-overlay" on:click|self={() => {}}>
  <div class="modal login-modal">
    <div class="modal-header">
      <h2>{activeStep === 'server' ? '添加服务器' : '登录'}</h2>
    </div>

    {#if activeStep === 'server'}
      <div class="form-group">
        <label>服务器名称</label>
        <input class="input" bind:value={serverName} placeholder="例如：我的网盘" />
      </div>
      <div class="form-group">
        <label>服务器地址</label>
        <input class="input" bind:value={serverUrl} placeholder="https://cloud.example.com" />
      </div>
      {#if error}
        <p class="error">{error}</p>
      {/if}
      <button class="btn" on:click={addServer} disabled={!serverUrl || !serverName}>
        <Server size={18} />
        添加服务器
      </button>
    {:else}
      <div class="form-group">
        <label>用户名</label>
        <div class="input-with-icon">
          <User size={16} />
          <input class="input" bind:value={username} placeholder="用户名/邮箱" />
        </div>
      </div>
      <div class="form-group">
        <label>密码</label>
        <div class="input-with-icon">
          <Lock size={16} />
          <input
            class="input"
            type={showPassword ? 'text' : 'password'}
            bind:value={password}
            placeholder="密码"
          />
          <button class="eye-btn" on:click={() => showPassword = !showPassword}>
            {#if showPassword}
              <EyeOff size={16} />
            {:else}
              <Eye size={16} />
            {/if}
          </button>
        </div>
      </div>
      {#if error}
        <p class="error">{error}</p>
      {/if}
      <button class="btn" on:click={doLogin} disabled={loading}>
        {#if loading}
          <span class="spinner">⟳</span>
        {:else}
          <Lock size={18} />
        {/if}
        登录
      </button>
    {/if}
  </div>
</div>

<style>
  .login-modal {
    width: 420px;
  }

  .modal-header {
    margin-bottom: 20px;
  }

  .modal-header h2 {
    font-size: 20px;
    font-weight: 600;
  }

  .form-group {
    margin-bottom: 16px;
  }

  .form-group label {
    display: block;
    font-size: 13px;
    color: var(--color-text-secondary);
    margin-bottom: 6px;
  }

  .input-with-icon {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-bg-elevated);
  }

  .input-with-icon:focus-within {
    border-color: var(--color-primary);
  }

  .input-with-icon .input {
    border: none;
    padding: 10px 0;
    background: transparent;
  }

  .input-with-icon .input:focus {
    outline: none;
  }

  .eye-btn {
    background: none;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    padding: 4px;
  }

  .eye-btn:hover {
    color: var(--color-text);
  }

  .error {
    color: var(--color-danger);
    font-size: 13px;
    margin-bottom: 12px;
  }

  .btn {
    width: 100%;
    justify-content: center;
    padding: 12px;
  }

  .spinner {
    display: inline-block;
    animation: spin 1s linear infinite;
  }
</style>
