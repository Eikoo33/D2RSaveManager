import { reactive } from 'vue'
import { api, ApiError, type Status } from './api'

export interface Toast {
  id: number
  kind: 'ok' | 'error' | 'info'
  text: string
}

export const store = reactive({
  status: null as Status | null,
  offline: false,
  /** incrémenté après chaque modification pour que les vues se rechargent */
  revision: 0,
  toasts: [] as Toast[],
  /** fiche à ouvrir dans l'onglet Characters (clic sur un nom de personnage ou de coffre, n'importe où) */
  navigate: null as { kind: 'character' | 'stash'; id: string } | null,
})

/** Ouvre la fiche d'un propriétaire d'objet : personnage, ou coffre partagé. */
export function openOwner(ownerType: string, ownerId: string) {
  store.navigate = { kind: ownerType === 'stash' ? 'stash' : 'character', id: ownerId }
}

let toastId = 0

export function toast(text: string, kind: Toast['kind'] = 'ok', ms = 4500) {
  const id = ++toastId
  store.toasts.push({ id, kind, text })
  setTimeout(() => {
    const i = store.toasts.findIndex((t) => t.id === id)
    if (i >= 0) store.toasts.splice(i, 1)
  }, ms)
}

export function toastError(e: unknown) {
  toast(e instanceof Error ? e.message : String(e), 'error', 7000)
}

export async function refreshStatus() {
  try {
    store.status = await api.status()
    localStorage.setItem('lang', store.status.language)
    store.offline = false
  } catch (e) {
    store.offline = e instanceof ApiError && e.code === 'OFFLINE'
  }
}

export function changed() {
  store.revision++
  void refreshStatus()
}

/** Couleurs des qualités, inspirées du jeu. */
export function qualityClass(quality: string, runeword: boolean): string {
  return runeword ? 'q-runeword' : `q-${quality}`
}
