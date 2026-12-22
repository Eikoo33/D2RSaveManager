"""Builds the static mockup of the overlay shown above the game (Backlog task TASK-148).

Pages written next to this folder: overlay-rest.html, overlay-search.html, overlay-results.html, overlay-card.html
(one per state) and overlay-all.html (the four states side by side). Nothing is read from the repository at build
time, and nothing comes from the game: the background is a drawn placeholder.
"""
import html
import os
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '..', 'common'))  # the shared layers
import cards  # noqa: E402
import svgs  # noqa: E402

# screen.css is left out: it would enlarge the fake game screen too
LAYERS = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css',
          '../../common/e.css', '../../common/components.css', 'overlay.css']
DOWN = "<svg viewBox='0 0 24 24' aria-hidden='true'><path d='M6 9l6 6 6-6'/></svg>"
UP = "<svg viewBox='0 0 24 24' aria-hidden='true'><path d='M6 15l6-6 6 6'/></svg>"
GLASS = "<svg class='glass' viewBox='0 0 24 24' aria-hidden='true'><circle cx='10.5' cy='10.5' r='6.5'/><path d='M15.5 15.5 21 21'/></svg>"

e = html.escape

# the fake game screen: blurred shapes and a discreet label
GAME = ('<div class="game" aria-hidden="true">'
        + ''.join(f'<i class="g{n}"></i>' for n in range(1, 6))
        + ''.join(f'<i class="s s{n}"></i>' for n in range(1, 6))
        + '<div class="game-label">Game (placeholder)</div></div>\n')

# state 1: the band at rest
REST = f'<div class="ov-band rest"><button class="ghost" title="Open the search">{DOWN}</button></div>\n'


def row(name, tone, sub, owner, place='', count=0, on=False):
    """One row of the list: an item, or a group of copies when count is given."""
    where = f'<span class="ov-owner">{e(owner)}</span>' + (f'<span class="ov-place">{e(place)}</span>' if place else '')
    n = f'<span class="ov-n" title="{count} copies">×{count}</span>' if count else '<span></span>'
    return (f'<li class="ov-row{" on" if on else ""}"><span class="ov-thumb"><img src="img/cap.png" alt=""></span>'
            f'<span class="ov-what"><span class="ov-name n-{tone}">{e(name)}</span><span class="ov-sub">{e(sub)}</span></span>'
            f'<span class="ov-where">{where}</span>{n}</li>')


def rows(shown=False):
    return [
        row('Harlequin Crest', 'unique', 'Shako · Unique', 'Eikar, Shared stash SC, Valhara', count=4, on=shown),
        row('Lore', 'runeword', 'Shako · Runeword', 'Ilda', 'Equipped — Head'),
        row('Doom Casque', 'rare', 'Shako · Rare', 'MuleItemV', 'Stash'),
        row("Mechanic's Shako of the Whale", 'magic', 'Shako · Magic', 'MuleItemVI', 'Inventory'),
        row('Superior Shako', 'normal', 'Shako · Normal · Socketed (2)', 'Shared stash SC', 'Tab 2'),
        row('Shako', 'normal', 'Normal · Ethereal', 'MuleItemIII', 'Stash'),
        row('Shako', 'normal', 'Normal', 'Shared stash SC', 'Tab 2'),
    ]


def band(typed='', listed=None):
    """States 2 to 4: the open band, its field, and the list when there is one."""
    text = f'<span class="typed">{e(typed)}</span><span class="caret"></span>' if typed else \
        '<span class="caret"></span><span class="invite">Search your items…</span>'
    listing = '' if listed is None else f'''<ul class="ov-list" role="listbox" aria-label="Items found">
{chr(10).join(listed)}
</ul>
<div class="ov-foot"><span class="more">5 more…</span><span>Saves read at 21:14</span></div>
'''
    return f'''<div class="ov-band open" role="search">
<div class="ov-head">
  <div class="ov-input focus">{GLASS}{text}</div>
  <button class="ghost" title="Fold the band">{UP}</button>
</div>
{listing}</div>
'''


# state 4: the card of the first copy, with the list of the copies and no favourite lists
CARD = '''<div class="cardcol float">
<aside class="fcard" role="dialog" aria-label="Harlequin Crest">
  <button class="ghost cclose" title="Close">✕</button>
  <div class="cwhere">
    <div><span class="k">Owner:</span> <span class="owner">Eikar</span></div>
    <div><span class="k">Location:</span> Equipped — Head <span class="k">· Size:</span> 2 × 2</div>
  </div>
  <div class="tooltip">
    <div class="picture"><img src="img/cap.png" alt=""></div>
    <div class="tname n-unique">Harlequin Crest</div>
    <div class="base n-base">Shako</div>
    <div class="meta">Unique · Helms · Elite · iLvl 73</div>
    <div class="line">Defense: 141</div>
    <div class="line">Durability: 8 of 12</div>
    <div class="line">Required Strength: 50</div>
    <div class="line">Required Level: 62</div>
    <div class="props-t">
      <div>+2 to All Skills</div>
      <div>+2 to all Attributes</div>
      <div>+142 to Life (Based on Character Level)</div>
      <div>+142 to Mana (Based on Character Level)</div>
      <div>Physical Damage Received Reduced by 10%</div>
      <div>50% Better Chance of Getting Magic Items</div>
    </div>
  </div>
</aside>
<section class="cblock">
  <h3 class="cblock-h"><span class="cblock-t"><span class="m-icon"><img src="img/cap.png" alt=""></span><span class="n-unique">Harlequin Crest</span></span><span class="cblock-n">4 copies</span></h3>
  <ul class="copies">
    <li class="self"><span class="owner">Eikar</span><span class="cplace">Equipped — Head</span></li>
    <li><span class="owner">Shared stash SC</span><span class="cplace">Tab 1</span></li>
    <li><span class="owner">Shared stash SC</span><span class="cplace">Tab 5</span></li>
    <li><span class="owner">Valhara</span><span class="cplace">Equipped — Head</span></li>
  </ul>
</section>
</div>
'''

# the four states: page, caption of the overview, body
STATES = [
    ('overlay-rest.html', 'At rest', GAME + REST),
    ('overlay-search.html', 'After a click on the arrow', GAME + band()),
    ('overlay-results.html', 'While typing', GAME + band('shako', rows())),
    ('overlay-card.html', 'After a click on a row', GAME + band('shako', rows(shown=True)) + CARD),
]


def build(name, title, body, cls=''):
    css = '\n'.join(open(os.path.join(HERE, f), encoding='utf-8').read() for f in LAYERS)
    css = css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24))
    # the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
    assert css.count('url(fonts/') == 3
    css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')
    doc = (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-148 mockup overlay, {title}</title>\n'
           f'<style>\n{css}\n</style></head>\n<body class="dir-b dir-d dir-d2 dir-e overlay{cls}">\n{body}</body></html>\n')
    with open(os.path.join(HERE, '..', name), 'w', encoding='utf-8', newline='\n') as out:
        out.write(doc)
    print('built', name)


for page, caption, content in STATES:
    # the script that moves a floating card goes with the card
    build(page, caption.lower(), content + (f'<script>\n{cards.DRAG}</script>\n' if 'cardcol' in content else ''))

build('overlay-all.html', 'the four states',
      ''.join(f'<div class="cell"><iframe src="{page}" title="{e(caption)}" scrolling="no"></iframe>'
              f'<div class="cap"><b>{n}</b>{e(caption)}</div></div>\n'
              for n, (page, caption, _) in enumerate(STATES, 1)), ' all')
