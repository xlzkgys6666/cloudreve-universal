<script lang="ts">
  import { transferCount, transferSpeed } from '../stores/app'
  import { ArrowDown, ArrowUp, Pause, Play } from 'lucide-svelte'
  import { onMount } from 'svelte'

  let count = 0
  let speed = 0
  let isExpanded = false

  transferCount.subscribe(v => count = v)
  transferSpeed.subscribe(v => speed = v)

  function toggleExpand() {
    isExpanded = !isExpanded
  }
</script>

{#if count > 0}
  <div class="transfer-bar" class:expanded={isExpanded} on:click={toggleExpand}>
    <div class="transfer-bar-content">
      <div class="transfer-info">
        <div class="transfer-count">
          <ArrowUp size={14} />
          <span>0</span>
          <ArrowDown size={14} />
          <span>{count}</span>
        </div>
        <div class="transfer-speed">
          {formatSpeed(speed)}
        </div>
      </div>
      <div class="transfer-progress">
        <div class="progress-bar">
          <div class="progress-fill" style="width: 45%"></div>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .transfer-bar {
    position: fixed;
    bottom: 0;
    left: 200px;
    right: 0;
    background: var(--color-bg-elevated);
    border-top: 1px solid var(--color-border);
    padding: 8px 16px;
    cursor: pointer;
    transition: all 0.3s;
    z-index: 100;
  }

  .transfer-bar:hover {
    background: var(--color-bg-hover);
  }

  .transfer-bar-content {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .transfer-info {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 13px;
    color: var(--color-text-secondary);
    white-space: nowrap;
  }

  .transfer-count {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .transfer-speed {
    color: var(--color-primary);
    font-weight: 500;
  }

  .transfer-progress {
    flex: 1;
    min-width: 100px;
  }

  .progress-bar {
    height: 4px;
    background: var(--color-bg-hover);
    border-radius: 2px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: var(--color-primary);
    border-radius: 2px;
    transition: width 0.3s;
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
