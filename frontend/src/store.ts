import { reactive } from 'vue'
import { api, ApiError, type Status } from './api'

export interface Toast {
  id: number
  kind: 'ok' | 'error' | 'info'
  text: string
  /** la notification reste jusqu'à ce que l'utilisateur la ferme : elle a un bouton de fermeture */
  closable: boolean
}

export const store = reactive({
  status: null as Status | null,
  offline: false,
  /** incrémenté après chaque modification pour que les vues se rechargent */
  revision: 0,
  toasts: [] as Toast[],
  /** fiche à ouvrir dans l'onglet Characters (clic sur un nom de personnage ou de coffre, n'importe où) */
  navigate: null as { kind: 'character' | 'stash'; id: string; itemId?: string } | null,
  /**
   * demande d'ouverture de l'onglet Transfer, sous-onglet Favourites : un nouvel objet à chaque demande ; `itemId`
   * (`ItemRecord.id`) montre les listes de cet objet
   */
  openFavourites: null as { itemId?: string } | null,
})

/**
 * Ouvre la fiche d'un propriétaire d'objet : personnage, ou coffre partagé.
 * Avec `itemId`, l'objet est sélectionné et son emplacement (onglet du coffre, groupe du personnage) affiché.
 */
export function openOwner(ownerType: string, ownerId: string, itemId?: string) {
  store.navigate = { kind: ownerType === 'stash' ? 'stash' : 'character', id: ownerId, itemId }
}

/** Ouvre Transfer › Favourites, sur les listes de l'objet `itemId` (`ItemRecord.id`) s'il est donné. */
export function openFavourites(itemId?: string) {
  store.openFavourites = { itemId }
}

/** motif des mules (réglage), null si vide ou invalide ; mis en cache tant que le réglage ne change pas */
let muleCache: { src: string; re: RegExp | null } | null = null
export function muleRegex(): RegExp | null {
  const src = store.status?.muleRegex?.trim() ?? ''
  if (muleCache?.src !== src) {
    let re: RegExp | null = null
    try {
      re = src ? new RegExp(src, 'i') : null
    } catch {
      re = null
    }
    muleCache = { src, re }
  }
  return muleCache.re
}

/** vrai si le nom du personnage correspond au motif des mules */
export function isMule(name: string): boolean {
  return muleRegex()?.test(name) ?? false
}

let toastId = 0

/** montre une notification, retirée après `ms` millisecondes ; `ms` null la garde jusqu'à sa fermeture */
export function toast(text: string, kind: Toast['kind'] = 'ok', ms: number | null = 4500) {
  const id = ++toastId
  store.toasts.push({ id, kind, text, closable: ms === null })
  if (ms !== null) setTimeout(() => closeToast(id), ms)
}

/** retire la notification `id`, si elle est encore là */
export function closeToast(id: number) {
  const i = store.toasts.findIndex((t) => t.id === id)
  if (i >= 0) store.toasts.splice(i, 1)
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

/**
 * Couleurs des qualités, inspirées du jeu : un mot runique dans la sienne, une rune (catégorie `rune`) en orange,
 * sinon la couleur de sa qualité.
 */
export function qualityClass(quality: string, runeword: boolean, category: string): string {
  if (runeword) return 'q-runeword'
  return category === 'rune' ? 'q-rune' : `q-${quality}`
}
