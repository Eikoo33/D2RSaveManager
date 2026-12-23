import { onActivated, onDeactivated, onMounted, onUnmounted } from 'vue'

/** period of the refresh of a view, in milliseconds */
const PERIOD_MS = 5000

/**
 * periodic refresh of a view kept alive (`KeepAlive`), shared by the Backups and Scans tabs: `load()` on mount, then
 * `refresh()` every 5 seconds. The timer stops when the view is deactivated or disappears; when it comes back, the view
 * is refreshed at once and the timer starts again.
 */
export function usePolling(load: () => Promise<void>, refresh: () => Promise<void>) {
  let timer: number | undefined
  function start() {
    stop()
    timer = window.setInterval(refresh, PERIOD_MS)
  }
  function stop() {
    window.clearInterval(timer)
  }

  let mounted = false
  onMounted(async () => {
    await load()
    mounted = true
    start()
  })
  onActivated(() => {
    // first display: the mount takes care of it
    if (!mounted) return
    void refresh()
    start()
  })
  onDeactivated(stop)
  onUnmounted(stop)
}
