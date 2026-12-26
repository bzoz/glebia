"""Maluje okret w przekroju do map swiata. Ta sama geometria co na schemacie, material zamiast kreski."""
import math
import numpy as np
from swiat import *
import okret as o


class Malarz:
    def __init__(self, m, ox, oy, s, kat=0.0):
        self.m, self.ox, self.oy, self.s = m, ox, oy, s
        self.MX, self.MY = (XX + .5 - ox) / s, (YY + .5 - oy) / s      # metry w kazdym pikselu
        self.ga, self.do = o.gora(self.MX[0]), o.dol(self.MX[0])
        self.os = o.os_(self.MX[0])
        self.rs = o.sztywny(self.MX[0])

    def X(self, x):
        return self.ox + x * self.s

    def Y(self, y):
        return self.oy + y * self.s

    def P(self, pts):
        return [(self.X(x), self.Y(y)) for x, y in pts]

    def pr(self, x, y, w, h, wmin=1):
        """Prostokat w metrach przyciagniety do pikseli."""
        a, b = int(round(self.X(x))), int(round(self.Y(y)))
        c, d = max(a + wmin, int(round(self.X(x + w)))), max(b + wmin, int(round(self.Y(y + h))))
        return a, b, c, d

    def mp(self, b):
        m = np.zeros((SH, SW), bool)
        m[max(0, b[1]):max(0, b[3]), max(0, b[0]):max(0, b[2])] = True
        return m

    def pudlo(self, x, y, w, h, c, blok=0.10, rant=True, em=None, wmin=1):
        """Skrzynia: gorna krawedz jasna, dolna i boki ciemniejsze."""
        b = self.pr(x, y, w, h, wmin)
        m = self.mp(b)
        self.m.maluj(m, c, blok)
        if rant and b[2] - b[0] > 2 and b[3] - b[1] > 2:
            a = self.m.alb
            a[b[1], b[0]:b[2]] *= 1.45
            a[b[3] - 1, b[0]:b[2]] *= 0.55
            a[b[1]:b[3], b[2] - 1] *= 0.72
            self.m.ny[b[1], b[0]:b[2]] = -1
        if em:
            self.m.swiec(m, *em)
        return b

    def walec(self, x, y, w, h, c, pion=False, blok=0.12, konce=0.0):
        """Walec lezacy (albo stojacy): nachylenie i cien z przekroju kolowego."""
        b = self.pr(x, y, w, h)
        m = self.mp(b)
        if pion:
            t = (XX + .5 - b[0]) / (b[2] - b[0]) * 2 - 1
        else:
            t = (YY + .5 - b[1]) / (b[3] - b[1]) * 2 - 1
        if konce:
            r = konce * self.s
            if pion:
                e = np.minimum(YY + .5 - b[1], b[3] - YY - .5)
            else:
                e = np.minimum(XX + .5 - b[0], b[2] - XX - .5)
            m &= np.abs(t) <= np.sqrt(np.clip(1 - np.clip(1 - e / r, 0, 1) ** 2, 0, 1)) + 0.02
        ton = 1.18 - 0.75 * np.abs(t + 0.25) ** 1.8
        n = (t, 0 * t) if pion else (0 * t, t)
        self.m.maluj(m, c, blok, n, ton=np.clip(ton, .3, 1.3))
        return b, m

    def rura(self, pts, c, gr=1, blok=0.0):
        """Rura gruba na gr pikseli, z jasna gorna krawedzia."""
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            a, b, c1, d = self.pr(min(x0, x1), min(y0, y1), abs(x1 - x0), abs(y1 - y0))
            pion = abs(y1 - y0) > abs(x1 - x0)
            if pion:
                b0 = (a, b, a + gr, d + (gr if y1 != y0 else 0))
            else:
                b0 = (a, b, c1 + gr, b + gr)
            self.m.maluj(self.mp(b0), c, blok)
            if gr > 1:
                if pion:
                    self.m.alb[b0[1]:b0[3], b0[0]] *= 1.4
                    self.m.alb[b0[1]:b0[3], b0[2] - 1] *= .7
                else:
                    self.m.alb[b0[1], b0[0]:b0[2]] *= 1.4
                    self.m.alb[b0[3] - 1, b0[0]:b0[2]] *= .7

    def lampa(self, x, y, c, moc=2.2, zas=5.5, szer=1.0, zar=3.0):
        b = self.pr(x - szer / 2, y, szer, .1)
        b = (b[0], b[1], b[2], b[1] + 1)
        mk = self.mp(b)
        self.m.maluj(mk, "#C8CCC8", 0)
        self.m.swiec(mk, c, zar)
        n = max(1, int(szer / 1.4))
        for k in range(n):
            self.m.lampa(self.X(x + (k + .5 - n / 2) * szer / n), self.Y(y) + 2, c, moc / n ** .5, zas * self.s)

    def dioda(self, x, y, c, moc=2.0):
        a, b = int(round(self.X(x))), int(round(self.Y(y)))
        if 0 <= a < SW and 0 <= b < SH:
            self.m.em[b, a] = lin(c) * moc

    def ekran(self, x, y, w, h, c, moc=1.6, ziarno=0):
        b = self.pr(x, y, w, h, 2)
        m = self.mp(b)
        self.m.maluj(m, "#0A1A20", 0)
        k = 0.35 + 0.9 * (ht(np.floor(XX / 2) + ziarno, YY) > .45)
        self.m.em[m] = lin(c) * (moc * k[m])[:, None]
        self.m.lampa((b[0] + b[2]) / 2, (b[1] + b[3]) / 2, c, .55, 2.4 * self.s)

    def czlowiek(self, x, y, kurtka="#2E4A7A", w_lewo=False, siedzi=False, czapka=None):
        """Marynarz: 1.8 m, stopy na y. Przy 6 px/m to 11 pikseli."""
        s = self.s
        a, b = int(round(self.X(x))), int(round(self.Y(y)))
        z = max(1, int(round(s / 6.25)))
        u = 1 if s >= 5 else 0
        k = -1 if w_lewo else 1

        def r(dx, dy, w, h, c):
            q = (a + (dx if k > 0 else -dx - w + 1), b + dy, 0, 0)
            m = self.mp((q[0], q[1], q[0] + w, q[1] + h))
            self.m.maluj(m, c, 0.02, szorstko=.03)
        if not u:
            r(0, -7, 2, 2, "#D9A982"); r(0, -5, 2, 3, kurtka); r(0, -2, 2, 2, "#1B2436")
            return
        if siedzi:
            r(0, -10, 3, 3, "#DDAE86"); r(0, -10, 3, 1, czapka or "#3A2A20"); r(0, -7, 3, 4, kurtka); r(3, -6, 2, 1, "#DDAE86"); r(0, -3, 4, 1, "#1E2A44"); r(3, -3, 1, 3, "#1E2A44")
            r(-1, -7, 1, 6, "#39434C"); r(0, -2, 3, 1, "#39434C")
        else:
            r(0, -11, 3, 3, "#DDAE86"); r(0, -11, 3, 1, czapka or "#3A2A20"); r(0, -8, 3, 4, kurtka); r(3, -7, 1, 2, kurtka); r(0, -4, 1, 4, "#1E2A44"); r(2, -4, 1, 4, "#1E2A44"); r(1, -4, 1, 1, "#1E2A44")


def okret_w_przekroju(m, ox, oy, s, balast=None, wlazy=None, brak=(), zalane=(), sruba=.35, swiatla=1.0, pusta_woda=()):
    """balast: funkcja x -> poziom wody w metrach (y), wlazy: ile otwarte 0..1 dla kazdej wyrzutni, brak: puste wyrzutnie."""
    q = Malarz(m, ox, oy, s)
    MX, MY = q.MX, q.MY
    d1 = 1.05 / s
    wlazy = wlazy or [0] * 8
    maly = s < 5
    ga, do, os, rs = [np.broadcast_to(a, MX.shape) for a in (q.ga, q.do, q.os, q.rs)]
    kad = (MY > ga) & (MY < do) & (MX > 0) & (MX < o.KON)
    szt = np.abs(MY - os) < rs

    # --- z tylu: sruba, maszty, stery
    for gl, l in o.sruba(sruba):
        mk = m.maska(q.P(l))
        u = np.clip((MX - 100.9) / 2.6, 0, 1)
        m.maluj(mk, "#F0A64A" if gl > 0 else "#8A5526", .1, (0, -.6), ton=.75 + .6 * u)
        m.dod[mk] = .55
    for x, h, r in o.MASZTY:
        q.walec(x - max(r, .1), -o.R - 6.6 - h, max(2 * r, .2), h + .3, "#5D6B76", True)
    q.pudlo(28.45, -o.R - 6.6 - 5.3, .5, .55, "#7E8C96")

    def pletwa(pts, jasna=1.0):
        mk = m.maska(q.P(pts))
        e = ndi.binary_erosion(mk)
        siatka = 1 - .22 * ((np.floor(XX - ox) % 9 == 0) | (np.floor(YY - oy) % 7 == 0))
        m.maluj(mk, "#40515D", .35, ton=siatka * jasna * (.86 + .28 * szum(XX * .2, YY * .2)))
        br = mk & ~e
        gora = mk & ~np.roll(mk, 1, 0)
        m.alb[br] = lin("#6B7F8C")
        m.ny[gora] = -1
        m.alb[gora] = lin("#A3B6C0")
        return mk
    pletwa(o.ster_gorny())
    pletwa(o.ster_dolny(), .8)
    # os zawiasu steru
    for y0, y1 in ((-8.0, float(o.gora(96.4))), (float(o.dol(96.4)), 6.3)):
        q.rura([(96.4, y0 + .1), (96.4, y1)], "#1C262E")

    # --- kiosk: pelne poszycie, zeby sylwetka byla mocna
    ks = pletwa(o.kiosk(), 1.12)
    for x, y, w, h in ((25.2, -o.R - 5.6, .5, .4), (26.1, -o.R - 5.6, .5, .4), (27.0, -o.R - 5.6, .5, .4)):
        b = q.pr(x, y, w, h)
        m.maluj(q.mp(b), "#0E171D", .2)
        m.em[b[1], b[0]:b[2]] = lin("#FFD9A0") * .5
    dr = q.pr(31.2, -o.R - 2.6, 1.1, 2.0)
    mk = q.mp(dr)
    m.alb[mk & ~q.mp((dr[0] + 1, dr[1] + 1, dr[2] - 1, dr[3]))] = lin("#1B262E")
    for k in range(4):
        b = q.pr(24.8 + k * 2.6, -o.R - .9, 1.5, .3)
        m.maluj(q.mp((b[0], b[1], b[2], b[1] + 1)), "#141D24", .2)

    # --- kadlub lekki: przestrzen miedzy kadlubami to balast
    tyl = .75 + .3 * szum(XX * .12, YY * .3)
    wr = (np.floor(XX - ox) % max(5, int(s * 1.55)) == 0) & ~szt
    m.maluj(kad, "#22343F", 0.02, ton=tyl - .3 * wr)
    poz = np.full(SW, -99.0) if balast is None else np.array([balast(x) for x in MX[0]])
    woda = kad & ~szt & (MY > poz[None])
    m.mokre[kad] = 0
    m.mokre[woda] = 1
    garb_w = kad & (MY < -o.R + .2 + os) & (MX > 30)       # garb jest zalewany zawsze
    m.mokre[garb_w] = 1
    # poszycie zewnetrzne: 1 px przekroju stali
    ob = kad & ~ndi.binary_erosion(kad, iterations=1)
    m.maluj(ob, "#6F828F", .8)
    m.ciety[ob] = True
    gg = kad & ~np.roll(kad, 1, 0)
    dd = kad & ~np.roll(kad, -1, 0)
    m.alb[gg] = lin("#C2D0D8")
    m.ny[gg] = -1
    m.alb[dd] = lin("#8A4B42")
    m.ny[dd] = 1
    m.mokre[ob] = 0
    pia = m.maska(q.P(o.piasta()))
    m.maluj(pia, "#EFA24A", .5, (0, np.clip((MY - float(o.os_(101))) / .9, -1, 1)), ton=1.15 - .5 * np.abs(MY - float(o.os_(101)) + .3))

    m.dod[pia] = .55

    # przegrody zbiornikow
    for x in (12, 21, 29.5, 38, 47, 55.7, 64.4, 75, 88):
        b = q.pr(x - .08, -12, .16, 24)
        mk = q.mp((b[0], b[1], b[0] + 1, b[3])) & kad & ~szt
        m.maluj(mk, "#6F828F", .7)
        m.mokre[mk] = 0
    # zawory denne i odpowietrzniki
    for x in (3.2, 5.6, 16.5, 25, 33.7, 42.5, 51.3, 60, 69.7, 81.5, 95.5):
        b = q.pr(x - .35, float(o.dol(x)) - 1.5 / s, .7, 1.5 / s)
        m.maluj(q.mp((b[0], b[1], b[2], b[1] + 2)), "#D9A92E", .3)
    # sonar: kula w wodzie, w oplywce
    r2 = np.hypot(MX - 4.9, MY - 1.2)
    ku = r2 < 2.25
    m.maluj(ku, "#3E5560", .4, ((MX - 4.9) / 2.25, (MY - 1.2) / 2.25), ton=1.25 - .35 * r2)
    kr = ku & (np.floor(XX) % 3 == 0) & (np.floor(YY) % 3 == 0)
    m.alb[kr] = lin("#A9C3C8")
    m.alb[(r2 < 2.25) & (r2 > 2.25 - d1)] = lin("#7D929C")
    m.mokre[ku] = 0

    # --- kadlub sztywny
    m.maluj(szt, "#59676B", 0)
    m.wn = szt.copy()
    m.mokre[szt] = 0
    SC = {"torp": ("#66736F", "#3C5552"), "cen": ("#54656F", "#2E4553"), "zal": ("#8A7A62", "#5B4A3A"), "rak": ("#4C5A66", "#33414D"),
          "rea": ("#5B6670", "#3D4853"), "masz": ("#6A6F66", "#41504A"), "ster": ("#5A6569", "#37454A"), "zeza": ("#39454A", "#2A3438")}
    b0 = np.floor(XX - ox)

    def sciana(x0, x1, y0, y1, k):
        a, b = SC[k]
        mk = szt & (MX >= x0) & (MX < x1) & (MY >= y0) & (MY < y1)
        h = (y1 - MY)
        t = .86 + .22 * szum(XX * .08, YY * .35)
        t = t - .22 * (b0 % max(5, int(round(s * 1.0))) == 0) + .10 * (b0 % max(5, int(round(s * 1.0))) == 1)
        low = mk & (h < 1.25)
        m.maluj(mk, a, 0, ton=t)
        m.maluj(low, b, 0, ton=t)
        lis = mk & (np.abs(h - 1.25) < .5 / s)
        m.alb[lis] *= .55
    sciana(8, 21, -6, -1.2, "torp"); sciana(8, 21, -1.2, 3.3, "torp"); sciana(8, 21, 3.3, 6, "zeza")
    sciana(21, 38, -6, -1.9, "cen"); sciana(21, 38, -1.9, 1.4, "zal"); sciana(21, 38, 1.4, 3.9, "torp"); sciana(21, 38, 3.9, 6, "zeza")
    sciana(38, 64.4, -6, 4.95, "rak"); sciana(38, 64.4, 4.95, 6, "zeza")
    sciana(64.4, 75, -6, 6, "rea")
    sciana(75, 88, -6, 4.2, "masz"); sciana(75, 88, 4.2, 6, "zeza")
    sciana(88, 94, -6, 6, "ster")

    def poklad(x0, x1, y):
        b = q.pr(x0, y, x1 - x0, .2)
        n = 1 if maly else 2
        mk = q.mp((b[0], b[1], b[2], b[1] + n)) & szt
        m.maluj(mk, "#4B575F", .5)
        t = mk & ~np.roll(mk, 1, 0)
        m.alb[t] = lin("#93A2A8")
        m.ny[t] = -1

    B = q
    W = lambda x, y, c, **k: B.lampa(x, y, c, k.get("moc", 2.4) * swiatla, k.get("zas", 5.2), k.get("sz", 1.1), k.get("zar", 3.2))
    BIALA, CIEPLA, CZERW, NIEB, SOD = "#E8F0E6", "#FFD9A0", "#FF4A38", "#8FD0FF", "#FFB45E"

    # --- przedzial torpedowy
    for y in (-3.4, -2.2):
        x0 = float(np.interp(y, [-3.4, -2.2], [2.9, 2.1]))
        B.walec(x0, y - .42, 12.0 - x0, .84, "#8B989E", blok=.3)
        B.pudlo(11.5, y - .55, .55, 1.1, "#C9A24A")
        B.dioda(12.3, y - .3, "#58F08A")
    poklad(8, 21, -1.2); poklad(8, 21, 3.3)
    for i, y in enumerate((-3.4, -2.2, .1, 1.25, 2.4)):
        x0 = 12.9 if i < 2 else 11.8
        B.walec(x0, y - .3, 6.2, .62, "#6E8B57", konce=.25)
        B.walec(x0, y - .3, .9, .62, "#D9772F", konce=.35)
        B.pudlo(x0 + 6.2, y - .3, .35, .62, "#B08A3E", rant=False)
        for u in (1.7, 4.6):
            B.pudlo(x0 + u, y + .3, .2, .5, "#3A464C", rant=False)
    B.pudlo(19.5, -4.4, 1.1, 3.2, "#48605C"); B.dioda(19.9, -3.9, "#58F08A"); B.dioda(20.2, -3.9, "#FFB45E")
    B.czlowiek(9.6, 3.3); B.czlowiek(18.9, 3.3, "#5A6B45", True)
    W(12.5, -5.2, BIALA); W(17.3, -5.3, BIALA); W(12.6, -.85, CIEPLA); W(17.6, -.85, CIEPLA)
    B.walec(10.8, 3.75, 8.4, 1.1, "#56666E", konce=.4)

    # --- centrala, kajuty, sprzet, akumulatory
    poklad(21, 38, -1.9); poklad(21, 38, 1.4); poklad(21, 38, 3.9)
    for i, x in enumerate((22.0, 24.0, 32.4, 34.6)):
        B.pudlo(x, -3.2, 1.35, 1.3, "#2F3F4B")
        B.ekran(x + .15, -4.35, 1.1, .95, ("#36D6C8", "#4DB8FF", "#5FE08A", "#36D6C8")[i], 1.5, i * 9)
        B.czlowiek(x + (1.75 if i < 2 else -.75), -1.9, "#27406E", i < 2, True)
    B.pudlo(36.3, -4.6, 1.3, 2.7, "#33454F")
    for k in range(5):
        B.dioda(36.6 + .3 * (k % 3), -4.2 + .45 * (k // 2), ("#58F08A", "#FFB45E", "#58F08A", "#FF5A4A", "#58F08A")[k])
    B.walec(28.35, -5.4, .55, 2.6, "#A7B3B8", True); B.pudlo(28.1, -3.7, 1.05, .55, "#D3B25A")
    B.czlowiek(29.35, -1.9, "#1F2E55", True, czapka="#E8ECEF")
    B.walec(30.0, -o.R, 1.4, 1.3, "#7F929E", True)
    W(23.2, -5.25, CZERW, moc=1.9, zar=2.4); W(26.2, -5.25, NIEB, moc=1.5); W(33.0, -5.25, NIEB, moc=1.5); W(36.4, -5.25, CZERW, moc=1.9, zar=2.4)
    for x in (21.9, 24.4, 26.9):
        for i, y in enumerate((-1.25, -.25, .75)):
            B.pudlo(x, y + .28, 2.1, .3, ("#B7543F", "#4E78A8", "#B7543F")[(i + int(x)) % 3])
            B.pudlo(x, y + .08, .45, .28, "#E6E2D4", rant=False)
        for u in (0, 2.05):
            B.rura([(x + u, -1.7), (x + u, 1.35)], "#59493A")
    W(25, -1.62, CIEPLA, moc=2.0); W(32.4, -1.62, CIEPLA, moc=2.6)
    B.pudlo(30.3, .35, 3.4, .22, "#C79A62", rant=False); B.rura([(31.9, .5), (31.9, 1.3)], "#59493A")
    B.czlowiek(30.0, 1.4, "#8A3B32", False, True); B.czlowiek(34.3, 1.4, "#E3E3DA", True, True)
    B.pudlo(35.4, -1.2, 2.2, 2.6, "#8D9A9C"); B.dioda(35.8, -.7, "#FFB45E")
    B.ekran(36.0, -.6, .9, .6, "#FFC46A", .9)
    for x in (21.9, 23.5, 25.1):
        B.walec(x, 1.8, 1.25, 2.05, "#7F93A0", True, konce=.5); B.pudlo(x, 2.25, 1.25, .3, "#FFD23F", rant=False)
    B.pudlo(27.6, 2.2, 2.6, 1.7, "#4D6B66"); B.walec(28.0, 2.5, 1.6, .9, "#7E98A0")
    B.pudlo(31.3, 1.9, 2.0, 2.0, "#5D5140"); B.pudlo(33.5, 2.4, 1.6, 1.5, "#6D604B"); B.pudlo(35.4, 1.8, 2.0, 2.1, "#4C5C62")
    W(26.7, 1.65, BIALA, moc=1.5); W(33.2, 1.65, BIALA, moc=1.5)
    for k in range(12):
        B.pudlo(22.0 + k * 1.28, 4.3, 1.0, 1.0, "#2F3A44"); B.pudlo(22.25 + k * 1.28, 4.1, .5, .25, "#D9A92E", rant=False)
        B.dioda(22.9 + k * 1.28, 4.8, "#58F08A", 1.2)

    # --- przedzial rakietowy
    poklad(38, 64.4, 4.95)
    for i, x in enumerate(o.RURY):
        t = float(o.gora(x)) + .1
        sc = B.pr(x - o.RURA_R, t, 2 * o.RURA_R, o.RURA_DOL - t)
        mk = B.mp(sc)
        u = (XX + .5 - sc[0]) / (sc[2] - sc[0]) * 2 - 1
        m.maluj(mk, "#16222B", .02, ton=1.3 - .6 * u * u)
        m.wn |= mk
        m.mokre[mk] = 1 if i in zalane else 0
        g = 1 if maly else 2
        for a, b, c, d in ((sc[0], sc[1], sc[0] + g, sc[3]), (sc[2] - g, sc[1], sc[2], sc[3]), (sc[0], sc[3] - g, sc[2], sc[3])):
            m.maluj(B.mp((a, b, c, d)), "#8295A1", .6)
            m.mokre[b:d, a:c] = 0
        m.alb[sc[1]:sc[3], sc[0]] = lin("#A9BAC3"); m.alb[sc[1]:sc[3], sc[2] - 1] = lin("#5C6E7A")
        # pokrywa
        f = wlazy[i]
        if f > .5:
            b = B.pudlo(x + o.RURA_R - .15, t - 2.7, .62, 2.75, "#DCE6EA", .5, wmin=3 if maly else 2)
            m.ciety[B.mp(b)] = True
            m.mokre[B.mp(b)] = 0
        else:
            B.pudlo(x - 1.42, t - .5, 2.84, .55, "#8EA2AE", .6)
            m.mokre[B.mp(B.pr(x - 1.42, t - .5, 2.84, .55))] = 0
        if i not in brak:
            rakieta(B, x, t + 1.0, i)
        # generator gazu na dnie rury
        B.pudlo(x - .55, o.RURA_DOL - .95, 1.1, .65, "#C98A2E", .1)
        B.dioda(x, 5.05, "#58F08A" if i not in brak else "#FF5A4A", 2.0)
        rm = B.mp(sc)
        m.dod[rm] = (.62 + .22 * np.cos((MY[rm] - 1.0) / 2.9 * np.pi)) * swiatla
    for x in [38.55] + [(a + b) / 2 for a, b in zip(o.RURY, o.RURY[1:])] + [63.8]:
        B.rura([(x, -5.3), (x, 4.7)], "#C98A2E", 1)
        W(x, -5.35, SOD, moc=1.0, sz=.3, zas=6)
        m.lampa(B.X(x), B.Y(1.0), lin(SOD), .5 * swiatla, 4 * s)

    # --- reaktor
    B.pudlo(65.3, -4.5, 8.9, 9.3, "#7C878C", .6)
    ib = B.pr(66.0, -3.8, 7.5, 7.9)
    ik = B.mp(ib)
    m.maluj(ik, "#39444E", 0, ton=.85 + .25 * szum(XX * .1, YY * .1) - .15 * (b0 % 6 == 0))
    wo = ik & (MY > 2.6)
    m.maluj(wo, "#1F6FA8", .0); m.mokre[wo] = .6
    pasy = B.mp(B.pr(65.3, -4.5, 8.9, .55))
    m.alb[pasy] = np.where((np.floor((XX + YY) / 3) % 2 == 0)[pasy][:, None], lin("#D9A92E"), lin("#22272B"))
    B.walec(70.75, -3.3, 1.95, 5.9, "#9AA7AC", True, konce=.9)
    B.rura([(69.0, .0), (70.9, .0)], "#D8553A", max(1, int(s * .4)))
    B.rura([(69.0, 1.9), (70.9, 1.9)], "#3D86C8", max(1, int(s * .4)))
    B.walec(66.75, -2.2, 2.6, 5.7, "#8E9BA2", True, konce=1.2)
    w0 = B.pr(67.05, -1.5, 2.0, 4.4)
    wm = B.mp(w0)
    m.maluj(wm, "#1C5E9A", 0)
    for k in range(4 if not maly else 3):
        xk = 67.25 + k * (.45 if not maly else .6)
        B.rura([(xk, .7), (xk, 2.6)], "#C7D6DC"); B.rura([(xk, -3.2), (xk, .6)], "#E0B23C")
    d = np.hypot((MX - 68.05) / .9, (MY - 1.7) / 1.1)
    m.em[wm] += (lin("#2FA0FF")[None] * (2.4 * np.exp(-d * .9) * swiatla)[wm][:, None])
    m.lampa(B.X(68.05), B.Y(1.6), lin("#3AA0FF"), 2.6 * swiatla, 6 * s)
    B.walec(69.75, -3.4, .8, 2.0, "#A9775A", True, konce=.4)
    W(68.0, -3.7, BIALA, moc=1.5, zas=4.5); W(72.6, -3.7, BIALA, moc=1.5, zas=4.5)
    st = max(1, int(s * .4))
    B.rura([(71.7, -5.0), (71.7, -3.2)], "#B9C4C8", st); B.rura([(71.7, -5.0), (77.4, -5.0)], "#B9C4C8", st); B.rura([(77.4, -5.0), (77.4, -2.6)], "#B9C4C8", st)
    B.czlowiek(64.6, 5.6, "#D9D9CF") if False else None

    # --- maszynownia
    poklad(75, 88, 4.2)
    for a, b in ((76.0, -1.0), (79.0, -1.0)):
        B.rura([(a + .6, -.6), (a + .6, .8)], "#6F7E86", st)
    mk = m.maska(B.P([(76.0, -2.9), (79.9, -4.0), (79.9, -.1), (76.0, -1.2)]))
    t = (MY + 2.05) / (.9 + 1.1 * (MX - 76.0) / 3.9)
    paski = ((np.floor(XX) % max(3, int(s * .55))) == 0)
    m.maluj(mk, "#5E8A7E", .2, (0 * t, np.clip(t, -1, 1)), ton=np.clip(1.2 - .7 * np.abs(t + .25) ** 1.8, .3, 1.3) * (1 - .35 * paski))
    B.walec(79.9, -2.35, .9, .55, "#C9D2D4")
    B.walec(80.6, -3.4, 2.9, 2.6, "#B8743A"); B.pudlo(80.6, -3.4, .4, 2.6, "#7E4B22", rant=False); B.pudlo(83.1, -3.4, .4, 2.6, "#7E4B22", rant=False)
    kb = B.pudlo(75.7, .8, 6.6, 3.3, "#6E8288", .3)
    ib = B.pr(76.0, 1.1, 6.0, 2.7); im = B.mp(ib)
    m.maluj(im, "#243640", 0)
    wo = im & (MY > 2.5); m.maluj(wo, "#1F6FA8", 0); m.mokre[wo] = .6
    for yy in (1.5, 2.1):
        B.rura([(76.2, yy), (81.8, yy)], "#7FB4C8")
    B.pudlo(84.0, -2.5, 3.0, 4.2, "#4F7470", .3)
    r3 = np.hypot(MX - 85.5, MY + .35)
    m.maluj(r3 < 1.15, "#A9B4B6", .1, ton=1.1 - .35 * (np.floor(np.arctan2(MY + .35, MX - 85.5) * 8) % 2))
    m.maluj(r3 < .4, "#D9A92E", .1)
    for y in (2.2,):
        B.walec(83.4, y, 3.6, 1.5, "#5C7C90", konce=.5); B.dioda(83.9, y + .5, "#58F08A")
    B.czlowiek(82.55, 4.2, "#C98A2E", False) if s >= 5 else B.czlowiek(82.55, 4.2, "#C98A2E")
    ya, yb = -.35, float(o.os_(101))
    pas = np.abs(MY - (ya + (yb - ya) * (MX - 87) / 14)) < .24
    m.maluj(pas & (MX > 87) & (MX < 101.2), "#C9D2D4", .1, ton=1.25 - 1.2 * np.abs(MY - (ya + (yb - ya) * (MX - 87) / 14)))
    m.mokre[pas & (MX > 87) & (MX < 101.2)] = 0
    for x in (77.5, 81.6, 85.6):
        W(x, -5.2 if x < 80 else -4.9 if x < 84 else -4.2, SOD, moc=2.3)
    W(79, .25, SOD, moc=.7, sz=.6); W(84.8, 1.95, SOD, moc=1.2, sz=.8)
    # --- rufa: lozysko, sterowanie
    B.pudlo(89.2, -1.5, 1.4, 2.1, "#7E8C92"); B.walec(91.0, -1.9, 1.6, .7, "#C98A2E", konce=.3)
    W(90.6, -2.9, CIEPLA, moc=1.6, sz=.7)
    st_ = m.maska(B.P(o.ster_glebokosci())) & (MX > 93.4)
    m.maluj(st_, "#51626E", .2); m.mokre[st_] = 0; m.alb[st_ & ~np.roll(st_, 1, 0)] = lin("#93A7B2"); m.ny[st_ & ~np.roll(st_, 1, 0)] = -1
    sk = m.maska(B.P(o.ster_kioskowy()))
    m.maluj(sk, "#56687A", .2); m.mokre[sk] = 0; m.alb[sk & ~np.roll(sk, 1, 0)] = lin("#A9BAC3"); m.ny[sk & ~np.roll(sk, 1, 0)] = -1

    # --- grodzie i sciana kadluba sztywnego (na wierzchu)
    # sciana ma stala grubosc liczona wzdluz normalnej
    ds = ndi.distance_transform_edt(szt)
    gr = 1.5 if maly else 2.3
    sc = szt & (ds <= gr)
    rury = np.zeros_like(szt)
    for x in o.RURY:
        rury |= np.abs(MX - x) < o.RURA_R
    sc_ = sc & ~(rury & (MY < 0))
    m.maluj(sc_, "#9AACB7", .8)
    m.ciety[sc_] = True
    m.alb[sc_ & (ds <= 1.2)] = lin("#D3DEE4")
    m.ny[sc_ & (MY < os)] = -.6
    for g in o.GRODZIE:
        b = B.pr(g - .15, -8, .3, 16)
        n = 1 if maly else 2
        mk = B.mp((b[0], b[1], b[0] + n, b[3])) & szt
        m.maluj(mk, "#8295A1", .8)
        m.ciety[mk] = True
        m.alb[mk & (XX.astype(int) == b[0])] = lin("#C2D0D8")
        if g not in (38.0, 64.4) and not maly:       # drzwi wodoszczelne
            yd = {21.0: 3.3, 75.0: 4.2, 88.0: 2.0}.get(g, 0)
            dr = B.mp((b[0], int(B.Y(yd - 1.9)), b[0] + n, int(B.Y(yd - .2))))
            m.alb[dr] = lin("#D9A92E")
    # przewody pod sufitem: powietrze (zolte), hydraulika (czerwona)
    if not maly:
        for k, (c, dy) in enumerate((("#D9A92E", .55), ("#A8483A", .85))):
            for x0, x1 in ((12.4, 20.8), (21.4, 37.8), (75.5, 87.6)):
                yy = float(o.os_(x0)) - o.RS + dy
                mk = (np.abs(XX + .5 - (B.X(x0) + B.X(x1)) / 2) < (x1 - x0) / 2 * s) & (np.abs(MY - (os - rs + dy)) < .5 / s) & szt
                m.maluj(mk, c, 0)
    return q


def rakieta(B, x, t, i=0, dl=o.RAK_L, r=o.RAK_R):
    """Biala rakieta z czarnym pasem i pomaranczowym noskiem; pionowy walec."""
    m = B.m
    mk = m.maska(B.P(o.rakieta(x, t, r, dl)))
    u = (B.MX - x) / r
    v = B.MY - t
    ton = np.clip(1.12 - .62 * np.abs(u + .3) ** 1.7, .3, 1.2)
    m.maluj(mk, "#E4E6DE", .25, (np.clip(u, -1, 1), 0 * u), .03, ton)
    m.wn |= mk
    m.mokre[mk] = 0
    for a, b, c in ((-.1, 1.35, "#E2602C"), (3.2, 3.4, "#59636E"), (5.2, 5.6, "#2A333D"), (8.6, 8.8, "#59636E"), (dl - .6, dl + .1, "#59636E")):
        z = mk & (v >= a) & (v < b)
        m.alb[z] = lin(c) * ton[z][:, None]
    z = mk & (v > 6.4) & (v < 7.6) & (np.abs(u) < .35)
    m.alb[z] = lin("#C93B34") * ton[z][:, None]
    return mk
