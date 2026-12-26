"""Morze i niebo: tlo pod okretem. Glebokosc w metrach liczona od powierzchni."""
import numpy as np
from swiat import *


def fala(x, s, amp=1.0, faza=0.0):
    """Wysokosc fali w metrach (dodatnia w gore) dla x w metrach: kilka skladowych, grzbiety ostrzejsze niz doliny."""
    h = 0
    for a, dl, f in ((.75, 38, .3), (.42, 21, 1.9), (.24, 11.5, 4.0), (.13, 6.1, 2.2), (.07, 3.2, .7)):
        c = np.cos(2 * np.pi * x / dl + f + faza * (38 / dl) ** .5)
        h = h + a * (c + .22 * np.cos(2 * (2 * np.pi * x / dl + f + faza * (38 / dl) ** .5)))
    return h * amp


def morze(gl, s, slonce_x, przeslona=None, sila=1.0, stops=WODA, promienie=True, kat=.42, faza=0.0, dno=True, barwa_promieni="#8FF0E0"):
    """gl: mapa glebokosci w metrach. Zwraca liniowy kolor wody i mape swiatla slonca (0..1)."""
    k = pasma(np.clip(gl, 0, 400) ** .5 / 20, 90, .35) * 20
    col = rampa(k ** 2, stops)
    # blask pod powierzchnia wokol slonca (okno Snella)
    r = np.hypot((XX - slonce_x) / 260, np.maximum(gl, 0) / 34)
    col = col + lin(barwa_promieni) * (pasma(np.exp(-r * r * 1.3) * .5, 40, .35) * sila)[..., None]
    sl = np.exp(-np.maximum(gl, 0) / 42)
    if promienie:
        a = XX + (YY) * kat - slonce_x                       # wspolrzedna w poprzek promieni
        a = a / (1 + np.maximum(gl, 0) * .004)
        p = szum(a * .013 + 7, 0 * a + 3 + faza) * .6 + szum(a * .041, 0 * a + 9.5 + faza) * .4
        p = step(.42, .82, p) * (.75 + .5 * szum(a * .17, YY * .012))
        if przeslona is not None:
            p = p * (1 - .92 * przeslona)
        col = col + lin(barwa_promieni) * (pasma(p * sl, 18, .4) * .22 * sila)[..., None]
        sl = sl * (.65 + .8 * p)
    if przeslona is not None:
        col = col * (1 - .45 * przeslona * np.exp(-np.maximum(gl, 0) / 150))[..., None]
    # dno: trzy grzbiety, kazdy blizszy ciemniejszy
    if dno:
        for l, (wys, cz, c1, c2) in enumerate(((74, .0061, "#0C4058", "#08293F"), (48, .0083, "#082C42", "#051B2D"), (20, .0117, "#041A2A", "#020D18"))):
            g = SH - wys - (szum(XX * cz + 31 * l, 0 * XX + 5 + l) - .5) * 78 - (szum(XX * cz * 6, 0 * XX + 15 + l) - .5) * 14 - (szum(XX * .17, 0 * XX + 33 + l) - .5) * 4
            mk = YY > g
            t = pasma(np.clip((YY - g) / 60, 0, 1), 6)
            c = lin(c1) * (1 - t[..., None]) + lin(c2) * t[..., None]
            gr = (YY - g < 1.2)
            col = np.where(mk[..., None], c * (1 + .6 * gr[..., None]), col)
    return col, sl


def cien_pod(maska, kat=.42, zanik=.988, rozmycie=3.0):
    """Cien okretu ciagniety w dol wzdluz promieni."""
    c = np.zeros((SH, SW), np.float32)
    w = np.zeros(SW, np.float32)
    ulamek = 0.0
    for y in range(SH):
        ulamek += kat
        n = int(ulamek)
        ulamek -= n
        if n:
            w = np.roll(w, -n)
        w = np.maximum(w * zanik, maska[y].astype(np.float32))
        c[y] = w
    return ndi.gaussian_filter(c, rozmycie)


def drobiny(col, gl, ziarno=3, ile=900, moc=1.0):
    """Snieg morski: pojedyncze piksele, trzy glebie ostrosci."""
    g = np.random.default_rng(ziarno)
    x, y = g.integers(0, SW, ile), g.integers(0, SH, ile)
    for a, b, r in zip(x, y, g.random(ile)):
        if gl[b, a] > 1.5:
            z = (.10 + .35 * r) * moc * np.exp(-gl[b, a] / 70)
            col[b, a] += lin("#9FE0DC") * z
            if r > .93 and a + 1 < SW:
                col[b, a + 1] += lin("#9FE0DC") * z * .5


def ryby(col, gl, cx, cy, n, ziarno, w_prawo=False, c="#7FB9BE", roz=(42, 12), sila=.5):
    """Lawica: rybka to 4x2 piksele z ogonem."""
    g = np.random.default_rng(ziarno)
    c = lin(c)
    for _ in range(n):
        x, y = int(cx + g.normal() * roz[0]), int(cy + g.normal() * roz[1])
        if not (4 < x < SW - 6 and 4 < y < SH - 4) or gl[y, x] < 3:
            continue
        k = 1 if w_prawo else -1
        a = sila * (.6 + .4 * g.random())
        for dx, dy, z in ((0, 0, 1), (1, 0, 1), (2, 0, .9), (0, 1, .55), (1, 1, .55), (-1, 0, .8), (-2, 0, .5), (-3, -1, .7), (-3, 1, .5)):
            px, py = x + dx * k, y + dy
            col[py, px] = col[py, px] * (1 - a * z) + c * a * z


NIEBO = {
    "dzien": [(0, "#2F6FB4"), (.45, "#6FA9D6"), (.8, "#B4D6E6"), (1, "#E3EEEA")],
    "swit": [(0, "#23365F"), (.4, "#6B6E9A"), (.7, "#D59A92"), (.9, "#F6C79A"), (1, "#FFE3B4")],
    "zmierzch": [(0, "#0E1838"), (.35, "#27305F"), (.6, "#6A4470"), (.8, "#C2605A"), (.93, "#F2924E"), (1, "#FFC46A")],
    "noc": [(0, "#050A1C"), (.5, "#0B1C3C"), (.85, "#16395A"), (1, "#24566E")],
    "sztorm": [(0, "#1C2831"), (.5, "#3A4C57"), (.85, "#6C8087"), (1, "#8E9F9F")],
}


def niebo(hor, pora="dzien", slonce=None, faza=0.0, chmury=.5, skala=1.0):
    """hor: wiersz horyzontu. Warstwy: rampa, slonce, chmury z podswietlonym brzuchem."""
    t = np.clip(YY / hor, 0, 1)
    col = rampa(pasma(t, 40), NIEBO[pora])
    cieply = {"dzien": "#FFF6DC", "swit": "#FFD9A6", "zmierzch": "#FF9A4A", "noc": "#CFE4F2", "sztorm": "#B9C6C8"}[pora]
    ciemny = {"dzien": "#8FB2CC", "swit": "#5A5A86", "zmierzch": "#2E2A52", "noc": "#0B1530", "sztorm": "#26343D"}[pora]
    if pora in ("noc", "zmierzch"):
        g = (ht(XX, YY) > .9985) & (t < .55)
        col[g] += lin("#CFE4F2") * (.9 * (1 - t[g] / .55) * ht(YY, XX)[g])[:, None]
    if slonce:
        sx, sy, r = slonce
        d = np.hypot(XX - sx, YY - sy)
        col += lin(cieply) * (pasma(np.exp(-d / (r * 5)), 44) * .55)[..., None]
        col[d < r] = lin("#FFF3D0" if pora != "noc" else "#E6EEE4") * (3.2 if pora != "noc" else 1.0)
    czysto = np.zeros_like(XX) if not slonce else np.exp(-(np.hypot((XX - slonce[0]) * .6, YY - slonce[1]) / (slonce[2] * 2.2)) ** 2)
    for n, (fx, fy, prog, moc) in enumerate(((.0052, .024, .60 - .2 * chmury, .85), (.011, .05, .66 - .2 * chmury, .6))):
        a, b = XX * fx / skala + faza * .3 + 11 * n, YY * fy / skala + 5 * n
        c0 = fbm(a, b, 5)
        c1 = fbm(a, b + .16, 5)
        pok = c0 - prog - .5 * czysto
        lit = pasma(np.clip((c0 - c1) * 4 + .45, 0, 1), 4)
        if pora in ("zmierzch", "swit"):
            # wysokie chmury stygna do fioletu, tylko brzuchy nisko nad horyzontem sa rozzarzone
            jas = lin("#5A4478") * (1 - step(.25, .95, t))[..., None] + (lin(cieply) * .8 + lin("#C2605A") * .2) * step(.25, .95, t)[..., None]
        else:
            jas = lin(cieply) * .95
        c = lin(ciemny) * (1 - lit[..., None]) + jas * lit[..., None] * (.35 + .65 * t)[..., None]
        a_ = (pok > .0) * .45 + (pok > .035) * .4
        col = col * (1 - (a_ * moc)[..., None]) + c * (a_ * moc)[..., None]
    return col
