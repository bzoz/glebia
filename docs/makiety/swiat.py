"""Swiat pikselowy makiet: 960x540 pikseli swiata, kazdy to 2x2 piksele ekranu.
Mapy jak w shaderze: kolor (alb), zar (em), przeslona swiatla (blok), nachylenie (nx, ny). Barwy liniowe, HDR, 1.0 = biel papieru."""
import math
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi
from scipy.fft import dctn, idctn
import okret as o

SW, SH = 960, 540
YY, XX = np.mgrid[0:SH, 0:SW].astype(np.float32)
PIX = np.stack([XX, YY], -1)


def lin(c):
    """Hex albo trojka sRGB 0..1 -> liniowe."""
    if isinstance(c, str):
        c = c.lstrip("#")
        c = [int(c[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    c = np.asarray(c, np.float32)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4).astype(np.float32)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def lum(c):
    return c[..., 0] * 0.2126 + c[..., 1] * 0.7152 + c[..., 2] * 0.0722


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


_TAB = np.random.default_rng(7).random((1024, 1024), np.float32)


def ht(x, y):
    """Skrot 0..1 z tablicy 1024x1024 (w shaderze: zwykly hash(vec2f))."""
    return _TAB[np.asarray(np.floor(y)).astype(np.int32) & 1023, np.asarray(np.floor(x)).astype(np.int32) & 1023]


def szum(x, y):
    """Szum wartosci, 0..1."""
    xi, yi = np.floor(x), np.floor(y)
    fx, fy = x - xi, y - yi
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b, c, d = ht(xi, yi), ht(xi + 1, yi), ht(xi, yi + 1), ht(xi + 1, yi + 1)
    return ((a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy).astype(np.float32)


def fbm(x, y, n=4):
    v, a = 0, 0.5
    for k in range(n):
        v = v + a * szum(x, y)
        x, y, a = x * 2.03 + 17.1, y * 2.03 + 9.7, a * 0.5
    return v / (1 - 0.5 ** n)


HS = ht(XX, YY)          # ziarno: jedna wartosc na piksel

BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], np.float32) / 16 + 1 / 32
BAY = BAYER[(YY.astype(int) & 3), (XX.astype(int) & 3)]


def pasma(v, n, k=0.35, bay=None):
    """Schodki tonalne, raster 4x4 tylko na waskiej granicy miedzy tonami."""
    b = BAY if bay is None else bay
    return np.floor(v * n + 0.5 + (b - 0.5) * k) / n


def rampa(t, stops):
    """Rampa barw interpolowana w sRGB, zwraca liniowe."""
    xs = [s[0] for s in stops]
    cs = np.array([[int(s[1][i:i + 2], 16) / 255 for i in (1, 3, 5)] for s in stops])
    return lin(np.stack([np.interp(t, xs, cs[:, i]) for i in range(3)], -1))


WODA = [(0, "#3FB4BC"), (6, "#2894A6"), (18, "#176F8C"), (40, "#0D4A6B"), (80, "#082E4C"), (160, "#051A30"), (400, "#020A16")]


class Mapy:
    def __init__(self):
        self.alb = np.zeros((SH, SW, 3), np.float32)
        self.em = np.zeros((SH, SW, 3), np.float32)
        self.kryje = np.zeros((SH, SW), np.float32)     # czy jest tu material (inaczej morze lub niebo)
        self.blok = np.zeros((SH, SW), np.float32)      # ile swiatla zabiera piksel
        self.nx = np.zeros((SH, SW), np.float32)
        self.ny = np.zeros((SH, SW), np.float32)
        self.wn = np.zeros((SH, SW), bool)              # wnetrze kadluba sztywnego: slonce tu nie dochodzi
        self.ciety = np.zeros((SH, SW), bool)           # stal w przekroju: zawsze czytelna, swieci wlasnym minimum
        self.mokre = np.zeros((SH, SW), np.float32)     # woda w zbiornikach
        self.dod = np.zeros((SH, SW), np.float32)       # rownomierne swiatlo dodane (wyrzutnie)
        self.lampy = []                                 # (x, y, kolor, moc, zasieg)

    def maska(self, pts):
        im = Image.new("1", (SW, SH), 0)
        ImageDraw.Draw(im).polygon([(float(x), float(y)) for x, y in pts], fill=1)
        return np.array(im)

    def maluj(self, m, c, blok=0.0, n=None, szorstko=0.06, ton=None):
        c = lin(c) if isinstance(c, str) else c
        z = 1 + szorstko * (HS[m] - 0.5) * 2
        if ton is not None:
            z = z * ton[m]
        self.alb[m] = (c if c.ndim == 1 else c[m]) * z[:, None]
        self.kryje[m] = 1
        self.em[m] = 0
        self.ciety[m] = False
        self.dod[m] = 0
        self.blok[m] = blok
        self.nx[m] = 0 if n is None else (n[0][m] if np.ndim(n[0]) else n[0])
        self.ny[m] = 0 if n is None else (n[1][m] if np.ndim(n[1]) else n[1])

    def swiec(self, m, c, moc=1.0):
        self.em[m] = lin(c) * moc

    def lampa(self, x, y, c, moc, zasieg):
        self.lampy.append((x, y, lin(c) if isinstance(c, str) else c, moc, zasieg))


def swiatlo(m):
    """Swiatla punktowe z cieniem: krok po kroku od piksela do lampy przez mape przeslony."""
    L = np.zeros((SH, SW, 3), np.float32)
    kx, ky = np.zeros((SH, SW), np.float32), np.zeros((SH, SW), np.float32)
    for x, y, c, moc, r in m.lampy:
        x0, x1, y0, y1 = max(0, int(x - r)), min(SW, int(x + r) + 1), max(0, int(y - r)), min(SH, int(y + r) + 1)
        if x0 >= x1 or y0 >= y1:
            continue
        px, py = XX[y0:y1, x0:x1], YY[y0:y1, x0:x1]
        dx, dy = x - px, y - py
        d = np.sqrt(dx * dx + dy * dy)
        n = int(min(96, max(12, r * 0.7)))
        tr = np.zeros_like(d)
        for k in range(1, n):
            t = k / n
            tr += m.blok[np.clip(np.rint(py + dy * t), 0, SH - 1).astype(int), np.clip(np.rint(px + dx * t), 0, SW - 1).astype(int)]
        vis = np.exp(-tr * d / n * 1.1)
        f = moc * vis * np.clip(1 - (d / r) ** 2, 0, 1) ** 2 / (1 + (d / (0.16 * r + 1)) ** 1.6)
        L[y0:y1, x0:x1] += f[..., None] * c
        w = f * float(lum(c)) / (d + 1)
        kx[y0:y1, x0:x1] += w * dx
        ky[y0:y1, x0:x1] += w * dy
    s = lum(L) + 1e-3
    return L, kx / s, ky / s


def ton_swiatla(l, n=3.0):
    """Schodki w skali logarytmicznej: n tonow na podwojenie jasnosci."""
    j = np.maximum(lum(l), 0.004)
    return l * (np.exp2(pasma(np.log2(j), n, 0.8)) / j)[..., None]


def poswiata(c, prog=0.85):
    j = np.minimum(np.maximum(c - prog, 0), 6.0)
    out = 0
    for s, w in ((1.5, .30), (4, .28), (11, .22), (30, .20)):
        out = out + w * np.stack([ndi.gaussian_filter(j[..., i], s) for i in range(3)], -1)
    return out


def ramie(c):
    k = 0.5
    return np.where(c <= k, c, k + (1 - k) * (1 - np.exp(-(c - k) / (1 - k))))


def na_ekran(col, bloom=0.42, winieta=0.35, cx=.5, cy=.5):
    """Obraz ostry w pikselach swiata + gladka poswiata w rozdzielczosci ekranu."""
    b = poswiata(col)
    duzy = np.repeat(np.repeat(col, 2, 0), 2, 1)
    gl = np.stack([ndi.zoom(b[..., i], 2, order=1) for i in range(3)], -1)
    v, u = np.mgrid[0:SH * 2, 0:SW * 2]
    q = (u / (SW * 2) - cx) ** 2 + (v / (SH * 2) - cy) ** 2
    out = ramie((duzy + gl * bloom) * (1 - winieta * q)[..., None])
    return Image.fromarray((srgb(out) * 255 + 0.5).astype(np.uint8))


# --- gaz: maly plyn 2D (dym, para), jak w Elektrowni ------------------------------------------------------------------

class Gaz:
    """Pola na prostokacie h x w: predkosc, gestosc dymu, zar. Sciany pelne, cisnienie z kosinusow."""

    def __init__(self, h, w):
        self.h, self.w = h, w
        self.u = np.zeros((h, w), np.float32)
        self.v = np.zeros((h, w), np.float32)
        self.q = np.zeros((3, h, w), np.float32)        # dym, zar, para
        self.Y, self.X = np.mgrid[0:h, 0:w].astype(np.float32)
        kx, ky = np.cos(np.pi * np.arange(w) / w), np.cos(np.pi * np.arange(h) / h)
        self.lap = 2 * kx[None] + 2 * ky[:, None] - 4
        self.lap[0, 0] = 1

    def krok(self, dt, wypor=0.0, wir=0.25, gas=(0.998, 0.93, 0.996), tlum=0.999, wiatr=None):
        bx, by = self.X - self.u * dt, self.Y - self.v * dt
        f = lambda a: ndi.map_coordinates(a, [by, bx], order=1, mode="nearest")
        self.u, self.v = f(self.u) * tlum, f(self.v) * tlum
        for i in range(3):
            self.q[i] = f(self.q[i]) * gas[i] ** dt
        self.v -= dt * wypor * (self.q[1] * 1.0 + self.q[2] * 0.12 + self.q[0] * 0.03)
        w = np.gradient(self.v, axis=1) - np.gradient(self.u, axis=0)
        gy, gx = np.gradient(np.abs(w))
        n = np.sqrt(gx * gx + gy * gy) + 1e-3
        self.u += dt * wir * gy / n * w
        self.v -= dt * wir * gx / n * w
        self.u[:, 0] = self.u[:, -1] = 0
        self.v[0] = self.v[-1] = 0
        div = np.gradient(self.u, axis=1) + np.gradient(self.v, axis=0)
        p = dctn(div, type=2, norm="ortho") / self.lap
        p[0, 0] = 0
        p = idctn(p, type=2, norm="ortho").astype(np.float32)
        self.u -= np.gradient(p, axis=1)
        self.v -= np.gradient(p, axis=0)
        if wiatr is not None:
            self.u += dt * 0.02 * (wiatr - self.u)
