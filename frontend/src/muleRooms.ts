import { computed, onMounted, onUnmounted, shallowReactive, watch } from 'vue'
import { api, type CharacterInfo } from './api'
import { type FreeSpace, freeSpace } from './freeSpace'
import { isMule, store } from './store'

/** Free room of a mule, or why its sheet could not be read. */
export type MuleRoom = { space: FreeSpace; error: null } | { space: null; error: string }

/** sheets asked at the same time: the browser opens six connections at most, and the page has other requests */
const AT_ONCE = 4

/**
 * Free room of every mule of the game mode shown, archives included. It lives as long as the page, not as the view that
 * shows it. What is read is kept until the saves change; it then stays shown until its next reading.
 */
export const muleRooms = shallowReactive({
  /** the characters of every folder, null before the first answer */
  characters: null as CharacterInfo[] | null,
  /** why they could not be read, null when they were */
  error: null as string | null,
  /** what is known of each mule, by its id, with the revision of the saves it comes from */
  rooms: shallowReactive(new Map<string, MuleRoom & { revision: number }>()),
})

export const mules = computed(() => muleRooms.characters?.filter(({ name }) => isMule(name)) ?? [])

/**
 * What is known of a mule, undefined before its first reading. The sheet of a save that cannot be read is never asked:
 * it has no item, and would look empty.
 */
export const roomOf = ({ id, error }: CharacterInfo): MuleRoom | undefined =>
  error === null ? muleRooms.rooms.get(id) : { space: null, error }

/** the first list, or the first reading of a mule, is still to come */
export const roomsAwaited = computed(() =>
  muleRooms.characters ? mules.value.some((mule) => !roomOf(mule)) : muleRooms.error === null,
)

/** a view shows the rooms: nothing is asked without it */
let shown = false
/** revision of the saves that gave the characters */
let listed: number | null = null
let listing = false
/** mules whose sheet is asked, by their id */
const asked = new Set<string>()

/** asks for what is missing: the characters, then the sheets, a few at a time. Each answer calls it again */
function readNext() {
  if (!shown) return
  if (listed !== store.revision) return void readCharacters()
  const missing = mules.value.filter(
    ({ id, error }) => error === null && !asked.has(id) && muleRooms.rooms.get(id)?.revision !== store.revision,
  )
  for (const mule of missing.slice(0, AT_ONCE - asked.size)) void readRoom(mule)
}

async function readCharacters() {
  if (listing) return
  listing = true
  const { revision } = store
  const [answer] = await Promise.allSettled([api.characters()])
  listing = false
  // the saves have changed meanwhile: this answer is the one of the former ones
  if (revision !== store.revision) return readNext()
  if (answer.status === 'rejected') {
    muleRooms.error = (answer.reason as Error).message
    return
  }
  listed = revision
  Object.assign(muleRooms, { characters: answer.value, error: null })
  readNext()
}

async function readRoom({ id, folder, name }: CharacterInfo) {
  asked.add(id)
  const { revision } = store
  let room: MuleRoom
  try {
    const { items, hiddenCells } = await api.character(folder, name)
    room = { space: freeSpace(items, hiddenCells), error: null }
  } catch (e) {
    room = { space: null, error: (e as Error).message }
  }
  asked.delete(id)
  if (revision === store.revision) muleRooms.rooms.set(id, { ...room, revision })
  readNext()
}

/** what has failed is asked again. Its reason stays until the answer */
function retry() {
  for (const room of muleRooms.rooms.values()) if (room.error !== null) room.revision = -1
  readNext()
}

/** To call in the `setup` of the view that shows the rooms, one at a time: they are read while it is there. */
export function followMuleRooms() {
  onMounted(() => {
    shown = true
    readNext()
  })
  onUnmounted(() => (shown = false))
  watch([() => store.revision, mules], readNext)
  // the backend answers again, or simply its status
  watch(() => store.status, retry)
}
