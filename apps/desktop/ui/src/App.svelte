<script lang="ts">
  import Sidebar from './components/Sidebar.svelte'
  import FileManager from './pages/FileManager.svelte'
  import TransferCenter from './pages/TransferCenter.svelte'
  import BackupManager from './pages/BackupManager.svelte'
  import ServerManager from './pages/ServerManager.svelte'
  import Settings from './pages/Settings.svelte'
  import LoginModal from './components/LoginModal.svelte'
  import TransferBar from './components/TransferBar.svelte'
  import { currentPage, isLoggedIn, showLogin, userInfo } from './stores/app'
  import { onMount } from 'svelte'
  import { isPorta }

  onMount(async () => {
    // 检查是否便携模式
    try {
      const portable = await isPortableMode()
      console.log('Portable mode:', portable)
    } catch (e) {
      console.log('Not in Tauri environment')
    }
  })

  function handleLogin() {
    showLogin.set(false)
    isLoggedIn.set(true)
  }

  let page = $currentPage
  currentPage.subscribe(v => page = v)

  let loggedIn = $isLoggedIn
  isLoggedIn.subscribe(v => loggedIn = v)

  let showLoginModal = $showLogin
  showLogin.subscribe(v => showLoginModal = v)
</script>

<div class="app-container">
  <Sidebar />
  
  <main class="main-content">
    {#if page === 'files'}
      <FileManager />
    {:else if page === 'transfer'}
      <TransferCenter />
    {:else if page === 'backup'}
      <BackupManager />
    {:else if page === 'servers'}
      <ServerManager />
    {:else if page === 'settings'}
      <Settings />
    {/if}
  </main>

  <TransferBar />

  {#if showLoginModal}
    <LoginModal onLogin={handleLogin} />
  {/if}
</div>

<style>
  .app-container {
    display: flex;
    height: 100vh;
    width: 100vw;
    background: var(--color-bg);
  }

  .main-content {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
</style>
