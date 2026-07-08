<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import {
    Folder, File, ChevronRight, ChevronDown,
    Search, Upload, Download, Trash2, Edit3, Share2,
    Grid, List, MoreVertical, Plus, ArrowUp, ArrowLeft
  } from 'lucide-svelte'
  import { showLogin, isLoggedIn } from '../stores/app'

  let path = '/'
  let files: any[] = []
  let loading = false
  let viewMode: 'grid' | 'list' = 'grid'
  let searchQuery = ''
  let selectedFiles: Set<string> = new Set()
  let breadcrumb: string[] = ['']

  onMount(() => {
    if ($isLoggedIn) loadFiles()
  })

  function getBreadcrumb(p: string): string[] {
    if (p === '/' || p === '') return ['']
    return p.split('/').filter(Boolean)
  }

  async function loadFiles() {
    loading = true
    try {
      const result: any = await invoke('list_directory', { path })
      files = result.objects || []
      breadcrumb = getBreadcrumb(path)
    } catch (e) {
      console.error('Load files failed:', e)
    } finally {
      loading = false
    }
  }

  function navigateTo(newPath: string) {
    path = newPath
    selectedFiles.clear()
    selectedFiles = selectedFiles
    loadFiles()
  }

  function enterFolder(name: string) {
    navigateTo(path === '/' ? `/${name}` : `${path}/${name}`)
  }

  function goUp() {
    if (path === '/' || path === '') return
    const parts = path.split('/').filter(Boolean)
    parts.pop()
    navigateTo(parts.length === 0 ? '/' : '/' + parts.join('/'))
  }

  function goToBreadcrumb(index: number) {
    const parts = breadcrumb.slice(0, index + 1)
    navigateTo(parts.length === 1 && parts[0] === '' ? '/' : '/' + parts.join('/'))
  }

  function toggleSelect(id: string) {
    if (selectedFiles.has(id)) {
      selectedFiles.delete(id)
    } else {
      selectedFiles.add(id)
    }
    selectedFiles = selectedFiles
  }

  function formatSize(size: number): string {
    if (size < 1024) return `${size} B`
    if (size < 1024 * 1024) return `${(size / 1024).toFixed(1)} KB`
    if (size < 1024 * 1024 * 1024) return `${(size / 1024 / 1024).toFixed(1)} MB`
    return `${(size / 1024 / 1024 / 1024).toFixed(2)} GB`
  }

  function formatDate(date: string): string {
    if (!date) return '-'
    return new Date(date).toLocaleString('zh-CN')
  }

  function getFileIcon(type: string, isFolder: boolean) {
    if (isFolder) return Folder
    if (type?.includes('image')) return () => {}
    return File
  }

  async function handleUpload() {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog')
      const selected = await open({ multiple: true })
      if (selected && Array.isArray(selected)) {
        for (const file of selected) {
          console.log('Upload file:', file)
        }
      }
    } catch (e) {
      console.error('Upload failed:', e)
    }
  }

  function handleDownload() {
    console.log('Download selected:', selectedFiles)
  }

  function handleDelete() {
    console.log('Delete selected:', selectedFiles)
  }
</script>

<div class="file-manager">
  <div class="toolbar">
    <div class="toolbar-left">
      <button class="btn btn-sm btn-secondary" on:click={goUp} disabled={path === '/' || path === ''}>
        <ArrowUp size={16} />
      </button>
      <div class="breadcrumb">
        <button class="breadcrumb-item" on:click={() => goToBreadcrumb(0)}>
          <span>根目录</span>
        </button>
        {#each breadcrumb.slice(1) as part, i}
          <ChevronRight size={14} class="breadcrumb-sep" />
          <button class="breadcrumb-item" on:click={() => goToBreadcrumb(i + 1)}>
            <span>{part}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="toolbar-center">
      <div class="search-box">
        <Search size={16} />
        <input class="input" bind:value={searchQuery} placeholder="搜索文件..." />
      </div>
    </div>

    <div class="toolbar-right">
      <button class="btn btn-sm btn-secondary" on:click={() => viewMode = viewMode === 'grid' ? 'list' : 'grid'}>
        {#if viewMode === 'grid'}
          <List size={16} />
        {:else}
          <Grid size={16} />
        {/if}
      </button>
      <button class="btn btn-sm btn-secondary" on:click={handleUpload}>
        <Upload size={16} />
      </button>
      {#if selectedFiles.size > 0}
        <button class="btn btn-sm btn-secondary" on:click={handleDownload}>
          <Download size={16} />
        </button>
        <button class="btn btn-sm btn-danger" on:click={handleDelete}>
          <Trash2 size={16} />
        </button>
      {/if}
      <button class="btn btn-sm btn-secondary" on:click={() => navigateTo(path)}>
        <Plus size={16} />
      </button>
    </div>
  </div>

  {#if loading}
    <div class="loading">
      <div class="spinner">⟳</div>
      <p>加载中...</p>
    </div>
  {:else}
    <div class="files-area" class:grid-view={viewMode === 'grid'} class:list-view={viewMode === 'list'}>
      {#if viewMode === 'grid'}
        {#each files as file (file.id)}
          <div
            class="file-card"
            class:selected={selectedFiles.has(file.id)}
            on:click={() => toggleSelect(file.id)}
            on:dblclick={() => file.is_folder ? enterFolder(file.name) : null}
          >
            <div class="file-icon">
              {#if file.is_folder}
                <Folder size={48} color="#3b82f6" />
              {:else if file.type?.includes('image')}
                <div class="image-thumb" style="background-image: url({file.pic || ''})"></div>
              {:else}
                <File size={48} color="#94a3b8" />
              {/if}
            </div>
            <div class="file-info">
              <div class="file-name" title={file.name}>{file.name}</div>
              <div class="file-meta">
                {#if !file.is_folder}
                  <span>{formatSize(file.size)}</span>
                {/if}
                <span>{formatDate(file.date)}</span>
              </div>
            </div>
          </div>
        {/each}
      {:else}
        <div class="list-header">
          <span class="col-name">文件名</span>
          <span class="col-size">大小</span>
          <span class="col-date">修改时间</span>
          <span class="col-actions">操作</span>
        </div>
        {#each files as file (file.id)}
          <div
            class="list-row"
            class:selected={selectedFiles.has(file.id)}
            on:click={() => toggleSelect(file.id)}
            on:dblclick={() => file.is_folder ? enterFolder(file.name) : null}
          >
            <div class="col-name">
              {#if file.is_folder}
                <Folder size={18} color="#3b82f6" />
              {:else}
                <File size={18} color="#94a3b8" />
              {/if}
              <span class="name-text" title={file.name}>{file.name}</span>
            </div>
            <span class="col-size">{file.is_folder ? '-' : formatSize(file.size)}</span>
            <span class="col-date">{formatDate(file.date)}</span>
            <div class="col-actions">
              <button class="icon-btn" on:click|stopPropagation={() => {}}>
                <Download size={16} />
              </button>
              <button class="icon-btn" on:click|stopPropagation={() => {}}>
                <Share2 size={16} />
              </button>
              <button class="icon-btn" on:click|stopPropagation={() => {}}>
                <MoreVertical size={16} />
              </button>
            </div>
          </div>
        {/each}
      {/if}
    </div>
  {/if}
</div>

<style>
  .file-manager {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--color-border);
    flex-wrap: wrap;
  }

  .toolbar-left {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }

  .breadcrumb {
    display: flex;
    align-items: center;
    gap: 4px;
    overflow: hidden;
    flex: 1;
  }

  .breadcrumb-item {
    background: none;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    font-size: 13px;
    padding: 4px 8px;
    border-radius: 4px;
    white-space: nowrap;
    transition: color 0.2s;
  }

  .breadcrumb-item:hover {
    color: var(--color-text);
    background: var(--color-bg-hover);
  }

  .breadcrumb-sep {
    color: var(--color-text-secondary);
    flex-shrink: 0;
  }

  .toolbar-center {
    flex: 1;
    max-width: 400px;
  }

  .search-box {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-bg-elevated);
  }

  .search-box .input {
    border: none;
    padding: 8px 0;
    background: transparent;
  }

  .search-box .input:focus {
    outline: none;
  }

  .toolbar-right {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .files-area {
    flex: 1;
    overflow: auto;
    padding: 16px;
  }

  .files-area.grid-view {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 12px;
  }

  .files-area.list-view {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .file-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 16px 12px;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.15s;
    border: 1px solid transparent;
  }

  .file-card:hover {
    background: var(--color-bg-hover);
  }

  .file-card.selected {
    background: rgba(59, 130, 246, 0.15);
    border-color: var(--color-primary);
  }

  .file-icon {
    width: 64px;
    height: 64px;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 8px;
  }

  .image-thumb {
    width: 100%;
    height: 100%;
    border-radius: 6px;
    background-size: cover;
    background-position: center;
  }

  .file-info {
    text-align: center;
    width: 100%;
  }

  .file-name {
    font-size: 13px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    margin-bottom: 4px;
  }

  .file-meta {
    font-size: 11px;
    color: var(--color-text-secondary);
    display: flex;
    gap: 8px;
    justify-content: center;
  }

  .list-header {
    display: grid;
    grid-template-columns: 1fr 120px 180px 120px;
    gap: 16px;
    padding: 8px 16px;
    font-size: 12px;
    color: var(--color-text-secondary);
    font-weight: 500;
    border-bottom: 1px solid var(--color-border);
    position: sticky;
    top: 0;
    background: var(--color-bg);
    z-index: 10;
  }

  .list-row {
    display: grid;
    grid-template-columns: 1fr 120px 180px 120px;
    gap: 16px;
    padding: 10px 16px;
    align-items: center;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
    font-size: 14px;
  }

  .list-row:hover {
    background: var(--color-bg-hover);
  }

  .list-row.selected {
    background: rgba(59, 130, 246, 0.15);
  }

  .col-name {
    display: flex;
    align-items: center;
    gap: 10px;
    overflow: hidden;
  }

  .name-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .col-size {
    color: var(--color-text-secondary);
    font-size: 13px;
  }

  .col-date {
    color: var(--color-text-secondary);
    font-size: 13px;
  }

  .col-actions {
    display: flex;
    gap: 4px;
    justify-content: flex-end;
  }

  .icon-btn {
    background: none;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    padding: 4px;
    border-radius: 4px;
    transition: all 0.15s;
  }

  .icon-btn:hover {
    color: var(--color-text);
    background: var(--color-bg-hover);
  }

  .loading {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    color: var(--color-text-secondary);
  }

  .loading .spinner {
    font-size: 32px;
    animation: spin 1s linear infinite;
  }
</style>
