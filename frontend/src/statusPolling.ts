import { onMounted, onUnmounted } from 'vue'
import { refreshStatus, store } from './store'

/** refresh of the status: every 2 s while the game runs (continuous scan), otherwise every 10 s */
const POLL_LIVE_MS = 2000
const POLL_IDLE_MS = 10000

/**
 * Follows the data of the backend as long as the root of a page is mounted (App, OverlayApp): reads the status at once,
 * then regularly, and moves `store.revision` on when the saves have changed. A view only watches `store.revision`.
 * `afterRead` runs after each reading, before the views are told; it must not fail.
 */
export function useStatusPolling(afterRead?: () => Promise<void>) {
  let poll: number | undefined
  let lastRevision = ''

  async function tick() {
    await refreshStatus()
    await afterRead?.()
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
