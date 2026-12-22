import { describe, expect, it } from 'vitest'
import css from './style.css?raw'

/**
 * No component keeps a local value that contradicts the variables of style.css: its literal colours, its rounded
 * corners and its fonts are the ones of the lists below, each with its reason. The lists are exact: a literal that is
 * no longer in its file is removed from them.
 */

// every component, read as text
const components = import.meta.glob<string>('./**/*.vue', { eager: true, query: '?raw', import: 'default' })

/**
 * text of a component (`App` or one of the components folder), without its comments; its script and its template are
 * included (an SVG carries colours)
 */
const source = (component: string) =>
  (components[`./components/${component}.vue`] ?? components[`./${component}.vue`])
    .replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, '')
    .replace(/^\s*\/\/.*$/gm, '')

/** values found by the first group of `pattern`, each one once */
const found = (component: string, pattern: RegExp) =>
  [...new Set([...source(component).matchAll(pattern)].map(([, value]) => value.trim()))].sort()

const COLOUR = /(#[0-9a-f]{3,8}\b|(?:rgb|hsl)a?\([^)]*\))/gi
const RADIUS = /border(?:-\w+)*-radius:\s*([^;]+);/g
const FONT = /font-family:\s*([^;]+);/g

const SHARED_RADII = ['0', 'var(--radius)', 'var(--radius-float)', '50%']
const SHARED_FONTS = ['var(--body)', 'var(--display)']

// reasons shared by several components
const SUCCESS = 'green of a success, no variable'
const WARNING = 'yellow of a warning, no variable'
const VEIL = 'black veil over the page, behind a window'
const SHADOW = 'black shadow'
const CHOSEN = 'warm background of what is chosen, value of the mockups, no variable'
const FREE_ROOM = 'green of the free room, no variable'
const CHEST = 'drawing of the chest: wood and lock'
const TRIGGER = 'colour of the badge of a trigger, no variable'
const NESTED = 'row of a floating menu: its corner follows the one of the menu, 4 px inside'

/** literals allowed in a component, each with its reason */
type Allowed = Record<string, Record<string, string>>

const PART_A = [
  'AboutDialog',
  'BackupRestore',
  'BackupSettings',
  'BufferPanel',
  'CarryConflicts',
  'CharacterCard',
  'CharactersView',
  'CollectionBar',
  'CollectionEntryDetail',
  'CollectionRestoreDialog',
  'CollectionStats',
  'CollectionView',
  'CollectionWall',
  'CopiesPanel',
  'DataImportDialog',
  'DialogHost',
  'ExperienceBar',
  'ExportMenu',
  'FavouriteListMenu',
  'FavouritesPanel',
  'FavouritesView',
  'FolderSidebar',
  'FreeSpacePanel',
]

const COLOURS_A: Allowed = {
  AboutDialog: { 'rgba(0, 0, 0, 0.6)': VEIL },
  BackupRestore: { '#2a2118': CHOSEN, '#9fd49a': SUCCESS },
  BackupSettings: {
    '#9fd49a': SUCCESS,
    '#35603a': 'border of a green badge, no variable',
    '#ffcc66': TRIGGER,
    '#6b5320': TRIGGER,
    '#9fc7e8': TRIGGER,
    '#2f4a61': TRIGGER,
    '#6b2f2a': 'border of the red badge of a git error, no variable',
  },
  BufferPanel: { '#ffcc66': WARNING },
  CarryConflicts: { '#ffcc66': WARNING },
  CharacterCard: { 'rgba(0, 0, 0, 0.35)': SHADOW },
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
  CollectionWall: { '#2a2118': CHOSEN },
  DataImportDialog: { '#ffcc66': WARNING, 'rgba(0, 0, 0, 0.6)': VEIL },
  DialogHost: { 'rgba(0, 0, 0, 0.6)': VEIL },
  ExportMenu: { 'rgba(0, 0, 0, 0.5)': SHADOW },
  FavouriteListMenu: { 'rgba(0, 0, 0, 0.5)': SHADOW },
  FreeSpacePanel: { '#3f9a4c': FREE_ROOM },
}

const RADII_A: Allowed = {
  ExportMenu: { 'calc(var(--radius-float) - 4px)': NESTED },
  FavouriteListMenu: { 'calc(var(--radius-float) - 4px)': NESTED },
}

const FONTS_A: Allowed = {
  BackupSettings: { 'var(--mono, monospace)': 'text of a commit message, in a fixed-width font' },
}

// one block per cleaning pass: its files and its allowed literals
const FILES = [...PART_A]
const COLOURS: Allowed = { ...COLOURS_A }
const RADII: Allowed = { ...RADII_A }
const FONTS: Allowed = { ...FONTS_A }

/** literals of a component that the list allows, sorted like the ones found */
const allowed = (list: Allowed, component: string) => Object.keys(list[component] ?? {}).sort()

it('gives one radius to every floating element', () => {
  expect(css).toMatch(/\n {2}--radius-float: 12px;\n/)
})

describe.each(FILES)('local styles of %s', (component) => {
  it('writes no other colour than the variables and its allowed literals', () => {
    expect(found(component, COLOUR)).toEqual(allowed(COLOURS, component))
  })

  it('rounds only what floats, with the shared radius', () => {
    const local = found(component, RADIUS).filter((radius) => !SHARED_RADII.includes(radius))
    expect(local).toEqual(allowed(RADII, component))
  })

  it('uses the shared fonts, never Georgia', () => {
    const local = found(component, FONT).filter((font) => !SHARED_FONTS.includes(font))
    expect(local).toEqual(allowed(FONTS, component))
    expect(source(component)).not.toContain('Georgia')
  })
})
