"""Makieta (a): ekran Projekt, okret jako czysty schemat."""
import sys
import numpy as np
from wspolne import *
import okret as o

K = KALKA
BIEL = "#F1F5FF"


def schemat(p, ox, oy, s, wybrana=3, lw=1.6):
    """Okret kreska na niebieskiej kalce. s: piksele na metr."""
    T = lambda pts: [(ox + x * s, oy + y * s) for x, y in pts]
    X = lambda x: ox + x * s
    Y = lambda y: oy + y * s
    cien = lw * 0.62

    for gl, l in o.sruba():
        p.poly(T(l), K["pelny2"] if gl > 0 else K["pelny"], 1, BIEL, cien)
    for m, h, r in o.MASZTY:
        p.rect(X(m - r), Y(-o.R - 6.6 - h), 2 * r * s, h * s + 4, 1, K["pelny"], 1, BIEL, cien)
    for st in (o.ster_gorny(), o.ster_dolny()):
        p.poly(T(st), K["pelny"], 1, BIEL, lw)
    p.poly(T(o.kiosk()), K["pelny"], 1, BIEL, lw)
    p.poly(T(o.obrys()), K["pelny"], 1, BIEL, lw)
    p.poly(T(o.piasta()), K["pelny2"], 1, BIEL, lw)
    # zbiorniki balastowe miedzy kadlubami
    for x in (12, 21, 29.5, 38, 47, 55.7, 64.4, 75, 88):
        for z in (-1, 1):
            a = float(o.os_(x))
            g = float(o.gora(x)) if z < 0 else float(o.dol(x))
            p.linia([(X(x), Y(g)), (X(x), Y(a + z * float(o.sztywny(x))))], BIEL, cien, 0.8)
    # woda w balascie: poziome kreski jak w rysunku technicznym
    for k in range(2, 40):
        y = -6.5 + k * 0.62
        for (a, b) in ((0.5, 7.4), (94.2, 100.4)):
            xs = [x for x in np.arange(a, b, 0.1) if float(o.gora(x)) + 0.35 < y < float(o.dol(x)) - 0.35 and
                  (x < 8 or x > 93.5) and not (x > 88 and abs(y - float(o.os_(x))) < 0.75) and not (x < 7.6 and (x - 4.9) ** 2 + (y - 1.2) ** 2 < 2.5 ** 2)]
            if len(xs) > 4 and y > -1.9:
                p.kreski((X(xs[0]), Y(y)), (X(xs[-1]), Y(y)), CYJAN, 1.0, 0.75, (7, 5) if k % 2 else (5, 7))
    # kadlub sztywny
    p.poly(T(o.obrys_sztywny()), K["tlo"], 1, BIEL, lw * 1.25)
    # kiosk wewnatrz: wlaz i szyby peryskopow
    p.linia([(X(27.3), Y(-o.R - 6.6)), (X(27.3), Y(-1.9))], BIEL, cien, 0.9)
    p.linia([(X(28.6), Y(-o.R - 6.6)), (X(28.6), Y(-1.9))], BIEL, cien, 0.9)
    p.rect(X(30.2), Y(-o.R - 5.2), 1.3 * s, 6.4 * s, 1, None, line=BIEL, lw=cien, la=0.9)
    p.poly(T(o.ster_kioskowy()), K["pelny2"], 1, BIEL, cien)
    # grodzie
    for g in o.GRODZIE:
        r, a = float(o.sztywny(g)), float(o.os_(g))
        p.linia([(X(g), Y(a - r)), (X(g), Y(a + r))], BIEL, lw * 2.2)

    def pudlo(x, y, w, h, r=0.2, fill=None, w1=cien):
        p.rect(X(x), Y(y), w * s, h * s, r * s, fill or K["pelny"], 1, BIEL, w1)

    def poklad(x0, x1, y):
        p.linia([(X(x0), Y(y)), (X(x1), Y(y))], BIEL, cien * 1.3)

    # dziob: sonar, wyrzutnie torped, torpedy
    p.kolo(X(4.9), Y(1.2), 2.2 * s, K["tlo"], 1, BIEL, lw)
    for k in range(-3, 4):
        p.linia([(X(4.9 + k * 0.55), Y(1.2 - math.sqrt(max(0, 1.9 ** 2 - (k * .55) ** 2)))), (X(4.9 + k * 0.55), Y(1.2 + math.sqrt(max(0, 1.9 ** 2 - (k * .55) ** 2))))], BIEL, 0.8, 0.6)
    for y in (-3.4, -2.2):
        pudlo(2.6 if y > -3 else 3.2, y - 0.38, 8.8, 0.76, 0.1, K["tlo"])
    for y in (-3.4, -2.2, 0.3, 1.4, 2.5):
        p.poly(T([(12.2, y), (12.5, y - .27), (17.6, y - .27), (18.2, y - .1), (18.2, y + .1), (17.6, y + .27), (12.5, y + .27)]), BIEL, .92)
    poklad(8.9, 21, -1.2)
    poklad(9.2, 21, 3.3)
    pudlo(11.6, 3.6, 8.2, 1.0)
    # centrala, kajuty, akumulatory
    poklad(21, 38, -1.9)
    poklad(21, 38, 1.4)
    poklad(21, 38, 3.9)
    for x in (22.2, 24.1, 32.6, 34.6):
        p.poly(T([(x, -1.9), (x, -3.6), (x + .5, -3.9), (x + 1.3, -3.1), (x + 1.3, -1.9)]), K["pelny"], 1, BIEL, cien)
    for x in (22.0, 24.4, 26.8):
        for y in (-1.45, -0.5, 0.45):
            pudlo(x, y, 2.0, 0.5, .15)
    pudlo(30.2, 0.0, 3.0, 0.25, 0)
    p.linia([(X(31.7), Y(.2)), (X(31.7), Y(1.4))], BIEL, cien)
    pudlo(34.6, -1.3, 2.5, 2.7, .1)
    pudlo(22.0, 1.9, 3.4, 2.0, .1)
    pudlo(26.0, 1.9, 2.2, 2.0, 1.0)
    pudlo(28.8, 1.9, 2.2, 2.0, 1.0)
    pudlo(32.0, 1.9, 5.0, 2.0, .1)
    for k in range(13):
        pudlo(22.3 + k * 1.18, 4.1, 0.95, 1.05, .05)
    # wyrzutnie i rakiety
    for i, x in enumerate(o.RURY):
        on = i == wybrana
        t = float(o.gora(x)) + 0.15
        p.rect(X(x - o.RURA_R), Y(t), 2 * o.RURA_R * s, (o.RURA_DOL - t) * s, 0.25 * s, K["tlo"], 1, AKCENT if on else BIEL, lw * (1.5 if on else 1))
        p.poly(T(o.rakieta(x, t + 1.1)), AKCENT if on else BIEL, 1 if on else .9)
        for y in (5.3, 6.0, 9.2):
            p.linia([(X(x - o.RAK_R), Y(t + 1.1 + y)), (X(x + o.RAK_R), Y(t + 1.1 + y))], K["tlo"], cien * 1.3)
        p.poly(T([(x - .45, o.RURA_DOL - .75), (x + .45, o.RURA_DOL - .75), (x + .7, o.RURA_DOL - .15), (x - .7, o.RURA_DOL - .15)]), K["pelny2"], 1, BIEL, cien)
        p.rect(X(x - 1.45), Y(t - .55), 2.9 * s, .62 * s, .3 * s, K["pelny2"], 1, AKCENT if on else BIEL, cien * 1.2)
    # reaktor
    pudlo(65.4, -4.4, 8.6, 9.0, .8, K["pelny"], lw)
    pudlo(65.9, -3.9, 7.6, 8.0, .5, K["tlo"])
    p.poly(T(o.kapsula(68.0, -1.9, 3.6, 1.25)), K["pelny"], 1, BIEL, lw)
    for k in range(6):
        x = 67.15 + k * .34
        p.linia([(X(x), Y(.9)), (X(x), Y(2.9))], BIEL, cien * 1.3)
        p.linia([(X(x), Y(-3.0)), (X(x), Y(1.5))], AKCENT, cien, .9)
    p.poly(T(o.kapsula(71.8, -3.4, 2.6, .95)), K["pelny"], 1, BIEL, lw)
    p.linia(T([(71.35, 2.0), (71.35, -1.2), (72.25, -1.2), (72.25, 2.0)]), BIEL, cien)
    p.linia(T([(69.25, .1), (70.85, .1)]), BIEL, cien * 1.4)
    p.linia(T([(69.25, 1.9), (71.0, 1.9)]), BIEL, cien * 1.4)
    p.linia(T([(71.8, -3.4), (71.8, -4.15), (76.4, -4.15), (76.4, -2.9)]), BIEL, lw * 1.2)
    # maszynownia: turbina, przekladnia, skraplacz, wal
    p.poly(T([(76.2, -3.1), (79.6, -4.0), (79.6, -.2), (76.2, -1.1)]), K["pelny"], 1, BIEL, lw)
    for k in range(6):
        x = 76.7 + k * .5
        h = 1 + .9 * (x - 76.2) / 3.4
        p.linia([(X(x), Y(-2.1 - h + .15)), (X(x), Y(-2.1 + h - .15))], BIEL, .9, .85)
    pudlo(80.6, -3.3, 2.7, 2.4, .2)
    p.tekst(X(81.95), Y(-2.1), "G", BIEL, int(1.25 * s), "SemiBold", "mm")
    p.linia([(X(76.2), Y(-2.1)), (X(80.6), Y(-2.1))], BIEL, lw * 1.6)
    p.linia([(X(77.6), Y(-.9)), (X(77.6), Y(.7))], BIEL, cien)
    p.linia([(X(79.0), Y(-.5)), (X(79.0), Y(.7))], BIEL, cien)
    pudlo(75.8, .7, 6.2, 3.3, .2, None, lw)
    p.linia(T([(82.0, 1.5), (76.8, 1.5), (76.8, 2.9), (82.0, 2.9)]), BIEL, cien)
    p.kolo(X(84.2), Y(2.75), .75 * s, K["tlo"], 1, BIEL, cien)
    p.poly(T([(83.8, 2.75), (84.5, 2.3), (84.5, 3.2)]), AKCENT)
    p.kolo(X(70.0), Y(2.95), .62 * s, K["tlo"], 1, BIEL, cien)
    p.poly(T([(69.65, 2.95), (70.25, 2.6), (70.25, 3.3)]), AKCENT)
    ya = -.35
    pudlo(83.9, -2.2, 2.9, 3.6, .3, None, lw)
    p.kolo(X(85.35), Y(ya), 1.0 * s, K["tlo"], 1, BIEL, cien)
    p.kolo(X(85.35), Y(ya), .3 * s, BIEL)
    p.linia([(X(86.8), Y(ya)), (X(101.2), Y(float(o.os_(101))))], BIEL, .42 * s)
    pudlo(89.3, -1.35, 1.7, 1.9, .15)
    p.poly(T(o.ster_glebokosci()), K["pelny2"], 1, BIEL, cien)
    # zawory denne
    for x in (3.2, 5.6, 16.5, 25, 33.7, 42.5, 51.3, 60, 69.7, 81.5, 95.5):
        y = Y(float(o.dol(x)))
        p.linia([(X(x) - .45 * s, y), (X(x) + .45 * s, y)], AKCENT, lw * 2)


def main():
    p = Plotno(K["tlo"])
    x0, y0, x1, y1 = POLE
    S, OX, OY = 12.9, 262.0, 412.0
    siatka(p, x0, y0, x1, y1, OX, OY, S * 2)
    schemat(p, OX, OY, S)
    X = lambda x: OX + x * S
    Y = lambda y: OY + y * S
    # przygaszenie siatki pod napisami i podpisy przedzialow
    yp = Y(8.75)
    p.linia([(X(0), yp + 15), (X(104), yp + 15)], BIEL, 1, .55)
    for x in [0, 8] + o.GRODZIE + [93.5, 104]:
        p.linia([(X(x), yp + 10), (X(x), yp + 20)], BIEL, 1.2, .8)
    for n, a, b in [("Balast", 0, 8)] + o.PRZEDZIALY[:-1] + [("Ster i balast", 88, 104)]:
        p.tekst((X(a) + X(b)) / 2, yp, n, BIEL, 14, "Medium", "mm")
        p.tekst((X(a) + X(b)) / 2, yp + 30, f"{b - a:.1f} m".replace(".", ","), K["cichy"], 13, "Regular", "mm")

    # podpisy nad okretem z odnosnikami
    def podpis(tx, ty, s, cel, kot="mm", c=BIEL):
        p.tekst(tx, ty, s, c, 14, "Medium", kot)
        w = p.szer(s) / 2
        sx = tx + (0 if kot == "mm" else w if kot == "lm" else -w)
        p.linia([(sx, ty + 11), (sx, cel[1] - 14 if abs(sx - cel[0]) > 2 else cel[1]), cel], c, 1, .7)
        p.kolo(*cel, 2.4, c)
    podpis(X(4.9), Y(-10.4), "Sonar", (X(4.9), Y(-.6)))
    podpis(X(14.5), Y(-10.4), "Wyrzutnie torped", (X(14.5), Y(-3.4)))
    p.tekst(X(23.2), Y(-12.3), "Kiosk", BIEL, 14, "Medium", "rm")
    p.tekst(X(36.6), Y(-15.2), "Peryskop i maszty", BIEL, 14, "Medium", "lm")
    p.linia([(X(36.3), Y(-15.2)), (X(32.7), Y(-15.2))], BIEL, 1, .7)
    podpis(X(69.6), Y(-12.6), "Reaktor", (X(68.0), Y(-1.5)))
    podpis(X(78.0), Y(-11.2), "Turbina", (X(78.0), Y(-3.5)))
    podpis(X(85.4), Y(-9.7), "Przekładnia", (X(85.4), Y(-2.1)))
    p.tekst(X(99.6), Y(-7.6), "Stery", BIEL, 14, "Medium", "lm")
    p.tekst(X(101.8), Y(4.6), "Śruba", BIEL, 14, "Medium", "mm")
    # wybrana wyrzutnia: wymiar i uchwyty
    rx = o.RURY[3]
    t = float(o.gora(rx))
    plakietka(p, X(rx), Y(t) - 40, "Wyrzutnia 4", dict(glebia=AKCENT, brzeg=AKCENT, tekst=TUSZ))
    p.linia([(X(rx), Y(t) - 28), (X(rx), Y(t) - 9)], AKCENT, 1.4)
    for sx in (-1.55, 1.55):
        for yy in (t - .6, o.RURA_DOL + .05):
            p.rect(X(rx + sx) - 3.5, Y(yy) - 3.5, 7, 7, 1, BIEL, 1, AKCENT, 1.3)
    # srodek wyporu i srodek ciezkosci
    xs = np.arange(0, 104.01, 0.25)
    pole = np.pi * o.promien(xs) ** 2 + 2.6 * o.garb(xs) * 2.2 + np.where((xs > 24) & (xs < 37.5), 6.4 * 1.9, 0)
    wyp = 1.025 * pole
    ciez = np.zeros_like(xs)
    for a, b, c in [(0, 8, 104), (8, 21, 138), (21, 38, 150), (38, 64.4, 172), (64.4, 75, 198), (75, 88, 124), (88, 104, 26)]:
        ciez[(xs >= a) & (xs < b)] = c
    W1, C1 = np.trapezoid(wyp, xs), np.trapezoid(ciez, xs)
    ciez *= W1 / C1 * 1.002
    C1 = np.trapezoid(ciez, xs)
    xw, xc = np.trapezoid(wyp * xs, xs) / W1, np.trapezoid(ciez * xs, xs) / C1
    print("wypor", W1, "ciezar", C1, "xw", xw, "xc", xc)

    # wykres pod okretem, w tej samej skali poziomej
    gy, gd = 662, 934
    skala = (gd - gy) / 240
    V = lambda v: gd - v * skala
    p.rect(x0 + 8, gy - 58, x1 - x0 - 16, gd - gy + 104, 6, K["panel"], .82, K["brzeg"], 1.2)
    p.tekst(X(0) - 18, gy - 34, "Ciężar i wypór wzdłuż kadłuba", BIEL, 16, "SemiBold")
    p.tekst(X(0) + 218, gy - 33, "tony na metr, w zanurzeniu, z wodą w balastach", K["cichy"], 13, "Regular")
    for v in (0, 60, 120, 180, 240):
        p.linia([(X(0), V(v)), (X(104), V(v))], K["cichy"], 1, .8 if v == 0 else .22)
        p.tekst(X(0) - 6, V(v), str(v), K["cichy"], 12, "Regular", "rm")
    p.poly([(X(0), V(0))] + [(X(a), V(b)) for a, b in zip(xs, wyp)] + [(X(104), V(0))], "#63A0F0", .30)
    p.linia([(X(a), V(b)) for a, b in zip(xs, wyp)], "#A9D3FF", 2)
    schody = []
    for a, b in zip([0, 8] + o.GRODZIE, [8] + o.GRODZIE + [104]):
        v = float(ciez[np.searchsorted(xs, a + .5)])
        schody += [(X(a), V(v)), (X(b), V(v))]
    p.linia(schody, AKCENT, 2)
    for g in o.GRODZIE + [8]:
        p.linia([(X(g), V(0)), (X(g), V(0) + 5)], K["cichy"], 1, .8)
    p.tekst(X(9.2), V(o.R ** 2 * np.pi * 1.025) - 13, "Wypór", BIEL, 13, "SemiBold", "lm")
    p.tekst(X(69.7), V(199) - 13, "Ciężar", BIEL, 13, "SemiBold", "mm")
    for x, n, c, dx in ((xw, "Środek wyporu", "#A9D3FF", 1 if xw > xc else -1), (xc, "Środek ciężkości", AKCENT, -1 if xw > xc else 1)):
        p.kreski((X(x), Y(5.6)), (X(x), V(0) + 8), c, 1.3, .8)
        p.poly([(X(x) - 6, V(0) + 18), (X(x), V(0) + 8), (X(x) + 6, V(0) + 18)], c)
        p.tekst(X(x) + dx * 12, V(0) + 24, f"{n} {x:.1f} m".replace(".", ","), BIEL, 13, "Medium", "lm" if dx > 0 else "rm")

    p.tekst(243, 1057, "Przeciągnij, aby przesunąć    D podziel    Del usuń    Ctrl+Z cofnij    Prawy przycisk przesuwa widok, kółko przybliża", K["cichy"], 12, "Regular")

    panele(p, K)
    pasek_gorny(p, K, "Projekt", "Projekt 3, okręt rakietowy", [("Zapisane", K["cichy"])])
    lewy(p)
    prawy(p, W1, C1)
    im = p.gotowe()
    im.save(TU / "a_projekt.png")


def ikona(p, x, y, co):
    """Ikony 20x18 z tej samej kreski co rysunek."""
    c, w = BIEL, 1.7
    l = lambda *pts: p.linia([(x + a, y + b) for a, b in pts], c, w)
    if co == "segment":
        l((2, -6), (18, -6)); l((2, 6), (18, 6))
    elif co == "dziob":
        p.linia([(x + 18, y - 7), (x + 11, y - 7), (x + 5, y - 5), (x + 2, y), (x + 5, y + 5), (x + 11, y + 7), (x + 18, y + 7)], c, w)
    elif co == "rufa":
        l((2, -7), (10, -5), (18, -1), (18, 1), (10, 5), (2, 7))
    elif co == "grodz":
        p.rect(x + 8, y - 8, 4, 16, 0, c)
    elif co == "kiosk":
        l((1, 6), (5, 6), (6, -5), (8, -7), (14, -7), (16, 6), (19, 6))
    elif co == "stery":
        l((3, 7), (7, -6), (15, -6), (17, 7), (3, 7))
    elif co == "balast":
        p.rect(x + 2, y - 7, 16, 14, 4, line=c, lw=w); p.kreski((x + 5, y + 1), (x + 16, y + 1), c, w, 1, (3, 2))
    elif co == "trym":
        l((2, 5), (18, 5)); p.poly([(x + 6, y + 5), (x + 10, y - 5), (x + 14, y + 5)], c)
    elif co == "powietrze":
        for a in (4, 10, 16):
            p.rect(x + a - 2.2, y - 7, 4.4, 14, 2.2, line=c, lw=1.4)
    elif co == "zawor":
        p.poly([(x + 2, y - 5), (x + 2, y + 5), (x + 18, y - 5), (x + 18, y + 5)], None, line=c, w=w)
    elif co == "reaktor":
        for a in (4, 8, 12, 16):
            p.rect(x + a - 1, y - 8, 2.2, 16, 0, c)
    elif co == "turbina":
        p.poly([(x + 2, y - 3), (x + 18, y - 8), (x + 18, y + 8), (x + 2, y + 3)], None, line=c, w=w)
    elif co == "silnik":
        p.kolo(x + 10, y, 8, line=c, lw=w); p.tekst(x + 10, y, "M", c, 11, "SemiBold", "mm")
    elif co == "sruba":
        for k in range(3):
            f = math.radians(90 + 120 * k)
            p.linia([(x + 10, y), (x + 10 + 8 * math.cos(f), y - 8 * math.sin(f))], c, 3.4)
        p.kolo(x + 10, y, 2.6, c)
    elif co == "bateria":
        p.rect(x + 2, y - 4, 16, 11, 1, line=c, lw=w); p.rect(x + 4, y - 7, 4, 3, 0, c); p.rect(x + 12, y - 7, 4, 3, 0, c)
    elif co == "wyrzutnia":
        p.rect(x + 5, y - 7, 10, 15, 1, line=c, lw=w); l((3, -8), (17, -8)); p.rect(x + 8.4, y - 3, 3.2, 9, 1.5, c)
    elif co == "torpeda":
        p.rect(x + 2, y - 2.5, 14, 5, 2.5, c); l((17, -4), (17, 4))
    elif co == "gaz":
        p.rect(x + 4, y - 1, 12, 8, 2, line=c, lw=w); l((7, -3), (7, -8)); l((13, -3), (13, -8)); l((10, -3), (10, -6))
    elif co == "centrala":
        p.rect(x + 2, y - 7, 16, 10, 1, line=c, lw=w); l((10, 3), (10, 7)); l((5, 7), (15, 7))
    elif co == "kajuty":
        for b in (-5, 1, 7):
            l((2, b), (18, b))
        l((2, -8), (2, 8)); l((18, -8), (18, 8))
    elif co == "sonar":
        p.kolo(x + 5, y, 2.2, c)
        for r in (6, 10, 14):
            p.d.arc([(x + 5 - r) * SS, (y - r) * SS, (x + 5 + r) * SS, (y + r) * SS], -42, 42, fill=p.k(c), width=int(1.5 * SS))
    elif co == "peryskop":
        l((10, 8), (10, -6), (16, -6)); l((6, 8), (14, 8))


def lewy(p):
    y = 80
    for grupa, el in [("Kadłub", [("segment", "Segment kadłuba"), ("dziob", "Dziób"), ("rufa", "Rufa"), ("grodz", "Gródź"), ("kiosk", "Kiosk"), ("stery", "Stery")]),
                      ("Pływalność", [("balast", "Zbiornik balastowy"), ("trym", "Zbiornik trymowy"), ("powietrze", "Sprężone powietrze"), ("zawor", "Zawór denny")]),
                      ("Napęd", [("reaktor", "Reaktor"), ("turbina", "Turbina"), ("silnik", "Silnik elektryczny"), ("bateria", "Akumulatory"), ("sruba", "Śruba")]),
                      ("Uzbrojenie", [("wyrzutnia", "Wyrzutnia rakiet"), ("gaz", "Wyrzut gazem"), ("torpeda", "Wyrzutnia torped")]),
                      ("Załoga i czujniki", [("centrala", "Centrala"), ("kajuty", "Kajuty"), ("sonar", "Sonar"), ("peryskop", "Peryskop")])]:
        p.tekst(21, y, grupa, K["cichy"], 13, "Medium")
        y += 32
        for ik, n in el:
            if n == "Wyrzutnia rakiet":
                p.rect(10, y - 15, 205, 30, 4, K["glebia"], 1, AKCENT, 1.4)
            ikona(p, 23, y, ik)
            p.tekst(57, y, n, BIEL, 14, "SemiBold")
            y += 32
        y += 6
    przycisk(p, 10, 1030, 98, 32, "Szablony", K)
    przycisk(p, 116, 1030, 98, 32, "Warstwy", K)


def prawy(p, W1, C1):
    x, xr = W - PRAWY + 20, W - 20
    p.tekst(x, 86, "Sprawdzenie projektu", BIEL, 17, "SemiBold")
    t = lambda v: f"{v:,.0f} t".replace(",", " ")
    y = 116
    for n, v in [("Wyporność w zanurzeniu", t(round(W1, -1))), ("Wyporność na powierzchni", t(round(W1 * .84, -1))), ("Ciężar okrętu", t(round(W1 * .84, -1))), ("Zapas pływalności", "16%")]:
        p.tekst(x, y, n, K["cichy"], 13, "Regular"); p.tekst(xr, y, v, BIEL, 14, "SemiBold", "rm"); y += 26
    y += 6
    for c, s in [(ZIELEN, "Zanurza się i wynurza"), (ZIELEN, "Stateczny, wraca do pionu"), (ZIELEN, "Garb przykrywa wszystkie wyrzutnie"), (AKCENT, "Rufa cięższa o 34 t, dolej wody w dziobie"), (ZIELEN, "Obieg reaktora jest zamknięty")]:
        p.kolo(x + 5, y, 5, c)
        for i, l in enumerate(lamac(s, 214, 13, "Medium")):
            p.tekst(x + 20, y + i * 17, l, BIEL, 13, "Medium")
        y += 25 + (len(lamac(s, 214, 13, "Medium")) - 1) * 17
    y += 10
    # wytrzymalosc kadluba: jedna os glebokosci
    p.tekst(x, y, "Wytrzymałość kadłuba", BIEL, 15, "SemiBold"); y += 26
    p.rect(x, y, 238, 8, 4, K["glebia"])
    p.rect(x, y, 238 * .58, 8, 4, ZIELEN)
    p.rect(x + 238 * .58 + 2, y, 238 * .24, 8, 0, AKCENT)
    p.rect(x + 238 * .82 + 2, y, 238 * .18 - 2, 8, 4, CZERWIEN)
    p.tekst(x, y + 22, "0 m", K["cichy"], 12, "Regular")
    p.tekst(x + 238 * .58, y + 22, "320 m", BIEL, 12, "Medium", "mm")
    p.tekst(x + 238 * .82, y + 22, "450 m", BIEL, 12, "Medium", "mm")
    y += 40
    p.tekst(x, y, "Bezpiecznie do 320 m, zgniecenie przy 450 m", K["cichy"], 12, "Regular")
    y += 40
    p.linia([(x, y - 14), (xr, y - 14)], K["brzeg"], 1.2)
    p.tekst(x, y + 6, "Wyrzutnia 4", BIEL, 17, "SemiBold")
    p.tekst(xr, y + 7, "z 8", K["cichy"], 13, "Regular", "rm"); y += 34
    for n, v in [("Średnica", "2,56 m"), ("Wysokość", "14,5 m"), ("Rakieta", "R-2 Mewa"), ("Pokrywa", "do 60 m")]:
        p.tekst(x, y, n, K["cichy"], 13, "Regular"); p.tekst(xr, y, v, BIEL, 14, "SemiBold", "rm"); y += 26
    y += 6
    p.tekst(x, y, "Rodzaj wyrzutni", K["cichy"], 13, "Regular"); y += 16
    for s, on, op in [("Winda", False, "tylko po wynurzeniu"), ("Powietrzna", False, "do 17 m"), ("Gazowo-parowa", True, "do 37 m")]:
        p.rect(x, y, 238, 40, 4, K["glebia"], 1, AKCENT if on else K["brzeg"], 1.6 if on else 1.2)
        p.kolo(x + 18, y + 20, 6, None, line=AKCENT if on else K["cichy"], lw=1.6)
        if on:
            p.kolo(x + 18, y + 20, 3.2, AKCENT)
        p.tekst(x + 34, y + 13, s, BIEL, 13, "SemiBold"); p.tekst(x + 34, y + 28, op, K["cichy"], 12, "Regular")
        y += 46
    p.tekst(x, 982, "Koszt", K["cichy"], 13, "Regular"); p.tekst(xr, 982, "412 / 600 mln zł", BIEL, 14, "SemiBold", "rm")
    p.rect(x - 1, 1004, 240, 50, 4, AKCENT)
    p.tekst(x + 119, 1030, "Wypłyń", TUSZ, 19, "Medium", "mm")


if __name__ == "__main__":
    main()
