"""Geometria okretu w metrach: x od dziobu (0) do rufy, y w dol od osi kadluba. Wspolna dla schematu i widoku z czastek."""
import math
import numpy as np

L = 104.0          # dlugosc z oplywem sruby
R = 6.8            # promien kadluba lekkiego
RS = 5.6           # promien kadluba sztywnego
DZIOB, RUFA = 15.0, 74.0      # miedzy nimi kadlub jest walcem
KON = 101.0        # koniec kadluba, dalej piasta
GARB = 3.0

GRODZIE = [21.0, 38.0, 64.4, 75.0, 88.0]
PRZEDZIALY = [("Torpedowy", 8.0, 21.0), ("Centrala i załoga", 21.0, 38.0), ("Rakietowy", 38.0, 64.4),
              ("Reaktor", 64.4, 75.0), ("Maszynownia", 75.0, 88.0), ("Ster", 88.0, 93.5)]
RURY = [40.3 + 3.12 * i for i in range(8)]   # osie wyrzutni
RURA_R, RAK_R, RAK_L = 1.28, 0.98, 11.4
RURA_DOL = 4.9


def os_(x):
    """Os rufy lekko uniesiona."""
    t = np.clip((np.asarray(x, float) - RUFA) / (KON - RUFA), 0, 1)
    return -0.7 * t * t


def promien(x):
    x = np.asarray(x, float)
    u = np.clip((DZIOB - x) / DZIOB, 0, 1)
    dz = R * np.power(np.clip(1 - u ** 2.25, 0, 1), 0.52)
    t = np.clip((x - RUFA) / (KON - RUFA), 0, 1)
    ru = R - (R - 0.95) * (1.45 * t ** 1.9 - 0.45 * t ** 3.4)
    return np.where(x < DZIOB, dz, ru) * ((x >= 0) & (x <= KON))


def garb(x):
    """Wysokosc garbu nad wyrzutniami."""
    x = np.asarray(x, float)
    s = lambda a, b: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
    return GARB * s(30.0, 38.2) * (1 - s(64.5, 82.0))


def gora(x):
    return os_(x) - promien(x) - garb(x)


def dol(x):
    return os_(x) + promien(x)


def sztywny(x):
    """Promien kadluba sztywnego, z denkami."""
    x = np.asarray(x, float)
    r = np.minimum(RS, promien(x) - 1.0)
    a, b = 8.0, 93.5
    e1 = np.clip((x - a) / 3.4, 0, 1)
    rb = float(min(RS, promien(b - 2.6) - 1.0))
    e2 = np.clip((b - x) / 2.6, 0, 1)
    r = np.where(x < a + 3.4, RS * np.sqrt(np.clip(1 - (1 - e1) ** 2, 0, 1)), r)
    r = np.where(x > b - 2.6, np.minimum(r, rb * np.sqrt(np.clip(1 - (1 - e2) ** 2, 0, 1))), r)
    return np.where((x > a) & (x < b), np.maximum(r, 0), 0)


def obrys(n=500):
    xs = np.concatenate([DZIOB * (1 - np.cos(np.linspace(0, math.pi / 2, 90))), np.linspace(DZIOB, KON, n)[1:]])
    g = [(float(x), float(y)) for x, y in zip(xs, gora(xs))]
    d = [(float(x), float(y)) for x, y in zip(xs, dol(xs))]
    return g + d[::-1]


def obrys_sztywny(n=400):
    xs = np.concatenate([8 + 3.4 * (1 - np.cos(np.linspace(0, math.pi / 2, 50))), np.linspace(11.4, 90.9, n)[1:-1],
                         90.9 + 2.6 * np.sin(np.linspace(0, math.pi / 2, 50))])
    r, o = sztywny(xs), os_(xs)
    r[0] = r[-1] = 0
    return [(float(x), float(a - b)) for x, a, b in zip(xs, o, r)] + [(float(x), float(a + b)) for x, a, b in zip(xs, o, r)][::-1]


def luk(cx, cy, r, a0, a1, n=12):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def kiosk():
    """Kiosk: lekko pochylona krawedz natarcia, zaokraglony szczyt, splyw ku garbowi."""
    t = -R - 6.6
    return ([(23.6, -R + 0.3), (24.1, -R - 0.7), (24.7, t + 1.6)] + luk(26.2, t + 1.5, 1.5, 180, 270) +
            [(34.2, t)] + luk(34.2, t + 0.9, 0.9, 270, 350) + [(35.9, -R - 3.2), (37.0, -R - 2.6), (38.0, -R + 0.3)])


def ster_kioskowy():
    y = -R - 3.7
    return [(26.0, y), (26.5, y - 0.26), (28.2, y - 0.30), (30.6, y - 0.05), (30.6, y + 0.05), (28.2, y + 0.30), (26.5, y + 0.26)]


def ster_gorny():
    return [(91.6, float(gora(91.6)) + 0.5), (94.2, -7.6), (94.8, -8.0), (98.3, -8.0), (98.7, -7.6), (98.9, float(gora(98.9)) + 0.4)]


def ster_dolny():
    return [(91.8, float(dol(91.8)) - 0.5), (94.2, 5.9), (94.8, 6.3), (98.3, 6.3), (98.7, 5.9), (98.9, float(dol(98.9)) - 0.4)]


def ster_glebokosci():
    y = float(os_(96.0))
    return [(91.0, y), (91.8, y - 0.32), (94.2, y - 0.40), (98.6, y - 0.1), (98.6, y + 0.1), (94.2, y + 0.40), (91.8, y + 0.32)]


def piasta():
    y = float(os_(101))
    return [(101.0, y - 0.95), (102.2, y - 0.9), (103.4, y - 0.55), (104.0, y), (103.4, y + 0.55), (102.2, y + 0.9), (101.0, y + 0.95)]


def sruba(obrot=0.35, n=7, rr=3.5):
    """Lopaty siedmiolopatowej sruby widziane z boku; zwraca (glebia, wielokat)."""
    y0, out = float(os_(101)), []
    for i in range(n):
        f = obrot + 2 * math.pi * i / n
        gl = math.sin(f)
        pts, tyl = [], []
        for k in range(11):
            u = k / 10
            r = 0.7 + (rr - 0.7) * u
            skos = 0.75 * u * u                                   # szablasty skos lopaty
            c = 0.95 * math.sin(math.pi * min(1, 0.22 + 0.78 * u)) ** 0.6 * (1 if u < 0.97 else 0.3)
            fi = f + skos * 0.8
            y = y0 - r * math.cos(fi)
            x = 101.9 + 0.75 * u * u
            pts.append((x - c * (0.45 + 0.55 * abs(gl)) - 0.15, y))
            tyl.append((x + c * (0.45 + 0.55 * abs(gl)) + 0.15, y + 0.22 * gl))
        out.append((gl, pts + tyl[::-1]))
    return sorted(out, key=lambda t: t[0])


MASZTY = [(27.3, 4.2, 0.16), (28.6, 5.3, 0.12), (30.3, 2.6, 0.22), (32.2, 3.4, 0.14)]


def kapsula(cx, y0, y1, r, n=10):
    return luk(cx, y0 + r, r, 180, 360, n) + luk(cx, y1 - r, r, 0, 180, n)


def rakieta(cx, y0, r=RAK_R, dl=RAK_L):
    """Rakieta w wyrzutni: ostrolukowy nos u gory (y0), prosty walec, dno."""
    n = 3.3 * r
    g = []
    for k in range(13):
        t = k / 12
        g.append((r * math.sin(t * math.pi / 2) ** 0.9, y0 + n * (1 - math.cos(t * math.pi / 2))))
    lewa = [(cx - a, b) for a, b in g[::-1]]
    prawa = [(cx + a, b) for a, b in g]
    return lewa + prawa[1:] + [(cx + r, y0 + dl), (cx - r, y0 + dl)]
