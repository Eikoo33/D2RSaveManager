import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402
os.chdir(os.path.dirname(os.path.abspath(__file__)))
body = open('body.html').read()
DRAG = open('../../common/drag.js').read()  # floating cards can be moved
layers = {'c': ['../../common/base.css'], 'b': ['../../common/base.css', '../../common/b.css'], 'a': ['../../common/base.css', '../../common/b.css', 'a.css'],
          'd': ['../../common/base.css', '../../common/b.css', '../../common/d.css'], 'd2': ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css'],
          'e': ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', '../../common/screen.css'],
          'e-locked': ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', '../../common/screen.css'],
          'e-nocard': ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', '../../common/screen.css']}
bodies = {'e': 'body-e.html', 'e-nocard': 'body-e-nocard.html', 'e-locked': 'body-e-nocard.html'}
classes = {'d': 'dir-b dir-d', 'd2': 'dir-b dir-d dir-d2', 'e': 'dir-b dir-d dir-d2 dir-e', 'e-nocard': 'dir-b dir-d dir-d2 dir-e', 'e-locked': 'dir-b dir-d dir-d2 dir-e'}
only = sys.argv[1:]
titles = {'a': 'A, Carved', 'b': 'B, Gold line', 'c': 'C, Quiet', 'd': 'D, header of A, windows of B', 'd2': 'D2, D with a slab main button', 'e': 'E, D2 with the layout decisions', 'e-nocard': 'E, no item chosen', 'e-locked': 'E, game mode locked'}
for k, files in layers.items():
    if only and k not in only:
        continue
    if not all(os.path.exists(f) for f in files):
        continue
    body = open(bodies.get(k, 'body.html')).read()
    if k == 'e-locked':
        # the game mode is locked in the settings: the two selectors and "Switch" leave the header, the mode stays written
        a, b = body.index('<div class="mode-pick">'), body.index('<div class="stats">')
        body = body[:a] + body[b:]
        body = body.replace('<div class="mode">', '<div class="mode locked" title="The game mode is locked. Unlock it in the settings.">', 1)
        body = body.replace('<div class="mode-shown">', '<div class="mode-shown"><svg class="padlock" viewBox="0 0 16 16" aria-hidden="true"><rect x="3" y="7" width="10" height="7" rx="1"/><path d="M5 7V5a3 3 0 0 1 6 0v2"/></svg>', 1)
    css = '\n'.join(open(f).read() for f in files)
    css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
           .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
    html = f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-34 mockup {titles[k]}</title>\n<style>\n{css}\n</style></head>\n<body class="{classes.get(k, 'dir-' + k)}">\n<!-- BODY -->\n{body}<!-- /BODY -->\n<script>\n{DRAG}</script>\n</body></html>\n'
    open(f'../{k}.html', 'w').write(html)
    print('built', k)
