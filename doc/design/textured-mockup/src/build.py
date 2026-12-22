"""Builds the pages of the textured mockup (study of TASK-150). Standard library only.

Usage: python3 build.py            the four pages
       python3 build.py --probe    also zz-probe-<variant>.html, the pages that contrast.py measures
"""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

os.chdir(os.path.dirname(os.path.abspath(__file__)))
COMMON = '../../common/'
CHARACTERS = '../../characters-tab-mockup/'

LAYERS = ['base.css', 'b.css', 'd.css', 'd2.css', 'e.css', 'components.css']


def read(path):
    return open(path, encoding='utf-8').read()


def css(textured):
    text = '\n'.join(read(COMMON + f) for f in LAYERS)
    if textured:
        text += '\n' + read('textured.css')
    screen = read(COMMON + 'screen.css')
    # the page zoom stops at 1.45, as in the application and in the built pages of the other mockups
    kept = [line for line in screen.splitlines() if '--z: 1.7' not in line and '--z: 2;' not in line]
    text += '\n' + '\n'.join(kept) + '\n'
    text = (text.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
            .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
    # the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
    assert text.count('url(fonts/') == 3
    return text.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')


def body(textured):
    # the screen is the one of the page e.html of the mockup of the Characters tab
    text = read(CHARACTERS + 'src/body-e.html')
    assert text.count('src="img/') > 20
    # the pictures of the items and of the classes stay in the folder of that mockup; img/ of this one holds the textures
    text = text.replace('src="img/', 'src="../characters-tab-mockup/img/')
    if textured:
        # one button is drawn pressed, so that a screenshot shows this state
        one = '<button class="small">☑ Select all</button>'
        assert text.count(one) == 1
        text = text.replace(one, '<button class="small pressed">☑ Select all</button>')
    return text


# the probe page: every text is recorded with its colour and its place, then hidden, so that a screenshot shows
# only what is behind the texts
PROBE = '''<script>
addEventListener('load', () => {
  const out = [];
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const node = walk.currentNode, el = node.parentElement;
    if (!node.nodeValue.trim() || el.closest('script, style, option, #probe')) continue;
    const range = document.createRange(); range.selectNodeContents(node);
    const r = range.getBoundingClientRect();
    if (r.width < 2 || r.height < 2) continue;
    const style = getComputedStyle(el);
    const surface = el.closest('.win-title, .cblock-h, .cwhere, button, .tooltip, .cblock, .top, .sidebar, .list, .sheet');
    out.push({ text: node.nodeValue.trim().slice(0, 24), color: style.color, size: parseFloat(style.fontSize), weight: style.fontWeight,
      disabled: !!el.closest(':disabled'), x: r.left, y: r.top, w: r.width, h: r.height,
      surface: surface ? surface.tagName.toLowerCase() + '.' + [...surface.classList].join('.') + (surface.getAttribute('role') === 'tab' ? '[tab]' : '') +
        (surface.closest('.top') && surface.tagName === 'BUTTON' ? '@top' : '') + (surface.closest('.sidebar') ? '@sidebar' : surface.closest('.list') ? '@list' : '') : '?' });
  }
  const hide = document.createElement('style');
  hide.textContent = '* { color: transparent !important; text-shadow: none !important; -webkit-text-fill-color: transparent !important; } ::placeholder { color: transparent !important; }';
  document.head.append(hide);
  const pre = document.createElement('pre'); pre.id = 'probe'; pre.hidden = true; pre.textContent = JSON.stringify(out);
  document.body.append(pre);
});
</script>
'''

DRAG = read(COMMON + 'drag.js')  # floating cards can be moved
BASE = 'dir-b dir-d dir-d2 dir-e'
PAGES = {
    'current': ('the current look, without texture', BASE, False),
    'textured-a': ('variant A, restrained', BASE + ' tex tex-a', True),
    'textured-b': ('variant B, stronger', BASE + ' tex tex-b', True),
}


def page(title, classes, textured, probe=''):
    return (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-150 textured mockup: {title}</title>\n'
            f'<style>\n{css(textured)}\n</style></head>\n<body class="{classes}">\n<!-- BODY -->\n{body(textured)}<!-- /BODY -->\n'
            f'<script>\n{DRAG}</script>\n{probe}</body></html>\n')


for name, (title, classes, textured) in PAGES.items():
    open(f'../{name}.html', 'w', encoding='utf-8').write(page(title, classes, textured))
    print('built', name)
    if '--probe' in sys.argv:
        open(f'../zz-probe-{name}.html', 'w', encoding='utf-8').write(page(title, classes, textured, PROBE))

# the three looks side by side: three frames of 1440 x 900, so that each page keeps the zoom factor 1
panes = ''.join(f'<figure><figcaption>{label}</figcaption><iframe src="{name}.html" width="1440" height="900" title="{label}"></iframe></figure>'
                for name, label in [('current', 'Current look'), ('textured-a', 'Variant A, restrained'), ('textured-b', 'Variant B, stronger')])
open('../compare.html', 'w', encoding='utf-8').write(
    '<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-150 textured mockup: the three looks</title>\n<style>\n'
    'html { background: #000; }\nbody { margin: 0; display: flex; width: 4320px; }\nfigure { margin: 0; width: 1440px; }\n'
    "figcaption { height: 40px; line-height: 40px; text-align: center; font: 600 16px/40px 'Segoe UI', system-ui, sans-serif; color: #e9dcc0; background: #1d1a17; border-bottom: 1px solid #6e5630; box-sizing: border-box; }\n"
    'iframe { display: block; border: 0; }\nfigure + figure iframe, figure + figure figcaption { border-left: 1px solid #6e5630; box-sizing: border-box; }\n'
    f'</style></head>\n<body>{panes}</body></html>\n')
print('built compare')
