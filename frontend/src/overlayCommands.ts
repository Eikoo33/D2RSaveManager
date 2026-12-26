import { reactive } from 'vue'
import { api, type BackupRun } from './api'
import type { Key } from './i18n'
import { sendToShell } from './overlayShell'

/** Command of the search field of the overlay: a text that starts with "/". */
export interface OverlayCommand {
  name: string
  /** what it does, in the interface language */
  label: Key
  /** what runs once it is chosen; missing while the command is not available: it is then greyed */
  run?: () => void
}

/** last backup asked in the overlay. It lives as long as the page, not as the panel */
export const overlayBackup = reactive({
  running: false,
  /** the run ended, null before the first one, during the next one and after a refusal */
  run: null as BackupRun | null,
  /** why the backend refused the backup, or did not answer */
  refusal: null as string | null,
})

/** removes the result of the last backup from the panel */
export const forgetBackup = () => Object.assign(overlayBackup, { run: null, refusal: null })

async function backUp() {
  if (overlayBackup.running) return
  forgetBackup()
  overlayBackup.running = true
  try {
    overlayBackup.run = (await api.runBackup()).lastRun
  } catch (e) {
    overlayBackup.refusal = (e as Error).message
  }
  overlayBackup.running = false
}

/** every command, in the order of the panel. A command becomes available with its `run` */
const COMMANDS: OverlayCommand[] = [
  { name: '/run', label: 'overlay.command.run' },
  { name: '/backup', label: 'overlay.command.backup', run: backUp },
  { name: '/room', label: 'overlay.command.room' },
  { name: '/spare', label: 'overlay.command.spare' },
  { name: '/cube', label: 'overlay.command.cube' },
  { name: '/goals', label: 'overlay.command.goals' },
  { name: '/char', label: 'overlay.command.char' },
  { name: '/fold', label: 'overlay.command.fold', run: () => sendToShell({ type: 'fold' }) },
]

/** commands whose name starts with the first word of a text, whatever its case */
export function matchingCommands(text: string): OverlayCommand[] {
  const [word] = text.toLowerCase().split(/\s/)
  return COMMANDS.filter(({ name }) => name.startsWith(word))
}
