"""Own ornaments, written as SVG data URIs for the CSS layers (no game asset)."""
import urllib.parse


def uri(svg):
    return 'url("data:image/svg+xml,' + urllib.parse.quote(svg, safe=" =:/'#(),.-") .replace('#', '%23') + '")'


def rotated(inner, size, rot, box=None):
    box = box or size
    c = box / 2
    return uri(f"<svg xmlns='http://www.w3.org/2000/svg' width='{size}' height='{size}' viewBox='0 0 {box} {box}'>"
               f"<g transform='rotate({rot} {c} {c})'>{inner}</g></svg>")


# B: gold double hairline corner with a small curl and a lozenge
FLOURISH = ("<path d='M0.5 22V0.5H22' stroke='#c9a45c' fill='none'/>"
            "<path d='M3.5 16V3.5H16' stroke='#8a6d3b' fill='none'/>"
            "<path d='M6.5 14c0-4.5 3-7.5 7.5-7.5' stroke='#c9a45c' fill='none'/>"
            "<path d='M2 2h3.5v3.5H2z' fill='#e3c98a'/>"
            "<circle cx='14.5' cy='6.5' r='1.3' fill='#c9a45c'/><circle cx='6.5' cy='14.5' r='1.3' fill='#c9a45c'/>")

# A: carved corner boss: a dark iron block with a bevel, a gold ring and a sapphire-free stone cabochon
BOSS = ("<defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'>"
        "<stop offset='0' stop-color='#5a534b'/><stop offset='.5' stop-color='#2c2824'/><stop offset='1' stop-color='#141210'/>"
        "</linearGradient><radialGradient id='s' cx='.4' cy='.35' r='.7'>"
        "<stop offset='0' stop-color='#6b645b'/><stop offset='.6' stop-color='#2a2622'/><stop offset='1' stop-color='#0d0c0b'/>"
        "</radialGradient></defs>"
        "<path d='M0 0h30l-4 4H4v22l-4 4z' fill='#6a625a'/>"
        "<path d='M1 1h26v6H7v20H1z' fill='url(#g)' stroke='#0a0908'/>"
        "<path d='M7 7h20l-3 3H10v14l-3 3z' fill='#0a0908' opacity='.7'/>"
        "<circle cx='9' cy='9' r='7.5' fill='url(#s)' stroke='#0a0908' stroke-width='1.5'/>"
        "<circle cx='9' cy='9' r='5' fill='none' stroke='#c9a45c' stroke-width='1'/>"
        "<path d='M9 5.5l3.5 3.5L9 12.5 5.5 9z' fill='#c9a45c' opacity='.85'/>")

# A: stone grain, feTurbulence, kept very low in contrast
NOISE = uri("<svg xmlns='http://www.w3.org/2000/svg' width='240' height='240'>"
            "<filter id='n'><feTurbulence type='fractalNoise' baseFrequency='.55' numOctaves='3' seed='7'/>"
            "<feColorMatrix values='0 0 0 0 .5  0 0 0 0 .47  0 0 0 0 .43  0 0 0 .3 0'/></filter>"
            "<rect width='100%' height='100%' filter='url(#n)'/></svg>")
CRACKS = uri("<svg xmlns='http://www.w3.org/2000/svg' width='520' height='520'>"
             "<filter id='m'><feTurbulence type='turbulence' baseFrequency='.012 .02' numOctaves='4' seed='3'/>"
             "<feColorMatrix values='0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 -2.2 1.1'/></filter>"
             "<rect width='100%' height='100%' filter='url(#m)' opacity='.35'/></svg>")


def corners(inner, size, box=None):
    return ', '.join(rotated(inner, size, r, box) for r in (0, 90, 270, 180))


if __name__ == '__main__':
    print(corners(FLOURISH, 24)[:200])
