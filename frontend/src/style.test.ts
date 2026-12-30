import { describe, expect, it } from 'vitest'
import html from '../index.html?raw'
import frame from './assets/frame.svg?raw'
import { CLASS_COLOR } from './classIcons'
import tooltip from './components/common/item-card/ItemTooltip.vue?raw'
import css from './style.css?raw'
import textures from './textures.css?raw'
import overlayLists from './components/overlay/overlayListPart.css?raw'

// files of the fonts folder: only the keys matter, none is loaded
const fontFiles = Object.keys(import.meta.glob('./assets/fonts/*')).map((path) => path.split('/').pop()!)

// every component, and the style sheets that some of them share, read as text
const components = import.meta.glob<string>(['./**/*.vue', './components/**/*.css'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

const withoutComments = (source: string) => source.replace(/\/\*[\s\S]*?\*\//g, '')

/** declarations of the first rule whose selector is exactly `selector` */
const rule = (source: string, selector: string) => {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return new RegExp(`(?:^|\\})\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(withoutComments(source))?.[1]
}

/** value of a declaration (variable or property) of `:root` */
const root = (name: string) =>
  new RegExp(`(?:^|;)\\s*${name}:\\s*([^;]+);`).exec(rule(css, ':root')!)?.[1]

/** name of each component (`App`, `ItemGrid`…) with its text, whatever its folder */
const byName: Record<string, string> = Object.fromEntries(
  Object.entries(components)
    .filter(([path]) => path.endsWith('.vue'))
    .map(([path, text]) => [path.split('/').pop()!.replace('.vue', ''), text]),
)

/** scoped style of a component */
const scoped = (component: string) => byName[component].split('<style scoped>')[1]

/** template of a component */
const template = (component: string) => byName[component].split('</script>')[1].split('<style scoped>')[0]

/** the only selectors in the display font: titles of windows, of grids and of groups, tabs, and the names of the
 *  sheets and of the details, of the cards and of the rows of the characters, as in the mockups */
const TITLES = [
  '.app-name',
  '.sheet-name',
  '.detail-name',
  '.character-name',
  '.window-title',
  '.title-strip > :is(h2, h3)',
  '.dialog-title',
  '.section-title',
  '.panel-title',
  '.card-band',
  '.band-title',
  '.group-title',
  '.subgroup-title',
  '.sub-title',
  '.act-title',
  '.block-title',
  '.copies-title',
  '.legend-title',
  '.depth-0 > .group-head',
  "button[role='tab']",
]

describe('files read by these tests', { tags: ['integration'] }, () => {
  it('are App, every component and every shared style sheet, whatever their folder', () => {
    const all = Object.keys(import.meta.glob(['./**/*.{vue,css}', '!./*.css']))
    expect(Object.keys(components).sort()).toEqual(all.sort())
  })
})

describe('palette of the graphic base', { tags: ['integration'] }, () => {
  it.each([
    ['--bg', '#0b0a09'],
    ['--panel', '#141210'],
    ['--panel-2', '#1d1a17'],
    ['--panel-3', '#26221d'],
    ['--text', '#e9dcc0'],
    ['--muted', '#bcb09a'],
    ['--faint', '#b4ac9e'],
    ['--gold', '#c9a45c'],
    ['--gold-bright', '#ffc433'],
    ['--gold-pale', '#e3c98a'],
    ['--gold-dim', '#8a6d3b'],
    ['--gold-deep', '#6e5630'],
    ['--border', '#3a3127'],
    ['--border-strong', '#5a4a30'],
    ['--game-red', '#ff4d4d'],
  ])('gives %s the value %s', (name, value) => {
    expect(root(name)).toBe(value)
  })

  it('declares no colour that nothing reads', () => {
    expect(css).not.toContain('--sapphire')
  })

  it('removes the rounded corners of the shared radius', () => {
    expect(root('--radius')).toBe('0')
  })

  it('writes the unmet requirements in the red of the game', () => {
    expect(rule(tooltip, '.line.unmet')).toContain('color: var(--game-red);')
  })
})

/** contrast ratio (WCAG 2) of two colours written #rrggbb */
const ratio = (text: string, background: string) => {
  const [dark, light] = [text, background]
    .map((colour) => {
      const channels = /^#(..)(..)(..)$/.exec(colour)!.slice(1).map((hex) => parseInt(hex, 16) / 255)
      const [r, g, b] = channels.map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
      return 0.2126 * r + 0.7152 * g + 0.0722 * b
    })
    .sort((a, b) => a - b)
  return (light + 0.05) / (dark + 0.05)
}

/** contrast ratio of two colours of `:root`, or written here, #rrggbb */
const contrast = (...colours: [string, string]) => {
  const [text, background] = colours.map((colour) => (colour.startsWith('#') ? colour : root(colour)!))
  return ratio(text, background)
}

/** a colour (red, green, blue) under a black veil of this opacity */
const under = (pixel: number[], veil: string) =>
  `#${pixel.map((v) => Math.round(v * (1 - Number(veil))).toString(16).padStart(2, '0')).join('')}`
/** lightest pixel of metal-worn.webp, under a black veil of this opacity */
const metalUnder = (veil: string) => under([43, 45, 46], veil)

describe('contrast of the texts', { tags: ['integration'] }, () => {
  const backgrounds = ['--bg', '--panel', '--panel-2', '--panel-3', '--well', '--chosen-bg']

  it('measures the contrast of two colours', () => {
    expect(contrast('--muted', '--panel-3')).toBeCloseTo(7.38, 1)
  })

  it.each(['--text', '--muted', '--faint'])('keeps %s at 7:1 or more on every background', (text) => {
    for (const background of backgrounds) {
      expect(contrast(text, background), background).toBeGreaterThanOrEqual(7)
    }
  })

  it('keeps the names of the characters and their texts at 4.5:1 or more on the metal of a card and of a row', () => {
    // the lightest end of the veil of textures.css
    const veil = /:is\(\.character-card, \.character-row\)[^{]*\{[^}]*?rgba\(0, 0, 0, ([\d.]+)\)/.exec(textures)![1]
    const metal = metalUnder(veil)
    const colours = [...CLASS_COLOR, 'var(--muted)', 'var(--faint)', 'var(--gold)']
    for (const colour of colours) {
      const text = /^var\((.*)\)$/.exec(colour)
      expect(ratio(text ? root(text[1])! : colour, metal), colour).toBeGreaterThanOrEqual(4.5)
    }
  })

  it('keeps the title and the count of a header of the item card at 4.5:1 or more on its metal', () => {
    // the lightest end of the veil of the header
    const veil = /\.card-band,[^{]*\{[^}]*?linear-gradient\(rgba\(0, 0, 0, ([\d.]+)\)/.exec(textures)![1]
    const metal = metalUnder(veil)
    expect(ratio(root('--gold-pale')!, metal)).toBeGreaterThanOrEqual(7)
    expect(ratio(root('--muted')!, metal)).toBeGreaterThanOrEqual(4.5)
  })

  it('keeps the name of an item, whatever its quality, at 4.5:1 or more on the metal of the band of its card', () => {
    const veil = /\.description > \.where \{[^}]*?linear-gradient\(rgba\(0, 0, 0, ([\d.]+)\)/.exec(textures)![1]
    const qualities = [...rule(css, ':root')!.matchAll(/(--q-[\w-]+): #/g)].map(([, name]) => name)
    expect(qualities.length).toBeGreaterThan(5)
    const low = qualities.filter((name) => ratio(root(name)!, metalUnder(veil)) < 4.5)
    // the grey of the inferior items is a colour of the game
    expect(low).toEqual(['--q-inferior'])
    expect(ratio(root('--q-inferior')!, metalUnder(veil))).toBeGreaterThanOrEqual(4.4)
  })

  it('keeps the names of every quality and the other texts of a tile at 4.5:1 or more on its stone', () => {
    // the lightest pixel of stone-button.webp, under the lightest end of the veil of a tile
    const veil = /#app \.item-frame,[^{]*\{[^}]*?linear-gradient\(rgba\(0, 0, 0, ([\d.]+)\)/.exec(textures)![1]
    const stone = under([91, 90, 93], veil)
    const qualities = [...rule(css, ':root')!.matchAll(/(--q-[\w-]+): #/g)].map(([, name]) => name)
    expect(qualities.length).toBeGreaterThan(5)
    const others = ['--muted', '--faint', '--duplicate', '--warn', '--buffer', '--gold', '--worse', '--ok']
    for (const text of [...qualities, ...others]) {
      expect(ratio(root(text)!, stone), text).toBeGreaterThanOrEqual(4.5)
    }
  })

  it('keeps the three ranks of the text in their order', () => {
    expect(contrast('--text', '--panel')).toBeGreaterThan(contrast('--muted', '--panel'))
    expect(contrast('--muted', '--panel')).toBeGreaterThan(contrast('--faint', '--panel'))
  })

  it('has the titles of the choices in bold gold, and the headings of their groups in gold only', () => {
    const list = scoped('ChoiceList')
    expect(rule(list, 'legend')).toMatch(/font-weight: 700;\s*color: var\(--gold\);/)
    expect(rule(list, '.group legend')).toContain('font-weight: normal;')
    expect(rule(list, '.group legend')).not.toContain('color')
  })

  it('dims a ticked skill that does not count by its colour, which stays readable, not by its opacity', () => {
    const style = components['./components/character-sheet/statistics/TimedSkillChoice.vue'].split('<style scoped>')[1]
    expect(rule(style, '.inactive')!.trim()).toBe('color: var(--muted);')
    expect(style).not.toContain('opacity')
  })

  // floors of the coloured texts: the blue of the charm sources is dark, to stay distinct from the other blues
  it.each([
    ['--error', 5.6],
    ['--charm', 3],
  ])('keeps %s at %s:1 or more on every background', (text, floor) => {
    for (const background of backgrounds) {
      expect(contrast(text, background), background).toBeGreaterThanOrEqual(floor)
    }
  })
})

describe('colours of two copies compared', { tags: ['integration'] }, () => {
  // the highlight of the row whose cards are open, where it is the lightest, over the background of a hovered row
  const LIT_ROW = '#483a22'

  it.each([
    ['--worse', '--worse-bg'],
    ['--ok', '--better-bg'],
  ])('keep %s readable on its band and its lines, and on the rows, hovered or lit', (text, own) => {
    for (const background of [own, '--panel-2', '--panel-3', LIT_ROW]) {
      expect(contrast(text, background), background).toBeGreaterThanOrEqual(4.5)
    }
  })

  it('are the same in a row, on a band and on a line', () => {
    for (const [name, worse, better] of [
      ['SpareValues', 'dt.worse,\n.worse .values', 'dt.better,\n.better .values'],
      ['CardBand', '.worse', '.better'],
      ['ComparedLine', '.worse', '.better'],
    ]) {
      expect(rule(scoped(name), worse), name).toContain('color: var(--worse);')
      expect(rule(scoped(name), better), name).toContain('color: var(--ok);')
    }
  })
})

describe('two cards side by side', { tags: ['integration'] }, () => {
  const cards = scoped('ComparedCards')

  // happy-dom computes no layout: the tops themselves were measured in a browser
  it('share the rows of one grid down to the lines of their texts and of their rolls', () => {
    expect(rule(cards, '.cards')).toContain('grid-template-rows: var(--rows);')
    // the card of the favourite lists or of the buttons of the overlay leaves its row to the one that has none
    expect(rule(cards, '.card :deep(:is(.item-favourite-lists, .card-actions))')).toContain('grid-row: lists;')
    const ends = ".card.floating:has(> :is(.item-favourite-lists, .card-actions:not([style*='none']))) > .description"
    expect(rule(cards, ends)).toContain('grid-row-end: lists-gap;')
    const levels = rule(cards, '.card,\n.description,\n.card :deep(:is(.where, .rolls-panel, .rolls))')
    expect(levels).toContain('grid-template: subgrid / subgrid;')
    expect(rule(tooltip, '.aligned')).toContain('grid-template: subgrid / subgrid;')
    expect(rule(tooltip, '.aligned :is(.props, .set, .sockets)')).toContain('display: contents;')
  })

  it('share the rows of their places too, one per line, beside the portrait of the owner', () => {
    // a container cannot be a subgrid
    expect(rule(cards, '.card :deep(.where)')).toMatch(/container: none;[^}]*grid-row: place \/ text;/)
    expect(rule(cards, '.card :deep(.where > .lines)')).toMatch(
      /display: grid;\s*grid-row: 1 \/ -1;\s*grid-template: subgrid \/ subgrid;\s*padding-left: 63px;/,
    )
    // it would be a line of the grid
    expect(rule(cards, '.card :deep(.where > .lines::before)')).toContain('content: none;')
    // out of the grid, in the size of a narrow card, whose width and gap are the room of the lines
    expect(rule(cards, '.card :deep(.owner-portrait)')).toMatch(/position: absolute;[^}]*width: 52px;\s*height: 68px;/)
  })

  it('have the same width, and bands of one line', () => {
    expect(rule(cards, '.cards')).toContain('grid-template-columns: repeat(2, minmax(0, 1fr));')
    expect(rule(scoped('CardBand'), '.band')).toContain('white-space: nowrap;')
  })

  it('have their tools above the bands, which stay in view while the cards scroll', () => {
    expect(rule(cards, '.band')).toMatch(/position: sticky;[^}]*z-index: 1;[^}]*top: 0;/)
    expect(rule(cards, '.compared-cards > :deep(.tools)')).toContain('z-index: 2;')
  })

  it('have their tools on the line of the titles of the bands', () => {
    const px = (text: string | undefined, name: string) => Number(new RegExp(`${name}: (-?\\d+)px;`).exec(text!)![1])
    const middle = px(rule(cards, '.cards'), '--band') / 2
    const buttons = px(rule(scoped('CardTools'), '.tools'), 'height') / 2
    expect(px(rule(cards, '.compared-cards > :deep(.tools)'), 'top')).toBe(middle - buttons)
  })

  it('scroll together, never each one on its own', () => {
    expect(rule(cards, '.scroll')).toMatch(/max-height: var\(--pair-height, none\);[^}]*overflow-y: auto;/)
    expect(cards.match(/overflow/g)).toHaveLength(1)
  })

  it('are one under the other, each with its rows, where they would be too narrow', () => {
    const stacked = cards.split('@container (width < 510px) {')[1]
    // both cards are in one block: the band of the second one can stay in view below the first card
    expect(rule(stacked, '.cards')).toContain('display: block;')
    expect(rule(stacked, '.card')).toContain('display: contents;')
    expect(rule(stacked, '.card.floating > .description')).toMatch(
      /--band: 0px;[^}]*--block-gap: 0px;[^}]*grid-template: var\(--rows\) \/ minmax\(0, 1fr\);/,
    )
    expect(rule(stacked, '.card:last-child .band')).toContain('bottom: 0;')
    // the tools are over the band in view, whichever it is
    const bands = '.with-tools .card:first-child .band,\n  .with-tools .card:last-child .band'
    expect(rule(stacked, bands)).toContain('padding-right: 98px;')
    // the band spans every row: without this column, the grid of a single card would put the text beside it
    expect(rule(cards, '.card > :deep(*)')).toContain('grid-column: 1;')
    // the widths of the sub-tab under which a card would have less than 250 px beside its row
    expect(rule(scoped('SpareView'), '.item-card')).toContain('width: min(618px, 40cqw + 12px);')
    expect(rule(scoped('SpareView'), '.item-card.better')).toContain('width: min(618px, 60cqw - 5px);')
    expect(scoped('SpareView')).toMatch(/\(width < 1245px\) \{\s*\.item-card\.spare \{\s*width: 320px;/)
    expect(scoped('SpareView')).toMatch(/\(width < 860px\) \{\s*\.item-card\.better \{\s*width: 320px;/)
  })
})

describe('fonts', { tags: ['integration'] }, () => {
  const faces = [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map(([, body]) => ({
    family: /font-family:\s*'([^']+)'/.exec(body)?.[1],
    src: /src:\s*url\('([^']+)'\)/.exec(body)?.[1],
    weight: /font-weight:\s*([^;]+);/.exec(body)?.[1],
    display: /font-display:\s*([^;]+);/.exec(body)?.[1],
  }))

  it('declares Cinzel and Source Sans 3 from the files of the application', () => {
    expect(faces).toEqual([
      { family: 'Cinzel', src: './assets/fonts/cinzel-var.ttf', weight: '400 900', display: 'swap' },
      { family: 'Source Sans 3', src: './assets/fonts/sourcesans3-var.ttf', weight: '200 900', display: 'swap' },
    ])
  })

  it('keeps the licence next to each font, and no other font', () => {
    expect(fontFiles.sort()).toEqual([
      'cinzel-OFL.txt',
      'cinzel-var.ttf',
      'sourcesans3-OFL.txt',
      'sourcesans3-var.ttf',
    ])
  })

  it('loads no font and no style sheet from the network', () => {
    for (const source of [css, html, ...Object.values(components)]) {
      expect(source).not.toMatch(/marcellus|fonts\.googleapis|fonts\.gstatic/i)
      expect(source).not.toMatch(/url\(\s*['"]?(https?:)?\/\//i)
      expect(source).not.toMatch(/@import/i)
    }
  })

  it('writes text and numbers in Source Sans 3, with aligned digits', () => {
    expect(root('--body')).toMatch(/^'Source Sans 3', /)
    expect(root('font-family')).toBe('var(--body)')
    expect(root('font-variant-numeric')).toBe('lining-nums tabular-nums')
  })

  it('writes the titles, the tabs and nothing else in semi-bold Cinzel, by a single shared rule', () => {
    expect(root('--display')).toMatch(/^'Cinzel', /)
    const users = [...css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]*)\{([^{}]*)\}/g)].filter(([, , body]) =>
      body.includes('var(--display)'),
    )
    expect(users).toHaveLength(1)
    expect(users[0][1].trim().split(/,\n/)).toEqual(TITLES)
    expect(users[0][2]).toContain('font-weight: 600;')
    for (const source of Object.values(components)) expect(source).not.toContain('var(--display)')
  })

  it('gives the title above the copies of a collection entry the look of the mockup, its weight to the shared rule', () => {
    const title = rule(scoped('CollectionEntryDetail'), '.copies-title')
    expect(title).toContain('margin: 12px 0 4px;')
    expect(title).toContain('padding-top: 10px;')
    expect(title).toContain('border-top: 1px solid var(--border);')
    expect(title).toContain('color: var(--gold);')
    expect(title).toContain('font-size: 12.5px;')
    expect(title).toContain('letter-spacing: 0.08em;')
    expect(title).not.toMatch(/font-weight|text-transform/)
  })

  it('writes each copy of a collection entry on one line: the owner in pale gold, its place in grey, shortened when too long', () => {
    const style = scoped('CollectionEntryDetail')
    expect(rule(style, '.copies li')).toContain('display: flex;')
    const owner = rule(style, '.owner')
    for (const text of ['min-width: 0;', 'overflow: hidden;', 'text-overflow: ellipsis;', 'white-space: nowrap;']) {
      expect(owner).toContain(text)
    }
    expect(rule(style, '.owner :deep(.name)')).toContain('color: var(--gold-pale);')
    expect(rule(style, '.owner :deep(.detail)')).toContain('color: var(--muted);')
  })

  it('leaves a heading that is not a title in the body font, semi-bold', () => {
    const heading = rule(css, 'h1,\nh2,\nh3')
    expect(heading).toContain('font-weight: 600;')
    expect(heading).not.toMatch(/font-family|letter-spacing/)
  })

  it('writes the count next to a title in Source Sans 3', () => {
    expect(
      rule(css, ':is(h1, h2, h3, .title, .panel-title, .group-title, .subgroup-title) .faint'),
    ).toContain('font-family: var(--body);')
  })

  /** elements that write `name` in the template of a component */
  const writers = (component: string, name: string) => {
    const page = document.createElement('div')
    // the content of a <template> is out of reach of querySelectorAll
    page.innerHTML = template(component).replace(/(<\/?)template\b/g, '$1div')
    return [...page.querySelectorAll('*')].filter((e) =>
      [...e.childNodes].some((n) => n.nodeType === Node.TEXT_NODE && n.textContent!.includes(`{{ ${name} }}`)),
    )
  }

  it.each([
    ['CollectionEntryDetail', 'entry.name'],
    ['CollectionReferenceCard', 'entry.name'],
    ['ItemTooltip', 'item.name'],
    ['MercenaryAuras', 'aura.name'],
    ['QuestDetails', 'l.name'],
    ['QuestsPanel', 'q.name'],
    ['QuestsPanel', 'wp.name'],
    ['ReferenceItemText', 'item.name'],
    ['SetPanel', 'm.name'],
    ['SheetItems', 'r.item.name'],
    ['SkillTreesPanel', 's.name'],
    ['StashStacks', 'r.item.name'],
  ])('writes the name of %s (%s) in the body font', (component, name) => {
    const found = writers(component, name)
    expect(found).not.toHaveLength(0)
    for (const writer of found) expect(writer.closest(TITLES.join())).toBeNull()
  })

  it.each([
    ['CharacterCard', 'character.name', '.character-name'],
    ['CharacterDetail', 'character.name', '.sheet-name'],
    ['CharacterRow', 'character.name', '.character-name'],
    ['MercenaryCard', 'mercenary.name', '.detail-name'],
    ['QuestDetails', 'chosen.q.name', '.detail-name'],
    ['SetPanel', 'info.name', '.card-band'],
    ['SkillDetails', 'skill.name', '.detail-name'],
    ['StashDetail', 'stash.name', '.sheet-name'],
  ])('writes the name that opens %s (%s) in the display font', (component, name, title) => {
    expect(writers(component, name).filter((writer) => writer.closest(title))).toHaveLength(1)
    // the body font of the names of the lists would win inside a title
    expect(writers(component, name).filter((writer) => writer.matches('.item-name'))).toEqual([])
  })

  it.each([
    ['AboutDialog', 'h2', 'app-name'],
    ['CollectionWall', 'component', 'group-head'],
    ['QuestDetails', 'h5', 'sub-title'],
    ['QuestsPanel', 'th class="act-title"', 'act-title'],
    ['SkillDetails', 'h5', 'sub-title'],
  ])('marks the title of %s (%s) for the shared rule', (component, tag, title) => {
    const tags = [...template(component).matchAll(new RegExp(`<${tag}[ >][^>]*`, 'g'))].map(([text]) => text)
    expect(tags).not.toHaveLength(0)
    for (const text of tags) expect(text).toMatch(new RegExp(`class="[^"]*\\b${title}\\b`))
  })

  it('draws the chevron of a foldable title in the body font: Cinzel has no "▾"', () => {
    expect(rule(css, '.group-title .chevron')).toContain('font-family: var(--body);')
  })
})

describe('header of a block of the item card', { tags: ['integration'] }, () => {
  it('wraps a long title at the left of its count, which keeps its place on one line', () => {
    expect(rule(css, '.card-band')).not.toContain('flex-wrap')
    expect(rule(css, '.card-band > :first-child')).toMatch(/min-width: 0;\s*overflow-wrap: anywhere;/)
    expect(rule(css, '.card-band .faint')).toMatch(/flex: none;/)
  })

  it('writes the count in the body font, beside the title in the display font', () => {
    const count = rule(css, '.card-band .faint')
    expect(count).toContain('font: 600 13px var(--body);')
    expect(count).toContain('letter-spacing: normal;')
    expect(rule(css, '.card-band')).toMatch(/font-size: 14\.5px;\s*letter-spacing: 0\.05em;/)
  })

  it('has no line under its gold strip, which is inside its padding', () => {
    expect(rule(css, '.card-band')).toContain('padding: 7px 13px 9px;')
    expect(css).not.toMatch(/\.card-band[^{}]*\{[^}]*border-bottom/)
  })

  it('has a class that takes a text off the screen, still read by a screen reader', () => {
    const hidden = rule(css, '.sr-only')
    expect(hidden).toContain('position: absolute;')
    expect(hidden).toContain('width: 1px;')
    expect(hidden).toContain('clip-path: inset(50%);')
    // inside its header: it does not lengthen what scrolls around it
    expect(rule(css, '.card-band')).toContain('position: relative;')
  })
})

describe('frame of the windows of the page and of the dialogs', { tags: ['integration'] }, () => {
  /** components whose template matches `pattern` */
  const using = (pattern: RegExp) =>
    Object.keys(byName)
      .filter((component) => component !== 'App' && pattern.test(template(component)))
      .sort()

  it('draws the frame of every window and dialog with a pseudo-element, over a gold border', () => {
    const box = rule(css, '.window,\n.dialog')
    expect(box).toContain('position: relative;')
    expect(box).toContain('border: 1px solid var(--gold);')
    expect(box).toContain('border-radius: var(--radius);')
    const corners = rule(css, '.window::before,\n.dialog::before')
    expect(corners).toContain("border-image: url('./assets/frame.svg') 24;")
    expect(corners).toContain('pointer-events: none;')
  })

  // Firefox cuts the image of a border at the wrong places inside an element enlarged by `zoom`: the drawing of the
  // corners is stretched along the sides
  it('draws the frame outside the zoom of the page, its sizes enlarged by hand', () => {
    const corners = rule(css, '.window::before,\n.dialog::before')
    expect(corners).toContain('zoom: calc(1 / var(--z));')
    expect(corners).toContain('inset: calc(-1px * var(--z));')
    expect(corners).toContain('border: calc(24px * var(--z)) solid transparent;')
    expect(corners!.replace(/calc\([^;]*;/g, '')).not.toMatch(/\d+px/)
  })

  it('draws the image of the frame nowhere else', () => {
    expect(css.split('assets/frame.svg')).toHaveLength(2)
    for (const source of Object.values(components)) expect(source).not.toContain('frame.svg')
  })

  it('leaves a block of the character sheet without a visible border, its width still counted in --panel-frame', () => {
    const panel = rule(css, '.panel')
    expect(panel).toContain('padding: 12px 12px 13px;')
    expect(panel).toContain('border: 1px solid transparent;')
    expect(root('--panel-frame')).toBe(`${2 * (12 + 1)}px`)
    expect(css).not.toMatch(/\.panel::before|\.panel > /)
  })

  it('gives a block inside a block a thin border', () => {
    expect(rule(css, '.panel .panel')).toContain('border-color: var(--border);')
  })

  // the look of the block is the one of the sheet: another screen that wants it is a decision of the user
  it('draws the block on the character sheet only, with no copy of its rule in a tab', () => {
    const users = Object.entries(components).filter(([, text]) => /class="(?:[^"]* )?panel[ "]/.test(text))
    expect(users.length).toBeGreaterThan(0)
    for (const [path, text] of users) {
      expect(path).toMatch(/^\.\/components\/character-sheet\//)
      expect(text).not.toMatch(/\.panel \{/)
    }
  })

  it('writes the title of an inner block in plain small gold capitals', () => {
    const title = rule(css, '.panel-title')
    expect(title).toContain('color: var(--gold);')
    expect(title).toContain('letter-spacing: 0.1em;')
    expect(title).not.toMatch(/background|border|text-align|text-transform/)
  })

  it('takes the golds of the frame from the palette', () => {
    const golds = ['--gold', '--gold-pale', '--gold-dim', '--gold-deep'].map(root)
    const used = new Set([...frame.matchAll(/#[0-9a-f]{6}/g)].map(([colour]) => colour))
    expect([...used].sort()).toEqual(golds.sort())
  })

  // a browser draws nothing of an SVG image that is not valid XML, for instance with "--" inside a comment
  it('writes the image of the frame as valid XML', () => {
    for (const [, comment] of frame.matchAll(/<!--([\s\S]*?)-->/g)) expect(comment).not.toContain('--')
    expect(frame.trim()).toMatch(/<\/svg>$/)
  })

  it('opens every dialog in the shared window', () => {
    expect(using(/<PopWindow\b/)).toEqual([
      'AboutDialog',
      'BackupSheet',
      'CollectionRestoreDialog',
      'DataImportDialog',
      'DialogHost',
      'ItemMoveDialog',
      'SettingsDialog',
    ])
  })

  it('writes the veil, the frame and the role of a dialog in the shared window only', () => {
    expect(using(/ class="(backdrop|dialog)[" ]|aria-modal/)).toEqual(['PopWindow'])
    const styled = Object.keys(components).filter((path) =>
      /\.(backdrop|dialog)\b|var\(--veil\)/.test(components[path]),
    )
    expect(styled).toEqual(['./components/common/PopWindow.vue'])
  })

  // the frame is drawn in the box of the window: it would scroll away with its content
  it('scrolls the content of a dialog inside its frame, never the frame', () => {
    expect(rule(scoped('PopWindow'), '.dialog')).not.toMatch(/overflow|border|background|box-shadow|position/)
    expect(rule(scoped('PopWindow'), '.dialog-body')).toContain('overflow: auto;')
    expect(rule(scoped('PopWindow'), '.dialog-body')).toContain('min-height: 0;')
    expect(rule(scoped('PopWindow'), '.dialog-foot')).toContain('flex: none;')
  })

  // the keyboard is in the window, not on an element of it: no ring around the gold frame
  it('draws no outline around a dialog that has the focus itself', () => {
    expect(rule(css, '.dialog:focus-visible')).toContain('outline: none;')
  })

  it('limits a dialog to the page', () => {
    const box = rule(scoped('PopWindow'), '.dialog')
    expect(box).toContain('width: min(var(--pop-w), calc(var(--screen-width) - 32px));')
    expect(box).toContain('max-height: calc(var(--screen-height) - 32px);')
  })

  // a sheet is as high as its parent: without a height of the window, it would have none
  it('gives a dialog of a set height that height, limited to the page, without padding around its content', () => {
    expect(rule(scoped('PopWindow'), '.dialog.sized')).toContain(
      'height: min(var(--pop-h), calc(var(--screen-height) - 32px));',
    )
    const body = rule(scoped('PopWindow'), '.sized > .dialog-body')
    expect(body).toContain('flex: 1;')
    expect(body).toContain('padding: 0;')
    expect(body).toContain('overflow: hidden;')
  })

  // the Settings window keeps its place and its size whatever its tab holds: its foot stays at the bottom of the page
  it('gives a tall dialog the height of the page, its content filling what its title and its foot leave', () => {
    expect(rule(scoped('PopWindow'), '.dialog.tall')).toContain('height: calc(var(--screen-height) - 72px);')
    expect(rule(scoped('PopWindow'), '.tall > .dialog-body')).toContain('flex: 1;')
  })

  it('puts the cross of a dialog at the right end of its title strip, without moving the title', () => {
    const cross = rule(scoped('PopWindow'), '.close')
    expect(cross).toContain('position: absolute;')
    expect(cross).toContain('right: 12px;')
  })

  it('gives a dialog a deep shadow', () => {
    expect(rule(css, '.dialog')).toContain('box-shadow: 0 18px 48px rgba(0, 0, 0, 0.85);')
  })

  it('never makes a window of the page scroll by itself: its content does, inside the frame', () => {
    for (const source of Object.values(components)) {
      for (const [, classes] of source.matchAll(/ class="([^"]*)"/g)) {
        const names = classes.split(' ')
        if (names.includes('window')) expect(names).not.toContain('scroll')
      }
    }
    expect(rule(css, '.window')).not.toContain('overflow')
  })

  it('centres the title of a window or of a dialog in a strip', () => {
    const strip = rule(css, '.window > .window-title,\n.window > .title-strip,\n.dialog > .dialog-title')
    expect(strip).toContain('text-align: center;')
    expect(strip).toContain('color: var(--gold-pale);')
    expect(strip).toContain('border-bottom: 1px solid var(--gold);')
  })

  it('writes a question as the first line of its window, without a strip', () => {
    expect(template('DialogHost')).not.toContain('dialog-title')
    expect(rule(scoped('DialogHost'), 'h3')).toContain('color: var(--gold-pale);')
  })

  it('shows the favourites of the Transfer tab on one row that scrolls sideways, its controls after its title', () => {
    expect(rule(scoped('FavouritesPanel'), '.head')).toContain('display: flex;')
    const row = rule(scoped('FavouritesPanel'), '.entries')
    expect(row).toContain('grid-auto-flow: column;')
    expect(row).toContain('grid-template-rows: var(--tile-height);')
    expect(row).toContain('grid-auto-columns: minmax(212px, 262px);')
    expect(row).toContain('overflow-x: auto;')
  })

  it('keeps the button of a strip on one line next to a long title, which wraps', () => {
    expect(rule(css, '.window > .window-title,\n.window > .title-strip,\n.dialog > .dialog-title')).toContain(
      'overflow-wrap: anywhere;',
    )
    expect(rule(css, '.title-strip > button')).toContain('white-space: nowrap;')
  })

  it('fills the height of the Transfer tab: the owners and the buffer take what is left', () => {
    expect(rule(scoped('MoveView'), '.move-view')).toMatch(/height: 100%;[^}]*flex-direction: column;/)
    expect(rule(scoped('MoveView'), '.move-view')).not.toContain('overflow')
    const transfer = rule(scoped('MoveView'), '.transfer')
    expect(transfer).toContain('flex: 1;')
    expect(transfer).toContain('min-height: 0;')
    expect(transfer).toContain('grid-template-rows: minmax(0, 1fr);')
    expect(transfer).toContain('grid-template-columns: minmax(0, 1fr) clamp(232px, 16%, 300px) minmax(0, 1fr);')
    expect(scoped('MoveView')).toMatch(/@container move-view \(width <= 1300px\) \{\s*\.transfer \{[^}]*212px/)
    expect(rule(scoped('FavouritesPanel'), '.favourites-panel')).toContain('flex: none;')
  })

  // 18 cells side by side, the equipment and the inventory. Out of the width: their gap of 16 px, the 10 px of the scroll
  // bar, which 100cqi counts, and 2 px for the rounding
  it('sizes the cells of an owner by the width of its window, from 24 to 34 px, the same in every grid', () => {
    const body = rule(scoped('OwnerPanel'), '.window-body')
    expect(body).toContain('container-type: inline-size;')
    expect(body).toContain('--cell: clamp(24px, calc((100cqi - 28px) / 18), 34px);')
    expect(rule(scoped('CharacterLayout'), '.layout-panels')).toContain('gap: 12px 16px;')
    expect(rule(scoped('StashGrids'), '.grid-block')).toContain('width: calc(10 * var(--cell));')
  })

  // dolls of 8 cells, inventory and stash of 10 cells each, two gaps of 16 px: the columns hold on one row from cells of
  // 18 px, and stop growing at 34 px, as without the summary
  it('puts the summary of the Overview under the grids, beside the dolls while the columns hold on one row', () => {
    const style = scoped('CharacterLayout')
    expect(rule(scoped('SheetOverview'), '.tab-panel')).toContain('container: overview / inline-size;')
    expect(rule(style, '.with-summary > :slotted(*)')).toContain('flex: 1 1 100%;')
    const [, wide] = style.split(`@container overview (width >= ${28 * 18 + 2 * 16}px) {`)
    expect(wide).toMatch(/\.with-summary \{\s*--cell: min\(34px, \(100% - 32px\) \/ 28\);\s*display: grid;/)
    expect(wide).toContain('grid-template-columns: calc(8 * var(--cell)) repeat(2, calc(10 * var(--cell)));')
    // the height of long dolls goes to the row of the summary, never above it
    expect(wide).toContain('grid-template-rows: auto 1fr;')
    expect(wide).toMatch(/\.with-summary > \.column:first-child \{\s*grid-row: 1 \/ span 2;/)
    expect(wide).toMatch(/\.with-summary > :slotted\(\*\) \{\s*grid-column: 2 \/ -1;/)
  })

  it('wraps the parts of the summary, and never cuts nor breaks a value', () => {
    const style = scoped('OverviewSummary')
    expect(rule(style, '.overview-summary')).toMatch(/display: flex;\s*flex-wrap: wrap;/)
    expect(rule(style, 'dd,\n.level')).toContain('white-space: nowrap;')
    // a part is never narrower than its longest word beside its value
    expect(rule(style, '.part')).toContain('min-width: min-content;')
    expect(rule(style, 'dt,\n.name')).toContain('overflow-wrap: break-word;')
    expect(style).not.toContain('ellipsis')
  })

  // out of the width: the gaps of 16 px, the 10 px of the scroll bar, which 100cqi counts, and 2 px for the rounding.
  // Three grids of 10 cells of 16 px need 524 px, two of them 348 px
  it('shows the tabs of a stash together three on a row, in cells from 16 to 34 px, on fewer columns when narrow', () => {
    const style = scoped('StashGrids')
    const grids = rule(style, '.stash-grids.overview')
    expect(grids).toContain('--columns: 3;')
    expect(grids).toContain(
      '--cell: clamp(16px, calc((100cqi - 12px - (var(--columns) - 1) * 16px) / (10 * var(--columns))), 34px);',
    )
    expect(grids).toContain('grid-template-columns: repeat(var(--columns), auto);')
    expect(grids).toContain('gap: 12px 16px;')
    const narrower = (width: number, columns: number) =>
      new RegExp(`@container \\(width < ${width}px\\) \\{\\s*\\.stash-grids\\.overview \\{\\s*--columns: ${columns};`)
    expect(style).toMatch(narrower(524, 2))
    expect(style).toMatch(narrower(348, 1))
    expect(style.indexOf('width < 524px')).toBeLessThan(style.indexOf('width < 348px'))
  })

  it('leaves the scroll of the tabs of a stash to the window of its owner, and centres the grids in it', () => {
    for (const component of ['StashTabs', 'StashGrids']) expect(scoped(component)).not.toContain('overflow')
    expect(rule(scoped('StashGrids'), '.stash-grids')).toContain('justify-content: safe center;')
    expect(rule(scoped('StashGrids'), '.free-line')).toContain('grid-column: 1 / -1;')
  })

  it('keeps the image of an item in view in small cells: smaller marks, no space around the image', () => {
    const style = scoped('StashGrids')
    expect(rule(style, '.grid-block')).toContain('container: stash-grid / inline-size;')
    // the only cell of the tile has its size: without it, a tall image keeps its own height and is cut
    expect(rule(style, '.overview .grid-block :deep(.tile)')).toContain('grid-template: 100% / 100%;')
    const small = style.split('@container stash-grid (width < 240px) {')[1]
    expect(small).toMatch(/\.grid-block :deep\(\.tile\) \{\s*padding: 0;/)
    expect(small).toMatch(/\.grid-block :deep\(\.corner\) \{\s*scale: 0\.6;\s*transform-origin: right top;/)
    // each mark shrinks towards its own corner
    expect(small).toMatch(/:deep\(\.corner-left\) \{\s*transform-origin: left top;/)
    expect(small).toMatch(/:deep\(\.corner-bottom\) \{\s*transform-origin: right bottom;/)
    expect(small).toMatch(/:deep\(\.corner-left\.corner-bottom\) \{\s*transform-origin: left bottom;/)
  })

  it('tightens the tabs of a stash, so that the English ones stay on one line at 1440 px', () => {
    expect(rule(scoped('StashTabs'), '.subtabs')).toContain('--tab-side: 8px;')
  })

  it('writes the free room of an owner without a frame, on compact lines', () => {
    const strip = rule(scoped('FreeSpacePanel'), '.free-space.plain')
    for (const line of ['padding: 0;', 'border: none;', 'background: none;']) expect(strip).toContain(line)
    expect(rule(scoped('FreeSpacePanel'), '.plain .fits')).toContain('gap: 4px 6px;')
  })

  it('gives each owner list the width of its prompt, on several lines in a narrow window', () => {
    expect(rule(scoped('OwnerPicker'), '.owners')).toContain('flex-wrap: wrap;')
    expect(rule(scoped('OwnerPicker'), '.owner')).toContain('flex: 1 1 165px;')
  })

  it('shows the control of the owner of a side in gold', () => {
    expect(rule(scoped('OwnerPicker'), '.owner:not(.unset)')).toContain('border-color: var(--gold);')
    expect(rule(scoped('OwnerPicker'), '.stash-owner.on')).toContain('border-color: var(--gold-dim);')
  })

  it('fills the height of the Favourites sub-tab with three windows, narrower on the sides in a narrow page', () => {
    const view = rule(scoped('FavouritesView'), '.favourites-view')
    expect(view).toContain('height: 100%;')
    const layout = rule(scoped('FavouritesView'), '.layout')
    expect(layout).toContain('height: 100%;')
    expect(layout).toContain('grid-template-columns: 272px minmax(0, 1fr) 348px;')
    expect(layout).toContain('grid-template-rows: minmax(0, 1fr);')
    expect(scoped('FavouritesView')).toMatch(
      /@container favourites-view \(width <= 1300px\) \{\s*\.layout \{[^}]*: 232px minmax\(0, 1fr\) 300px;/,
    )
    expect(scoped('FavouritesView')).not.toContain('overflow')
  })

  it.each([
    ['MoveView', 'move-view'],
    ['FavouritesView', 'favourites-view'],
  ])('never makes a card of %s higher than the sub-tab, which never scrolls as a whole', (view, name) => {
    expect(rule(scoped(view), `.${name}`)).toContain(`container: ${name} / size;`)
    expect(template(view)).toMatch(/class="item-card in-view"/)
    expect(rule(css, '.card-column.in-view')).toContain('max-height: var(--card-limit, 100cqh);')
  })

  it('never makes the two cards of SpareView higher than the sub-tab', () => {
    expect(rule(scoped('SpareView'), '.spare-view')).toContain('container: spare-view / size;')
    expect(rule(scoped('SpareView'), '.item-card')).toContain('--pair-height: 100cqh;')
  })

  // stretched between two sides, it would cover the whole sub-tab
  it('gives the cards of the Favourites sub-tab a fixed width, and no side but the ones of their place', () => {
    const view = scoped('FavouritesView')
    expect(rule(view, '.favourites-view')).toContain('position: relative;')
    expect(rule(view, '.item-cards')).toMatch(/position: absolute;[^}]*top: 0;[^}]*left: 0;/)
    const card = rule(view, '.item-card')!
    expect(card.split(';').map((line) => line.trim()).filter(Boolean)).toEqual(['position: absolute', 'width: 300px'])
    expect(view.split('@container')[1]).toMatch(/\.item-card \{\s*width: 268px;\s*\}/)
    expect(view).not.toContain('grid-area')
  })

  it('dims only the image of a favourite not found: its texts and its button stay clear', () => {
    const entries = scoped('FavouriteEntries')
    expect(rule(entries, '.entry.missing .icon-box')).toContain('opacity: 0.35;')
    expect(entries).not.toMatch(/\.entry\.missing \{[^}]*opacity/)
    expect(rule(entries, '.not-found')).toContain('color: var(--warn);')
  })

  it('keeps a long result of the buffer short: it scrolls, and leaves the room to the items', () => {
    const entries = scoped('FavouriteEntries')
    expect(rule(entries, '.outcome')).toContain('flex: none;')
    expect(rule(entries, '.outcome .lines')).toMatch(/max-height: 112px;[^}]*overflow-y: auto;/)
  })

  it('hides the note of a duplicated favourite in a narrow page, where the hint of its row gives it', () => {
    expect(scoped('FavouriteEntries')).toMatch(
      /@container favourites-view \(width <= 1300px\) \{\s*\.first-copy \{\s*display: none;/,
    )
  })

  it('gives the feet of the favourite lists and of the open list the same height', () => {
    expect(rule(scoped('FavouritesView'), '.layout')).toContain('--foot-height: 74px;')
    for (const window of ['FavouriteLists', 'FavouriteEntries']) {
      expect(rule(scoped(window), '.window-foot')).toContain('height: var(--foot-height);')
    }
  })

  it('keeps the item whose lists are shown above them, in a gold frame that a long name does not leave', () => {
    const style = scoped('FavouriteLists')
    // out of .window-body, which scrolls: the sides and the top are the ones of its padding
    expect(rule(style, '.item-filter')).toMatch(/flex: none;\s*padding: 10px 10px 0;/)
    expect(rule(style, '.asked-item')).toMatch(/border: 1px solid var\(--gold-dim\);[^}]*overflow-wrap: anywhere;/)
    expect(rule(style, '.asked-item b')).toContain('font-weight: 600;')
    expect(rule(style, '.holding')).toContain('font-size: 12.5px;')
  })

  it('draws the item whose lists are shown whole beside its two lines, without a frame nor a background', () => {
    const style = scoped('FavouriteLists')
    expect(rule(style, '.asked-item')).toMatch(/display: flex;\s*align-items: center;/)
    // !important: over the height that ItemTypeIcon writes on a tall item
    expect(rule(style, '.asked-item .picture')).toMatch(
      /width: 40px;\s*height: 52px !important;\s*border: 0;\s*background: none;/,
    )
    expect(rule(style, '.asked-item .picture :deep(img)')).toMatch(/max-width: 100%;\s*max-height: 100%;/)
    expect(rule(style, '.asked-text')).toContain('min-width: 0;')
  })

  it('shows to the keyboard that the lists took the focus, inside their scrolling part', () => {
    expect(rule(scoped('FavouriteLists'), '.window-body:focus-visible')).toMatch(
      /outline: 2px solid var\(--gold\);\s*outline-offset: -2px;/,
    )
  })

  it('dims the search of the items to add while no list is open', () => {
    const field = rule(scoped('ItemSearchPicker'), 'input:disabled')
    expect(field).toContain('opacity: 0.45;')
    expect(field).toContain('cursor: not-allowed;')
  })

  it('greys the saves folder given at the start without fading it: its path stays readable', () => {
    const field = rule(scoped('SettingsDialog'), 'input:disabled')
    expect(field).toContain('color: var(--muted);')
    expect(field).toContain('background: var(--panel-3);')
    expect(field).toContain('cursor: not-allowed;')
    expect(field).not.toContain('opacity')
  })

  it('keeps the name and the button of a new favourite list on one line', () => {
    expect(rule(scoped('FavouriteLists'), '.new-list')).not.toContain('flex-wrap')
    expect(rule(scoped('FavouriteLists'), '.new-list .form-field')).toMatch(/flex: 1;[^}]*min-width: 0;/)
  })

  it('keeps the title of the equipment clear of the choice of the weapon set', () => {
    expect(rule(scoped('CharacterLayout'), '.grid-block')).toContain('position: relative;')
    expect(rule(scoped('CharacterLayout'), '.swap')).toContain('position: absolute;')
    expect(rule(scoped('CharacterLayout'), '.panel-title:has(.swap)')).toContain('padding-right: 62px;')
  })

  // layout of the Character and Mercenary tabs, in the style sheet that both load
  const wearer = components['./components/character-sheet/wearer.css']
  const basis = (source: string, selector: string) =>
    Number(/flex: \d+ 1 (\d+)px;/.exec(rule(source, selector)!)![1])
  const blockGap = () => Number(/gap: 12px (\d+)px;/.exec(rule(wearer, '.wearer-body')!)![1])

  it('gives the blocks of the Character tab their full size, on two rows at 1440 px', () => {
    const gap = blockGap()
    // eight columns of cells of 34 px, the largest of CharacterLayout
    expect(basis(wearer, '.equipment-column')).toBe(8 * 34)
    const main = basis(wearer, '.stats-main,\n.stats-advanced')
    const resistances = basis(wearer, '.stats-resistances')
    expect([main, resistances]).toEqual([340, 440])
    // under the doll and the statistics, the resistances and the advanced statistics are side by side; on the same line
    // as them, one above the other. 844 px: window of a backup, narrower than the 848 px of the tab without its scroll
    // bar
    expect(rule(wearer, '.stats-side')).toMatch(/flex: 1 1 440px;\s*display: flex;\s*flex-wrap: wrap;/)
    expect(basis(wearer, '.equipment-column') + gap + main).toBeLessThanOrEqual(844)
    expect(resistances + gap + main).toBeLessThanOrEqual(844 - 10)
  })

  it('takes the layout of the Character and Mercenary tabs from one style sheet', () => {
    for (const tab of ['SheetCharacter', 'SheetMercenary']) {
      expect(byName[tab], tab).toContain('<style scoped src="./wearer.css"></style>')
      expect(scoped(tab), tab).not.toMatch(/\.stats-|\.wearer/)
    }
    expect(scoped('SheetCharacter')).not.toContain('.equipment-column')
  })

  it('shrinks the doll of the mercenary down to six columns, so that its statistics stay beside it', () => {
    const column = rule(scoped('SheetMercenary'), '.mercenary .equipment-column')!
    expect(basis(scoped('SheetMercenary'), '.mercenary .equipment-column')).toBe(6 * 34)
    // it takes the room left on its line before the resistances do, up to its width on the Character tab
    expect(Number(/flex: (\d+) /.exec(column)![1])).toBeGreaterThan(100)
    expect(column).toContain(`max-width: ${basis(wearer, '.equipment-column')}px;`)
  })

  it('puts the choice of the weapon set of the character sheet at the right end of the bar under the tabs', () => {
    expect(rule(scoped('CharacterDetail'), '.sheet-bar')).toMatch(/display: flex;[^}]*align-items: flex-end;/)
    expect(rule(scoped('CharacterDetail'), '.weapon-set')).toContain('margin-left: auto;')
  })

  it('keeps the title of the Horadric Cube, whose grid is only three cells wide, on one line', () => {
    expect(template('CharacterLayout')).toContain('<div class="panel-title" :class="{ narrow: p.cols < 4 }">')
    expect(rule(scoped('CharacterLayout'), '.panel-title.narrow')).toContain('white-space: nowrap;')
  })

  it('scrolls the items of the buffer in the height left, its invitation right under them', () => {
    const body = rule(scoped('BufferPanel'), '.window-body')
    expect(body).toContain('flex: 0 1 auto;')
    expect(body).not.toContain('height')
    expect(rule(css, '.window-body')).toContain('overflow: auto;')
    expect(rule(scoped('BufferPanel'), '.note')).toContain('flex: none;')
    expect(rule(scoped('BufferPanel'), '.drop-hint')).toContain('flex: none;')
    expect(rule(scoped('BufferPanel'), '.drop-hint')).toContain('border-radius: var(--radius-float);')
  })

  it('outlines the whole buffer in white under a dragged item, its gold frame hidden', () => {
    expect(rule(scoped('BufferPanel'), '.buffer-panel.drop-target::before')).toContain('content: none;')
  })

  it('gives the block of an act the thin border of the inner panels', () => {
    expect(template('QuestsPanel')).toMatch(/class="act panel"/)
    expect(rule(scoped('QuestsPanel'), '.act')).not.toMatch(/border|background/)
  })
})

describe('buttons', { tags: ['integration'] }, () => {
  // :where() adds no specificity: the scoped rules of the components still win over the plate
  const text = "button:where(:not([role='tab']))"

  it('draws a text button as a dark square plate with one gold hairline', () => {
    const plate = rule(css, `${text},\na.button`)
    expect(plate).toContain('background: #100e0c;')
    expect(plate).toContain('border: 1px solid var(--gold-deep);')
    expect(plate).toContain('border-radius: var(--radius);')
    expect(rule(css, `${text}:hover:not(:disabled),\na.button:hover`)).toContain('border-color: var(--gold);')
  })

  it('leaves the tabs out of the plate: they have their own look', () => {
    const shared = rule(css, 'button,\na.button')
    expect(shared).toContain('cursor: pointer;')
    expect(shared).not.toMatch(/(background|border|border-radius|padding):/)
    expect(css).not.toMatch(/(^|\n)button:hover/)
  })

  it('draws the main button as a plate in a bevelled gold frame with cut corners', () => {
    const main = rule(css, ':is(button, a).primary')
    expect(main).toMatch(/linear-gradient\([^;]*padding-box,[^;]*linear-gradient\([^;]*border-box;/)
    expect(main).toContain('clip-path: polygon(')
    expect(main).not.toContain('url(')
  })

  it('sets a blue gem at each end of the main button, and only there', () => {
    expect(rule(css, ':is(button, a).primary::before,\n:is(button, a).primary::after')).toContain('radial-gradient(')
    expect(rule(css, ':is(button, a).primary::before')).toContain('left: 10px;')
    expect(rule(css, ':is(button, a).primary::after')).toContain('right: 10px;')
    expect(css).not.toMatch(/button(\.danger)?::(before|after)/)
  })

  // the cut corners cut what is drawn outside the button, its focus outline included
  it('keeps the keyboard focus of the main button visible, inside its frame', () => {
    expect(rule(css, ':is(button, a).primary:focus-visible')).toMatch(/outline-offset: -\d+px;/)
  })

  it('keeps the other buttons of a dialog at their own height next to the main button, which is taller', () => {
    expect(rule(scoped('PopWindow'), '.actions')).toContain('align-items: center;')
  })

  it('gives a dangerous button a red frame, also when hovered', () => {
    expect(rule(css, 'button.danger')).toContain('border-color: #8a332d;')
    expect(rule(css, 'button.danger:hover:not(:disabled)')).toContain('border-color: var(--red);')
  })
})

describe('scroll bars', { tags: ['integration'] }, () => {
  it('shows a thin gold bar on every part that scrolls', () => {
    const all = rule(css, '*')
    expect(all).toContain('scrollbar-width: thin;')
    expect(all).toContain('scrollbar-color: var(--gold-deep) #0a0908;')
  })

  it('leaves no other colour of scroll bar', () => {
    // the page of the overlay has no bar at all around its surfaces (overlayHtml.test.ts)
    const inCss = ['scrollbar-width: thin', 'scrollbar-color: var(--gold-deep) #0a0908', 'scrollbar-width: none']
    for (const source of [css, ...Object.values(components)]) {
      expect(source.match(/scrollbar-(color|width):[^;]+/g) ?? []).toEqual(source === css ? inCss : [])
    }
  })
})

describe('tabs of the header and sub-tabs', { tags: ['integration'] }, () => {
  const open = "button[role='tab'][aria-selected='true']"
  const styleOf = (path: string) => components[path].split('<style scoped>')[1]
  const tabBars = Object.keys(components).filter((path) => components[path].includes('role="tablist"')).sort()
  const subTabBars = tabBars.filter((path) => path !== './App.vue')

  it('knows every tab bar of the application', () => {
    expect(tabBars).toEqual([
      './App.vue',
      './components/character-sheet/CharacterDetail.vue',
      './components/common/item-card/CardTabs.vue',
      './components/overlay/OverlayTabs.vue',
      './components/settings/LogPanel.vue',
      './components/settings/SettingsDialog.vue',
      './components/stash/StashDetail.vue',
      './components/transfer/TransferView.vue',
      './components/transfer/move/StashTabs.vue',
    ])
  })

  it('sets one blue gem in gold in the middle of the gold line of the open tab', () => {
    expect(rule(css, `${open}::before`)).toContain('background: var(--gold);')
    const gem = rule(css, `${open}::after`)
    expect(gem).toContain('left: 50%;')
    expect(gem).toContain('radial-gradient(')
    expect(css.split(`${open}::after`)).toHaveLength(2)
  })

  it('writes a tab as plain text, without a slab', () => {
    const tab = rule(css, "button[role='tab']")
    expect(tab).toContain('background: none;')
    expect(tab).toContain('border: 0;')
    expect(rule(css, "button[role='tab']:hover:not(:disabled)")).toContain('background: none;')
  })

  it.each(tabBars)('marks the open tab of %s by the attribute the gem relies on', (path) => {
    expect(components[path]).toMatch(/role="tab"[^>]*:aria-selected="/)
  })

  it.each(subTabBars)('gives %s the shared sub-tab bar, without a local style of its tabs', (path) => {
    expect(components[path]).toMatch(/class="subtabs[ "][^>]*role="tablist"/)
    expect(styleOf(path)).not.toMatch(/tabs button|role='tab'/)
  })

  it('holds the sub-tabs of the Transfer tab, its help and its selection on one line that wraps', () => {
    const strip = rule(scoped('TransferView'), '.strip')
    expect(strip).toContain('display: flex;')
    expect(strip).toContain('flex-wrap: wrap;')
    expect(rule(scoped('TransferView'), '.help')).toContain('flex: 1 1 320px;')
  })

  it('lets a bar reduce the size of its tabs, unchanged for the other bars', () => {
    const tab = rule(css, "button[role='tab']")
    expect(tab).toContain('padding: 6px var(--tab-side, 14px) 8px;')
    expect(tab).toContain('font-size: var(--tab-size, 13.5px);')
    expect(tab).toContain('letter-spacing: var(--tab-spacing, 0.1em);')
  })

  // the six French tabs hold on one line from 781 px, their letters at the full size: only their sides give way
  it('keeps the letters of the sheet tabs at the size of the mockup, their sides following the width of the sheet', () => {
    const sheet = scoped('CharacterDetail')
    expect(rule(sheet, '.subtabs')).toContain('--tab-side: clamp(4px, calc((100cqi - 749px) / 12), 12px);')
    expect(rule(sheet, '.subtabs')).not.toMatch(/--tab-size|--tab-spacing/)
  })

  it('gives the tabs of the sheet the small size of the mockup when the sheet is too narrow', () => {
    const narrow = scoped('CharacterDetail').split('@container (width < 800px) {')[1]?.split('\n}')[0]
    expect(narrow).toContain('--tab-side: 7px;')
    expect(narrow).toContain('--tab-size: 12px;')
    expect(narrow).toContain('--tab-spacing: 0.04em;')
  })

  it('leaves the gem and the gold line of the header to the shared rules', () => {
    expect(styleOf('./App.vue')).not.toMatch(/radial-gradient|content:/)
  })

  it('draws the double gold line under the header', () => {
    const header = rule(styleOf('./App.vue'), '.top')
    expect(header).toContain('border-bottom: 1px solid var(--gold);')
    expect(header).toMatch(/box-shadow:\s*inset 0 -2px 0 #0c0b0a,\s*inset 0 -3px 0 var\(--gold-deep\);/)
  })
})

describe('sheet in a narrow window', { tags: ['integration'] }, () => {
  /** content of the container query of a sheet narrower than `width` */
  const narrower = (component: string, query: string) =>
    scoped(component).split(`@container ${query} {`)[1]?.split('\n}')[0] ?? ''
  const pixels = (source: string, selector: string, name: string) =>
    Number(new RegExp(`${name}: (\\d+)px;`).exec(rule(source, selector)!)?.[1])
  const sheets = [
    { component: 'CharacterDetail', query: '(width < 800px)', body: '.body', gap: '--column-gap' },
  ]
  /** width under which the name, the status values and the buttons of an item row overlap, measured in Edge on the
   *  reference saves in both languages */
  const ITEM_ROW = 384
  /** the container query counts the scroll bar of the sheet, the columns do not have it */
  const SCROLL_BAR = 10

  it.each(sheets)('puts the card of $component under the tab or the list', ({ component, query, body }) => {
    const narrow = narrower(component, query)
    expect(rule(narrow, body)).toContain('grid-template-columns: minmax(0, 1fr);')
    // nothing stretches: the card follows the content at once, and choosing an item does not resize the list
    expect(rule(narrow, body)).toContain('align-content: start;')
  })

  it.each(sheets)('gives the card of $component its own height once it is under', ({ component, query }) => {
    const narrow = narrower(component, query)
    expect(rule(narrow, '.preview-column')).toContain('contain: none;')
    expect(rule(narrow, '.preview')).toContain('position: static;')
    expect(rule(narrow, '.preview')).toContain('max-height: none;')
  })

  it.each(sheets)('writes the narrow rules of $component after the wide ones', ({ component, query }) => {
    const [wide, narrow] = scoped(component).split(`@container ${query} {`)
    for (const selector of ['.body', '.preview-column', '.preview']) {
      expect(rule(wide, selector)).toBeDefined()
      const after = narrow.split('\n}').slice(1).join('\n}').split('@media')[0]
      expect(rule(after, selector)).toBeUndefined()
    }
  })

  it.each(sheets)('keeps the two columns of $component only where the left one holds an item row', (sheet) => {
    const source = scoped(sheet.component)
    const threshold = Number(/width < (\d+)px/.exec(sheet.query)![1])
    const card = pixels(source, '.body', '--preview-width') + pixels(source, '.body', sheet.gap)
    expect(threshold - SCROLL_BAR - card).toBeGreaterThanOrEqual(ITEM_ROW)
  })

  it('puts the blocks of the acts in one column where there is no room for two of 340 px, never cutting one', () => {
    const quests = scoped('QuestsPanel')
    expect(rule(quests, '.acts')).toContain('columns: calc(340px + var(--panel-frame)) 2;')
    expect(rule(quests, '.act')).toContain('break-inside: avoid;')
    // the frame and the padding are the ones of every panel
    expect(rule(quests, '.act')).not.toContain('padding')
  })

  it('gives room to the rows of the quests: icons of 36 px, rows of 40 px, difficulties of 64 px', () => {
    const quests = scoped('QuestsPanel')
    expect(rule(quests, '.quests .name')).toMatch(/height: 40px;\s*padding-left: 46px;/)
    expect(rule(quests, '.quest-icon')).toMatch(/left: 4px;\s*width: 36px;\s*height: 36px;/)
    expect(rule(quests, 'th,\ntd')).toContain('padding: 2px 4px;')
    // the same width everywhere: « Cauchemar » holds in it (55 px and its padding)
    expect(quests.match(/width: 64px;/g)).toHaveLength(1)
    expect(quests).not.toContain('@container')
  })

})

describe('sheet of the shared stash', { tags: ['integration'] }, () => {
  it('fills the height of its window; a tab with a list takes what the header leaves, and scrolls apart', () => {
    const sheet = scoped('StashDetail')
    expect(rule(sheet, '.detail')).toMatch(/height: 100%;\s*min-height: 0;/)
    // the grids are higher than the window: the whole sheet scrolls
    expect(rule(sheet, '.body')).toContain('flex: 1 0 auto;')
    // a very low window: the filter (38 px), its gap (10 px) and the smallest list, then the whole sheet scrolls
    expect(rule(sheet, '.body.own-scroll')).toMatch(
      /flex: 1 1 0;\s*min-height: calc\(var\(--list-min-height\) \+ 48px\);/,
    )
    const stacks = scoped('StashStacks')
    expect(rule(stacks, '.filtered-list')).toMatch(/flex: 1;\s*flex-direction: column;\s*gap: 10px;\s*min-height: 0;/)
    expect(rule(stacks, '.list')).toMatch(/flex: 1 1 0;\s*min-height: 0;/)
  })

  it('gives the grids of the Overview the width that sizes their cells, and puts them on the left', () => {
    expect(rule(scoped('StashOverview'), '.overview-panel')).toContain('container-type: inline-size;')
    expect(rule(scoped('StashOverview'), '.overview-panel > .stash-grids')).toContain('justify-content: start;')
  })
})

describe('Items tab of the character sheet', { tags: ['integration'] }, () => {
  const list = scoped('SheetItems')
  const pixels = (text: string, name: string) => Number(new RegExp(`${name}: (\\d+)px;`).exec(text)?.[1])
  /** content of the container query of a list that has no room for whole rows */
  const [, threshold, narrow] = /@container item-rows \(width < (\d+)px\) \{([\s\S]*?)\n\}/.exec(list)!

  it('holds the list and the card in the height left by the header, each one scrolling apart', () => {
    const body = rule(scoped('CharacterDetail'), '.body.own-scroll')
    expect(body).toContain('flex: 1 1 0;')
    // the row does not grow with the card, whatever its height
    expect(body).toContain('grid-template-rows: minmax(0, 1fr);')
    // a very low window: the filter (38 px), its gap (10 px) and the smallest list, then the whole sheet scrolls
    expect(body).toContain('min-height: calc(var(--list-min-height) + 48px);')
    expect(rule(list, '.filtered-list')).toMatch(/display: flex;\s*flex-direction: column;/)
    expect(rule(list, '.list')).toMatch(/flex: 1 1 0;\s*min-height: 0;/)
  })

  it('keeps whole rows, status marks and place, beside the card in a window of 1440 px', () => {
    // row without its place, as measured for the shared stash; gap and place; padding and scroll bar of the list
    const column = 384 + 8 + pixels(rule(list, '.place')!, 'width')
    expect(Number(threshold)).toBe(column - 12 - 10)
    // sheet of 844 px (window of a backup copy, narrower than the 858 px of the tab), less its sides and the card
    expect(844 - 2 * 18 - (306 + 2 * 8)).toBeGreaterThanOrEqual(column)
  })

  it('beside the card in a narrow window, hides the status marks and puts the place under the name', () => {
    expect(rule(list, '.list')).toContain('container: item-rows / inline-size;')
    expect(rule(narrow, '.item > .item-badges')).toContain('display: none;')
    expect(rule(narrow, '.row .item')).toContain('flex-wrap: wrap;')
    expect(rule(narrow, '.item > .place')).toMatch(/flex: 0 0 100%;[\s\S]*text-align: left;/)
    // the buttons go under the item, otherwise they would leave about 40 px to its name
    expect(rule(narrow, '.row')).toContain('flex-wrap: wrap;')
    expect(rule(narrow, '.row .item')).toContain('flex: 1 1 calc(100% - 20px);')
  })

  it('writes the words of the status marks as in the general Items tab, in a list that has the room', () => {
    const [, from, wide] = /@container item-rows \(width >= (\d+)px\) \{([\s\S]*?)\n\}/.exec(list) ?? []
    expect(rule(wide ?? '', '.item > .item-badges')).toContain('container: badge-words / inline-size;')
    // widths from which ItemBadges writes the words: one or two marks, then more
    const [few, many] = [...scoped('ItemBadges').matchAll(/@container badge-words \(width >= (\d+)px\)/g)].map(
      ([, width]) => Number(width),
    )
    const name = pixels(rule(wide, '.item-text')!, 'min-width')
    // rest of a row, as measured: checkbox, type icon, place, buttons, gaps and paddings
    const rest = 252
    // from the first width, the words of two marks show beside the smallest name
    expect(Number(from)).toBe(name + few + rest)
    // window of 1440 px without a card (list of 858 px, less its padding and its scroll bar): the words of every mark
    expect(rule(wide, '.item > .item-badges')).toContain(`flex: 1 1 ${many}px;`)
    expect(rule(wide, '.item-text')).toContain(`flex-basis: ${name}px;`)
    expect(858 - 12 - 10).toBeGreaterThanOrEqual(name + many + rest)
  })
})

describe('quests and waypoints of the sheet', { tags: ['integration'] }, () => {
  it('dims what is done in the quests and the waypoints, and leaves what is left in the main text colour', () => {
    const style = scoped('QuestsPanel')
    expect(rule(style, '.state')).toContain('color: var(--text);')
    expect(rule(style, '.state.done')).toContain('opacity:')
    expect(rule(style, '.reward')).toContain('color: var(--warn);')
  })
})

describe('narrow list of the characters beside an open sheet', { tags: ['integration'] }, () => {
  const view = scoped('CharactersView')

  it('gives the list the width of the mockup, and the locations their fixed 240px', () => {
    expect(rule(view, '.layout')).toContain('--list-width: 264px;')
    expect(rule(view, '.layout')).toContain('grid-template-columns: 240px minmax(0, 1fr);')
    expect(rule(view, '.layout.has-drawer')).toContain(
      'grid-template-columns: 240px calc(var(--list-width) + var(--window-gap)) minmax(0, 1fr);',
    )
    expect(view).toMatch(/@media \(max-width: 1300px\) \{\s*\.layout \{\s*--list-width: 236px;/)
  })

  it('puts the two labelled filters side by side, never narrower than their values', () => {
    const field = rule(view, '.layout.has-drawer .form-field')!
    expect(field).toContain('flex: 1 1 0;')
    expect(field).not.toContain('min-width')
    // a track in minmax(0, 1fr) would let the field shrink under its longest value
    expect(rule(view, '.form-field')).toContain('grid-template-columns: 1fr;')
    expect(rule(view, '.toolbar')).toContain('align-items: flex-end;')
    // height of a select, even with the tallest shape (2×4)
    expect(rule(scoped('SizeSelect'), '.trigger')).toMatch(/min-height: 36px;\s*padding: 5px 10px;/)
    expect(rule(view, '.layout.has-drawer .toolbar > :is(input, select)')).toContain('flex: 1 1 100%;')
  })

  it('tightens the two labelled filters in a narrow window, so that they stay side by side', () => {
    const narrow = view.split('@media (max-width: 1300px) {')[1]!
    expect(narrow).toMatch(
      /\.form-field select,\s*\.layout.has-drawer .form-field :deep\(.trigger\) \{\s*gap: 6px;\s*padding-inline: 4px;/,
    )
  })

  it('gives the rows the height of the mockup, 3 px apart, taller when their texts need it', () => {
    const row = rule(scoped('CharacterRow'), '.character-row')!
    expect(row).toContain('min-height: 46px;')
    expect(row).not.toMatch(/[\s;]height:/)
    expect(rule(view, '.rows')).toMatch(/display: flex;\s*flex-direction: column;\s*gap: 3px;/)
  })

  it('cuts neither the name, nor the class, nor the level of a row: the marks go under them', () => {
    const row = scoped('CharacterRow')
    expect(row).not.toContain('text-overflow')
    expect(row).not.toContain('nowrap')
    expect(rule(row, '.second')).toContain('flex-wrap: wrap;')
  })

  it('frames the row of the open sheet in gold, ticked or not', () => {
    const row = scoped('CharacterRow')
    expect(rule(row, '.character-row.open')).toMatch(/border-color: var\(--gold\);\s*box-shadow: inset 0 0 0 1px/)
    const frame = (selector: string) => row.indexOf(`\n${selector} {`)
    // it comes after the other states, whose border it replaces
    expect(frame('.character-row.open')).toBeGreaterThan(frame('.character-row.selected'))
    expect(frame('.character-row.open')).toBeGreaterThan(frame('.character-row:hover'))
  })
})

describe('names of the characters, on the cards and on the rows', { tags: ['integration'] }, () => {
  const sizes = (component: string, selector: string) =>
    [...rule(scoped(component), selector)!.matchAll(/(--name[\w-]*): ([\d.]+)px;/g)].map(([, name, px]) => [name, Number(px)])

  it('follow one shared rule: a long name is smaller, one that still does not fit wraps', () => {
    expect(rule(css, '.character-name')).toMatch(/font-size: var\(--name\);[^}]*overflow-wrap: anywhere;/)
    expect(rule(css, '.character-name.long')).toContain('font-size: var(--name-long);')
    expect(rule(css, '.character-name.longest')).toContain('font-size: var(--name-longest);')
    for (const component of ['CharacterCard', 'CharacterRow'])
      expect(rule(scoped(component), '.name')).not.toMatch(/font-size|letter-spacing/)
  })

  it('are never under 12 px, smaller where the banner or a narrow list takes the room', () => {
    expect(sizes('CharacterCard', '.card')).toEqual([['--name', 15.5], ['--name-long', 14], ['--name-longest', 13]])
    expect(sizes('CharacterCard', '.card.hardcore')).toEqual([['--name-long', 13], ['--name-longest', 12]])
    expect(sizes('CharacterRow', '.texts')).toEqual([['--name', 14], ['--name-long', 13], ['--name-longest', 13]])
    const narrow = scoped('CharacterRow').split('@container character-row (width < 210px) {')[1]?.split('\n}')[0] ?? ''
    expect(narrow).toContain('--name-longest: 12px;')
  })

  it('keep the height of their line, whatever their size', () => {
    expect(rule(scoped('CharacterCard'), '.name')).toContain('line-height: 21px;')
    expect(rule(scoped('CharacterRow'), '.name')).toContain('line-height: 17.5px;')
  })
})

describe('cards of the characters', { tags: ['integration'] }, () => {
  const card = scoped('CharacterCard')

  it('are at least 270 px wide, as in the mockup', () => {
    expect(rule(scoped('CharactersView'), '.grid')).toContain('repeat(auto-fill, minmax(270px, 1fr))')
  })

  it('never cut a name, and keep it clear of the checkbox and of the banner', () => {
    expect(rule(card, '.name')).toContain('padding-right: 20px;')
    expect(rule(card, '.card.hardcore .name')).toContain('padding-right: 44px;')
    expect(card).not.toContain('text-overflow')
  })

  it('never draw a portrait larger than its file, 100 px, in a card made taller by its badges', () => {
    expect(rule(card, '.portrait')).toContain('width: 100px;')
    expect(rule(card, '.avatar')).toMatch(/width: 100%;\s*height: 100px;/)
  })

  it('write the level over a veil that keeps it readable on the lightest portrait', () => {
    const veil = /linear-gradient\(([^;]*)\);/.exec(rule(card, '.portrait::after')!)![1].replace(/\s+/g, ' ')
    // the level is 23 px high from the bottom edge: the veil keeps its full strength until there
    expect(veil).toBe('transparent, color-mix(in srgb, var(--black) 70%, transparent) 14px')
    expect(rule(card, '.portrait::after')).toContain('height: 40px;')
    expect(rule(card, '.level')).toMatch(/bottom: 4px;/)
    // a white portrait behind the veil at 70%
    expect(ratio('#e9dcc0', '#4d4d4d')).toBeGreaterThanOrEqual(4.5)
  })
})

describe('recessed grids', { tags: ['integration'] }, () => {
  it('sinks the grid of the items into the page, without a rounded corner', () => {
    const well = rule(scoped('ItemGrid'), '.cells')
    expect(well).toContain('border: 1px solid var(--black);')
    expect(well).toContain('background-color: var(--well);')
    expect(well).toMatch(/box-shadow:\s*inset 0 3px 8px var\(--black\),\s*0 0 0 1px var\(--black\),/)
    expect(well).toMatch(/,\s*0 0 0 2px #3f3933,\s*0 0 0 3px var\(--black\);/)
  })

  it('sinks each slot of the equipment, in the gap between two slots', () => {
    const slot = rule(scoped('EquipmentDoll'), '.slot')
    expect(slot).toContain('border: 1px solid var(--black);')
    expect(slot).toContain('background: var(--well);')
    expect(slot).toMatch(/box-shadow:\s*inset 0 2px 6px var\(--black\),\s*0 0 0 1px #3f3933;/)
  })

  it('keeps the border of an item in the colour of its quality', () => {
    for (const component of ['ItemGrid', 'EquipmentDoll']) {
      expect(rule(scoped(component), '.tile')).toContain('border: 1px solid currentColor;')
    }
  })

  it('dims a tile left out by a filter, more than an ethereal one', () => {
    for (const component of ['ItemGrid', 'EquipmentDoll']) {
      const style = scoped(component)
      expect(rule(style, '.tile.dimmed')).toContain('opacity: 0.22;')
      // same weight as the rule of the ethereal items: the last one wins
      expect(style.indexOf('.tile.dimmed {')).toBeGreaterThan(style.indexOf('.tile.eth {'))
    }
  })

  it('outlines the exchanged weapons with gold dashes, which leave their place to the outline of the focus', () => {
    const exchanged = rule(scoped('EquipmentDoll'), '.tile.exchanged:not(:focus-visible)')
    expect(exchanged).toContain('outline: 2px dashed var(--gold);')
  })

  it('keeps the exchange button in the free cells of the doll, and lights its sign alone during the simulation', () => {
    const style = scoped('WeaponExchange')
    const button = rule(style, '.exchange')!
    // column 3, beside the four rows of the right hand; a content larger than the cell would widen it
    expect(button).toContain('grid-area: 2 / 3 / span 4 / span 1;')
    expect(button).toMatch(/width: 100%;\s*min-width: 0;/)
    expect(button).toContain('padding: 0;')
    expect(rule(style, ".exchange[aria-pressed='true'] svg")).toContain('color: var(--gold-bright);')
    expect(style).not.toContain('background')
  })

  it('outlines the free spots of a size with green dashes, over a very light fill', () => {
    const spot = rule(scoped('ItemGrid'), '.spot')
    expect(spot).toContain('border: 2px dashed var(--spot-line);')
    expect(spot).toContain('background: var(--spot-bg);')
  })

  it.each(['ItemGrid', 'EquipmentDoll'])('leaves no rounded corner in %s', (component) => {
    expect(scoped(component)).not.toContain('border-radius')
  })
})

describe('page of the collection', { tags: ['integration'] }, () => {
  const page = rule(scoped('CollectionView'), '.layout')

  it('gives the wall the width left by its two side windows, the right one narrower in a narrow page', () => {
    expect(page).toContain('grid-template-columns: 232px minmax(0, 1fr) var(--statistics-width);')
    expect(page).toContain('--statistics-width: 264px;')
    const narrow = scoped('CollectionView').split('@media (max-width: 1300px) {')[1] ?? ''
    expect(narrow).toContain('--statistics-width: 244px;')
  })

  it('fills the height of the tab: each window scrolls inside its frame, the bar of the wall stays', () => {
    expect(page).toContain('height: 100%;')
    expect(page).toContain('grid-template-rows: minmax(0, 1fr);')
    const wall = scoped('CollectionWall')
    expect(rule(wall, '.wall')).toMatch(/display: flex;\s*flex-direction: column;\s*flex: 1;\s*min-height: 0;/)
    expect(rule(wall, '.body')).toMatch(/flex: 1;\s*min-height: 0;\s*overflow: auto;/)
  })
})

describe('cards of the entries over the collection wall', { tags: ['integration'] }, () => {
  it('float over the tiles, and scroll with them: the wall never moves', () => {
    const wall = scoped('CollectionWall')
    expect(rule(wall, '.body')).toContain('position: relative;')
    expect(rule(wall, '.card')).toMatch(/position: absolute;\s*width: 292px;/)
    expect(wall).not.toContain('grid-template-columns')
  })

  it('keep a long list of copies low enough: it scrolls inside its card', () => {
    expect(rule(scoped('CollectionEntryDetail'), '.copies')).toMatch(/max-height: \d+px;\s*overflow-y: auto;/)
  })
})

describe('titles of the collection wall', { tags: ['integration'] }, () => {
  const style = scoped('CollectionWall')

  it('writes the count of a complete group in green', () => {
    expect(rule(style, '.count.complete')).toContain('color: var(--ok);')
  })

  it('draws a vertical rule per level on the left of a group, without a gap between two groups', () => {
    const group = rule(style, '.group')!
    expect(group).toMatch(/repeating-linear-gradient\(\s*90deg,\s*var\(--border\) 0 1px,/)
    expect(group).toContain('padding: 10px 0 0 calc(var(--level) * var(--step));')
    expect(group).not.toContain('margin')
    const levels = [1, 2, 3].map((n) => rule(style, `.group.depth-${n}`))
    expect(levels).toEqual([1, 2, 3].map((n) => expect.stringContaining(`--level: ${n};`)))
  })

  it('aligns the tiles under the chevron of their title', () => {
    expect(rule(style, '.fold')).toContain('padding: 2px 4px;')
    expect(rule(style, '.tiles')).toMatch(/margin: 0;\s*padding: 6px 0 4px 4px;/)
  })
})

describe('name of an owner', { tags: ['integration'] }, () => {
  const style = scoped('OwnerLink')

  it('has a permanent thin underline, in the dark gold of the lines', () => {
    const name = rule(style, '.owner-link .name')
    expect(name).toContain('text-decoration: underline 1px var(--gold-deep);')
    expect(name).toContain('text-underline-offset: 3px;')
  })

  it('underlines the place that follows it only on hover and focus', () => {
    expect(rule(style, '.owner-link .detail')).toContain('text-decoration: underline 1px transparent;')
  })

  it('turns the whole link to gold, underline included, on hover and focus', () => {
    const lit = rule(style, '.owner-link:is(:hover, :focus-visible) :is(.name, .detail)')
    expect(lit).toContain('color: var(--gold);')
    expect(lit).toContain('text-decoration-color: currentColor;')
  })
})

describe('words of the status marks', { tags: ['integration'] }, () => {
  const style = scoped('ItemBadges')
  /** content of the query of the container `badge-words` from `width` */
  const from = (width: number) =>
    style.split(`@container badge-words (width >= ${width}px) {`)[1]?.split('\n}')[0] ?? ''

  it('are hidden, unless a parent is a container named badge-words', () => {
    expect(rule(style, '.words')).toContain('display: none;')
  })

  it('show from 200 px for one or two marks, from 360 px for more', () => {
    expect(rule(from(200), '.item-badges:not(:has(> :nth-child(3))) .words')).toContain('display: inline;')
    expect(rule(from(360), '.words')).toContain('display: inline;')
  })

  it('never break inside a mark, and take the colour of the mark, or the main text colour on the lit row', () => {
    expect(rule(style, '.words')).toContain('white-space: nowrap;')
    expect(rule(style, '.words')).toContain('color: var(--badge-color, currentColor);')
  })
})

/** a tile of an item: the entries of a grid of tiles, and the tiles of "Move to…", which stand above a reason */
const TILE = ':is(.tile-grid > li, .item-frame)'
/** the item shown among the tiles, and the ticked favourites in both places */
const MARKED = '#app :is(.tile-grid > li:is(.shown, .picked), .favourites-view li.picked)'
/** the image of a tile, and the one of a row of the Favourites sub-tab */
const IMAGE = '#app :is(.tile-grid, .item-frame, .favourites-view .entries, .spare-view .entry) .type-icon'

describe('tiles of the buffer and of the favourites panel', { tags: ['integration'] }, () => {
  const px = (value?: string) => Number(/^(\d+)px$/.exec(value ?? '')?.[1])
  const declared = (selector: string, name: string) =>
    new RegExp(`(?:^|;)\\s*${name}:\\s*([^;]+);`).exec(rule(css, selector) ?? '')?.[1]

  it('keeps the image of any item inside the tile, its padding and its border', () => {
    const padding = px(declared(TILE, 'padding')?.split(' ')[0])
    // the height wins over the one that the icon writes on a tall item
    const [, height] = /^(\d+)px !important$/.exec(declared(IMAGE, 'height')!)!
    expect(Number(height) + 2 * padding + 2).toBeLessThanOrEqual(px(root('--tile-height')))
    expect(rule(scoped('ItemTypeIcon'), 'img')).toContain('object-fit: contain;')
  })

  it('gives 72 px to a tile, and 40 × 56 px to its image, whole, without a frame nor a background', () => {
    expect(root('--tile-height')).toBe('72px')
    expect(declared(TILE, 'padding')).toBe('5px 8px')
    expect(declared(IMAGE, 'width')).toBe('40px')
    expect(declared(IMAGE, 'height')).toBe('56px !important')
    expect(declared(IMAGE, 'border')).toBe('0')
    expect(declared(IMAGE, 'background')).toBe('none')
    expect(declared(`${IMAGE} img`, 'max-width')).toBe('100%')
    expect(declared(`${IMAGE} img`, 'max-height')).toBe('100%')
  })

  it('writes the name of the item in semi-bold', () => {
    expect(rule(scoped('ItemTile'), '.name')).toContain('font-weight: 600;')
  })

  it('frames a tile in thin gold, brighter on hover, and keeps its gold mark apart', () => {
    expect(declared(TILE, 'border')).toBe('1px solid var(--gold-dim)')
    // its stone is in textures.css, hovered or not: a lighter one would take the contrast of the names
    expect(rule(css, `${TILE}:hover`)!.trim()).toBe('border-color: var(--gold);')
    // the gold is translucent: it lies on the background of the tile, not on the texture
    expect(declared(MARKED, 'background')).toMatch(/^linear-gradient\(.*\), var\(--panel-2\)$/)
  })
})

describe('tiles of "Move to…"', { tags: ['integration'] }, () => {
  const style = scoped('ItemMoveDialog')

  it('take the frame, the backgrounds and the image of the shared tiles', () => {
    expect(template('ItemMoveDialog')).toContain('<label class="item-frame">')
    // written once, in style.css
    for (const body of [rule(style, '.member label'), rule(style, '.member.excluded label')]) {
      expect(body).not.toMatch(/background|padding|radius|[^-]height: \d/)
    }
    expect(rule(style, '.member label:hover')).toBeUndefined()
  })

  it('have the measures of the grid of the buffer; a long name or a reason makes them higher, never lower', () => {
    expect(rule(style, '.member label')).toContain('min-height: var(--tile-height);')
    const grid = rule(style, '.series')
    expect(grid).toContain('grid-template-columns: repeat(auto-fill, minmax(var(--tile-width), 1fr));')
    expect(grid).toContain('gap: var(--tile-gap);')
  })

  it('keep their states apart on this background', () => {
    // included: the gold line of a tile; excluded: neutral dashes, the tile dimmed; refused: the content alone in grey
    expect(rule(style, '.member label')).not.toContain('border')
    expect(rule(style, '.member.excluded label')).toContain('border: 1px dashed var(--border);')
    expect(rule(style, '.member.excluded label')).toContain('opacity: 0.45;')
    // its dashes win over the hover of a tile: it has its own
    expect(rule(style, '.member.excluded label:hover')).toContain('border-color: var(--gold-dim);')
    expect(rule(style, '.member.blocked .item-tile')).toContain('filter: grayscale(1);')
  })
})

describe('rows of the Favourites sub-tab', { tags: ['integration'] }, () => {
  const entries = scoped('FavouriteEntries')
  const results = scoped('ItemSearchPicker')
  const declared = (source: string, selector: string, name: string) =>
    new RegExp(`(?:^|;)\\s*${name}:\\s*([^;]+);`).exec(rule(source, selector) ?? '')?.[1]

  it('gives a row of the open list the measures of a tile, so that its image stays inside', () => {
    expect(IMAGE).toContain('.favourites-view .entries')
    expect(declared(entries, '.entry', 'padding')).toBe(declared(css, TILE, 'padding'))
    // a row grows with the number of its copies
    expect(declared(entries, '.entry', 'min-height')).toBe('var(--tile-height)')
    expect(declared(entries, '.entry', 'height')).toBeUndefined()
  })

  it('gives a row of the open list the look of a tile: its thin gold frame, its hover, its name in semi-bold', () => {
    for (const name of ['border', 'border-radius', 'background']) {
      expect(declared(entries, '.entry', name), name).toBe(declared(css, TILE, name))
    }
    expect(rule(entries, '.entry:hover')).toBe(rule(css, `${TILE}:hover`))
    expect(rule(entries, '.name')).toContain('font-weight: 600;')
  })

  it('gives the same look to a row of Sort out', () => {
    const row = scoped('SpareRow')
    for (const name of ['border', 'border-radius', 'background', 'padding']) {
      expect(declared(row, '.entry', name), name).toBe(declared(css, TILE, name))
    }
    expect(rule(row, '.entry:hover')).toBe(rule(css, `${TILE}:hover`))
  })

  it('outlines the asked item in gold twice as thick as its neighbours, without the fill of the item shown', () => {
    const asked = rule(entries, '.entry.target')!
    expect(asked).toContain('border-color: var(--gold);')
    expect(asked).toContain('box-shadow: inset 0 0 0 1px var(--gold);')
    expect(asked).not.toContain('background')
    expect(rule(entries, '.entry.shown')!.trim()).toBe('border-color: var(--gold);')
  })

  it('sets the results of the search off from the texture of their window by plain backgrounds', () => {
    expect(declared(results, '.result', 'background')).toBe('var(--panel-2)')
    expect(declared(results, ".result:has(> .pick:hover:not(:disabled, [aria-disabled='true']))", 'background')).toBe(
      'var(--panel-3)',
    )
  })

  it('lays the gold of the item shown over the background of its row, which nothing hides', () => {
    const mark = rule(css, '#app :is(.result:has(> .row.sel), .row:has(> .item.sel), :is(.favourites-view, .spare-view) li.shown:not(.picked))')
    expect(mark).toContain('background-image:')
    expect(mark).not.toMatch(/background(-color)?:/)
    // the button of a result covers its row: it stays transparent, hovered or not
    expect(declared(results, '.pick', 'background')).toBe('transparent')
    expect(declared(results, '.pick:hover:not(:disabled)', 'background')).toBe('transparent')
  })

  it('writes what the button does above it in a narrow window, in feet that stay as high as each other', () => {
    expect(scoped('FavouritesView')).toMatch(
      /@container favourites-view \(width <= 1050px\) \{\s*\.layout \{\s*--foot-height: 110px;/,
    )
    const [, narrow] = entries.split('@container favourites-view (width <= 1050px) {')
    expect(rule(narrow, '.window-foot')).toMatch(/flex-direction: column;\s*align-items: stretch;/)
    // the button of an item not found goes under its texts
    expect(rule(narrow, '.entry.missing')).toContain('flex-wrap: wrap;')
    expect(rule(narrow, '.entry.missing .text')).toContain('flex-basis: 180px;')
  })

  it('gives the button of the panel the height of "Select all" beside it', () => {
    expect(rule(scoped('FavouritesPanel'), 'button.to-buffer')).toContain('padding: 7px 10px;')
  })

  it('stretches the tick over the whole row, under its links and its buttons, which keep their role', () => {
    const tick = scoped('FavouriteTick')
    expect(declared(tick, '.pick', 'position')).toBe('absolute')
    expect(declared(tick, '.pick', 'inset')).toBe('0')
    expect(declared(tick, '.pick', 'background')).toBe('transparent')
    expect(declared(tick, '.pick:hover:not(:disabled)', 'background')).toBe('transparent')
    // the outline of the focus stays inside the row, which a scroll would cut
    expect(declared(tick, '.pick:focus-visible', 'outline-offset')).toBe('-4px')
    const above = Number(declared(tick, '.pick', 'z-index'))
    expect(Number(declared(entries, '.owner-link,\n.buffer-toggle,\n.remove', 'z-index'))).toBeGreaterThan(above)
    for (const place of [entries, scoped('FavouritesPanel')]) {
      expect(declared(place, '.entry', 'position')).toBe('relative')
      expect(declared(place, '.entry', 'isolation')).toBe('isolate')
    }
  })

  it('never cuts the image of a result: its row has no height of its own', () => {
    for (const selector of ['.result', '.pick']) expect(rule(results, selector)).not.toContain('height')
  })
})

describe('card of the overlay', { tags: ['integration'] }, () => {
  it('is never higher than its window: its head, buttons and tabs stay, its open tab gives its height, then its text', () => {
    const surface = scoped('OverlaySurface')
    const height = rule(surface, '.overlay-surface.floats')
    // one more pixel: the window rounds its height down to a pixel of the screen, which would call a scroll bar
    expect(height).toContain('max-height: calc(var(--screen-height) + 1px);')
    expect(height).toContain('overflow: clip;')
    expect(rule(surface, '.floats .overlay-head')).toContain('flex: none;')
    expect(rule(surface, '.floats .overlay-content')).toContain('min-height: 0;')
    expect(rule(scoped('OverlayCardActions'), '.card-actions')).toContain('flex: none;')
    expect(rule(scoped('CardTabs'), '.subtabs')).toContain('flex: none;')
    const part = components['./components/overlay/overlayCardPart.css']
    expect(rule(part, '.card-part')).toContain('flex: 0 10000000000 auto;')
    expect(rule(part, '.card-part')).toContain('min-height: 104px;')
    expect(rule(part, '.text')).toContain('flex: 0 100000 auto;')
    for (const name of ['OverlayCard', 'OverlayCardSet', 'OverlayReferenceCard'])
      expect(components[`./components/overlay/${name}.vue`]).toContain('<style scoped src="./overlayCardPart.css">')
    expect(rule(part, '.text')).toContain('overflow: hidden auto;')
    expect(rule(scoped('OverlayReferenceCard'), '.no-copy')).toContain('flex: none;')
  })

  // its window grows up to the height of the screen: a limit of their own would make them scroll for nothing
  it('never limits the height of its lists: neither the one of a tab, nor the menu of the favourite lists', () => {
    expect(components['./components/overlay/overlayCardPart.css']).not.toContain('max-height')
    expect(scoped('OverlayCopiesList')).not.toContain('max-height')
    expect(rule(scoped('OverlayCardActions'), '.card-actions .lists-menu :deep(.lines)')).toContain('max-height: none;')
  })

  // the last part to give its height: the card would cut the lists that its window has no room for
  it('scrolls the menu of the favourite lists when its text has no more height to give', () => {
    const actions = scoped('OverlayCardActions')
    const block = rule(actions, '.card-actions:has(> .lists-menu)')
    for (const line of ['display: flex;', 'flex-direction: column;', 'flex-shrink: 1;', 'min-height: 118px;'])
      expect(block).toContain(line)
    const menu = rule(actions, '.card-actions .lists-menu')
    for (const line of ['display: flex;', 'flex-direction: column;', 'min-height: 0;']) expect(menu).toContain(line)
    expect(rule(actions, '.buttons,\n.message')).toContain('flex: none;')
  })

  it('gives a pair the same limit: both cards scroll together under their bands, without a shadow of their own', () => {
    const pair = scoped('OverlayPair')
    const height = rule(pair, '.overlay-pair')
    for (const line of ['width: 618px;', 'max-width: 100%;', 'max-height: calc(var(--screen-height) + 1px);'])
      expect(height).toContain(line)
    const cards = rule(pair, '.overlay-pair > :deep(.compared-cards)')
    for (const line of ['display: flex;', 'min-height: 0;', 'filter: none;']) expect(cards).toContain(line)
    expect(rule(pair, '.bare :deep(.tools),\n.bare :deep(.grip::before)')).toContain('visibility: hidden;')
  })

  // a bar that took some width would cut the lines elsewhere: the text would need another height, and call it again
  it('keeps the lines of its text whether they scroll or not', () => {
    expect(rule(scoped('OverlaySurface'), '.floats .overlay-content')).toContain('container-type: inline-size;')
    expect(rule(components['./components/overlay/overlayCardPart.css'], '.text > .tooltip')).toContain('width: 100cqw;')
  })

  it('never scrolls the page of its window, which the panel still does on a low screen', () => {
    const page = ':root:has(> body > #app > :is(.overlay-surface.floats, .overlay-pair))'
    expect(rule(css, page)).toContain('overflow: hidden;')
    expect(rule(css, ':root.overlay')).not.toContain('overflow')
  })

  // a message in place of the item is under the head too
  it('has a gold line under its head, the one above the part of a tab; the list of the copies has none', () => {
    const under = '.text,\n.overlay-content > .note,\n.card-part'
    const part = components['./components/overlay/overlayCardPart.css']
    expect(rule(part, under)).toBe('\n  border-top: 1px solid var(--gold-deep);\n')
    expect(rule(scoped('OverlayCopiesList'), '.overlay-content > .note,\n.card-part')).toContain('border-top: 0;')
  })

  it('writes the whole name of the item in its head, and never under the pin and the ✕', () => {
    for (const [name, title] of [
      ['OverlayCard', '.described'],
      ['OverlayReferenceCard', '.name'],
    ]) {
      const body = rule(scoped(name), title)
      for (const line of ['flex: 1;', 'min-width: 0;', 'padding-right: 56px;', 'overflow-wrap: anywhere;'])
        expect(body).toContain(line)
    }
  })

  // hidden, the buttons of its head keep their room
  it('draws none of its buttons while the panel is folded, and does not move its head', () => {
    const source = scoped('OverlaySurface')
    expect(rule(source, '.overlay-surface.bare :deep(button)')).toMatch(/^\s*visibility: hidden;\s*$/)
    expect(rule(source, '.floats .overlay-head')).toContain('padding-left: 20px;')
    expect(source).not.toContain('.overlay-head.grip {')
  })

  // the shell makes the window of the card narrower on a screen under 960 logical px (`placement.rs` of d2r-overlay):
  // a card that kept its 304 px would have its close button cut
  it('is never wider than its window', () => {
    const card = rule(scoped('OverlaySurface'), '.overlay-surface.floats')
    expect(card).toContain('width: 304px;')
    expect(card).toContain('max-width: 100%;')
  })
})

describe('long lists of the overlay', { tags: ['integration'] }, () => {
  // each growth would lay out again every row already drawn
  it.each([
    ['OverlaySpare', 'spare-rows', scoped('OverlaySpare'), '84px'],
    ['OverlayFavourites', 'plain-rows', overlayLists, '48px'],
    ['OverlayBuffer', 'plain-rows', overlayLists, '48px'],
  ])('cost the browser nothing for their rows out of view, and keep their room: %s', (view, list, source, height) => {
    expect(template(view)).toMatch(new RegExp(`<ul[^>]* class="[^"]*\\b${list}"`))
    const row = rule(source, `.${list} :deep(.list-row)`)
    expect(row).toContain('content-visibility: auto;')
    expect(row).toContain(`contain-intrinsic-height: auto ${height};`)
  })
})

describe('end of the rows drawn of a long list', { tags: ['integration'] }, () => {
  // in a grid of tiles, it would have the frame of a tile
  it('is never seen, whatever the look of the rows', () => {
    expect(rule(scoped('GrowingRows'), '.end')).toContain('visibility: hidden;')
  })
  // the strip of the favourites of Transfer › Move scrolls sideways
  it('comes near as soon on the left as above', () => {
    const near = rule(scoped('GrowingRows'), '.near')
    expect(near).toMatch(/right: 0;[^]*width: 1000px;[^]*height: 1000px;/)
  })
})

describe('vertical gold bar of a selection', () => {
  const WIDTH = 'var(--selection-bar)'
  // on a border of the row: its first pixel is the gold left border, the rest is inside
  const WITH_BORDER = 'calc(var(--selection-bar) - 1px)'

  // the first length of a gold shadow that goes sideways only
  const SHADOW = /(calc\([^;]*?\)|var\(--[\w-]+\)|[\d.]+px)\s+0\s+0(?:\s+0)?\s+var\(--gold\)/

  /** every vertical gold bar of a source: the selector of its rule, and its width when it is not the shared one */
  const bars = (source: string) =>
    [...withoutComments(source).matchAll(/([^{};]+)\{([^{}]*)\}/g)].flatMap(([, selector, body]) => {
      const value = (name: string) => new RegExp(`(?:^|[;\\s])${name}:\\s*([^;]+);`).exec(body)?.[1]
      const shadow = SHADOW.exec(value('box-shadow') ?? '')?.[1]
      const border = /^(\S+)\s+solid\s+var\(--gold\)$/.exec(
        value('border-left') ?? value('border-inline-start') ?? '',
      )?.[1]
      const strip = /^\s*linear-gradient\(var\(--gold\), var\(--gold\)\)/.test(value('background-image') ?? '')
      // a rule that only moves the strip of another one gives its size again
      const size = /^\s*(\S+) 100%,/.exec(value('background-size') ?? '')?.[1]
      // by default, a background starts inside the border: a gold border, given by another rule, would add its width
      const besideBorder = size && strip && value('background-origin') !== 'border-box'
      const band = besideBorder ? `border + ${size}` : size
      // the width of a border whose colour alone changes is in another rule
      const recoloured = value('border-left-color') === 'var(--gold)'
      const drawn = border === '1px' && shadow === WITH_BORDER ? WIDTH : (border ?? shadow ?? band)
      const width = drawn ?? (strip || recoloured ? 'not given' : undefined)
      return width ? [[selector.trim().replace(/\s+/g, ' '), width]] : []
    })

  it('has one width, written once', { tags: ['integration'] }, () => {
    expect(root('--selection-bar')).toBe('2px')
  })

  it('has this width wherever it is drawn', { tags: ['integration'] }, () => {
    const sources = { 'style.css': css, 'textures.css': textures, ...components }
    const found = Object.entries(sources).flatMap(([path, source]) =>
      bars(source).map(([selector, width]) => [path.split('/').pop(), selector, width]),
    )
    expect(found.filter(([, , width]) => width !== WIDTH)).toEqual([])
    expect(found.map(([file, selector]) => `${file} ${selector}`).sort()).toEqual([
      'CollectionSelector.vue .choices li.on',
      'FavouriteListMenu.vue .line.on',
      'FavouriteLists.vue .lists li.on',
      'FolderSidebar.vue li.active:not(.drop)',
      'OverlayCopiesList.vue .line[aria-current], .line[aria-current]:hover:not(:disabled)',
      'OverlayListRow.vue .list-row:has(.copy[aria-current]:only-child), .copy[aria-current]:not(:only-child)',
      "OverlaySearch.vue .option[aria-selected='true']",
      'QuestsPanel.vue tbody tr.selected > :first-child',
      // no selection: the notice of the simulated exchange of the weapons, with the same bar
      'SheetCharacter.vue .simulation',
      'SkillDetails.vue .facts tr.shown > :first-child',
      'overlayCardPart.css .card-part li[aria-current]',
      'style.css #app .result:has(> .row.child.sel)',
      'style.css #app :is(.result:has(> .row.sel), .row:has(> .item.sel), :is(.favourites-view, .spare-view) li.shown:not(.picked))',
    ])
  })

  it.each([
    ['a shadow', 'box-shadow: inset 3px 0 0 var(--gold);', '3px'],
    ['a shadow after another one', 'box-shadow: 0 1px 2px #000, inset 4px 0 0 0 var(--gold);', '4px'],
    ['a border', 'border-left: 3px solid var(--gold);', '3px'],
    [
      'a border and the whole width inside',
      `border-left: 1px solid var(--gold); box-shadow: inset ${WIDTH} 0 0 var(--gold);`,
      '1px',
    ],
    ['a strip of the background', 'background-size: 3px 100%, 100% 100%;', '3px'],
    [
      'a strip that starts after the border of its line',
      `background-image: linear-gradient(var(--gold), var(--gold)); background-size: ${WIDTH} 100%, 100% 100%;`,
      `border + ${WIDTH}`,
    ],
    ['a strip without a size', 'background-image: linear-gradient(var(--gold), var(--gold));', 'not given'],
    ['the colour of a border', 'border-left-color: var(--gold);', 'not given'],
  ])('finds another width written as %s', { tags: ['unit'] }, (_, body, width) => {
    expect(bars(`.row { ${body} }`)).toEqual([['.row', width]])
  })

  it.each([
    ['a frame', 'box-shadow: inset 0 0 0 1px var(--gold);'],
    ['a line under a tab', 'box-shadow: inset 0 -2px 0 var(--gold);'],
    ['the rule of a nested list', 'border-left: 2px solid var(--gold-deep);'],
    ['the red bar of an error', 'box-shadow: inset 2px 0 0 var(--game-red);'],
  ])('is not %s', { tags: ['unit'] }, (_, body) => {
    expect(bars(`.row { ${body} }`)).toEqual([])
  })
})

describe('marks of the item shown and of the item picked', { tags: ['integration'] }, () => {
  // an id wins over every scoped rule, hovering included, whatever the order of the style sheets
  const tile = '#app .tile:is(.sel, .picked, .shown)'
  const row = '#app :is(.result:has(> .row.sel), .row:has(> .item.sel), :is(.favourites-view, .spare-view) li.shown:not(.picked))'
  const child = '#app .result:has(> .row.child.sel)'
  const owners = [
    'ItemGrid',
    'EquipmentDoll',
    'CollectionTile',
    'ItemsView',
    'ItemResultRow',
    'CharacterDetail',
    'SheetItems',
    'StashDetail',
  ]

  it('gives the same gold frame to the item shown and to the item picked', () => {
    const mark = rule(css, tile)
    expect(mark).toContain('border-color: var(--gold);')
    expect(mark).toContain('box-shadow: inset 0 0 0 1px var(--gold);')
  })

  it('marks the tile of the item shown, and a ticked favourite in both places, like the one of a grid', () => {
    const mark = rule(css, MARKED)
    expect(mark).toContain('border-color: var(--gold);')
    expect(mark).toContain('box-shadow: inset 0 0 0 1px var(--gold);')
    expect(mark).toContain('background: linear-gradient(')
  })

  it('fills a marked tile with gold, except an unusable item, which keeps the red of the game', () => {
    expect(rule(css, `${tile}:not(.unusable)`)).toContain('background: linear-gradient(')
    expect(rule(scoped('ItemGrid'), '.tile.unusable')).toContain('background: var(--unusable-bg);')
    expect(rule(scoped('EquipmentDoll'), '.tile.unusable')).toContain('background: var(--unusable-bg);')
  })

  it('lights the row of the item shown, with a gold mark on its left', () => {
    const mark = rule(css, row)
    expect(mark).toMatch(
      /background-image:\s*linear-gradient\(var\(--gold\), var\(--gold\)\),\s*linear-gradient\(90deg,/,
    )
    expect(mark).toMatch(/background-size:\s*var\(--selection-bar\) 100%,/)
  })

  it('writes the value of every status mark of the lit row in the main text colour', () => {
    expect(rule(css, row)).toContain('--badge-color: var(--text);')
    expect(rule(scoped('ItemBadges'), '.text')).toContain('color: var(--badge-color, currentColor);')
  })

  it('keeps the pictogram and the border of a status mark in the colour of its statistic on the lit row', () => {
    expect(rule(scoped('ItemBadges'), '.item-badge')).not.toContain('--badge-color')
  })

  it('leaves the colour of a status mark to the mark itself, not to its box', () => {
    expect(rule(scoped('ItemBadges'), '.item-badge')).not.toMatch(/(?:^|[;\s])color:/)
    for (const mark of ['.badge-ethereal', '.badge-skilltab', '.badge-sockets']) {
      expect(rule(scoped('ItemBadges'), mark)).toMatch(/(?:^|[;\s])color:/)
    }
  })

  it('puts the gold mark of a copy after the indent, on the line of its group', () => {
    expect(rule(css, child)).toMatch(/background-position:\s*20px 0,/)
    expect(rule(css, child)).toMatch(/background-size:\s*var\(--selection-bar\) 100%,\s*calc\(100% - 20px\) 100%;/)
  })

  it.each(owners)('leaves the marks of %s to the shared rules', (component) => {
    expect(scoped(component)).not.toMatch(/\.(sel|picked|shown)\b/)
  })

  it('uses the blue of the former mark nowhere', () => {
    for (const source of [css, ...Object.values(components)]) expect(source).not.toContain('--selected')
  })

  it('ticks the picked rows in gold', () => {
    expect(rule(scoped('SheetItems'), '.pick')).toContain('accent-color: var(--gold);')
  })
})

describe('line between the rows of a list of items', { tags: ['integration'] }, () => {
  // the lists of the Items tab and of the two sheets
  const rows = ['ItemsView', 'ItemResultRow', 'SheetItems']
  const LINE = '#app .item-line'

  it('is drawn by one rule, whose id wins over the transparent border of a row of a sheet', () => {
    expect(rule(css, LINE)?.trim()).toBe('border-bottom: 1px solid var(--border);')
    expect(rule(components['./components/items/itemRow.css'], '.result')).not.toContain('border')
    expect(rule(scoped('SheetItems'), '.row')).not.toContain('border-bottom')
  })

  it.each(rows)('is under every row of %s', (component) => {
    const elements = [...template(component).matchAll(/<div\b[^>]*?\sclass="((?:result|row)(?: [^"]*)?)"/g)]
    expect(elements.map(([, classes]) => classes.split(' ').includes('item-line'))).toEqual([true])
  })
})

describe('buttons "Select all" and "Unselect all"', { tags: ['integration'] }, () => {
  it('are drawn by one component, in the list of the characters, in the favourites and in the bar of the picks', () => {
    const drawn = Object.keys(byName).filter((name) => /t\('chars\.(un)?selectAll'\)/.test(byName[name]))
    expect(drawn).toEqual(['SelectAllButton'])
    expect(template('CharactersView').match(/<SelectAllButton\b/g)).toHaveLength(2)
    expect(template('FavouritesPanel').match(/<SelectAllButton\b/g)).toHaveLength(2)
    expect(template('FavouriteEntries').match(/<SelectAllButton\b/g)).toHaveLength(2)
    expect(template('MoveSelectionBar').match(/<SelectAllButton\b/g)).toHaveLength(1)
  })

  it('have their icon before their label, on one line, at the height of the neighbouring lists', () => {
    const button = rule(scoped('SelectAllButton'), 'button.select-all')
    expect(button).toContain('display: inline-flex;')
    expect(button).toContain('align-items: center;')
    expect(button).toContain('gap: 6px;')
    expect(button).toContain('padding: 7px 10px;')
    expect(button).toContain('white-space: nowrap;')
  })

  it('have tighter sides in the narrow list of the characters', () => {
    expect(rule(scoped('CharactersView'), '.layout.has-drawer .select-actions button')).toContain('padding-inline: 6px;')
  })
})

describe('bar of the picked items', { tags: ['integration'] }, () => {
  it('gives its other buttons the padding of "Unselect all", so that all have the same height', () => {
    expect(rule(scoped('MoveSelectionBar'), '.move-selection button.small')).toContain('padding: 7px 10px;')
  })

  it('wraps in a narrow sheet', () => {
    expect(rule(scoped('MoveSelectionBar'), '.move-selection')).toContain('flex-wrap: wrap;')
  })

  it('keeps the menu of the lists inside the bar, wherever its button wraps', () => {
    const bar = scoped('MoveSelectionBar')
    // the place of the button goes up to the end of its line; the menu starts at its left, or ends at its right
    expect(rule(bar, '.add-to-list-place')).toMatch(/position: relative;\s*flex: 1 1 auto;/)
    expect(rule(bar, '.add-to-list-place :deep(.menu)')).toMatch(/right: auto;\s*left: min\(0px, 100% - 264px\);/)
    expect(rule(scoped('FavouriteListMenu'), '.menu')).toContain('width: 264px;')
  })
})

describe('square corners of the items', { tags: ['integration'] }, () => {
  it.each([
    'CharacterDetail',
    'CharacterLayout',
    'CollectionTile',
    'ItemMoveDialog',
    'ItemResultRow',
    'ItemTile',
    'ItemsView',
    'MoveSelectionBar',
    'SheetItems',
    'StashDetail',
    'StashStacks',
  ])('leaves no rounded corner in %s', (component) => {
    expect(scoped(component)).not.toMatch(/border-radius: [^;]*[1-9]/)
  })
})

describe('page of the backups', { tags: ['integration'] }, () => {
  /** rules of a component in a narrow page */
  const narrow = (component: string) =>
    scoped(component).split('@container settings-page (width <= 1300px) {')[1]?.split('\n}')[0] ?? ''

  it('gives the settings the column of the mockup, narrower in a narrow page', () => {
    const page = rule(scoped('BackupView'), '.backup-view')
    expect(page).toContain('--side-width: 488px;')
    expect(page).toContain('--side-width-narrow: 380px;')
  })

  it('leaves the history at least half of the height, whatever the number of dated backups', () => {
    expect(rule(scoped('BackupView'), '.work')).toContain('grid-template-rows: fit-content(50%) minmax(0, 1fr);')
    // without it, the row would never be lower than its windows
    expect(rule(scoped('BackupView'), '.top-row')).toContain('min-height: 0;')
    expect(rule(scoped('BackupView'), '.top-row')).toContain('grid-template-rows: minmax(0, 1fr);')
  })

  it('gives an open backup the height of its characters, and keeps three rows of the history', () => {
    const open = rule(scoped('BackupView'), '.work:has(.copy-head)')
    expect(open).toContain('grid-template-rows: auto minmax(var(--history-min), 1fr);')
    expect(rule(scoped('BackupView'), '.work')).toContain('--history-min: 210px;')
    // a row of the history takes two lines in a narrow page
    expect(rule(narrow('BackupView'), '.work')).toContain('--history-min: 270px;')
  })

  it('writes the result of a backup and its folder on the same line', () => {
    expect(rule(scoped('BackupState'), '.run-result code')).not.toContain('display:')
  })

  it('puts the state next to the backups to restore, narrower in a narrow page', () => {
    expect(rule(scoped('BackupView'), '.top-row')).toContain('grid-template-columns: 372px minmax(0, 1fr);')
    expect(rule(narrow('BackupView'), '.top-row')).toContain('grid-template-columns: 256px minmax(0, 1fr);')
    // the label of a fact, then its value under it: both do not fit on one line of 256 px
    expect(rule(narrow('BackupState'), '.state-facts')).toContain('grid-template-columns: minmax(0, 1fr);')
  })

  it('draws the actions of a dated backup at the contrast of the text, and keeps its mark at every width', () => {
    expect(rule(scoped('BackupRestore'), '.copy-row .ghost')).toContain('color: var(--text);')
    expect(scoped('BackupRestore')).not.toMatch(/\.go[^}]*display: none/)
  })

  it('hides the box of the characters of a backup, which cannot be selected', () => {
    expect(rule(scoped('BackupRestore'), '.character-row :deep(.check)')).toContain('display: none;')
  })

  it('spaces the framed rows of the characters of a backup, and lights the frame of the one hovered, its mark included', () => {
    const restore = scoped('BackupRestore')
    expect(rule(restore, '.character')).toContain('margin-top: 3px;')
    expect(rule(restore, '.character')).not.toContain('border')
    expect(rule(restore, '.character:hover > .character-row')).toContain('border-color: var(--border-strong);')
  })

  it('writes the result of a restore in a band of the full width, under the header of the sheet', () => {
    expect(rule(scoped('CharacterDetail'), 'header')).toContain('flex-wrap: wrap;')
    const band = rule(scoped('BackupSheet'), '.outcome')
    expect(band).toContain('flex: 0 0 100%;')
    // after ✕, the last element of the header
    expect(band).toContain('order: 1;')
    // the path where the character was set aside has no space
    expect(band).toContain('overflow-wrap: anywhere;')
  })

  it('shows the keyboard focus on a row of the characters of a backup', () => {
    expect(rule(scoped('BackupRestore'), '.character:focus-visible')).toContain('outline: 2px solid var(--gold);')
  })

  it('folds the rows of the history on the width of the page, not of the browser window', () => {
    expect(scoped('BackupHistory')).not.toContain('@media')
    expect(rule(narrow('BackupHistory'), 'summary')).toContain('grid-template-areas:')
    // the badge of a new folder goes under the name of the folder: the column is too narrow for both. The wide rule
    // comes first, otherwise it would win
    const [wide, folded] = scoped('BackupHistory').split('@container settings-page')
    expect(rule(wide, '.target')).toContain('white-space: nowrap;')
    expect(rule(folded, '.target')).toContain('white-space: normal;')
  })
})

describe('page of the scans', { tags: ['integration'] }, () => {
  /** rules of a component in a narrow page */
  const narrow = (component: string) =>
    scoped(component).split('@container settings-page (width <= 1300px) {')[1]?.split('\n}')[0] ?? ''

  it('gives the settings the column of the mockup, narrower in a narrow page', () => {
    const page = rule(scoped('ScansView'), '.scans-view')
    expect(page).toContain('--side-width: 300px;')
    expect(page).toContain('--side-width-narrow: 264px;')
  })

  it('keeps the state, the title of the history and its filter above the list, which scrolls alone', () => {
    expect(rule(scoped('ScanState'), '.card-head')).toContain('flex: none;')
    for (const part of ['.list-title', '.filter']) {
      expect(rule(scoped('ScanHistory'), part)).toContain('flex: none;')
    }
  })

  it('gives the list of the scans the height left by what stays above it, whatever the height of the window', () => {
    const body = rule(css, '.window-body')
    expect(body).toContain('flex: 1;')
    expect(body).toContain('min-height: 0;')
    expect(body).toContain('overflow: auto;')
    // no local height: the tab fills the window, then its page and its columns do (.settings-page, .settings-grid)
    expect(rule(scoped('ScansView'), '.scans-view')).toContain('height: 100%;')
    expect(rule(scoped('ScanHistory'), '.window-body')).not.toMatch(/flex|height/)
  })

  it('writes the last scan smaller in a narrow page, where it shares its line with the button', () => {
    expect(rule(scoped('ScanState'), '.last')).toContain('font-size: 18px;')
    expect(rule(narrow('ScanState'), '.last')).toContain('font-size: 16px;')
  })

  it('frames the state in red, with a bar on its left, when the last scan left files unread', () => {
    const state = rule(scoped('ScanState'), '.scan.error')
    expect(state).toContain('border-color: var(--game-red);')
    expect(state).toContain('box-shadow: inset 2px 0 0 var(--game-red);')
  })

  it('folds the rows of the history on the width of the page, not of the browser window', () => {
    expect(scoped('ScanHistory')).not.toContain('@media')
    // the content read goes under the result, and its header is hidden
    expect(rule(narrow('ScanHistory'), '.row')).toMatch(/'when trig result dur'\s*'\. \. target target'/)
    expect(rule(narrow('ScanHistory'), '.columns .target')).toContain('display: none;')
  })

  it('writes no result nor status in green', () => {
    for (const component of ['ScanState', 'ScanHistory']) expect(scoped(component)).not.toContain('var(--ok')
  })

  it('keeps the headers over their columns: they leave the same room as the list for the scroll bar', () => {
    for (const part of ['.columns-line', '.window-body']) {
      const css = rule(scoped('ScanHistory'), part)
      expect(css).toContain('scrollbar-gutter: stable;')
      expect(css).toContain('padding: 0 16px;')
    }
    // the gutter exists only in a box that can scroll
    expect(rule(scoped('ScanHistory'), '.columns-line')).toContain('overflow: hidden;')
  })
})

describe('page with a settings column', { tags: ['integration'] }, () => {
  it('gives the settings a column of their own width on the right, at the full height of the tab', () => {
    const grid = rule(css, '.settings-grid')
    expect(grid).toContain('grid-template-columns: minmax(0, 1fr) var(--side-width);')
    expect(grid).toContain('height: 100%;')
    expect(grid).toContain('gap: var(--window-gap);')
    // the row never grows with its windows: each one scrolls inside its frame
    expect(grid).toContain('grid-template-rows: minmax(0, 1fr);')
  })

  it('narrows the settings column on the width of the page, not of the browser window', () => {
    const page = rule(css, '.settings-page')
    expect(page).toContain('container: settings-page / inline-size;')
    expect(page).toContain('height: 100%;')
    // a padding here would shift the threshold: the query measures the page without it
    expect(page).not.toContain('padding')
    const [wide, narrow] = css.split('@container settings-page (width <= 1300px) {')
    expect(rule(wide, '.settings-grid')).toBeDefined()
    expect(rule(narrow.split('\n}')[0], '.settings-grid')).toContain(
      'grid-template-columns: minmax(0, 1fr) var(--side-width-narrow);',
    )
  })

  it('keeps the foot of a window under the content that scrolls, on a thin line', () => {
    const foot = rule(css, '.window-foot')
    expect(foot).toContain('flex: none;')
    expect(foot).toContain('justify-content: flex-end;')
    expect(foot).toContain('border-top: 1px solid var(--border);')
  })

  it('marks the changes not saved with a gold dot, at the left of the foot', () => {
    expect(rule(css, '.unsaved')).toContain('flex: 1;')
    expect(rule(css, '.unsaved')).toContain('color: var(--gold-pale);')
    expect(rule(css, '.unsaved::before')).toContain('color: var(--gold);')
    expect(scoped('BackupSettings')).not.toContain('.unsaved')
  })

  it('stacks the label, the input and the hint of a field, its texts in the readable secondary colour', () => {
    expect(rule(css, '.form-field')).toContain('display: grid;')
    // a long path wraps or scrolls in its input: it never widens the column
    expect(rule(css, '.form-field')).toContain('grid-template-columns: minmax(0, 1fr);')
    expect(rule(css, ".form-field > input[type='text']")).toContain('width: 100%;')
    expect(rule(css, '.field-label')).toContain('color: var(--muted);')
    expect(rule(css, '.field-hint')).toContain('color: var(--muted);')
  })

  it('writes the important part of a hint in the colour of the text', () => {
    expect(rule(css, '.field-hint strong')).toContain('color: var(--text);')
  })

  it('writes the facts of a state in two columns, the value brighter than its label', () => {
    expect(rule(css, '.state-facts')).toContain('grid-template-columns: auto minmax(0, 1fr);')
    expect(rule(css, '.state-facts dt')).toContain('color: var(--muted);')
    const value = rule(css, '.state-facts dd')
    expect(value).toContain('margin: 0;')
    expect(value).toContain('font-weight: 600;')
    expect(rule(css, '.state-facts .badge')).toContain('font-weight: normal;')
  })

  it('marks the history row of a failure with a red bar on its left', () => {
    expect(rule(css, '.history-row')).toContain('border-bottom: 1px solid var(--border);')
    expect(rule(css, '.history-row.error')).toContain('box-shadow: inset 2px 0 0 var(--game-red);')
  })

  it('writes the cause of a failure on a second line of its row, in the red of the game', () => {
    const cause = rule(css, '.history-cause')
    expect(cause).toContain('color: var(--game-red);')
    expect(cause).toContain('grid-column: 3 / -1;')
    // the cause names a file, sometimes by a long path without a space
    expect(cause).toContain('overflow-wrap: anywhere;')
  })

  it.each([
    ['.trigger-badge.manual', '--gold-pale', '--gold-deep'],
    ['.trigger-badge:is(.daily, .scheduled)', '--automatic', '--automatic-border'],
    ['.trigger-badge:is(.game_start, .game, .game_stop, .live)', '--warn', '--warn-border'],
  ])('gives the badge %s the colours of its trigger', (selector, text, border) => {
    expect(rule(css, selector)).toContain(`color: var(${text});`)
    expect(rule(css, selector)).toContain(`border-color: var(${border});`)
  })
})

describe('text buttons with an icon', { tags: ['integration'] }, () => {
  it('put the icon first in the button, before its text', () => {
    const uses = Object.values(byName).flatMap((text) => [...text.matchAll(/(\S+)\s*<ButtonIcon /g)])
    expect(uses.length).toBeGreaterThan(9)
    for (const [use, before] of uses) expect(before, use).toMatch(/>$/)
    const first = Object.values(byName).flatMap((text) => [
      ...text.matchAll(/<button\b(?:[^>"]|"[^"]*")*>\s*<ButtonIcon /g),
    ])
    expect(first).toHaveLength(uses.length)
  })

  it('set the icon and the text on one line, 8 px apart, centred in a button wider than them', () => {
    const line = rule(css, 'button:has(> .button-icon)')!
    expect(line.split(';').map((text) => text.trim()).filter(Boolean)).toEqual([
      'display: inline-flex',
      'align-items: center',
      'justify-content: center',
      'gap: 8px',
    ])
  })

  it('keep the size of the arrow of a back button', () => {
    expect(rule(scoped('BackButton'), '.back')).toContain('gap: 7px;')
    expect(rule(scoped('BackButton'), '.back .button-icon')).toMatch(/width: 15px;\s*height: 15px;/)
  })
})

describe('checkboxes shown on hover', { tags: ['integration'] }, () => {
  it('shows a box when its row is hovered, when Tab reaches the box, and while a box of the list is ticked', () => {
    const shown = withoutComments(css)
      .split('}')
      .map((text) => text.split('{'))
      .filter(([selector, body]) => selector.includes('.hover-check') && body.includes('opacity: 1;'))
      .flatMap(([selector]) => selector.trim().split(/,\n/))
    // never `:focus-within` on the row: closing the card of an item gives the focus back to its row
    expect(shown).toEqual([
      '.hover-check-host:hover .hover-check',
      ':root:not([data-pointer-focus]) .hover-check:is(:focus-visible, :has(:focus-visible))',
      '.checking .hover-check',
    ])
  })
})
