import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import svgs
os.chdir(os.path.dirname(os.path.abspath(__file__)))
body = open('body.html').read()
layers = {'c': ['base.css'], 'b': ['base.css', 'b.css'], 'a': ['base.css', 'b.css', 'a.css'],
          'd': ['base.css', 'b.css', 'd.css'], 'd2': ['base.css', 'b.css', 'd.css', 'd2.css'],
          'e': ['base.css', 'b.css', 'd.css', 'd2.css', 'e.css', 'screen.css'],
          'e-nocard': ['base.css', 'b.css', 'd.css', 'd2.css', 'e.css', 'screen.css']}
bodies = {'e': 'body-e.html', 'e-nocard': 'body-e-nocard.html'}
classes = {'d': 'dir-b dir-d', 'd2': 'dir-b dir-d dir-d2', 'e': 'dir-b dir-d dir-d2 dir-e', 'e-nocard': 'dir-b dir-d dir-d2 dir-e'}
only = sys.argv[1:]
titles = {'a': 'A, Carved', 'b': 'B, Gold line', 'c': 'C, Quiet', 'd': 'D, header of A, windows of B', 'd2': 'D2, D with a slab main button', 'e': 'E, D2 with the layout decisions', 'e-nocard': 'E, no item chosen'}
for k, files in layers.items():
    if only and k not in only:
        continue
    if not all(os.path.exists(f) for f in files):
        continue
    body = open(bodies.get(k, 'body.html')).read()
    css = '\n'.join(open(f).read() for f in files)
    css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
           .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
    html = f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-34 mockup {titles[k]}</title>\n<style>\n{css}\n</style></head>\n<body class="{classes.get(k, 'dir-' + k)}">\n<!-- BODY -->\n{body}<!-- /BODY -->\n</body></html>\n'
    open(f'../{k}.html', 'w').write(html)
    print('built', k)
