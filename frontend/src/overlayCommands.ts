import { reactive, type Reactive } from 'vue'
import { api, type BackupOverview, type Status } from './api'
import { ITEM_SIZES, sizeText } from './freeSpace'
import { type Key, t } from './i18n'
import { showLists, showRoom, showSpare } from './overlayPanelView'
import { sendToShell } from './overlayShell'
import { changed } from './store'

/** Command of the search field of the overlay: a text that starts with "/". */
export interface OverlayCommand {
  name: string
  /** what it does, in the interface language */
  label: Key
  /**
   * what runs once it is chosen, with the text typed after its name; missing while the command is not available: it is
   * then greyed. It gives the reason when it refuses this text
   */
  run?: (typed: string) => string | void
  /** Enter never runs it from the start of its name: the user types it in full, or chooses its row */
  inFull?: true
}

/** What a command asked the backend. It lives as long as the page, not as the panel */
interface Asked<T> {
  running: boolean
  /** null before the first answer, during a request and after a refusal */
  answer: T | null
  /** why the backend refused, or did not answer */
  refusal: string | null
}
const newAsked = <T>() => reactive<Asked<T>>({ running: false, answer: null, refusal: null })

/** backup asked by `/backup` */
export const overlayBackup = newAsked<BackupOverview>()
/** scan asked by `/scan` */
export const overlayScan = newAsked<Status>()

/** removes from the panel the answer or the refusal of the last commands */
export function forgetAnswers() {
  for (const asked of [overlayBackup, overlayScan]) Object.assign(asked, { answer: null, refusal: null })
}

/** sends a request of a command, one at a time; its result takes the place of the previous ones */
async function ask<T>(asked: Reactive<Asked<T>>, request: () => Promise<T>) {
  if (asked.running) return
  forgetAnswers()
  asked.running = true
  try {
    Object.assign(asked, { answer: await request() })
  } catch (e) {
    asked.refusal = (e as Error).message
  }
  asked.running = false
}

async function rescan() {
  const status = await api.rescan()
  changed()
  return status
}

/** "2x3", with an "x" in upper case, a "×" or spaces if need be; without a size, the last one used */
function room(typed: string) {
  const sizes = ITEM_SIZES.map(([w, h]) => sizeText(w, h))
  const size = typed.replace(/\s/g, '').replace(/x/i, '×')
  if (size && !sizes.includes(size)) return t('overlay.unknownSize', { size: typed, sizes: sizes.join(', ') })
  showRoom(size || undefined)
}

/** every command. A `run` makes a command available */
const COMMANDS: OverlayCommand[] = [
  // the first one is what "/" then Enter runs: it changes nothing
  { name: '/fold', label: 'overlay.command.fold', run: () => sendToShell({ type: 'fold' }) },
  { name: '/run', label: 'overlay.command.run' },
  { name: '/backup', label: 'overlay.command.backup', run: () => void ask(overlayBackup, api.runBackup) },
  { name: '/room', label: 'overlay.command.room', run: room },
  { name: '/spare', label: 'overlay.command.spare', run: showSpare },
  { name: '/cube', label: 'overlay.command.cube' },
  { name: '/goals', label: 'overlay.command.goals' },
  { name: '/char', label: 'overlay.command.char' },
  { name: '/scan', label: 'overlay.command.scan', run: () => void ask(overlayScan, rescan) },
  { name: '/settings', label: 'overlay.command.settings', run: () => sendToShell({ type: 'openSettings' }) },
  { name: '/close', label: 'overlay.command.close', run: () => sendToShell({ type: 'closeCards' }) },
  { name: '/quit', label: 'overlay.command.quit', run: () => sendToShell({ type: 'quit' }), inFull: true },
  { name: '/buffer', label: 'overlay.command.buffer', run: () => showLists('buffer') },
  { name: '/fav', label: 'overlay.command.fav', run: () => showLists('favourites') },
  { name: '/rw', label: 'overlay.command.rw' },
  { name: '/grail', label: 'overlay.command.grail' },
  { name: '/sets', label: 'overlay.command.sets' },
  { name: '/last', label: 'overlay.command.last' },
]
const isGreyed = (command: OverlayCommand) => Number(!command.run)
// the panel shows the available ones first
COMMANDS.sort((a, b) => isGreyed(a) - isGreyed(b))

const firstWord = (text: string) => text.toLowerCase().split(/\s/)[0]

/** what follows the name of a command */
export const typedAfterName = (text: string) => text.replace(/^\S+\s*/, '')

/** commands whose name starts with the first word of a text, whatever its case */
export const matchingCommands = (text: string) => COMMANDS.filter(({ name }) => name.startsWith(firstWord(text)))

/**
 * command that Enter runs without any other choice: the one typed in full, otherwise the first available one
 * that does not have to be. None when the one typed in full is not available: a longer name is not what the
 * user wrote
 */
export function defaultCommand(text: string): OverlayCommand | undefined {
  const found = matchingCommands(text)
  const command = found.find(({ name }) => name === firstWord(text)) ?? found.find(({ run, inFull }) => run && !inFull)
  return command?.run && command
}
