import { writable } from 'svelte/store'

export type Page = 'files' | 'transfer' | 'backup' | 'servers' | 'settings'

export const currentPage = writable<Page>('files')
export const isLoggedIn = writable(false)
export const showLogin = writable(true)
export const userInfo = writable({ name: '', avatar: '', used: 0, total: 0 })
export const theme = writable('system')
export const transferCount = writable(0)
export const transferSpeed = writable(0)
