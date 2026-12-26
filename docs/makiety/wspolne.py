"""Wspolne narzedzia makiet: paleta, plotno wektorowe z wygladzaniem, napisy Barlow, elementy interfejsu."""
from pathlib import Path
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFont

TU = Path(__file__).resolve().parent
FONT = TU.parent.parent / "assets" / "font"
W, H = 1920, 1080
GORA, LEWY, PRAWY = 54, 225, 278          # pasek gorny, panele boczne
POLE = (LEWY, GORA, W - PRAWY, H)         # srodek ekranu
SS = 3


def hx(s):
    s = s.lstrip("#")
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))


# Interfejs: ekrany projektowe (niebieska kalka) i ekran proby (granat).
KALKA = dict(tlo="#1D4C9E", siatka="#3363B4", siatka2="#5C86CC", panel="#17408A", glebia="#123472", brzeg="#3D68B4",
             tekst="#F1F5FF", cichy="#A9C0EA", pelny="#2A5DB4", pelny2="#3B6CC4")
NOC = dict(panel="#101F3F", glebia="#0B1730", brzeg="#263A63", tekst="#EEF3FC", cichy="#93A5C6")
AKCENT, CZERWIEN, ZIELEN, TUSZ, CYJAN = "#FFD23F", "#E5484D", "#5FD6A0", "#0B1730", "#63D2E0"

_f = {}


def font(rozmiar, waga="Medium"):
    k = (rozmiar, waga)
    if k not in _f:
        _f[k] = ImageFont.truetype(str(FONT / f"Barlow-{waga}.ttf"), rozmiar)
    return _f[k]


class Plotno:
    """Ksztalty w pikselach ekranu, rysowane w 3x i zmniejszane; napisy ostre, w 1x, zawsze na wierzchu."""

    def __init__(self, tlo):
        if isinstance(tlo, str):
            self.im = Image.new("RGB", (W * SS, H * SS), hx(tlo))
        else:
            self.im = tlo.convert("RGB").resize((W * SS, H * SS), Image.NEAREST)
        self.d = ImageDraw.Draw(self.im, "RGBA")
        self.napisy = []

    @staticmethod
    def k(c, a=1.0):
        return hx(c) + (int(round(a * 255)),)

    def _p(self, pts):
        return [(x * SS, y * SS) for x, y in pts]

    def poly(self, pts, fill=None, a=1.0, line=None, w=1.5, la=1.0):
        p = self._p(pts)
        if fill:
            self.d.polygon(p, fill=self.k(fill, a))
        if line:
            self.linia(pts + [pts[0], pts[1]], line, w, la)

    def linia(self, pts, c, w=1.5, a=1.0):
        self.d.line(self._p(pts), fill=self.k(c, a), width=max(1, int(round(w * SS))), joint="curve")

    def kreski(self, p0, p1, c, w=1.2, a=1.0, wzor=(5, 4)):
        L = math.dist(p0, p1)
        if L < 1:
            return
        dx, dy = (p1[0] - p0[0]) / L, (p1[1] - p0[1]) / L
        t, i = 0.0, 0
        while t < L:
            e = min(L, t + wzor[i % len(wzor)])
            if i % 2 == 0:
                self.linia([(p0[0] + dx * t, p0[1] + dy * t), (p0[0] + dx * e, p0[1] + dy * e)], c, w, a)
            t, i = e, i + 1

    def rect(self, x, y, w, h, r=0, fill=None, a=1.0, line=None, lw=1.5, la=1.0):
        b = [x * SS, y * SS, (x + w) * SS - 1, (y + h) * SS - 1]
        if fill:
            self.d.rounded_rectangle(b, r * SS, fill=self.k(fill, a))
        if line:
            self.d.rounded_rectangle(b, r * SS, outline=self.k(line, la), width=max(1, int(round(lw * SS))))

    def kolo(self, x, y, r, fill=None, a=1.0, line=None, lw=1.5, la=1.0):
        b = [(x - r) * SS, (y - r) * SS, (x + r) * SS, (y + r) * SS]
        if fill:
            self.d.ellipse(b, fill=self.k(fill, a))
        if line:
            self.d.ellipse(b, outline=self.k(line, la), width=max(1, int(round(lw * SS))))

    def tekst(self, x, y, s, c, rozmiar=14, waga="Medium", kotwica="lm", a=1.0):
        self.napisy.append((x, y, s, c, rozmiar, waga, kotwica, a))

    def szer(self, s, rozmiar=14, waga="Medium"):
        return font(rozmiar, waga).getlength(s)

    def gotowe(self):
        im = self.im.resize((W, H), Image.BOX)
        d = ImageDraw.Draw(im, "RGBA")
        for x, y, s, c, r, w, k, a in self.napisy:
            d.text((x, y), s, font=font(r, w), fill=self.k(c, a), anchor=k)
        return im


# --- elementy interfejsu ---------------------------------------------------------------------------------------------

def przycisk(p, x, y, w, h, s, pal, wlaczony=False, rozmiar=14, waga="SemiBold"):
    if wlaczony:
        p.rect(x, y, w, h, 4, AKCENT)
        p.tekst(x + w / 2, y + h / 2, s, TUSZ, rozmiar, waga, "mm")
    else:
        p.rect(x, y, w, h, 4, pal["glebia"], line=pal["brzeg"], lw=1.3)
        p.tekst(x + w / 2, y + h / 2, s, pal["tekst"], rozmiar, waga, "mm")


def przelacznik(p, x, y, on, pal):
    p.rect(x, y, 32, 18, 9, AKCENT if on else pal["brzeg"])
    p.kolo(x + (23 if on else 9), y + 9, 6, TUSZ if on else pal["cichy"])


def pasek_gorny(p, pal, ekran, nazwa, prawo=()):
    p.rect(0, 0, W, GORA, 0, pal["panel"])
    p.tekst(24, 28, "Głębina", pal["tekst"], 21, "SemiBold")
    p.tekst(112, 29, nazwa, pal["cichy"], 16, "Regular")
    x = 112 + p.szer(nazwa, 16, "Regular") + 18
    przycisk(p, x, 13, 76, 28, "Okręty", pal)
    zak = ["Projekt", "Rakieta", "Próba", "Zlecenia"]
    sz, x0 = 104, W / 2 - 208
    p.rect(x0, 11, sz * 4, 33, 16, pal["glebia"])
    for i, z in enumerate(zak):
        on = z == ekran
        if on:
            p.rect(x0 + i * sz, 11, sz, 33, 16, AKCENT)
        p.tekst(x0 + i * sz + sz / 2, 28, z, TUSZ if on else pal["tekst"], 15, "SemiBold", "mm")
    przycisk(p, W - 58, 13, 40, 28, "EN", pal)
    x = W - 74
    for s, c in prawo:
        p.tekst(x, 28, s, c, 15, "Medium", "rm")
        x -= p.szer(s, 15) + 22


def panele(p, pal):
    p.rect(0, GORA, LEWY, H - GORA, 0, pal["panel"])
    p.rect(W - PRAWY, GORA, PRAWY, H - GORA, 0, pal["panel"])


def siatka(p, x0, y0, x1, y1, ox, oy, krok, co=5):
    """Papier milimetrowy: co piata linia mocniejsza."""
    i = math.ceil((x0 - ox) / krok)
    while ox + i * krok < x1:
        g = i % co == 0
        p.linia([(ox + i * krok, y0), (ox + i * krok, y1)], KALKA["siatka2" if g else "siatka"], 1, 0.55 if g else 0.5)
        i += 1
    i = math.ceil((y0 - oy) / krok)
    while oy + i * krok < y1:
        g = i % co == 0
        p.linia([(x0, oy + i * krok), (x1, oy + i * krok)], KALKA["siatka2" if g else "siatka"], 1, 0.55 if g else 0.5)
        i += 1


def plakietka(p, x, y, s, pal, c=None, kotwica="m"):
    w = p.szer(s, 14, "SemiBold") + 16
    if kotwica == "m":
        x -= w / 2
    p.rect(x, y - 12, w, 24, 4, pal["glebia"], 0.88, pal["brzeg"], 1.2)
    p.tekst(x + w / 2, y, s, c or pal["tekst"], 14, "SemiBold", "mm")


def lamac(s, szer, rozmiar, waga="Regular"):
    f, out, w = font(rozmiar, waga), [], ""
    for slowo in s.split():
        t = (w + " " + slowo).strip()
        if f.getlength(t) > szer and w:
            out.append(w)
            w = slowo
        else:
            w = t
    return out + [w]


def akapit(p, x, y, s, c, szer, rozmiar=14, odstep=19, waga="Regular"):
    for l in lamac(s, szer, rozmiar, waga):
        p.tekst(x, y, l, c, rozmiar, waga)
        y += odstep
    return y
