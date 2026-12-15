import { onBeforeUnmount, ref, type Ref } from 'vue'

/**
 * liste déroulante faite maison, partagée par SizeSelect et ExportMenu ; `root` est la référence de gabarit de
 * l'élément qui contient le bouton et la liste. `show()` l'ouvre, `close()` la ferme, et un clic ailleurs dans la
 * page la ferme aussi. Les clics de la page ne sont écoutés que pendant qu'elle est ouverte ; le composant qui
 * disparaît ouvert cesse de les écouter.
 */
export function useDropdown(root: Ref<HTMLElement | null>) {
  const open = ref(false)

  function onOutside(e: MouseEvent) {
    if (!root.value!.contains(e.target as Node)) close()
  }
  function show() {
    open.value = true
    document.addEventListener('mousedown', onOutside)
  }
  function close() {
    open.value = false
    document.removeEventListener('mousedown', onOutside)
  }
  onBeforeUnmount(close)

  return { open, show, close }
}
