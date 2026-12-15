import { onActivated, onDeactivated, onMounted, onUnmounted } from 'vue'

/** période du rafraîchissement d'une vue, en millisecondes */
const PERIOD_MS = 5000

/**
 * rafraîchissement périodique d'une vue gardée en vie (`KeepAlive`), partagé par les onglets Sauvegardes et Scans :
 * `load()` au montage, puis `refresh()` toutes les 5 secondes. L'horloge s'arrête quand la vue est mise en veille ou
 * disparaît ; à son retour, la vue est rafraîchie aussitôt et l'horloge repart.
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
    // premier affichage : le montage s'en charge
    if (!mounted) return
    void refresh()
    start()
  })
  onDeactivated(stop)
  onUnmounted(stop)
}
