import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterInfo,
  type DescribedItem,
  type ItemRecord,
  type Status,
  type StashInfo,
} from '../api'
import { dialog } from '../dialogs'
import { endItemDrag } from '../itemDrag'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import BufferPanel from './BufferPanel.vue'
import EquipmentDoll from './EquipmentDoll.vue'
import { DOLL_COLS, DOLL_ROWS, SLOTS } from '../dollSlots'
import ItemGrid from './ItemGrid.vue'
import { itemTypeIcon } from '../itemTypeIcons'

/** objet décrit, comme `ItemRecord.item` */
const described = (over: Partial<DescribedItem>): DescribedItem => ({
  name: '',
  baseName: '',
  code: '',
  category: 'misc',
  categoryLabel: '',
  quality: 'normal',
  qualityLabel: 'Normal',
  tier: null,
  runeword: false,
  ethereal: false,
  identified: true,
  itemLevel: 1,
  levelReq: null,
  strengthReq: null,
  dexterityReq: null,
  requiredClass: null,
  defense: null,
  durability: null,
  maxDurability: null,
  quantity: null,
  sockets: 0,
  properties: [],
  setBonuses: [],
  socketed: [],
  setKey: null,
  setItemId: null,
  uniqueId: null,
  invWidth: 1,
  invHeight: 1,
  graphic: null,
  equipSlots: [],
  ...over,
})

const CHARM: BufferedItem = {
  reference: '/Eikar.d2s|character|1012-1034|4104371330|e83120aeac99aa76',
  name: 'Ruby Small Charm',
  itemId: '/Eikar#4',
  ownerId: '/Eikar',
  folder: '',
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 2,
  y: 0,
  invWidth: 1,
  invHeight: 1,
  equipSlots: [],
  contentHash: 'e83120aeac99aa76',
  duplicateId: false,
  item: described({
    name: 'Ruby Small Charm',
    baseName: 'Small Charm',
    code: 'cm1',
    category: 'char',
    categoryLabel: 'Small Charm',
    quality: 'magic',
    qualityLabel: 'Magic',
    graphic: 2,
    properties: ['+5 to Life'],
  }),
}
const GRIP: BufferedItem = {
  reference: 'Archive/Lydia.d2s|character|920-959|2662620430|84aa7b8472e06373',
  name: 'Venom Grip',
  itemId: 'Archive/Lydia#0',
  ownerId: 'Archive/Lydia',
  folder: 'Archive',
  location: 'stash',
  locationLabel: 'Personal stash',
  x: 0,
  y: 4,
  invWidth: 2,
  invHeight: 2,
  equipSlots: [10],
  contentHash: '84aa7b8472e06373',
  duplicateId: false,
  item: described({
    name: 'Venom Grip',
    baseName: 'Demonhide Gloves',
    code: 'xlg',
    category: 'glov',
    categoryLabel: 'Gloves',
    quality: 'unique',
    qualityLabel: 'Unique',
    uniqueId: 291,
    invWidth: 2,
    invHeight: 2,
    equipSlots: [10],
    properties: ['+5% to Maximum Poison Resist'],
  }),
}
const RUNE: BufferedItem = {
  reference: '/Shared.d2i|tab0|300-314|-|0123456789abcdef',
  name: 'Ber Rune',
  itemId: '/Shared.d2i#7',
  ownerId: '/Shared.d2i',
  folder: '',
  location: 'stash-tab-1',
  locationLabel: 'Tab 1',
  x: 3,
  y: 1,
  invWidth: 1,
  invHeight: 1,
  equipSlots: [],
  contentHash: '0123456789abcdef',
  duplicateId: false,
  item: described({ name: 'Ber Rune', baseName: 'Ber Rune', code: 'r30', category: 'rune', categoryLabel: 'Rune' }),
}

const CHARACTERS = [
  { id: '/Eikar', name: 'Eikar', folder: '', archived: false },
  { id: 'Archive/Lydia', name: 'Lydia', folder: 'Archive', archived: true },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', folder: '', archived: false }] as StashInfo[]

const view = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })

let read: ReturnType<typeof vi.spyOn>
let remove: ReturnType<typeof vi.spyOn>
let clear: ReturnType<typeof vi.spyOn>

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  dialog.current = null
  moveBuffer.entries = []
  moveBuffer.unverified = []
  moveBuffer.notices = []
  moveBuffer.loadError = null
  read = vi.spyOn(api, 'buffer').mockResolvedValue(view({ entries: [CHARM, GRIP] }))
  remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(view({ entries: [GRIP] }))
  clear = vi.spyOn(api, 'clearBuffer').mockResolvedValue(view())
})

async function open(props = { characters: CHARACTERS, stashes: STASHES }) {
  const w = mount(BufferPanel, { props })
  await flushPromises()
  return w
}

const panel = (w: VueWrapper) => w.get('.buffer-panel')
const entries = (w: VueWrapper) => w.findAll('.buffer-panel .entry')
/** nom, propriétaire et place de chaque objet du tampon, chacun dans son élément */
const listed = (w: VueWrapper) =>
  entries(w).map((e) => [e.get('.name').text(), e.get('.owner').text(), e.get('.place').text()])
const clearButton = (w: VueWrapper) => w.find('.buffer-panel button.clear')

describe('panneau du tampon : lecture', () => {
  it("lit le tampon à l'ouverture et montre chaque objet avec son propriétaire et sa place", async () => {
    const w = await open()
    expect(read).toHaveBeenCalledOnce()
    expect(panel(w).get('.panel-title').text()).toBe('Buffer (2)')
    expect(panel(w).get('ul.entries').classes()).toContain('tile-grid')
    expect(listed(w)).toEqual([
      ['Ruby Small Charm', 'Eikar', 'Inventory'],
      ['Venom Grip', 'Lydia (Archive)', 'Personal stash'],
    ])
  })

  it("nomme un coffre partagé, et montre l'id d'un propriétaire pas encore lu", async () => {
    read.mockResolvedValue(view({ entries: [RUNE, CHARM] }))
    const w = await open({ characters: [], stashes: STASHES })
    expect(listed(w)).toEqual([
      ['Ber Rune', 'Shared stash', 'Tab 1'],
      ['Ruby Small Charm', '/Eikar', 'Inventory'],
    ])
  })

  it('invite à y glisser un objet quand il est vide, sans bouton pour le vider', async () => {
    read.mockResolvedValue(view())
    const w = await open()
    expect(panel(w).get('.panel-title').text()).toBe('Buffer (0)')
    expect(panel(w).get('.empty').text()).toBe('Drag an item here to put it in the buffer.')
    expect(clearButton(w).exists()).toBe(false)
  })

  it('le dit en français', async () => {
    store.status = { language: 'fr' } as Status
    read.mockResolvedValue(view())
    const w = await open()
    expect(panel(w).get('.panel-title').text()).toBe('Tampon (0)')
    expect(panel(w).get('.empty').text()).toBe('Glissez un objet ici pour le mettre dans le tampon.')
  })

  it('relit le tampon quand les sauvegardes changent', async () => {
    const w = await open()
    read.mockResolvedValue(view({ entries: [GRIP] }))
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(listed(w).map(([name]) => name)).toEqual(['Venom Grip'])
  })

  it('dit pourquoi le tampon ne se lit pas, puis le relit quand les sauvegardes changent', async () => {
    read.mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = await open()
    const error = panel(w).get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(entries(w)).toHaveLength(2)
  })
})

const MISSING = { name: 'Shako', reason: 'missing', message: 'The item is no longer in the saves.' } as const
const MODIFIED = { name: 'Ring', reason: 'modified', message: 'The item was modified in its save.' } as const
const UNREADABLE = { reference: GRIP.reference, name: 'Venom Grip', file: 'Archive/Lydia.d2s' }
/** texte de chaque message du panneau */
const notices = (w: VueWrapper) => w.findAll('.buffer-panel .notice .text').map((n) => n.text())
/** relit le tampon, comme après un changement des sauvegardes */
async function reread() {
  store.revision++
  await flushPromises()
}

describe('panneau du tampon : messages des références retirées ou non vérifiées', () => {
  it('nomme chaque objet retiré du tampon par la lecture, avec la raison du backend', async () => {
    read.mockResolvedValue(view({ entries: [CHARM], removed: [MISSING, MODIFIED] }))
    const w = await open()
    expect(w.findAll('.buffer-panel .notice.removed .text').map((n) => n.text())).toEqual([
      'Removed from the buffer: Shako. The item is no longer in the saves.',
      'Removed from the buffer: Ring. The item was modified in its save.',
    ])
  })

  it('nomme chaque objet gardé sans vérification, avec le fichier qui ne se lit pas', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    const w = await open()
    expect(w.findAll('.buffer-panel .notice.unverified .text').map((n) => n.text())).toEqual([
      'Not checked: Venom Grip (Archive/Lydia.d2s cannot be read), kept in the buffer.',
    ])
    expect(entries(w)).toHaveLength(0)
    expect(clearButton(w).exists()).toBe(true)
  })

  it('le dit en français', async () => {
    store.status = { language: 'fr' } as Status
    read.mockResolvedValue(
      view({
        removed: [{ name: 'Shako', reason: 'missing', message: "L'objet n'est plus dans les sauvegardes." }],
        unverified: [UNREADABLE],
      }),
    )
    const w = await open()
    expect(notices(w)).toEqual([
      "Retiré du tampon : Shako. L'objet n'est plus dans les sauvegardes.",
      'Non vérifié : Venom Grip (Archive/Lydia.d2s ne peut pas être lu), gardé dans le tampon.',
    ])
    expect(panel(w).get('.notice button.close').attributes('title')).toBe('Fermer')
    const removeReference = panel(w).get('.notice.unverified button.remove-reference')
    expect(removeReference.text()).toBe('Retirer du tampon')
    expect(removeReference.attributes('title')).toBe(
      'Retire du tampon cet objet non vérifié ; il reste dans sa sauvegarde',
    )
  })

  it('garde les messages des lectures précédentes, ajoutés à la suite', async () => {
    read.mockResolvedValueOnce(view({ removed: [MISSING] })).mockResolvedValueOnce(view({ removed: [MODIFIED] }))
    const w = await open()
    await reread()
    expect(notices(w)).toEqual([
      'Removed from the buffer: Shako. The item is no longer in the saves.',
      'Removed from the buffer: Ring. The item was modified in its save.',
    ])
  })

  it('ne répète pas un message ouvert : même objet et même raison, ou même référence non vérifiée', async () => {
    read.mockResolvedValue(view({ removed: [MISSING], unverified: [UNREADABLE] }))
    const w = await open()
    await reread()
    expect(notices(w)).toHaveLength(2)
    read.mockResolvedValue(view({ removed: [{ ...MODIFIED, name: 'Shako' }] }))
    await reread()
    expect(notices(w)).toHaveLength(3)
  })

  it('garde les messages quand le panneau est fermé puis rouvert', async () => {
    read.mockResolvedValueOnce(view({ removed: [MISSING] }))
    ;(await open()).unmount()
    const w = await open()
    expect(notices(w)).toEqual(['Removed from the buffer: Shako. The item is no longer in the saves.'])
  })

  it('ferme un message par son bouton ✕, sans rien demander au backend', async () => {
    read.mockResolvedValueOnce(view({ removed: [MISSING, MODIFIED], unverified: [UNREADABLE] }))
    const w = await open()
    const close = panel(w).findAll('.notice button.close')
    expect(close.map((b) => [b.text(), b.attributes('title'), b.classes('ghost')])).toEqual([
      ['✕', 'Close', true],
      ['✕', 'Close', true],
      ['✕', 'Close', true],
    ])
    await close[0].trigger('click')
    await panel(w).findAll('.notice button.close')[1].trigger('click')
    expect(notices(w)).toEqual(['Removed from the buffer: Ring. The item was modified in its save.'])
    expect(remove).not.toHaveBeenCalled()
  })

  it('remontre un message fermé si une lecture suivante le donne de nouveau', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    const w = await open()
    await panel(w).get('.notice button.close').trigger('click')
    expect(notices(w)).toEqual([])
    await reread()
    expect(notices(w)).toHaveLength(1)
  })

  it('retire du tampon une référence non vérifiée par un bouton encadré, et ferme son message', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    remove.mockResolvedValue(view())
    const w = await open()
    const button = panel(w).get('.notice.unverified button.remove-reference')
    expect(button.text()).toBe('Remove from the buffer')
    expect(button.attributes('title')).toBe('Remove this unchecked item from the buffer; it stays in its save')
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith(GRIP.reference)
    expect(notices(w)).toEqual([])
    expect(clearButton(w).exists()).toBe(false)
  })

  it('montre aussi les messages de la vue renvoyée par une action', async () => {
    remove.mockResolvedValue(view({ entries: [GRIP], removed: [MISSING] }))
    const w = await open()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(notices(w)).toEqual(['Removed from the buffer: Shako. The item is no longer in the saves.'])
  })
})

describe('panneau du tampon : tuiles', () => {
  it('montre chaque objet en tuile : son image, et son nom à la couleur de sa qualité', async () => {
    const w = await open()
    const images = entries(w).map((e) => e.get('.type-icon img').attributes('src'))
    expect(images).toEqual(
      [CHARM, GRIP].map((b) => (itemTypeIcon(b.item.code, b.item.category, b.item) as { src: string }).src),
    )
    expect(entries(w).map((e) => e.get('.name').classes())).toEqual([['name', 'q-magic'], ['name', 'q-unique']])
  })

  it("marque d'un « ⧉ » orange, au coin de son image, l'objet à l'identifiant du jeu en double, et lui seul", async () => {
    read.mockResolvedValue(view({ entries: [CHARM, { ...GRIP, duplicateId: true }] }))
    const w = await open()
    expect(entries(w).map((e) => e.find('.icon-box .duplicate-mark').exists())).toEqual([false, true])
  })

  it("nomme l'objet dans la langue des objets d'aujourd'hui, celle de sa description", async () => {
    read.mockResolvedValue(view({ entries: [{ ...CHARM, item: { ...CHARM.item, name: 'Petit charme de rubis' } }] }))
    const w = await open()
    expect(listed(w)).toEqual([['Petit charme de rubis', 'Eikar', 'Inventory']])
  })

  it('signale le survol de chaque tuile, avec son objet', async () => {
    const w = await open()
    await entries(w)[1].trigger('mouseenter')
    await entries(w)[0].trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[GRIP], [CHARM]])
  })

  it("n'a pas de colonne de fiche, et un clic sur une tuile ne la choisit pas", async () => {
    const w = await open()
    await entries(w)[1].trigger('click')
    expect(w.find('.buffer-panel .card').exists()).toBe(false)
    expect(w.find('.buffer-panel .tooltip').exists()).toBe(false)
    expect(entries(w).filter((e) => e.classes('sel'))).toEqual([])
  })

  it("n'a pas de tuiles quand le tampon est vide", async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    const w = await open()
    expect(w.find('.buffer-panel .entries').exists()).toBe(false)
  })
})

describe('panneau du tampon : retirer et vider', () => {
  it('retire un objet par son bouton ✕, avec sa référence, et montre le tampon renvoyé', async () => {
    const w = await open()
    const button = entries(w)[0].get('button.remove')
    expect(button.text()).toBe('✕')
    expect(button.classes()).toContain('ghost')
    expect(button.attributes('title')).toBe('Remove from the buffer')
    await button.trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith(CHARM.reference)
    expect(listed(w).map(([name]) => name)).toEqual(['Venom Grip'])
  })

  it("dit pourquoi un objet n'a pas pu être retiré, en le nommant", async () => {
    remove.mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    const w = await open()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    const refused = panel(w).get('.refused')
    expect(refused.text()).toBe('Ruby Small Charm: This reference is not in the buffer.')
    expect(refused.classes()).toContain('error-text')
    expect(entries(w)).toHaveLength(2)
  })

  it('vide le tampon par un bouton encadré, après confirmation', async () => {
    const w = await open()
    const button = clearButton(w)
    expect(button.text()).toBe('Empty the buffer')
    expect(button.attributes('title')).toBe('Remove every item from the buffer; the items stay in their saves')
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    await flushPromises()
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Empty the buffer?',
      message: 'The items stay in their saves.',
      okLabel: 'Empty',
      danger: false,
    })
    expect(clear).not.toHaveBeenCalled()
    dialog.current!.resolve('')
    await flushPromises()
    expect(clear).toHaveBeenCalledOnce()
    expect(entries(w)).toHaveLength(0)
  })

  it('ferme en le vidant les messages des références non vérifiées, pas ceux des objets retirés', async () => {
    read.mockResolvedValue(view({ entries: [CHARM], removed: [MISSING], unverified: [UNREADABLE] }))
    const w = await open()
    await clearButton(w).trigger('click')
    await flushPromises()
    dialog.current!.resolve('')
    await flushPromises()
    expect(notices(w)).toEqual(['Removed from the buffer: Shako. The item is no longer in the saves.'])
  })

  it('ne vide rien si la confirmation est annulée', async () => {
    const w = await open()
    await clearButton(w).trigger('click')
    await flushPromises()
    dialog.current!.resolve(null)
    await flushPromises()
    expect(clear).not.toHaveBeenCalled()
    expect(entries(w)).toHaveLength(2)
  })

  it('le propose en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(clearButton(w).text()).toBe('Vider le tampon')
    expect(clearButton(w).attributes('title')).toBe(
      'Retire tous les objets du tampon ; ils restent dans leurs sauvegardes',
    )
    expect(entries(w)[0].get('button.remove').attributes('title')).toBe('Retirer du tampon')
    await clearButton(w).trigger('click')
    await flushPromises()
    expect(dialog.current).toMatchObject({
      title: 'Vider le tampon ?',
      message: 'Les objets restent dans leurs sauvegardes.',
      okLabel: 'Vider',
    })
  })

  it("dit pourquoi le tampon n'a pas pu être vidé", async () => {
    clear.mockRejectedValue(new ApiError(500, 'IO_ERROR', 'The buffer could not be written.'))
    const w = await open()
    await clearButton(w).trigger('click')
    await flushPromises()
    dialog.current!.resolve('')
    await flushPromises()
    const refused = panel(w).get('.refused')
    expect(refused.text()).toBe('The buffer could not be written.')
    expect(refused.classes()).toContain('error-text')
    expect(entries(w)).toHaveLength(2)
  })

  it("efface le message d'une action précédente à l'action suivante", async () => {
    remove.mockRejectedValueOnce(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    const w = await open()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(panel(w).find('.refused').exists()).toBe(true)
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(panel(w).find('.refused').exists()).toBe(false)
  })
})

describe('panneau du tampon : glisser-déposer', () => {
  it("laisse saisir un objet du tampon, avec son id d'API, pour le déposer ailleurs", async () => {
    const w = await open()
    const entry = entries(w)[1]
    expect(entry.attributes('draggable')).toBe('true')
    const dataTransfer = new DataTransfer()
    await entry.trigger('dragstart', { dataTransfer })
    expect(dataTransfer.getData('text/plain')).toBe('Archive/Lydia#0')
    expect(dataTransfer.effectAllowed).toBe('move')
    expect(w.emitted('drag')).toEqual([[GRIP]])
  })

  it('accepte un dépôt sur tout le panneau, et le signale', async () => {
    const w = await open()
    const over = new Event('dragover', { cancelable: true })
    panel(w).element.dispatchEvent(over)
    expect(over.defaultPrevented).toBe(true)
    await panel(w).trigger('drop')
    expect(w.emitted('drop')).toEqual([[]])
  })
})

describe("panneau du tampon : empreinte de l'objet glissé", () => {
  afterEach(endItemDrag)

  /** grille de 10 × 4 où déposer, avec un objet 1 × 1 en (3, 1) */
  const target = () =>
    mount(ItemGrid, {
      props: {
        items: [{ id: 'x', x: 3, y: 1, item: { name: 'Objet x', invWidth: 1, invHeight: 1 } } as ItemRecord],
        cols: 10,
        rows: 4,
        movable: true,
      },
    })
  const cell = (grid: VueWrapper, x: number, y: number) => grid.findAll('.drop-cell')[y * 10 + x]
  const footprints = (grid: VueWrapper) =>
    grid.findAll('.footprint').map((f) => [f.attributes('style'), f.classes().includes('bad')])

  it("donne la taille de l'objet du tampon à son empreinte sur une grille", async () => {
    const w = await open()
    const grid = target()
    await entries(w)[1].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await cell(grid, 0, 0).trigger('dragenter')
    expect(footprints(grid)).toEqual([['grid-column: 1 / span 2; grid-row: 1 / span 2;', false]])
    await cell(grid, 2, 0).trigger('dragenter')
    expect(footprints(grid)).toEqual([['grid-column: 3 / span 2; grid-row: 1 / span 2;', true]])
  })

  it("efface l'empreinte à la fin du glisser de l'objet du tampon", async () => {
    const w = await open()
    const grid = target()
    await entries(w)[0].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await cell(grid, 0, 0).trigger('dragenter')
    expect(footprints(grid)).toEqual([['grid-column: 1 / span 1; grid-row: 1 / span 1;', false]])
    await entries(w)[0].trigger('dragend')
    expect(footprints(grid)).toEqual([])
  })

  it("entoure en rouge l'emplacement d'une poupée qui n'accepte pas l'objet du tampon", async () => {
    const w = await open()
    const doll = mount(EquipmentDoll, {
      props: { items: [], slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS, movable: true },
    })
    const slot = (key: string) => doll.findAll('.slot')[SLOTS.findIndex((s) => s.key === key)]
    const outlined = () =>
      doll.findAll('.slot').flatMap((s, i) =>
        s.classes().includes('footprint') ? [[SLOTS[i].key, s.classes().includes('bad')]] : [],
      )
    // les gants de Lydia ne vont qu'aux mains (emplacement 10)
    await entries(w)[1].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await slot('gloves').trigger('dragenter')
    expect(outlined()).toEqual([['gloves', false]])
    await slot('head').trigger('dragenter')
    expect(outlined()).toEqual([['head', true]])
  })
})

describe("panneau du tampon : contour au survol d'un glisser", () => {
  afterEach(endItemDrag)

  /** grille d'où glisser un objet 1 × 1 */
  const source = () =>
    mount(ItemGrid, {
      props: {
        items: [{ id: 'x', x: 0, y: 0, item: { name: 'Objet x', invWidth: 1, invHeight: 1 } } as ItemRecord],
        cols: 10,
        rows: 4,
        movable: true,
      },
    })
  const outlined = (w: VueWrapper) => panel(w).classes().includes('drop-target')

  it("entoure le panneau tant qu'un objet glissé le survole, sans clignoter sur ses tuiles", async () => {
    const w = await open()
    const grid = source()
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(outlined(w)).toBe(false)
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(true)
    // le navigateur entre dans la tuile avant de quitter le panneau
    await entries(w)[0].trigger('dragenter')
    await panel(w).trigger('dragleave')
    expect(outlined(w)).toBe(true)
    await entries(w)[0].trigger('dragleave')
    expect(outlined(w)).toBe(false)
  })

  it('efface le contour au dépôt sur le panneau, et à la fin du glisser', async () => {
    const w = await open()
    const grid = source()
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    await panel(w).trigger('drop')
    expect(outlined(w)).toBe(false)
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    await grid.get('.tile').trigger('dragend')
    expect(outlined(w)).toBe(false)
  })

  it("n'entoure pas le panneau pour un objet glissé depuis le tampon, ni sans objet glissé", async () => {
    const w = await open()
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(false)
    await entries(w)[0].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(false)
    await entries(w)[0].trigger('dragend')
    // le glisser suivant, depuis une grille, l'entoure de nouveau
    await source().get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(true)
  })

  it("ne propose pas le dépôt d'un objet compact (rune, gemme, potion…), qui ne va jamais dans le tampon", async () => {
    const w = await open()
    const rune = { id: '/Eikar#9', ownerId: '/Eikar', compact: true, x: 0, y: 0, item: { name: 'Ber Rune' } }
    const grid = mount(ItemGrid, { props: { items: [rune as ItemRecord], cols: 10, rows: 4, movable: true } })
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(false)
    const over = new Event('dragover', { cancelable: true })
    panel(w).element.dispatchEvent(over)
    expect(over.defaultPrevented).toBe(false)
  })
})
