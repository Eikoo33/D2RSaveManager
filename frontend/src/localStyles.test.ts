import { describe, expect, it } from 'vitest'
import css from './style.css?raw'

/**
 * No component keeps a local value that contradicts the variables of style.css: its literal colours, its rounded
 * corners and its fonts are the ones of the lists below, each with its reason. The components are read from the folder,
 * so a new one is covered without being declared. The lists are exact: a literal that is no longer in its file is
 * removed from them.
 */

// App and every component, read as text
const files = import.meta.glob<string>(['./App.vue', './components/*.vue'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

/** name of each component (`App`, `ItemGrid`…) with its text */
const sources: Record<string, string> = Object.fromEntries(
  Object.entries(files).map(([path, text]) => [path.replace(/^.*\/|\.vue$/g, ''), text]),
)

/** text of a component without its comments; its script and its template are included (an SVG carries colours) */
const source = (component: string) =>
  sources[component].replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, '').replace(/^\s*\/\/.*$/gm, '')

/** body of a rule of the style of a component; its selector is at the start of a line */
const rule = (component: string, selector: string) => sources[component].split(`\n${selector} {`)[1].split('}')[0]

/** values found by the first group of `pattern`, each one once, sorted */
const found = (text: string, pattern: RegExp) =>
  [...new Set([...text.matchAll(pattern)].map(([, value]) => value.trim()))].sort()

const SHARED_RADII = ['0', 'var(--radius)', 'var(--radius-float)', '50%']
const SHARED_FONTS = ['var(--body)', 'var(--display)']

const colours = (text: string) => found(text, /(#[0-9a-f]{3,8}\b|(?:rgb|hsl)a?\([^)]*\))/gi)
const localRadii = (text: string) =>
  found(text, /border(?:-\w+)*-radius:\s*([^;]+);/g).filter((radius) => !SHARED_RADII.includes(radius))
const localFonts = (text: string) =>
  found(text, /font-family:\s*([^;]+);/g).filter((font) => !SHARED_FONTS.includes(font))

/** literals allowed in a component, each with its reason */
type Allowed = Record<string, Record<string, string>>

// reasons shared by several literals
const SUCCESS = 'green of a success, no variable'
const WARNING = 'yellow of a warning, no variable'
const TRIGGER = 'colour of the badge of a trigger, no variable'
const AUTOMATIC = 'blue of an automatic or modified entry, no variable'
const VEIL = 'black veil over the page, behind a window'
const SHADOW = 'black shadow'
const CHOSEN = 'warm background of what is chosen, value of the mockups, no variable'
const FREE_ROOM = 'green of the free room, no variable'
const CHEST = 'drawing of the chest: wood and lock'
const BANNER = 'background and text of a full-width message'
const TOAST = 'background, frame and text of a success or of a failure'
const HEADER = 'stone plate of the header and text of its tabs, values of the mockup'
const HARDCORE = 'drawing of the hardcore banner'
const TURQUOISE = 'turquoise of the new version banner, kept by its mockup'
const WELL = 'recessed cells of the grids: background, lines and rim'
const TILE = 'background of an item tile, at rest and hovered'
const MARK = 'dark background under a mark of an item'
const PORTRAIT = 'background of the portrait'
const NESTED = 'row of a floating menu: its corner follows the one of the menu, 4 px inside'

const COLOURS: Allowed = {
  AboutDialog: { 'rgba(0, 0, 0, 0.6)': VEIL },
  App: {
    '#211d1a': HEADER,
    '#161412': HEADER,
    '#0c0b0a': HEADER,
    '#c9b48c': HEADER,
    '#f0d48a': HEADER,
    '#3a1714': BANNER,
    '#ffb3ab': BANNER,
    '#33280f': BANNER,
    '#ffd98a': BANNER,
    '#22301f': TOAST,
    '#3f6b37': TOAST,
    '#7a2e28': TOAST,
    '#ffd5d0': TOAST,
  },
  BackupRestore: { '#2a2118': CHOSEN, '#9fd49a': SUCCESS },
  BackupSettings: {
    '#9fd49a': SUCCESS,
    '#35603a': 'border of a green badge, no variable',
    '#ffcc66': TRIGGER,
    '#6b5320': TRIGGER,
    '#9fc7e8': TRIGGER,
    '#2f4a61': TRIGGER,
    '#6b2f2a': 'border of the red badge of a git error',
  },
  BufferPanel: { '#ffcc66': WARNING },
  CarryConflicts: { '#ffcc66': WARNING },
  CharacterCard: { 'rgba(0, 0, 0, 0.35)': SHADOW },
  CharacterDetail: {
    '#000': PORTRAIT,
    '#3a2d20': PORTRAIT,
    '#19140f': PORTRAIT,
    'rgba(0, 0, 0, 0.45)': SHADOW,
  },
  CharactersView: {
    '#2a2118': CHOSEN,
    '#7a4e2a': CHEST,
    '#5e3a1e': CHEST,
    '#f0d77a': CHEST,
    '#a6e0a6': FREE_ROOM,
    '#2f7a3a': FREE_ROOM,
    'rgba(24, 92, 38, 0.35)': FREE_ROOM,
    'rgba(0, 0, 0, 0.35)': SHADOW,
  },
  CollectionBar: { '#9fd49a': SUCCESS },
  CollectionRestoreDialog: { '#ffcc66': WARNING, 'rgba(0, 0, 0, 0.6)': VEIL },
  CollectionStats: { '#9fd49a': SUCCESS },
  CollectionTile: { '#080706': WELL },
  CollectionWall: { '#2a2118': CHOSEN },
  DataImportDialog: { '#ffcc66': WARNING, 'rgba(0, 0, 0, 0.6)': VEIL },
  DialogHost: { 'rgba(0, 0, 0, 0.6)': VEIL },
  EquipmentDoll: {
    '#000': WELL,
    '#080706': WELL,
    '#3f3933': WELL,
    'rgba(30, 25, 19, 0.85)': TILE,
    'rgba(60, 48, 34, 0.9)': TILE,
    'rgba(8, 7, 6, 0.8)': MARK,
  },
  ExportMenu: { 'rgba(0, 0, 0, 0.5)': SHADOW },
  FavouriteListMenu: { 'rgba(0, 0, 0, 0.5)': SHADOW },
  FreeSpacePanel: { '#3f9a4c': FREE_ROOM },
  HardcoreBanner: { '#d42a1c': HARDCORE, '#7d140c': HARDCORE, '#f4ecdc': HARDCORE, '#3b0d08': HARDCORE },
  ItemBadges: { '#9fc4d6': 'spectral blue of the ethereal state' },
  ItemGrid: {
    '#000': WELL,
    '#080706': WELL,
    '#12100e': WELL,
    '#2a251f': WELL,
    '#3f3933': WELL,
    'rgba(30, 25, 19, 0.85)': TILE,
    'rgba(60, 48, 34, 0.9)': TILE,
    'rgba(8, 7, 6, 0.8)': MARK,
    'rgba(120, 100, 70, 0.18)': 'hatching of a cell taken by a hidden item',
    '#3f9a4d': FREE_ROOM,
    'rgba(60, 170, 80, 0.06)': FREE_ROOM,
  },
  ItemMoveDialog: { '#ffcc66': WARNING, 'rgba(0, 0, 0, 0.6)': VEIL },
  ItemTile: { 'rgba(8, 7, 6, 0.8)': MARK },
  ItemsView: { '#2a2118': CHOSEN, 'rgba(8, 7, 6, 0.35)': 'darker background of the copies under their group' },
  LogPanel: { '#ffcc66': WARNING },
  MoveView: { '#ffcc66': WARNING },
  PickMark: { '#1a1408': 'dark tick on its gold plate' },
  QuestDetails: { '#ffcc66': WARNING },
  QuestsPanel: { '#ffcc66': WARNING },
  ScansView: {
    '#9fd49a': SUCCESS,
    '#9fc7e8': AUTOMATIC,
    '#2f4a61': AUTOMATIC,
    '#ffcc66': WARNING,
    '#6b5320': WARNING,
  },
  SettingsDialog: { 'rgba(0, 0, 0, 0.6)': VEIL },
  StashDetail: { '#2a2118': CHOSEN },
  UpdateBanner: { '#0f3236': TURQUOISE, '#8fe3dc': TURQUOISE, '#b5f0ea': TURQUOISE },
}

const RADII: Allowed = {
  ExportMenu: { 'calc(var(--radius-float) - 4px)': NESTED },
  FavouriteListMenu: { 'calc(var(--radius-float) - 4px)': NESTED },
  SizeSelect: { '6px': 'row lit inside the rounded open list, value of the mockup' },
}

const FONTS: Allowed = {
  BackupSettings: { 'var(--mono, monospace)': 'text of a commit message, in a fixed-width font' },
  CollectionTile: { 'Georgia, serif': 'old font of a name, to clean' },
  ItemsView: { 'Georgia, serif': 'old font of a name, to clean' },
}

/** literals of a component that the list allows, sorted like the ones found */
const allowed = (list: Allowed, component: string) => Object.keys(list[component] ?? {}).sort()

describe.each(Object.keys(sources))('local styles of %s', (component) => {
  it('writes no other colour than the variables and its allowed literals', () => {
    expect(colours(source(component))).toEqual(allowed(COLOURS, component))
  })

  it('has square corners, or the shared radius of what floats', () => {
    expect(localRadii(source(component))).toEqual(allowed(RADII, component))
  })

  it('uses the shared fonts', () => {
    expect(localFonts(source(component))).toEqual(allowed(FONTS, component))
  })
})

describe('lists of the allowed literals', () => {
  it('name only components that exist', () => {
    const listed = [COLOURS, RADII, FONTS].flatMap(Object.keys)
    expect(listed.filter((component) => !(component in sources))).toEqual([])
  })
})

describe('fixes of the local styles', () => {
  it('keeps the header of the log on the background of its window', () => {
    expect(rule('LogPanel', 'th')).toContain('background: var(--panel);')
  })

  it('derives the border of a tinted badge from its text, whatever the form of the colour', () => {
    expect(rule('ItemBadges', '.tinted,\n.badge-ethereal,\n.badge-skilltab')).toContain(
      'border-color: color-mix(in srgb, currentColor 40%, transparent);',
    )
  })
})

describe('elements that float', () => {
  it.each([
    ['App', '.toast'],
    ['ItemFavouriteLists', '.item-favourite-lists'],
    ['ItemTooltip', '.tooltip'],
    ['SizeSelect', '.options'],
    ['StatSources', '.sources'],
  ])('rounds the corners of %s (%s)', (component, selector) => {
    expect(rule(component, selector)).toContain('border-radius: var(--radius-float);')
  })

  it('squares the composition of a skill placed in its column, which does not float', () => {
    expect(rule('SkillDetails', '.composition :deep(.sources)')).toContain('border-radius: var(--radius);')
  })
})

describe('shared style sheet', () => {
  it('has square corners, or the shared radius of what floats', () => {
    expect(css).toMatch(/--radius: 0;\n\s*--radius-float: 12px;/)
    expect(localRadii(css)).toEqual([])
    expect(css.split('\n.tile-grid > li {')[1].split('}')[0]).toContain('border-radius: var(--radius-float);')
  })

  it('keeps no colour of the old palette', () => {
    expect(css).not.toMatch(/#(d4ad62|0e0c0a|16130f|1e1914|272019|30271e|e5c88f|5e4a2b)\b|rgba?\(212,\s*173,\s*98/i)
  })

  it('writes the names of the items in the font of the text', () => {
    expect(css.split('\n.item-name {')[1].split('}')[0]).toContain('font-family: var(--body);')
    // the only Georgia left: the fallback of the titles
    expect(css.match(/.*Georgia.*/g)).toEqual(["  --display: 'Cinzel', Georgia, serif;"])
  })
})
