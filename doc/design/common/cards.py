"""The floating card of an item, written once for the build scripts of the mockups.

column() returns the column of three blocks styled by components.css:
1. the card: the owner and the place, then the description;
2. the favourite lists of the item;
3. the copies of the item, the copy shown in gold. A caller that gives no copies gets no third block.
"""
import html
import os

e = html.escape

# the script that lets the pointer move a floating card; a build script puts it at the end of its pages
DRAG = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'drag.js'), encoding='utf-8').read()


def column(name, quality, pic, base, meta, owner, place, size, lines, props, after='', lists=(), copies=(),
           cls='float', style=''):
    """lines: (text, unmet) pairs; props: texts; lists: names of the favourite lists; copies: (owner, place, shown)."""
    lines_html = ''.join(f'<div class="line{" unmet" if unmet else ""}">{e(text)}</div>' for text, unmet in lines)
    props_html = ''.join(f'<div>{e(p)}</div>' for p in props)
    if not lists:
        favs = '<span class="favnone">In no list</span>'
    else:
        favs = '<span class="favchips">' + ''.join(f'<span class="favchip">{e(n)}</span>' for n in lists) + '</span>'
    rows = ''.join(f'<li class="{"self" if shown else ""}"><span class="owner">{e(o)}</span><span class="cplace">{e(p)}</span></li>'
                   for o, p, shown in copies)
    count = f'{len(copies)} copies' if len(copies) != 1 else '1 copy'
    # the Transfer tab and its Favourites sub-tab give no copies: the card has two blocks there
    copies_block = '' if not copies else f'''<section class="cblock grow short">
  <h3 class="cblock-h"><span class="cblock-t"><span class="m-icon"><img src="{pic}" alt=""></span><span class="q-{quality}">{e(name)}</span></span><span class="cblock-n">{count}</span></h3>
  <div class="cscroll">
  <ul class="copies">{rows}</ul>
  </div>
</section>'''
    return f'''<div class="cardcol {cls}"{f' style="{style}"' if style else ''}>
<aside class="fcard" role="dialog" aria-label="{e(name)}">
  <button class="ghost cclose" title="Close">✕</button>
  <div class="cwhere">
    <div><span class="k">Owner:</span> <span class="owner">{e(owner)}</span></div>
    <div><span class="k">Location:</span> {e(place)} <span class="k">· Inventory size:</span> {e(size)} cells</div>
  </div>
  <div class="tooltip">
    <div class="picture"><img src="{pic}" alt=""></div>
    <div class="tname q-{quality}">{e(name)}</div>
    <div class="base q-{quality}">{e(base)}</div>
    <div class="meta">{e(meta)}</div>
    {lines_html}
    <div class="props-t">{props_html}</div>
    {after}
  </div>
</aside>
<section class="cblock favs">
  <h3 class="cblock-h"><span class="cblock-t"><span class="st">★</span> Favourite lists</span>{favs}</h3>
</section>
{copies_block}
</div>'''
