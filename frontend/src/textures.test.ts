/** @module-tag integration */
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import ViewSelector from './components/common/ViewSelector.vue'
import main from './main.ts?raw'
import overlay from './overlay.ts?raw'
import base from './style.css?raw'
import css from './textures.css?raw'

/**
 * Texture layer of the graphic base (textures.css): stone, worn metal, ornament band and gold strip laid over the rules
 * of style.css. These tests read the text of the layer and the folder of the tiles, and match its selectors against
 * sample elements, in the places where the application has them.
 */

// files of the textures folder: only the keys matter, none is loaded
const tiles = Object.keys(import.meta.glob('./assets/textures/*')).map((path) => path.split('/').pop()!)

// App and every component, read as text
const files = import.meta.glob<string>(['./App.vue', './components/**/*.vue'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

const withoutComments = (text: string) => text.replace(/\/\*[\s\S]*?\*\//g, '')
const layer = withoutComments(css)

/** rules of the layer: selector and declarations. happy-dom refuses a line break inside `:not()` */
const rules = [...layer.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selector, body]) => ({
  selector: selector.replace(/\s+/g, ' ').replace(/(?<=\() | (?=\))/g, '').trim(),
  body,
}))

/** rules that draw a background on an element, hovered or pressed included */
const painting = rules.filter(({ body }) => /(?:^|[;\s])background(?:-image)?:/.test(body))

/** texts of the backgrounds that the layer gives to an element, or to its layer `::before` */
const paint = (element: Element, pseudo: '' | '::before' = '') =>
  painting
    .filter(({ selector }) => (selector.match(/::[\w-]+$/)?.[0] ?? '') === pseudo)
    .map(({ selector, body }) => ({ selector: selector.replace(/::[\w-]+$|:hover|:active|:not\(:disabled\)/g, ''), body }))
    .filter(({ selector }) => element.matches(selector))
    .map(({ body }) => body)
    .join('\n')

/** sample put in the page; the element to check carries the attribute `data-it`; without it, it is the page itself */
const sample = (html: string) => {
  document.body.innerHTML = `<div id="app"><div class="app">${html}</div></div>`
  return document.querySelector('[data-it]') ?? document.querySelector('.app')!
}

afterEach(() => {
  document.body.innerHTML = ''
})

describe('components read by these tests', () => {
  it('are App and every component, whatever their folder', () => {
    expect(Object.keys(files).sort()).toEqual(Object.keys(import.meta.glob('./**/*.vue')).sort())
  })
})

describe('tiles of the texture layer', () => {
  it('uses every tile of the folder, and no other image', () => {
    const used = [...layer.matchAll(/url\(([^)]*)\)/g)].map(([, url]) => url.replace(/['"]/g, ''))
    expect(tiles).toHaveLength(7)
    expect([...new Set(used)].sort()).toEqual(tiles.map((tile) => `./assets/textures/${tile}`).sort())
  })

  it.each([
    ['the application', main],
    ['the overlay', overlay],
  ])('is read by %s right after the shared style sheet, whose rules it completes', (_name, entry) => {
    expect(entry).toMatch(/import '\.\/style\.css'\nimport '\.\/textures\.css'\n/)
  })

  it('never follows the size of the window', () => {
    expect(rules.length).toBeGreaterThan(0)
    expect(layer).not.toMatch(/\d[dls]?v(?:h|w|min|max|i|b)\b|--screen-/)
  })

  it('draws every tile at a size in px, but the band, as high as its title, and the slot, as wide as its cell', () => {
    const sized = [
      ...layer.matchAll(/textures\/([\w-]+)\.\w+'\)[^,;]*?\/ ([^,;]+?)(?: (?:repeat-x|padding-box|content-box))*[,;]/g),
    ]
    const sizes = [...new Set(sized.map(([, tile, size]) => `${tile}: ${size}`))].sort()
    expect(sizes).toEqual([
      'band-ornament: auto 100%',
      'cell-slot: var(--slot)',
      'gold-trim: 128px 2px',
      'gold-trim: 128px 3px',
      'metal-worn: 512px 512px',
      'stone-button: 256px 256px',
      'stone-page: 512px 512px',
      'stone-window: 768px 768px',
    ])
    expect(layer).toContain('--slot: calc(100% / var(--cols)) calc(100% / var(--rows));')
    expect(sized).toHaveLength(layer.split('url(').length - 1)
  })
})

describe('textured elements', () => {
  it.each([
    ['the page', '<div></div>', 'stone-page'],
    ['the header', '<header class="top" data-it></header>', 'metal-worn'],
    ['the edge of the header', '<header class="top" data-it></header>', 'gold-trim'],
    ['a window', '<section class="window" data-it></section>', 'stone-window'],
    ['a side window', '<aside class="sidebar window side" data-it></aside>', 'metal-worn'],
    ['the title of a window', '<div class="window"><h2 class="window-title" data-it></h2></div>', 'band-ornament'],
    ['a title with buttons', '<div class="window"><div class="title-strip" data-it></div></div>', 'gold-trim'],
    ['the title of a dialog', '<div class="dialog"><h3 class="dialog-title" data-it></h3></div>', 'band-ornament'],
    [
      'the edge of the title of a dialog',
      '<div class="dialog"><h3 class="dialog-title" data-it></h3></div>',
      'gold-trim',
    ],
    ['the title of a card block', '<div class="card-band" data-it></div>', 'metal-worn'],
    [
      'the first band of an item card',
      '<div class="card-block description"><div class="where" data-it></div></div>',
      'metal-worn',
    ],
    ['the edge of the title of a card block', '<div class="card-band" data-it></div>', 'gold-trim'],
    ['the card of a character', '<article class="card character-card" data-it></article>', 'metal-worn'],
    ['the row of a character', '<article class="character-row" data-it></article>', 'metal-worn'],
    ['a button', '<button data-it></button>', 'stone-button'],
    ['a small button', '<button class="small" data-it></button>', 'stone-button'],
    ['a link framed as a button', '<a class="button" data-it></a>', 'stone-button'],
    ['the main button', '<button class="primary" data-it></button>', 'stone-button'],
    ['a link framed as the main button', '<a class="button primary" data-it></a>', 'stone-button'],
    ['a grid of items', '<div class="grid cells" data-it></div>', 'cell-slot'],
    ['the line under the secondary tabs', '<div class="subtabs" data-it></div>', 'gold-trim'],
    ['the line under a group title', '<h3 class="section-title" data-it></h3>', 'gold-trim'],
    [
      'a floating item card',
      '<div class="card-column floating"><div class="card-block" data-it></div></div>',
      'stone-page',
    ],
    ['the top edge of a block of the character sheet', '<div class="panel" data-it></div>', 'gold-trim'],
    ['a floating collection entry', '<div class="entry-detail floats" data-it></div>', 'stone-page'],
    ['a row of "Sort out"', '<div class="spare-view"><ul><li class="entry" data-it></li></ul></div>', 'stone-button'],
    ['the band and the head of the overlay', '<div class="overlay-texture metal" data-it></div>', 'metal-worn'],
    ['their bottom edge', '<div class="overlay-texture metal" data-it></div>', 'gold-trim'],
    ['the panel of the overlay', '<div class="overlay-texture stone" data-it></div>', 'stone-window'],
    ['the head of a card of the overlay', '<div class="overlay-texture ornament" data-it></div>', 'band-ornament'],
    ['a card of the overlay', '<div class="overlay-texture dark-stone" data-it></div>', 'stone-page'],
    ['an item of the buffer', '<ul class="tile-grid"><li data-it></li></ul>', 'stone-button'],
    ['an item of "Move to…"', '<label class="item-frame" data-it></label>', 'stone-button'],
    [
      'an item of the open favourite list',
      '<div class="favourites-view"><ul class="entries"><li data-it></li></ul></div>',
      'stone-button',
    ],
  ])('gives %s its texture', (_name, html, tile) => {
    expect(paint(sample(html))).toContain(`textures/${tile}.`)
  })

  it.each([
    ['a tab of the header', '<header class="top"><nav><button role="tab" data-it></button></nav></header>'],
    ['a secondary tab', '<div class="subtabs"><button role="tab" aria-selected="true" data-it></button></div>'],
    ['an icon button', '<button class="ghost small" data-it></button>'],
    ['an icon link', '<a class="ghost" data-it></a>'],
    ['a button shown as a link', '<button class="link" data-it></button>'],
    ['an item of a grid', '<div class="grid cells"><button class="tile" data-it></button></div>'],
    ['a slot of the equipment', '<div class="grid doll"><div class="slot" data-it></div></div>'],
    ['the grid of the cards', '<div class="window"><div class="grid" data-it></div></div>'],
    ['the grid of the skills', '<div class="panel"><div class="cells" data-it></div></div>'],
    ['a filter', '<button class="chip" data-it></button>'],
    ['a choice of a view selector', '<div class="views"><button class="small" data-it></button></div>'],
    ['a shared stash to choose', '<button class="stash-owner" data-it></button>'],
    ['a button of an action without return', '<button class="danger" data-it></button>'],
    ['a dialog', '<div class="dialog" data-it></div>'],
    ['the content of a dialog', '<div class="dialog"><div class="dialog-body" data-it></div></div>'],
    ['the foot of a dialog', '<div class="dialog"><div class="dialog-foot" data-it></div></div>'],
    [
      'a row of a list opened from a side window',
      '<div class="window side"><ul class="options floats"><li class="active" data-it></li></ul></div>',
    ],
    ['the star of the favourite lists', '<button class="small star" data-it></button>'],
    ['the buffer button', '<button class="small buffer-toggle" data-it></button>'],
    ['the buffer button of an item in the buffer', '<button class="small buffer-toggle on" data-it></button>'],
    ['a ticked card of a character', '<article class="card character-card selected" data-it></article>'],
    ['a ticked row of a character', '<article class="character-row selected" data-it></article>'],
    ['the row of the open sheet', '<article class="character-row open" data-it></article>'],
    ['the card of a collection entry', '<div class="entry-detail card" data-it></div>'],
    ['a menu', '<ul class="options floats" data-it></ul>'],
    ['a message of the last action', '<div class="toast floats" data-it></div>'],
    ['a card docked in its page', '<div class="card-column"><div class="card-block" data-it></div></div>'],
    ['the item shown, in the buffer', '<ul class="tile-grid"><li class="shown" data-it></li></ul>'],
    [
      'the item shown, in the open favourite list',
      '<div class="favourites-view"><ul class="entries"><li class="shown" data-it></li></ul></div>',
    ],
    ['a ticked item, in the panel of the favourites', '<ul class="tile-grid"><li class="picked" data-it></li></ul>'],
    [
      'a ticked item, in the open favourite list',
      '<div class="favourites-view"><ul class="entries"><li class="picked" data-it></li></ul></div>',
    ],
    ['the row shown in "Sort out"', '<div class="spare-view"><ul><li class="entry shown" data-it></li></ul></div>'],
    ['a result of "Add items"', '<div class="favourites-view"><ul><li class="result" data-it></li></ul></div>'],
    ['a field', '<input type="text" data-it>'],
    ['a list to choose from', '<select data-it></select>'],
    ['the band of the overlay itself, under its texture', '<button class="overlay-band" data-it></button>'],
  ])('leaves %s without texture', (_name, html) => {
    expect(paint(sample(html))).toBe('')
  })

  it('leaves flat the choices of the real view selector', () => {
    const app = sample('')
    const selector = mount(ViewSelector, {
      props: { label: 'View', options: [{ value: 'a', label: 'A' }], modelValue: 'a' },
      attachTo: app,
    })
    expect(app.contains(selector.element)).toBe(true)
    expect(paint(selector.get('button').element)).toBe('')
    selector.unmount()
  })

  // a flat button of a component says so in its scoped style; the plate of the layer would cover it
  it('leaves flat every button that its component draws without a background or on its own one', () => {
    const plated: string[] = []
    let checked = 0
    for (const [path, text] of Object.entries(files)) {
      const [page, style = ''] = text.split('</script>').pop()!.split('<style scoped>')
      for (const [, classes] of page.matchAll(/<button\b(?:[^>"]|"[^"]*")*?\sclass="([^"]*)"/g)) {
        for (const name of classes.split(' ')) {
          if (!new RegExp(`\\.${name}(?![\\w-])[^{},]*(?:,[^{}]*)?\\{[^}]*\\bbackground:`).test(style)) continue
          checked++
          if (paint(sample(`<button class="${classes}" data-it></button>`))) plated.push(`${path} ${classes}`)
        }
      }
    }
    expect(checked).toBeGreaterThan(10)
    expect(plated).toEqual([])
  })
})

/** declarations of the rule of the layer whose selector is exactly `selector` */
const rule = (selector: string) => rules.find((r) => r.selector === selector)?.body ?? ''

// the texture of a surface of the overlay is on a layer of its own, which alone takes the opacity: a background of the
// surface itself would hide the game
describe('surfaces of the overlay', () => {
  it('leaves the surface itself without a background, whatever its look', () => {
    expect(rule('#app .overlay-surface')).toContain('background: none;')
  })

  it('leaves every icon button of a head without a plate, hovered too, the cross of a card included', () => {
    expect(files['./components/overlay/OverlaySurface.vue']).toMatch(
      /\n\.overlay-head :deep\(button\.ghost:hover:not\(:disabled\)\) \{\s*border-color: transparent;\s*background: none;/,
    )
  })

  it('reads one opacity: on the layer of a texture, on the plate of a button and in the veil', () => {
    const uses = Object.entries(files).filter(([, text]) => text.includes('var(--overlay-opacity)'))
    expect(uses.map(([path]) => path)).toEqual(['./components/overlay/OverlayTexture.vue'])
    expect(files['./components/overlay/OverlayTexture.vue']).toContain('\n  opacity: var(--overlay-opacity);')
    expect(base).not.toContain('--overlay-opacity')
    const reading = rules.filter(({ body }) => body.includes('var(--overlay-opacity)'))
    expect(reading.map(({ selector }) => selector.replace(/:not\((?!\.views).*\)/, ''))).toEqual([
      '#app .overlay-surface',
      '#app .overlay-surface :not(.views) > :is(button, a.button)::before',
      '#app .overlay-pair .card-block::before',
    ])
    expect(reading[0].body).toContain(
      '--overlay-veil: color-mix(in srgb, var(--well) calc(var(--overlay-opacity) * 70%), transparent);',
    )
    for (const { body } of reading.slice(1)) expect(body).toMatch(/\sopacity: var\(--overlay-opacity\);/)
  })

  it('lays the dark stone of a pair on a layer of each block, under its texts; its title bands have none', () => {
    const block = rule('#app .overlay-pair .card-block')
    for (const line of ['position: relative;', 'isolation: isolate;', 'background: none;', 'box-shadow: none;'])
      expect(block).toContain(line)
    expect(rule('#app .overlay-pair .card-block::before')).toContain('textures/stone-page.webp')
    const band = rule('#app .overlay-pair :is(.card-band, .description > .where)')
    expect(band).toMatch(/background: none;\s*box-shadow: none;\s*text-shadow: inherit;/)
    // their lower edge is no longer the gold strip
    expect(rule('#app .overlay-pair .card-band')).toContain('border-bottom: 1px solid var(--gold-deep);')
    expect(files['./components/overlay/OverlayCardActions.vue']).toMatch(
      /:deep\(\.card-band\) \{\s*border-bottom: 1px solid var\(--gold-deep\);\s*background: none;\s*box-shadow: none;\s*text-shadow: inherit;/,
    )
  })

  const surface = (html: string) => sample(`<section class="overlay-surface"><div>${html}</div></section>`)

  it.each(['<button data-it></button>', '<button class="small" data-it></button>', '<a class="button" data-it></a>'])(
    'lays the plate of %s on a layer of its own, that takes the opacity',
    (html) => {
      const button = surface(html)
      // the last rule wins: it has the weight of the one of the application, and comes after it
      expect(paint(button)).toMatch(/background: none;\s*$/)
      expect(paint(button, '::before')).toContain('textures/stone-button.')
      expect(paint(sample(html), '::before')).toBe('')
    },
  )

  it('leaves flat, in the overlay too, the buttons without a plate in the application', () => {
    const lists = rules
      .filter(({ selector }) => selector.includes(':is(button, a.button):not([role'))
      .map(({ selector }) => selector.match(/:not\((\[role[^)]*)\)/)![1])
    expect(lists).toHaveLength(3)
    expect(new Set(lists).size).toBe(1)
  })
})

describe('states and sizes of the textured elements', () => {
  it('sinks a pressed button: darker stone, a shade instead of the light of its edges', () => {
    const pressed = rule('#app :is(button, a.button):active:not(:disabled)')
    expect(pressed).toContain('--plate-top: rgba(0, 0, 0, 0.5);')
    expect(pressed).toMatch(/--plate-relief: inset 0 2px 5px 1px var\(--black\)/)
    expect(pressed).not.toContain('255, 255, 255')
    expect(rule('#app :is(button, a).primary:active:not(:disabled)')).toContain('inset 0 3px 6px var(--black)')
    // the pressed look comes after the hovered one, that a pressed button also has
    expect(layer.indexOf(':active:not(:disabled)')).toBeGreaterThan(layer.indexOf(':hover:not(:disabled)'))
  })

  it('keeps the height of a title and of a divider: the padding takes the place of the line', () => {
    expect(base).toContain('padding: 9px 10px 8px;')
    const band = rule('.window > :is(.window-title, .title-strip), .dialog > .dialog-title')
    expect(band).toMatch(/padding-bottom: 9px;\s*border-bottom: 0;/)
    expect(base).toMatch(/\.section-title \{[^}]*padding-bottom: 4px;[^}]*border-bottom: 1px solid/)
    expect(rule('.section-title')).toMatch(/padding-bottom: 5px;\s*border-bottom: 0;/)
  })

  it('lays the gold line and the gem of an open secondary tab on the gold strip', () => {
    const open = ".subtabs button[role='tab'][aria-selected='true']"
    expect(rule(`${open}::before`)).toContain('bottom: 1px;')
    expect(rule(`${open}::after`)).toContain('bottom: -2px;')
  })

  it('replaces the double line of the header, that would cover its gold strip', () => {
    expect(rule('#app > .app > .top')).toContain('box-shadow: none;')
  })

  it.each([
    ['the open place', '<aside class="sidebar window side"><ul><li class="active" data-it></li></ul></aside>'],
    ['the open favourite list', '<div class="window side"><ul class="lists"><li class="on" data-it></li></ul></div>'],
  ])('darkens the metal under %s', (_name, html) => {
    expect(paint(sample(html))).toContain('background: rgba(0, 0, 0, 0.42);')
  })
})

describe('tiles of the items of the Transfer tab', () => {
  const TILES =
    '#app .tile-grid > li:not(.shown, .picked), #app .item-frame, #app .favourites-view .entries > li:not(.shown, .picked), #app .spare-view .entry:not(.shown)'


  it('darkens the stone of the buttons under the texts, more towards the bottom', () => {
    expect(rule(TILES)).toContain(
      'linear-gradient(rgba(0, 0, 0, 0.58), rgba(0, 0, 0, 0.72))',
    )
  })
})

describe('blocks of the character sheet', () => {
  it('fades the veil of a block towards its bottom, for the stone of the window to show', () => {
    expect(rule('.panel').replace(/\s+/g, ' ')).toContain(
      'linear-gradient( color-mix(in srgb, var(--well) 82%, transparent), ' +
        'color-mix(in srgb, var(--well) 62%, transparent) 70%, color-mix(in srgb, var(--well) 34%, transparent) )',
    )
  })

  it('lays the strip and the veil from the very edge of a block, over its transparent border', () => {
    expect(rule('.panel')).toContain('background-origin: border-box;')
  })

  it('darkens a block inside a block, without a strip nor a shade', () => {
    const nested = rule('.panel .panel')
    expect(nested).toContain('background: rgba(0, 0, 0, 0.34);')
    expect(nested).toContain('box-shadow: none;')
    expect(nested).not.toContain('url(')
  })
})

describe('colours of the texture layer', () => {
  it('changes the colour of no text', () => {
    expect(layer).not.toMatch(/[\s;{]color:/)
  })

  /** gold frame of the main button, at rest then hovered, in a style sheet */
  const frames = (text: string) =>
    [...text.matchAll(/linear-gradient\(135deg,[^)]*\)/g)].map(([frame]) => frame)

  it('keeps the gold frame of the main button, at rest and hovered', () => {
    expect(frames(base)).toHaveLength(2)
    expect(frames(layer)).toEqual(frames(base))
  })

  it('writes no other colour than the variables, black shades, white lights and the frame of the main button', () => {
    const own = frames(layer).reduce((text, frame) => text.replace(frame, ''), layer)
    expect(own.match(/#[0-9a-f]{3,8}\b/gi)).toBeNull()
    const shades = [...own.matchAll(/(?:rgb|hsl)a?\([^)]*\)/g)].map(([colour]) => colour)
    expect(shades.filter((colour) => !/^rgba\((0, 0, 0|255, 255, 255), [\d.]+\)$/.test(colour))).toEqual([])
  })
})
