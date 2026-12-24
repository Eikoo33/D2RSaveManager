import { onMounted, onUnmounted } from 'vue'
import { ensureConfig } from './config'
import { refreshStatus, store } from './store'

/** refresh of the status: every 2 s while the game runs (continuous scan), otherwise every 10 s */
const POLL_LIVE_MS = 2000
const POLL_IDLE_MS = 10000

/**
 * Regular reading of the status, for the root of a page (App, OverlayApp): at the mount, then until the unmount. The
 * settings and the views follow it.
 */
export function useStatusPolling() {
  let poll: number | undefined
  let lastRevision = ''

  async function tick() {
    await refreshStatus()
    // configuration read once at load (backend stopped: at the next status that answers), then read again when the status
    // announces another version of the settings (changed elsewhere, backend restarted)
    await ensureConfig(store.status?.settingsVersion)
    // the game (or another tool) changed the saves: the views are reloaded
    const s = store.status
    if (s && lastRevision && s.revision !== lastRevision) store.revision++
    if (s) lastRevision = s.revision
  }

  async function loop() {
    try {
      await tick()
    } finally {
      poll = window.setTimeout(loop, store.status?.gameRunning ? POLL_LIVE_MS : POLL_IDLE_MS)
    }
  }

  onMounted(() => void loop())
  onUnmounted(() => clearTimeout(poll))
}
