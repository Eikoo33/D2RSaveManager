import { reactive } from 'vue'
import { api, ApiError, type CharacterRef } from './api'
import { changed, toast, toastError } from './store'
import { t, tCount } from './i18n'

export interface DialogState {
  kind: 'confirm' | 'prompt' | 'alert'
  title: string
  message: string
  okLabel: string
  danger: boolean
  value: string
  placeholder: string
  resolve: (v: string | null) => void
}

export const dialog = reactive({ current: null as DialogState | null })

function open(d: Omit<DialogState, 'resolve'>): Promise<string | null> {
  return new Promise((resolve) => {
    dialog.current = {
      ...d,
      resolve: (v) => {
        dialog.current = null
        resolve(v)
      },
    }
  })
}

export async function confirmDialog(
  title: string,
  message: string,
  okLabel = t('confirm'),
  danger = false,
): Promise<boolean> {
  return (await open({ kind: 'confirm', title, message, okLabel, danger, value: '', placeholder: '' })) !== null
}

/** Avertissement à un seul bouton : se résout quand l'utilisateur l'a fermé. */
export async function alertDialog(title: string, message: string): Promise<void> {
  await open({ kind: 'alert', title, message, okLabel: t('ok'), danger: false, value: '', placeholder: '' })
}

export function promptDialog(title: string, message: string, value = '', okLabel = t('ok'), placeholder = '') {
  return open({ kind: 'prompt', title, message, okLabel, danger: false, value, placeholder })
}

/** Nom d'une place des sauvegardes : les personnages actifs, ou un dossier d'archive cité. */
export function folderLabel(folder: string) {
  return folder === '' ? t('activeCharacters') : t('folder.quoted', { name: folder })
}

/**
 * Déplace des personnages ; si le jeu est lancé, propose de forcer.
 * Renvoie true si le déplacement a eu lieu.
 */
export async function moveCharacters(refs: CharacterRef[], target: string, createTarget = false): Promise<boolean> {
  const movable = refs.filter((r) => r.folder !== target)
  if (movable.length === 0) return false
  const run = async (force: boolean) => {
    const res = await api.move(movable, target, { createTarget, force })
    const names = res.moved.map((m) => m.name).join(', ')
    const key = target === '' ? 'move.restored' : 'move.archived'
    toast(tCount(key, res.moved.length, { names, folder: folderLabel(target) }))
    changed()
    return true
  }
  try {
    return await run(false)
  } catch (e) {
    if (e instanceof ApiError && e.code === 'GAME_RUNNING') {
      const ok = await confirmDialog(
        t('move.gameTitle'),
        t('move.gameText'),
        t('move.force'),
        true,
      )
      if (ok) {
        try {
          return await run(true)
        } catch (e2) {
          toastError(e2)
        }
      }
      return false
    }
    toastError(e)
    return false
  }
}

/** Demande un nom puis crée un dossier d'archive ; renvoie son nom. */
export async function createFolderInteractive(): Promise<string | null> {
  const name = await promptDialog(
    t('folder.newTitle'),
    t('folder.newText'),
    '',
    t('folder.create'),
    t('folder.placeholder'),
  )
  if (!name || !name.trim()) return null
  try {
    await api.createFolder(name.trim())
    toast(t('folder.created', { name: name.trim() }))
    changed()
    return name.trim()
  } catch (e) {
    toastError(e)
    return null
  }
}
