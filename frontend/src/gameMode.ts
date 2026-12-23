import { computed } from 'vue'
import type { GameMode } from './api'
import { t } from './i18n'
import { store } from './store'

/** name of a mode in the language of the interface: "Reign of the Warlock, Hardcore" */
export function modeName(mode: GameMode): string {
  return t('gameMode.name', {
    kind: t(`gameMode.kind.${mode.gameKind}`),
    hardcore: t(`gameMode.hardcore.${mode.hardcore}`),
  })
}

/** true if the two modes are the same */
export const sameMode = (a: GameMode, b: GameMode) => a.gameKind === b.gameKind && a.hardcore === b.hardcore

/**
 * Text of the empty lists when the mode shown has no save (missing from `gameModes`: mode chosen with a toggle, shown
 * empty); null if it has some, or as long as the status is not read.
 */
export const noSaveInMode = computed(() => {
  const s = store.status
  if (!s || s.gameModes.some((m) => sameMode(m, s.gameMode))) return null
  return t('gameMode.noSave', { mode: modeName(s.gameMode) })
})
