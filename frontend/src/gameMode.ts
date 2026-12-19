import { computed } from 'vue'
import type { GameMode } from './api'
import { t } from './i18n'
import { store } from './store'

/** nom d'un mode dans la langue de l'interface : « Reign of the Warlock, Hardcore » */
export function modeName(mode: GameMode): string {
  return t('gameMode.name', {
    kind: t(`gameMode.kind.${mode.gameKind}`),
    hardcore: t(`gameMode.hardcore.${mode.hardcore}`),
  })
}

/** vrai si les deux modes sont le même */
export const sameMode = (a: GameMode, b: GameMode) => a.gameKind === b.gameKind && a.hardcore === b.hardcore

/**
 * Texte des listes vides quand le mode affiché n'a aucune sauvegarde (absent de `gameModes` : mode choisi par une
 * bascule, montré vide) ; null s'il en a, ou tant que le statut n'est pas lu.
 */
export const noSaveInMode = computed(() => {
  const s = store.status
  if (!s || s.gameModes.some((m) => sameMode(m, s.gameMode))) return null
  return t('gameMode.noSave', { mode: modeName(s.gameMode) })
})
