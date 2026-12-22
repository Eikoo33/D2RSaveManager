"""Builds the TASK-125 pages (About window, new version notice) from the layers of mockup E and about.css."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'common'))  # the shared layers
import svgs  # noqa: E402

os.chdir(os.path.dirname(os.path.abspath(__file__)))
files = ['../../common/base.css', '../../common/b.css', '../../common/d.css', '../../common/d2.css', '../../common/e.css', '../../common/components.css', 'about.css', '../../common/screen.css']
css = '\n'.join(open(f, encoding='utf-8').read() for f in files)
css = (css.replace('{{FLOURISH}}', svgs.corners(svgs.FLOURISH, 24)).replace('{{BOSS}}', svgs.corners(svgs.BOSS, 46, 30))
       .replace('{{NOISE}}', svgs.NOISE).replace('{{CRACKS}}', svgs.CRACKS))
# the fonts are shared with the mockup of the Characters tab: the pages load them from its folder
assert css.count('url(fonts/') == 3
css = css.replace('url(fonts/', 'url(../characters-tab-mockup/fonts/')

EXT = '<svg class="ext" viewBox="0 0 16 16" aria-hidden="true"><path d="M9 2h5v5M14 2L7 9M12 10v4H2V4h4"/></svg>'
CHECK = '<svg class="ab-mark" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M7.5 12.5l3 3 6-7"/></svg>'
ARROW = '<svg class="ab-mark" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 7v9M8 12.5l4 4 4-4"/></svg>'
QUERY = '<svg class="ab-mark" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M8 12h8"/></svg>'

app = open('body-e-nocard.html', encoding='utf-8').read()
# the header as the application writes it (en.ts): rescan, userGuide, settings, about
app = (app.replace('title="Rescan"', 'title="Reload saves"').replace('title="User guide"', 'title="User guide (PDF)"'))
assert 'title="Reload saves"' in app and 'title="User guide (PDF)"' in app

BANNER = f'''  <div class="up-banner">
    <span><strong>Version 1.7 is available.</strong> <span class="up-now">You have version 1.6.</span></span>
    <button>Download {EXT}</button>
    <button class="up-quiet up-push">Ignore this version</button>
  </div>
'''

STATES = {
    'uptodate': ('1.7', f'<div class="ab-state ok">{CHECK}<span class="ab-text">This is the latest version.</span></div>'),
    'update': ('1.6', f'<div class="ab-state new">{ARROW}<span class="ab-text">Version 1.7 is available.'
                      f'<span class="ab-sub"><a href="#">Releases</a>: what each version changes</span></span>'
                      f'<button class="primary">Download</button></div>'),
    'unchecked': ('1.6', f'<div class="ab-state unknown">{QUERY}<span class="ab-text">The latest version could not be checked.'
                         f'<span class="ab-sub">See <a href="#">Releases</a> for the versions published.</span></span></div>'),
}


def dialog(state):
    version, block = STATES[state]
    return f'''<div class="pop-veil">
  <div class="ab-win pop win" role="dialog" aria-modal="true">
    <h2 class="win-title">About</h2>
    <div class="win-body">
      <div class="ab-head">
        <img src="img/favicon.svg" alt="">
        <div class="ab-name">D2R Save Manager</div>
        <div class="ab-version">Version {version}</div>
      </div>
      {block}
      <h3 class="ab-group">Help</h3>
      <ul class="ab-links">
        <li><a href="#">User guide (PDF)</a><span class="ab-where">downloads the guide, in English</span></li>
        <li><a href="#">Report a problem or ask a question {EXT}</a><span class="ab-where">GitHub issues</span></li>
      </ul>
      <h3 class="ab-group">Sources and licenses</h3>
      <ul class="ab-links">
        <li><a href="#">License: Apache-2.0 {EXT}</a><span class="ab-where">the full text</span></li>
        <li><a href="#">Third-party components and their licenses {EXT}</a><span class="ab-where">game data and images</span></li>
        <li><a href="#">GitHub repository {EXT}</a><span class="ab-where">the source code</span></li>
        <li><a href="#">Releases {EXT}</a><span class="ab-where">every version and its installer</span></li>
      </ul>
    </div>
    <div class="ab-foot"><button>Close</button></div>
  </div>
</div>
'''


def page(name, title, body, cls=''):
    html = ('<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>TASK-125 mockup, ' + title + '</title>\n'
            f'<style>\n{css}\n</style></head>\n<body class="dir-b dir-d dir-d2 dir-e {cls}">\n{body}</body></html>\n')
    open(f'../{name}.html', 'w', encoding='utf-8').write(html)
    print('built', name)


def with_banner(body, dot=True):
    assert '</header>' in body
    body = body.replace('<div class="app">', '<div class="app has-banner">', 1).replace('</header>\n', '</header>\n' + BANNER, 1)
    return body


def with_dot(body):
    old = '<button class="ghost" title="About">'
    assert old in body
    return body.replace(old, '<button class="ghost has-news" title="About">', 1)


page('about-uptodate', 'About, up to date', app + dialog('uptodate'))
page('about-update', 'About, a new version', with_dot(with_banner(app)) + dialog('update'))
page('about-unchecked', 'About, not checked', app + dialog('unchecked'))
page('banner', 'the new version notice', with_dot(with_banner(app)))
page('banner-ignored', 'the notice ignored', with_dot(app))

MODE = '''<div class="mode">
      <div class="mode-shown"><span>Reign of the Warlock</span><span>Softcore</span></div>
      <div class="mode-pick">
        <select><option>Reign of the Warlock</option></select>
        <select><option>Softcore</option></select>
        <button class="small" disabled>Switch</button>
      </div>
      <div class="stats"><span>9 active</span><span>0 archived</span><span>459 items</span></div>
    </div>'''
header = f'''<p class="hd-cap"><b>Today</b> (crop of the user guide screenshot new-version.png): four signs, no word. "?" downloads a PDF, "&#9432;" opens About.</p>
<div class="hd-today"></div>
<p class="hd-cap"><b>The same four buttons in the graphic base</b> (mockup E), with the dot of a new version on &#9432;</p>
<header class="top">{MODE}
  <div class="icons">
    <button class="ghost">&#10227;</button><button class="ghost">?</button><button class="ghost">&#9881;</button><button class="ghost has-news">&#9432;</button>
  </div>
</header>
<p class="hd-cap"><b>Proposal A</b>: the guide and About behind one "Help" button (menu drawn open); the dot says a new version exists</p>
<header class="top">{MODE}
  <div class="icons">
    <button class="ghost">&#10227;</button><button class="ghost">&#9881;</button><button class="hd-help open has-news">? Help</button>
  </div>
  <div class="hd-menu">
    <div><span>User guide (PDF)</span><small>download</small></div>
    <div><span>About</span><small>Version 1.6</small></div>
    <div class="hd-new"><span>Version 1.7 is available.</span></div>
  </div>
</header>
<div class="hd-space"></div>
<p class="hd-cap"><b>Proposal B</b>: the four buttons stay, each with its word</p>
<header class="top">{MODE}
  <div class="hd-labelled">
    <button><span class="g">&#10227;</span><span class="w">Scan</span></button>
    <button><span class="g">?</span><span class="w">Guide</span></button>
    <button><span class="g">&#9881;</span><span class="w">Settings</span></button>
    <button class="has-news"><span class="g">&#9432;</span><span class="w">About</span></button>
  </div>
</header>
'''
page('header-detail', 'the header buttons', header, 'hd-page')

page('about-detail', 'About, close-up', dialog('update'))
