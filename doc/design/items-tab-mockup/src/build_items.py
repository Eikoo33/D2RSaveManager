"""Builds the static mockups of the Items tab (Backlog task TASK-106) in the graphic base of mockup E.

Pages written next to this folder: items.html (a search, a group open, the card of a copy) and items-all.html (no
search, no item chosen, the paging line). Nothing is read from the repository at build time.
"""
import html
import os
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

DRAG = open(os.path.join(HERE, '..', '..', 'common', 'drag.js'), encoding='utf-8').read()  # floating cards can be moved
LAYERS = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 'items.css', '../../common/screen.css']
BUF = "<svg viewBox='0 0 24 24' aria-hidden='true'><path d='M4 13v6h16v-6'/><path d='M4 13h4.5l1.5 2.5h4l1.5-2.5H20'/><path d='M12 3v9'/><path d='M8.5 8.5 12 12l3.5-3.5'/></svg>"
CHEV = "<svg class='chev' viewBox='0 0 24 24' aria-hidden='true'><path d='M6 9l6 6 6-6'/></svg>"
SOCK = "<svg viewBox='0 0 16 16' aria-hidden='true'><circle cx='8' cy='8' r='5.5'/><circle cx='8' cy='8' r='2'/></svg>"
BOLT = "<svg viewBox='0 0 16 16' aria-hidden='true'><path d='M9 1 4 9h4l-1 6 5-8H8z'/></svg>"
FLAKE = "<svg viewBox='0 0 16 16' aria-hidden='true'><path d='M8 1v14M2 4.5l12 7M14 4.5l-12 7'/></svg>"
ETH = "<svg viewBox='0 0 16 16' aria-hidden='true'><path d='M8 1.5 13.5 8 8 14.5 2.5 8z' stroke-dasharray='2 1.6'/></svg>"

e = html.escape


def badge(kind, text):
    """One status badge with its words (the application draws the icon and the number only)."""
    icon = {'sock': SOCK, 'light': BOLT, 'cold': FLAKE, 'eth': ETH}[kind]
    cls = '' if kind == 'sock' else ' ' + kind
    return f"<span class='bdg{cls}'>{icon}{e(text)}</span>"


def acts(buffer='off', star='off'):
    """The fixed column of the row's buttons: the buffer button, then one star button."""
    def one(state, cls, label, inner):
        if state == 'none':
            return "<span class='act none'></span>"
        on = f' {cls}' if state == 'on' else ''
        return f"<button class='act{on}' title='{label}'>{inner}</button>"
    return ("<div class='acts'>" + one(buffer, 'on-buf', 'Put in the buffer', BUF)
            + one(star, 'on-star', 'Add to a favourite list', '★' if star == 'on' else '☆') + '</div>')


def row(img, name, tone, sub, where=('', ''), props='', qty='', marks='', kind='', buffer='off', star='off', count='',
        owners=''):
    """A result row. kind: '' (item), 'banner', 'banner open', 'child', with ' sel' for the chosen one."""
    banner = 'banner' in kind
    head = (CHEV if banner else '') + e(name)
    if qty:
        head += f" <span class='qty'>×{qty}</span>"
    head += marks
    if banner:
        place = f"<div><span class='cnt'>×{count} copies</span></div><div class='owners'>{owners}</div>"
        buttons = "<div class='acts'></div>"
    else:
        place = f"<div class='owner'>{e(where[0])}</div><div class='place'>{e(where[1])}</div>"
        buttons = acts(buffer, star)
    return (f"<div class='irow {kind}'><div class='icon'><img src='img/{img}.png' alt=''></div>"
            f"<div><div class='iname n-{tone}'>{head}</div><div class='isub'>{e(sub)}</div></div>"
            f"<div class='props'>{props}</div><div class='where'>{place}</div>{buttons}</div>")


STAR = "<span class='mark-star' title='In: Magic find'>★</span>"
STAR2 = "<span class='mark-star'>★×2</span>"
BUFMARK = f"<span class='mark-buf' title='In the buffer'>{BUF}</span>"


def diff(*lines):
    return "<div class='diff'>" + " <span class='sep'>·</span> ".join(e(x) for x in lines) + '</div>'


def link(name):
    return f"<span class='owner' style='font-size:13px'>{e(name)}</span>"


SEARCH_ROWS = [
    row('lightplateboots', "Aldur's Advance", 'set', 'Battle Boots · Set', ('MuleItemV', 'Personal stash'), marks=STAR,
        star='on'),
    row('morningstar', "Aldur's Rhythm", 'set', 'Jagged Star · Set', kind='banner', count=2,
        owners=link('MuleItemVI') + ', ' + link('TotoI')),
    row('antlers', "Aldur's Stony Gaze", 'set', "Hunter's Guise · Set", ('TotoI', 'Personal stash'),
        props=badge('sock', '2 sockets')),
    row('r11', 'Amn Rune', 'rune', 'Normal', ('Shared stash SC', 'Runes'), qty=98, buffer='none', star='none'),
    row('bonehelm', 'Bulwark', 'runeword', 'Bone Visage · Runeword', ('Valhara', 'Mercenary'),
        props=badge('eth', 'Ethereal') + badge('sock', '3 sockets')),
    row('cap', 'Harlequin Crest', 'unique', 'Shako · Unique', kind='banner', count=4, marks=STAR2,
        owners=link('Eikar') + ', ' + link('Shared stash SC') + ', ' + link('Valhara')),
    row('voulge', 'Insight', 'runeword', 'Runeword', kind='banner open', count=2,
        owners=link('Ilda') + ', ' + link('Shared stash SC')),
    row('voulge', 'Colossus Voulge', 'base', 'Insight · Runeword', ('Ilda', 'Mercenary'), kind='child',
        props=badge('eth', 'Ethereal') + badge('sock', '4 sockets')
        + diff('Level 12 Meditation Aura When Equipped', '+233% Enhanced Damage', '182% Bonus to Attack Rating',
               '+2 to Critical Strike')),
    row('poleaxe', 'Cryptic Axe', 'base', 'Insight · Runeword', ('Shared stash SC', 'Tab 1'), kind='child sel',
        marks=BUFMARK, buffer='on',
        props=badge('eth', 'Ethereal') + badge('sock', '4 sockets')
        + diff('Level 15 Meditation Aura When Equipped', '+240% Enhanced Damage', '208% Bonus to Attack Rating',
               '+4 to Critical Strike')),
]

ALL_ROWS = [
    row('lightplateboots', "Aldur's Advance", 'set', 'Battle Boots · Set', ('MuleItemV', 'Personal stash'), marks=STAR,
        star='on'),
    row('morningstar', "Aldur's Rhythm", 'set', 'Jagged Star · Set', kind='banner', count=2,
        owners=link('MuleItemVI') + ', ' + link('TotoI')),
    row('antlers', "Aldur's Stony Gaze", 'set', "Hunter's Guise · Set", ('TotoI', 'Personal stash'),
        props=badge('sock', '2 sockets')),
    row('smallcharm03', 'Amber Small Charm', 'magic', 'Small Charm · Magic', ('Eikar', 'Inventory'), marks=BUFMARK,
        buffer='on', props=badge('light', '11% lightning resist')),
    row('smallcharm03', 'Amber Small Charm', 'magic', 'Small Charm · Magic', ('Eikar', 'Inventory'), marks=BUFMARK,
        buffer='on', props=badge('light', '11% lightning resist')),
    row('smallcharm02', 'Amber Small Charm', 'magic', 'Small Charm · Magic', ('Eikar', 'Personal stash'),
        marks=BUFMARK, buffer='on', props=badge('light', '10% lightning resist')),
    row('smallcharm01', 'Amber Small Charm of Inertia', 'magic', 'Small Charm · Magic', ('Valhara', 'Inventory'),
        props=badge('sock', '3% faster run/walk').replace(SOCK, "<svg viewBox='0 0 16 16'><path d='M2 5h9M2 8h12M2 11h7'/></svg>")
        + badge('light', '11% lightning resist')),
    row('smallcharm01', 'Amber Small Charm of the Glacier', 'magic', 'Small Charm · Magic', ('Shared stash SC', 'Tab 2'),
        props=badge('light', '10% lightning resist')),
    row('gsv', 'Amethyst', 'normal', 'Normal', ('Shared stash SC', 'Gems'), qty=99, buffer='none', star='none'),
    row('r11', 'Amn Rune', 'rune', 'Normal', ('Shared stash SC', 'Runes'), qty=98, buffer='none', star='none'),
    row('amu3', 'Amulet of Bone Spirit', 'magic', 'Amulet · Magic', ('Ilda', 'Personal stash')),
    row('mask', "Andariel's Visage", 'unique', 'Demonhead · Unique', kind='banner', count=2, marks=STAR2,
        owners=link('Ilda') + ', ' + link('Valhara')),
    row('ringmail', 'Angelic Mantle', 'set', 'Ring Mail · Set', ('MuleItemIII', 'Personal stash')),
    row('sash', 'Arachnid Mesh', 'unique', 'Spiderweb Sash · Unique', ('Eikar', 'Equipped — Belt')),
    row('gauntlets', "Archer's War Gauntlets of Alacrity", 'magic', 'War Gauntlets · Magic',
        ('Lydia', 'Equipped — Gloves')),
]

CARD = """
<div class="cardcol" style="top:{top}px">
<aside class="fcard" role="dialog" aria-label="Insight">
  <button class="ghost cclose" title="Close">✕</button>
  <div class="cwhere">
    <div><span class="k">Owner:</span> <span class="owner">Shared stash SC</span></div>
    <div><span class="k">Location:</span> Tab 1 <span class="k">· Inventory size:</span> 2 × 4 cells</div>
  </div>
  <div class="tooltip">
    <div class="picture"><img src="img/poleaxe.png" alt=""></div>
    <div class="tname n-runeword">Insight</div>
    <div class="runes"><img src="img/r08.png" alt="Ral Rune"><img src="img/r03.png" alt="Tir Rune"><img src="img/r07.png" alt="Tal Rune"><img src="img/r12.png" alt="Sol Rune"></div>
    <div class="base n-base">Cryptic Axe</div>
    <div class="meta">Runeword · Weapons · Elite · iLvl 99</div>
    <div class="line">Durability: 33 of 33</div>
    <div class="line">Required Dexterity: 93</div>
    <div class="line">Required Strength: 155</div>
    <div class="line">Required Level: 59</div>
    <div class="props-t">
      <div>Level 15 Meditation Aura When Equipped</div>
      <div>+35% Faster Cast Rate</div>
      <div>+240% Enhanced Damage</div>
      <div>+9 to Minimum Damage</div>
      <div>208% Bonus to Attack Rating</div>
      <div>Adds 5-30 fire damage</div>
      <div>+75 poison damage over 5 seconds</div>
      <div>+4 to Critical Strike</div>
      <div>+5 to all Attributes</div>
      <div>+2 to Mana after each Kill</div>
      <div>23% Better Chance of Getting Magic Items</div>
      <div>Ethereal (Cannot be Repaired), Socketed (4)</div>
    </div>
    <div class="sock-t">Socketed</div>
    <div class="sock">Ral Rune · Tir Rune · Tal Rune · Sol Rune</div>
  </div>
</aside>
<section class="cblock favs">
  <h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span><span class="favnone">In no list</span></h3>
</section>
<section class="cblock grow short">
  <h3 class="cblock-h"><span class="cblock-t"><span class="m-icon"><img src="img/poleaxe.png" alt=""></span><span class="n-runeword">Insight</span></span><span class="cblock-n">2 copies</span></h3>
  <div class="cscroll">
  <ul class="copies">
    <li class=""><span class="owner">Ilda</span><span class="cplace">Mercenary</span></li>
    <li class="self"><span class="owner">Shared stash SC</span><span class="cplace">Tab 1</span></li>
  </ul>
  </div>
</section>
</div>
"""

EXAMPLES = ['harlequin', 'ber|jah', '"all resistances"', 'grand charm life', 'ethereal socketed', '-normal rune']
QUALITIES = [('Unique', 182, 'unique'), ('Set', 61, 'set'), ('Runeword', 19, 'runeword'), ('Rare', 29, 'rare'),
             ('Crafted', 6, 'crafted'), ('Magic', 102, 'magic'), ('Superior', 1, ''), ('Normal', 95, '')]
TYPES = [('Runes', 29), ('Gems', 35), ('Jewels', 35), ('Charms', 83), ('Rings', 36), ('Amulets', 25), ('Helms', 24),
         ('Body armor', 25), ('Shields', 17), ('Gloves', 23), ('Boots', 18), ('Belts', 16), ('Weapons', 107),
         ('Misc', 22)]


def chips(values, counts):
    out = []
    for v in values:
        label, n = v[0], v[1]
        tone = f' c-{v[2]}' if len(v) > 2 and v[2] else ''
        if counts is not None:
            n = counts.get(label, 0)
        zero = ' zero' if n == 0 else ''
        out.append(f"<button class='chip{'' if zero else tone}{zero}'>{label} <span class='n'>{n}</span></button>")
    return ''.join(out)


def page(query, total, rows_total, rows, card, qcounts, tcounts, foot, with_set=False):
    ex = ''.join(f"<button class='small'>{e(x)}</button>" for x in EXAMPLES)
    value = f' value="{e(query)}"' if query else ''
    clear = '<button class="ghost clear" title="Clear">✕</button>' if query else ''
    if query:
        strip = (f"<span class='lead'>Filters:</span><span class='fchip'><b>Search</b> {e(query)}<span class='x'>✕</span></span>"
                 "<button class='small'>Reset filters</button>")
    else:
        strip = "<span class='lead'>No filter.</span>"
    strip += ("<span class='help'>Click a row to see the item. ↑ ↓ to navigate. "
              f"{BUF} puts it in the buffer, <span class='st'>★</span> in a favourite list.</span>")
    return f"""<div class="app">
  <header class="top">
    <div class="brand">
      <img class="logo" src="img/favicon.svg" alt="">
      <h1>D2R Save Manager</h1>
    </div>
    <nav class="tabs" role="tablist">
      <button role="tab">Characters</button>
      <button role="tab" class="on">Items</button>
      <button role="tab">Collection</button>
      <button role="tab">Transfer</button>
      <button role="tab">Backups</button>
      <button role="tab">Scans</button>
    </nav>
    <div class="spacer"></div>
    <div class="mode">
      <div class="mode-shown"><span>Reign of the Warlock</span><span>Softcore</span></div>
      <div class="mode-pick">
        <select><option>Reign of the Warlock</option></select>
        <select><option>Softcore</option></select>
        <button class="small" disabled>Switch</button>
      </div>
      <div class="stats"><span>9 active</span><span>1 archived</span><span>495 items</span></div>
    </div>
    <div class="icons">
      <button class="ghost" title="Rescan">⟳</button>
      <button class="ghost" title="User guide">?</button>
      <button class="ghost" title="Settings">⚙</button>
      <button class="ghost" title="About">ⓘ</button>
    </div>
  </header>

  <div class="content">
    <aside class="search-win win">
      <h2 class="win-title">Search</h2>
      <div class="win-body">
        <div>
          <div class="sfield"><input type="text" placeholder="Search an item, a property…"{value}>{clear}</div>
          <div class="shelp">Words = AND · <kbd>|</kbd> = OR · <kbd>-word</kbd> excludes · <kbd>"…"</kbd> exact phrase. Accents ignored.</div>
          <div class="examples">{ex}</div>
        </div>
        <div class="fblock">
          <span class="flabel">Location</span>
          <div class="seg"><button class="on">All</button><button>Active</button><button>Archived</button></div>
        </div>
        <div class="fblock"><span class="flabel">Quality</span><div class="chips">{chips(QUALITIES, qcounts)}</div></div>
        <div class="fblock"><span class="flabel">Type</span><div class="chips">{chips(TYPES, tcounts)}</div></div>
        <div class="fblock">
          <span class="flabel">Options</span>
          <div class="checks">
            <label><input type="checkbox"> Ethereal only</label>
            <label><input type="checkbox"> In the buffer only</label>
          </div>
        </div>
        <div class="pair">
          <label class="fblock"><span class="flabel">Min. sockets</span><select><option>—</option></select></label>
          <label class="fblock"><span class="flabel">Owner</span><select><option>All</option></select></label>
        </div>
        <div class="export">
          <button class="wide">Full export</button>
          <p>Export the whole inventory, whatever the search</p>
        </div>
      </div>
    </aside>

    <main class="results-win win">
      <h2 class="win-title">Items</h2>
      <div class="rbody{' has-card' if card else ''}{' has-set' if with_set else ''}">
        <div class="rbar">
          <div class="total"><b>{total}</b> item(s) <span class="rows">· {rows_total} rows</span></div>
          <div class="spacer"></div>
          <label class="field"><span>Sort by</span><select><option>Name</option></select></label>
        </div>
        <div class="strip">{strip}</div>
        <div class="rlist">
{chr(10).join(rows)}
        </div>
        {foot}
        {card}
      </div>
    </main>
  </div>
</div>
"""


def build(name, title, body):
    css = '\n'.join(open(os.path.join(HERE, f), encoding='utf-8').read() for f in LAYERS)
    css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
           .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
    # the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
    assert css.count('url(fonts/') == 3
    css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
    doc = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-106 mockup {title}</title>\n'
           f'<style>\n{css}\n</style></head>\n<body class="dir-b dir-d dir-d2 dir-e tab-items">\n{body}<script>\n{DRAG}</script>\n</body></html>\n')
    with open(os.path.join(HERE, '..', name), 'w', encoding='utf-8') as out:
        out.write(doc)
    print('built', name)


QUERY = 'aldur | harlequin | insight | bulwark | "amn rune"'
build('items.html', 'Items, a search and the card of a copy',
      page(QUERY, 12, 7, SEARCH_ROWS, CARD.format(top=CARD_TOP if (CARD_TOP := int(os.environ.get('CARD_TOP', '84'))) else 84),
           {'Unique': 4, 'Set': 4, 'Runeword': 3, 'Normal': 1}, {'Runes': 1, 'Helms': 6, 'Boots': 1, 'Weapons': 4}, ''))
FOOT = ("<div class='rfoot'><span><b>150</b> of <b>420</b> rows shown</span><span class='meter'><i style='width:36%'></i></span>"
        "<button class='small'>Show more (270 remaining)</button></div>")
build('items-all.html', 'Items, no search', page('', 495, 420, ALL_ROWS, '', None, None, FOOT))

# the same search with a set item chosen: three blocks, the description, the favourite lists, the pieces of the set
SET_ROWS = [row('lightplateboots', "Aldur's Advance", 'set', 'Battle Boots · Set', ('MuleItemV', 'Personal stash'),
                marks=STAR, star='on', kind='sel')] + [r.replace("irow child sel'", "irow child'") for r in SEARCH_ROWS[1:]]
CARD_SET = """
<div class="cardcol" style="top:84px">
<aside class="fcard" role="dialog" aria-label="Aldur's Advance">
  <button class="ghost cclose" title="Close">✕</button>
  <div class="cwhere">
    <div><span class="k">Owner:</span> <span class="owner">MuleItemV</span></div>
    <div><span class="k">Location:</span> Personal stash <span class="k">· Inventory size:</span> 2 × 2 cells</div>
  </div>
  <div class="tooltip">
    <div class="picture"><img src="img/lightplateboots.png" alt=""></div>
    <div class="tname n-set">Aldur's Advance</div>
    <div class="base n-base">Battle Boots</div>
    <div class="meta">Set · Boots · Exceptional · iLvl 87</div>
    <div class="line">Defense: 44</div>
    <div class="line">Durability: Indestructible</div>
    <div class="line">Required Strength: 95</div>
    <div class="line">Required Level: 45</div>
    <div class="props-t">
      <div>+40% Faster Run/Walk</div>
      <div>+180 Maximum Stamina</div>
      <div>10% Damage Taken Goes To Mana</div>
      <div>Heal Stamina Plus 32%</div>
      <div>+50 to Life</div>
      <div>Fire Resist +46%</div>
      <div>Indestructible</div>
    </div>
    <div class="set-t">Set bonuses</div>
    <div class="set">
      <div>+15 to Dexterity (2 items)</div>
      <div>+15 to Dexterity (3 items)</div>
      <div>+15 to Dexterity (4 items)</div>
    </div>
  </div>
</aside>
<section class="cblock favs">
  <h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span><span class="favchips"><span class="favchip">Magic find</span></span></h3>
</section>
<section class="cblock grow">
  <h3 class="cblock-h"><span class="cblock-t n-set">Aldur's Watchtower</span><span class="cblock-n">3 of 4 owned</span></h3>
  <ul class="members">
    <li class="member"><div class="m-head"><span class="m-icon"><img src="img/antlers.png" alt=""></span><span class="n-set m-name">Aldur's Stony Gaze</span><span class="m-base">Hunter's Guise</span></div><ul class="copies"><li class=""><span class="owner">TotoI</span><span class="cplace">Personal stash</span></li></ul></li>
    <li class="member missing"><div class="m-head"><span class="m-icon"><img src="img/fullplate.png" alt=""></span><span class="n-set m-name">Aldur's Deception</span><span class="m-base">Shadow Plate</span></div><div class="m-none">Not owned</div></li>
    <li class="member"><div class="m-head"><span class="m-icon"><img src="img/morningstar.png" alt=""></span><span class="n-set m-name">Aldur's Rhythm</span><span class="m-base">Jagged Star</span></div><ul class="copies"><li class=""><span class="owner">MuleItemVI</span><span class="cplace">Personal stash</span></li><li class=""><span class="owner">TotoI</span><span class="cplace">Inventory</span></li></ul></li>
    <li class="member current"><div class="m-head"><span class="m-icon"><img src="img/lightplateboots.png" alt=""></span><span class="n-set m-name">Aldur's Advance</span><span class="m-base">Battle Boots</span></div><ul class="copies"><li class="self"><span class="owner">MuleItemV</span><span class="cplace">Personal stash</span></li></ul></li>
  </ul>
</section>
</div>
"""
build('items-set.html', 'Items, a search and the card of a set item',
      page(QUERY, 12, 7, SET_ROWS, CARD_SET,
           {'Unique': 4, 'Set': 4, 'Runeword': 3, 'Normal': 1}, {'Runes': 1, 'Helms': 6, 'Boots': 1, 'Weapons': 4}, ''))

# the same search with a copy of a unique chosen: three blocks, the description, the favourite lists, the copies
HQ = dict(img='cap', name='Shako', tone='base', sub='Harlequin Crest · Unique', kind='child')
UNIQUE_ROWS = SEARCH_ROWS[:5] + [
    row('cap', 'Harlequin Crest', 'unique', 'Shako · Unique', kind='banner open', count=4, marks=STAR2,
        owners=link('Eikar') + ', ' + link('Shared stash SC') + ', ' + link('Valhara')),
    row(where=('Eikar', 'Equipped — Head'), marks=STAR, star='on', props=diff('Defense: 141'), **HQ),
    row(where=('Shared stash SC', 'Tab 1'), props=diff('Defense: 98'), **HQ),
    row(where=('Shared stash SC', 'Tab 5'), marks=STAR, star='on', props=diff('Defense: 112'),
        **dict(HQ, kind='child sel')),
    row(where=('Valhara', 'Equipped — Head'), props=diff('Defense: 127'), **HQ),
    row('voulge', 'Insight', 'runeword', 'Runeword', kind='banner', count=2,
        owners=link('Ilda') + ', ' + link('Shared stash SC')),
]
CARD_UNIQUE = """
<div class="cardcol" style="top:84px">
<aside class="fcard" role="dialog" aria-label="Harlequin Crest">
  <button class="ghost cclose" title="Close">✕</button>
  <div class="cwhere">
    <div><span class="k">Owner:</span> <span class="owner">Shared stash SC</span></div>
    <div><span class="k">Location:</span> Tab 5 <span class="k">· Inventory size:</span> 2 × 2 cells</div>
  </div>
  <div class="tooltip">
    <div class="picture"><img src="img/cap.png" alt=""></div>
    <div class="tname n-unique">Harlequin Crest</div>
    <div class="base n-base">Shako</div>
    <div class="meta">Unique · Helms · Elite · iLvl 69</div>
    <div class="line">Defense: 112</div>
    <div class="line">Durability: 11 of 12</div>
    <div class="line">Required Strength: 50</div>
    <div class="line">Required Level: 62</div>
    <div class="props-t">
      <div>+2 to All Skills</div>
      <div>+2 to all Attributes</div>
      <div>+148 to Life (Based on Character Level)</div>
      <div>+148 to Mana (Based on Character Level)</div>
      <div>Physical Damage Received Reduced by 10%</div>
      <div>50% Better Chance of Getting Magic Items</div>
    </div>
  </div>
</aside>
<section class="cblock favs">
  <h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span><span class="favchips"><span class="favchip">Magic find</span></span></h3>
</section>
<section class="cblock grow short">
  <h3 class="cblock-h"><span class="cblock-t"><span class="m-icon"><img src="img/cap.png" alt=""></span><span class="n-unique">Harlequin Crest</span></span><span class="cblock-n">4 copies</span></h3>
  <div class="cscroll">
  <ul class="copies">
    <li class=""><span class="owner">Eikar</span><span class="cplace">Equipped — Head</span></li>
    <li class=""><span class="owner">Shared stash SC</span><span class="cplace">Tab 1</span></li>
    <li class="self"><span class="owner">Shared stash SC</span><span class="cplace">Tab 5</span></li>
    <li class=""><span class="owner">Valhara</span><span class="cplace">Equipped — Head</span></li>
  </ul>
  </div>
</section>
</div>
"""
build('items-unique.html', 'Items, a search and the card of a copy of a unique',
      page(QUERY, 12, 7, UNIQUE_ROWS, CARD_UNIQUE,
           {'Unique': 4, 'Set': 4, 'Runeword': 3, 'Normal': 1}, {'Runes': 1, 'Helms': 6, 'Boots': 1, 'Weapons': 4}, ''))

# the same page with the menu of the star open on the chosen copy: one line per favourite list, ticked when the
# item is in it, then the creation of a list
MENU = """<div class="starmenu" role="menu" aria-label="Favourite lists">
  <div class="starmenu-t"><span class="st">★</span> Favourite lists</div>
  <label class="sm-row on"><input type="checkbox" checked> <span>Magic find</span><span class="sm-n">4 items</span></label>
  <label class="sm-row"><input type="checkbox"> <span>For Ilda</span><span class="sm-n">3 items</span></label>
  <label class="sm-row"><input type="checkbox"> <span>Trade and runes</span><span class="sm-n">12 items</span></label>
  <div class="sm-new"><input type="text" placeholder="Name of the new list"><button class="small" disabled>Create</button></div>
</div>"""
sel = next(i for i, r in enumerate(UNIQUE_ROWS) if "irow child sel" in r)
STAR_ROWS = list(UNIQUE_ROWS)
assert STAR_ROWS[sel].endswith('</div></div>')
STAR_ROWS[sel] = STAR_ROWS[sel][:-len('</div>')].replace("irow child sel", "irow child sel menu-open") + MENU + '</div>'
build('items-star.html', 'Items, the menu of the star open on a copy',
      page(QUERY, 12, 7, STAR_ROWS, CARD_UNIQUE,
           {'Unique': 4, 'Set': 4, 'Runeword': 3, 'Normal': 1}, {'Runes': 1, 'Helms': 6, 'Boots': 1, 'Weapons': 4}, ''))

# the same card with the item in ten favourite lists: the band gives their number, the chips wrap under it
LISTS = ['Magic find', 'For Ilda', 'Trade and runes', 'Hardcore', 'Uber Tristram', 'Sorceress', 'To socket',
         'Keep', 'Cow runs', 'Gifts']
ONE = '<h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span><span class="favchips"><span class="favchip">Magic find</span></span></h3>'
MANY = ('<h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span>'
        f'<span class="cblock-n">{len(LISTS)} lists</span></h3><div class="favchips">'
        + ''.join(f'<span class="favchip">{e(n)}</span>' for n in LISTS) + '</div>')
assert ONE in CARD_UNIQUE
build('items-lists.html', 'Items, the card of an item that is in ten favourite lists',
      page(QUERY, 12, 7, UNIQUE_ROWS, CARD_UNIQUE.replace('cblock favs', 'cblock favs many').replace(ONE, MANY),
           {'Unique': 4, 'Set': 4, 'Runeword': 3, 'Normal': 1}, {'Runes': 1, 'Helms': 6, 'Boots': 1, 'Weapons': 4}, ''))
