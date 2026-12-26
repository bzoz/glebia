"""Makieta (d): ekran Rakieta. Przekroj polowkowy w wyrzutni, tor lotu, wyjscie z wody, przebieg startu."""
import numpy as np
from wspolne import *
import projekt

K, BIEL = KALKA, "#F1F5FF"
SK, CX = 65.0, 500.0
Y0 = 96.0                                   # gorna krawedz rury
YR = Y0 + 1.45 * SK                         # nos rakiety
R_, RR, DL = .98, 1.28, 11.4
Y = lambda v: YR + v * SK
X = lambda u: CX + u * SK


def liczby():
    """Proste wzory, te same liczby na wykresach i w panelach."""
    g, m0 = 9.81, 30.0
    dv1 = 240 * g * math.log(m0 / (m0 - 19.6))
    dv2 = 250 * g * math.log(8.25 / (8.25 - 6.4))
    v = dv1 + dv2 - 1300
    Rz = 6371.0
    Q = (v / 1000) ** 2 / (398600 / (Rz + 60))
    fi = 2 * math.asin(Q / (2 - Q))
    gam = math.pi / 4 - fi / 4
    a = Rz / (2 - Q)
    e = math.sqrt(1 - Q * (2 - Q) * math.cos(gam) ** 2)
    th = np.linspace(-fi / 2, fi / 2, 160)
    r = a * (1 - e * e) / (1 - e * np.cos(th))
    return dict(dv1=dv1, dv2=dv2, v=v, zasieg=fi * Rz, tor=((th + fi / 2) * Rz, r - r[0]), szczyt=float(r.max() - r[0]))


def profil(v):
    n = 3.3 * R_
    v = np.asarray(v, float)
    t = np.arccos(np.clip(1 - v / n, 0, 1))
    return np.where(v < n, R_ * np.sin(np.clip(t, 0, np.pi / 2)) ** .9, R_)


def bryla(a, b, strona=0, wc=0.0, n=40):
    """Wycinek rakiety od a do b (metry od nosa); strona -1 lewa polowa, 1 prawa, 0 calosc; wc: odsuniecie od scianki."""
    vs = a + (b - a) * np.linspace(0, 1, n) ** 2 if a == 0 else np.linspace(a, b, n)       # nos: gesciej przy czubku
    r = np.maximum(profil(vs) - wc, 0)
    P = [(X(float(x)), Y(float(v))) for x, v in zip(r, vs)]
    L = [(X(-float(x)), Y(float(v))) for x, v in zip(r, vs)]
    if strona == 1:
        return P + [(X(0), Y(b)), (X(0), Y(a))]
    if strona == -1:
        return L + [(X(0), Y(b)), (X(0), Y(a))]
    return P + L[::-1]


def ciag(p, pts, c, w=1.5, a=1.0):
    p.linia(pts, c, w, a)


def silnik(p, a, b, dysza, ladunek, wybrany):
    """Prawa polowka: obudowa, ladunek paliwa z kanalem, dysza. a..b: obudowa w metrach."""
    p.poly(bryla(a, b, 1), K["pelny"], 1)
    p.poly(bryla(a + .10, b - .12, 1, .09), K["tlo"], 1, BIEL, 1)
    kan = .27
    p.rect(X(kan), Y(a + .34), (R_ - .13 - kan) * SK, (b - a - .80) * SK, 5, AKCENT if wybrany else "#8FB4EC", .95 if wybrany else .85)
    # kanal gwiazdowy: linie na paliwie
    for k in range(1, 4):
        x = X(kan + k * (R_ - .13 - kan) / 4)
        p.linia([(x, Y(a + .34) + 5), (x, Y(b - .46) - 5)], K["tlo"], 1, .35)
    p.rect(X(0), Y(a + .2), .16 * SK, .3 * SK, 2, BIEL, .95)                                 # zaplonnik
    # dysza
    g, w = b - .30, dysza
    pts = [(X(.42), Y(g)), (X(.13), Y(g + .32)), (X(.20), Y(g + .5)), (X(w), Y(g + .5 + .62)), (X(w - .06), Y(g + .5 + .62)), (X(.10), Y(g + .5)), (X(.05), Y(g + .32)), (X(.34), Y(g))]
    p.poly([(X(0), Y(g))] + [pts[k] for k in (7, 6, 5, 4)] + [(X(0), Y(g + 1.12))], K['pelny2'], 1)
    p.poly(pts, BIEL, 1)


def odnosnik(p, x, y, cel, s, op=None, prawo=True, c=BIEL, on=False):
    d = 1 if prawo else -1
    p.tekst(x, y, s, c, 14, "SemiBold" if on else "Medium", "lm" if prawo else "rm")
    if op:
        p.tekst(x, y + 17, op, K["cichy"], 12, "Regular", "lm" if prawo else "rm")
    p.linia([(x - d * 8, y), (x - d * 26, y), cel], AKCENT if on else BIEL, 1.1, .75)
    p.kolo(*cel, 2.6, AKCENT if on else BIEL)


def wyrzutnia(p):
    yd = Y(DL)                                      # dno rakiety
    yk = Y0 + 14.0 * SK
    # kadlub okretu: poszycie garbu i dno
    for a, b in ((X(-RR) - 52, X(-RR) - 8), (X(RR) + 8, X(RR) + 52)):
        p.rect(a, Y0 + 8, b - a, 15, 0, K["pelny2"], 1)
        p.linia([(a, Y0 + 8), (b, Y0 + 8)], BIEL, 1.6); p.linia([(a, Y0 + 23), (b, Y0 + 23)], BIEL, 1.1)
        p.rect(a, Y0 + 3.0 * SK, b - a, 10, 0, K["pelny2"], 1)
        p.linia([(a, Y0 + 3.0 * SK), (b, Y0 + 3.0 * SK)], BIEL, 1.1); p.linia([(a, Y0 + 3.0 * SK + 10), (b, Y0 + 3.0 * SK + 10)], BIEL, 1.1)
    # rura w przekroju
    for z in (-1, 1):
        a = X(z * RR) if z > 0 else X(-RR) - 8
        p.rect(a, Y0 + 2, 8, yk - Y0, 0, K["pelny2"], 1, BIEL, 1.3)
    p.rect(X(-RR), Y0 + 2, 2 * RR * SK, yk - Y0, 0, K["tlo"], 1)
    p.rect(X(-RR) - 8, yk, 2 * RR * SK + 16, 10, 2, K["pelny2"], 1, BIEL, 1.3)
    # pokrywa
    p.poly([(X(-RR) - 16, Y0), (X(-RR) - 12, Y0 - 12), (X(-.8), Y0 - 20), (X(.8), Y0 - 20), (X(RR) + 12, Y0 - 12), (X(RR) + 16, Y0)], K["pelny2"], 1, BIEL, 1.6)
    # woda nad membrana
    for i, yy in enumerate(np.arange(Y0 + 16, Y0 + .85 * SK, 11)):
        p.kreski((X(-RR) + 6, yy), (X(RR) - 6, yy), CYJAN, 1.1, .7, (9, 6) if i % 2 else (6, 9))
    p.d.arc([X(-RR) * SS, (Y0 + .72 * SK) * SS, X(RR) * SS, (Y0 + 1.72 * SK) * SS], 180, 360, fill=p.k(CYJAN), width=int(2.4 * SS))
    # uszczelki i amortyzatory
    for v in (3.7, 6.35, 9.6):
        for z in (-1, 1):
            a = X(R_) + 1 if z > 0 else X(-RR) + 1
            p.rect(a, Y(v), (RR - R_) * SK - 2, 9, 2, "#A9C0EA", .95)
    # generator gazu
    p.rect(X(-RR), yd + .62 * SK, 2 * RR * SK, 5, 0, K["pelny2"], 1, BIEL, 1)
    p.rect(X(-.62), yd + .72 * SK, 1.24 * SK, .36 * SK, 6, AKCENT, .95, BIEL, 1.2)
    for k in (-.95, -.75, .75, .95):
        p.linia([(X(k), yd + .60 * SK), (X(k), yd + .32 * SK)], AKCENT, 1.8)
        p.poly([(X(k) - 4, yd + .36 * SK), (X(k) + 4, yd + .36 * SK), (X(k), yd + .20 * SK)], AKCENT)


def rysunek(p):
    wyrzutnia(p)
    A = dict(ladunek=(0, 2.0), przyrzady=(2.0, 3.0), st2=(3.0, 5.15), lacznik=(5.15, 6.05), st1=(6.05, 11.0), rufa=(11.0, 11.4))
    # lewa polowka: widok z zewnatrz
    p.poly(bryla(0, DL, 0), "#DCE6F8", 1)
    p.poly(bryla(0, 1.45, -1), "#F29A6B", 1)
    for k in range(9):                                                                     # walec: ciemniej przy krawedzi
        vs = DL * np.linspace(0, 1, 120) ** 2
        r = profil(vs)
        f0, f1 = 1 - (k + 1) * .045, 1 - k * .045
        p.poly([(X(-float(x) * f0), Y(float(v))) for x, v in zip(r, vs)] + [(X(-float(x) * f1), Y(float(v))) for x, v in zip(r[::-1], vs[::-1])], "#2A4F96", .30 * (1 - k / 9))
    for v in (1.45, 2.0, 3.0, 5.15, 6.05, 11.0):
        r = float(profil(v))
        p.linia([(X(-r), Y(v)), (X(0), Y(v))], K["glebia"], 1.4, .85)
    p.poly(bryla(5.25, 5.55, -1), "#33456E", 1)
    p.poly(bryla(11.0, 11.4, -1), "#7C93C0", 1)
    p.rect(X(-.62), Y(7.6), .32 * SK, 1.5 * SK, 2, "#D8504C", 1)
    for v in (6.05, 11.0, 5.15, 3.0):
        for k in range(1, 6):
            p.kolo(X(-math.sin(k * math.pi / 13) * R_), Y(v) + 6, 1.3, "#5C78B0")
    # prawa polowka: przekroj
    p.poly(bryla(0, DL, 1), K["tlo"], 1)
    p.poly(bryla(0, 2.0, 1), K["pelny"], 1); p.poly(bryla(.14, 1.95, 1, .08), K["tlo"], 1, BIEL, 1)
    p.poly([(X(0), Y(.55)), (X(.15), Y(.62)), (X(.34), Y(1.1)), (X(.44), Y(1.82)), (X(0), Y(1.82))], "#8FB4EC", .9, BIEL, 1)
    p.poly(bryla(2.0, 3.0, 1), K["pelny"], 1); p.poly(bryla(2.06, 2.94, 1, .08), K["tlo"], 1, BIEL, 1)
    p.kolo(X(.30), Y(2.5), .20 * SK, K["pelny2"], 1, BIEL, 1.2); p.kolo(X(.30), Y(2.5), .07 * SK, BIEL)
    for k in range(3):
        p.rect(X(.58), Y(2.17 + k * .24), .22 * SK, .16 * SK, 1, "#8FB4EC", .9)
    p.rect(X(.02), Y(2.2), .07 * SK, .6 * SK, 1, CYJAN, .9)
    p.poly(bryla(5.0, 6.05, 1), K["pelny"], 1); p.poly(bryla(5.05, 6.0, 1, .08), K["tlo"], 1, BIEL, 1)
    silnik(p, 3.0, 5.15, .50, 0, False)
    p.poly(bryla(10.9, 11.4, 1), K["pelny"], 1); p.poly(bryla(10.9, 11.4, 1, .08), K["tlo"], 1)
    silnik(p, 6.05, 11.0, .72, 0, True)
    p.poly(bryla(0, DL, 0), None, line=BIEL, w=2)
    p.linia([(X(0), Y(0)), (X(0), Y(DL))], BIEL, 1.2)
    p.kreski((X(0), Y0 - 34), (X(0), Y0 + 14.5 * SK), BIEL, 1, .55, (14, 4, 3, 4))
    # wybrany stopien
    p.poly(bryla(6.05, 11.0, 0, -.07), None, line=AKCENT, w=2)
    for u, v in ((-R_ - .07, 6.05), (R_ + .07, 6.05), (-R_ - .07, 11.0), (R_ + .07, 11.0)):
        p.rect(X(u) - 4, Y(v) - 4, 8, 8, 1, BIEL, 1, AKCENT, 1.4)
    # podpisy
    xp, xl = X(RR) + 62, X(-RR) - 62
    odnosnik(p, xp, Y(.9), (X(.3), Y(1.4)), "Ładunek próbny", "650 kg, nadajnik i spadochron")
    odnosnik(p, xp, Y(2.45), (X(.30), Y(2.5)), "Przyrządy", "żyroskop i komputer")
    odnosnik(p, xp, Y(3.95), (X(.62), Y(3.95)), "Człon 2", "6,4 t paliwa, 58 s")
    odnosnik(p, xp, Y(5.45), (X(.62), Y(5.45)), "Łącznik członów", "rozdziela się po 62 s")
    odnosnik(p, xp, Y(8.0), (X(.62), Y(8.0)), "Człon 1", "19,6 t paliwa, 62 s", on=True)
    odnosnik(p, xp, Y(10.95), (X(.45), Y(11.55)), "Dysza ruchoma", "wychylenie do 6°")
    odnosnik(p, xl, Y0 - 4, (X(-1.0), Y0 - 9), "Pokrywa", "otwierana do 60 m", False)
    odnosnik(p, xl, Y0 + .92 * SK, (X(-.9), Y0 + .82 * SK), "Membrana", "trzyma wodę nad rurą", False)
    odnosnik(p, xl, Y(6.42), (X(-1.13), Y(6.42)), "Uszczelki", "gaz nie ucieka bokiem", False)
    odnosnik(p, xl, Y(DL) + .3 * SK, (X(-.5), Y(DL) + .88 * SK), "Generator gazu", "9 bar przy 32 m", False)
    # wymiar dlugosci
    xw = X(-RR) - 26
    p.linia([(xw, Y(0)), (xw, Y(DL))], BIEL, 1, .6)
    for v in (0, DL):
        p.linia([(xw - 5, Y(v)), (xw + 5, Y(v))], BIEL, 1.2, .8)
    p.rect(xw - 27, Y(3.55) - 11, 54, 22, 3, K["tlo"]); p.tekst(xw, Y(3.55), "11,4 m", BIEL, 13, "Medium", "mm")


def karta(p, x, y, w, h, tytul, op=None):
    p.rect(x, y, w, h, 6, K["panel"], .88, K["brzeg"], 1.2)
    p.tekst(x + 18, y + 24, tytul, BIEL, 16, "SemiBold")
    if op:
        p.tekst(x + 18 + p.szer(tytul, 16, "SemiBold") + 14, y + 25, op, K["cichy"], 13, "Regular")


def tor(p, d, x, y, w, h):
    karta(p, x, y, w, h, "Tor lotu", "wysokość i odległość w tej samej skali")
    gx0, gx1, gd = x + 40, x + w - 40, y + h - 66
    zs = d["zasieg"]
    sk = (gx1 - gx0) / (zs * 1.02)
    Rz = 6371 * sk
    cx, cy = (gx0 + gx1) / 2, gd + Rz - Rz * (1 - math.cos(zs / 6371 / 2)) + 26
    fi0 = zs / 6371 / 2

    def P(s, wys):
        f = s / 6371 - fi0
        r = Rz + wys * sk
        return cx + r * math.sin(f), cy - r * math.cos(f)
    dl = np.linspace(-90, zs + 90, 80)
    # morze i powietrze
    for g, a in ((100, .16), (50, .18), (20, .22)):
        p.poly([P(s, g) for s in dl] + [P(s, 0) for s in dl[::-1]], "#8FB4EC", a)
    p.poly([P(s, 0) for s in dl] + [P(s, -60) for s in dl[::-1]], K["glebia"], 1)
    p.linia([P(s, 0) for s in dl], CYJAN, 2)
    s, wys = d["tor"]
    pt = [P(a, b) for a, b in zip(s, wys)]
    p.linia(pt[4:], BIEL, 2.2)
    p.linia(pt[:5], AKCENT, 3.4)
    i = int(np.argmax(wys))
    p.kreski(P(s[i], 0), P(s[i], wys[i]), BIEL, 1, .5)
    for q, n, op, dx, dy, kot in ((pt[0], "Wyrzut", None, -16, 28, "lm"), (pt[4], "Silniki gasną", "120 s, 4,9 km/s", -45, -74, "lm"), (pt[i], f"Szczyt {round(d['szczyt'], -1):.0f} km", None, 0, -18, "mm"), (pt[-1], "Poligon na morzu", None, 24, 28, "rm")):
        p.kolo(*q, 5, AKCENT, 1, K["panel"], 2)
        p.tekst(q[0] + dx, q[1] + dy, n, BIEL, 13, "SemiBold", kot)
        if op:
            p.linia([(q[0] - 14, q[1] + dy + 28), (q[0] - 3, q[1] - 8)], BIEL, 1.1, .7)
            p.tekst(q[0] + dx, q[1] + dy + 16, op, K["cichy"], 12, "Regular", kot)
    q = P(zs * .5, 0)
    p.tekst(q[0], q[1] + 24, f"{round(zs, -1):,.0f} km po powierzchni".replace(",", " "), K["tekst"], 13, "Medium", "mm")
    q = P(zs * .80, 58)
    p.tekst(q[0] - 14, q[1] + 2, "powietrze", K["cichy"], 12, "Regular", "mm")


def wyjscie(p, x, y, w, h):
    karta(p, x, y, w, h, "Prędkość przy wyjściu z wody")
    gx0, gx1, g0, g1 = x + 48, x + w - 24, y + h - 40, y + 62
    XX_ = lambda d: gx0 + d / 50 * (gx1 - gx0)
    YY_ = lambda v: g0 - v / 32 * (g0 - g1)
    for v in (0, 10, 20, 30):
        p.linia([(gx0, YY_(v)), (gx1, YY_(v))], K["cichy"], 1, .8 if v == 0 else .22)
        p.tekst(gx0 - 8, YY_(v), str(v), K["cichy"], 12, "Regular", "rm")
    for d in (0, 10, 20, 30, 40, 50):
        p.tekst(XX_(d), g0 + 14, f"{d}" + (" m" if d == 50 else ""), K["cichy"], 12, "Regular", "mm")
    p.tekst(gx1, y + 25, "m/s, głębokość wyrzutu", K["cichy"], 12, "Regular", "rm") if w > 420 else None
    f = lambda d, v0: np.sqrt(np.maximum(v0 * v0 - 16.5 * d, 0))
    dd = np.linspace(0, 50, 80)
    p.rect(gx0, YY_(17), gx1 - gx0, g0 - YY_(17), 0, CZERWIEN, .16)
    p.kreski((gx0, YY_(17)), (gx1, YY_(17)), "#FF9B95", 1.4, 1)
    p.tekst(gx0 + 8, YY_(0) - 13, "Poniżej 17 m/s rakieta się przewraca", BIEL, 12, "Medium", "lm")
    for v0, c, mx in ((30, AKCENT, 50), (24, "#A9D3FF", 34.0)):
        z = dd[dd <= mx]
        p.linia([(XX_(a), YY_(float(f(a, v0)))) for a in z], c, 2.4)
    p.tekst(XX_(12), YY_(float(f(12, 30))) - 14, "Gazowo-parowa", BIEL, 13, "SemiBold", "lm")
    p.tekst(XX_(25.5), YY_(9), "Powietrzna", BIEL, 13, "SemiBold", "rm")
    a, b = XX_(32), YY_(float(f(32, 30)))
    p.kreski((a, b), (a, g0), AKCENT, 1.2, .9)
    p.kolo(a, b, 5.5, AKCENT, 1, K["panel"], 2)
    p.tekst(a + 10, b - 12, "19 m/s z 32 m", BIEL, 13, "SemiBold", "lm")


def masa(p, x, y, w, h):
    karta(p, x, y, w, h, "Masa startowa 30,0 t")
    el = [("Paliwo członu 1", 19.6, AKCENT, TUSZ), ("Budowa członu 1", 2.15, "#8FB4EC", TUSZ), ("Paliwo członu 2", 6.4, "#C98A2E", BIEL), ("Budowa członu 2", 1.2, "#6A93DA", BIEL), ("Ładunek próbny", .65, BIEL, TUSZ)]
    s, a, b = (w - 36 - 8) / 30.0, x + 18, y + 52
    for n, m, c, t in el:
        p.rect(a, b, m * s, 26, 3, c)
        if m * s > 40:
            p.tekst(a + m * s / 2, b + 13, f"{m:.1f}".replace(".", ","), t, 13, "SemiBold", "mm")
        a += m * s + 2
    yy = b + 48
    for n, m, c, t in el:
        p.rect(x + 18, yy - 5, 10, 10, 2, c)
        p.tekst(x + 38, yy, n, BIEL, 13)
        p.tekst(x + w - 18, yy, f"{m:.2f} t".replace(".", ",").replace("0 t", " t") if m not in (.65, 2.15) else f"{m:.2f} t".replace(".", ","), BIEL, 13, "SemiBold", "rm")
        yy += 21


def przebieg(p, x, y, w, h):
    """Piec klatek startu, w jednej skali, wspolna linia wody."""
    karta(p, x, y, w, h, "Przebieg startu", "z 32 m, wyrzutnia gazowo-parowa")
    n, sz = 6, (w - 36) / 6
    yw = y + 122
    dn = y + h - 44
    p.rect(x + 18, yw, w - 36, dn - yw, 0, "#1B4E8E", .9)
    p.linia([(x + 18 + i * 4, yw + 1.6 * math.sin(i * .55) + .8 * math.sin(i * .21)) for i in range(int((w - 36) / 4) + 1)], CYJAN, 2)
    kl = [("Woda w rurze", "−8 s"), ("Wyrzut", "0 s"), ("Bąbel gazu", "0,9 s"), ("Wyjście", "1,7 s"), ("Zapłon", "2,4 s"), ("Lot", "5 s")]

    def rak(cx, yn, s=1.0, k=0.0):
        pts = [(0, 0), (1.9, 2.6), (3.4, 6), (4, 10), (4, 43), (-4, 43), (-4, 10), (-3.4, 6), (-1.9, 2.6)]
        c_, s_ = math.cos(k), math.sin(k)
        P = [(cx + (a * c_ - b * s_) * s, yn + (a * s_ + b * c_) * s) for a, b in pts]
        p.poly(P, BIEL, 1)
        return [(cx + (a * c_ - b * s_) * s, yn + (a * s_ + b * c_) * s) for a, b in ((-2.4, 44), (2.4, 44), (0, 74))]
    for i, (a, b) in enumerate(kl):
        cx = x + 18 + sz * (i + .5)
        if i:
            p.linia([(x + 18 + sz * i, y + 48), (x + 18 + sz * i, y + h - 12)], K["brzeg"], 1, .9)
        # kawalek garbu z rura
        yt = dn - 58
        p.rect(cx - sz / 2 + 1, yt, sz - 2, 58, 0, K["pelny2"], 1)
        p.linia([(cx - sz / 2 + 1, yt), (cx + sz / 2 - 1, yt)], BIEL, 1.3)
        p.rect(cx - 8, yt - 1, 16, 54, 1, CYJAN if i in (0,) else "#CFF4EE" if i in (1, 2) else "#2E8FB4", .85 if i else .55, BIEL, 1.2)
        p.linia([(cx + 11, yt), (cx + 11, yt - 18)], BIEL, 2.4)
        if i == 0:
            rak(cx, yt + 5, 1.0)
        if i == 1:
            p.kolo(cx, yt - 5, 13, "#CFF4EE", .55); rak(cx, yt - 20, 1.0)
        if i == 2:
            p.poly([(cx, yw + 6), (cx + 11, yw + 20), (cx + 14, yw + 44), (cx + 9, yw + 66), (cx + 4, yt - 1), (cx - 4, yt - 1), (cx - 10, yw + 66), (cx - 14, yw + 42), (cx - 10, yw + 19)], "#CFF4EE", .55)
            rak(cx, yw + 12, 1.0)
        if i == 3:
            p.poly([(cx - 20, yw + 1), (cx - 10, yw - 7), (cx - 5, yw - 12), (cx + 5, yw - 12), (cx + 11, yw - 6), (cx + 20, yw + 1), (cx + 6, yw + 14), (cx - 7, yw + 14)], "#CFF4EE", .85)
            rak(cx, yw - 32, 1.0)
        if i >= 4:
            yn = yw - 66 if i == 4 else yw - 68
            o_ = rak(cx + (0 if i == 4 else 8), yn, 1.0 if i == 4 else .85, 0 if i == 4 else .32)
            p.poly(o_, AKCENT, 1)
            if i == 4:
                p.poly([(cx - 18, yw + 1), (cx - 12, yw - 5), (cx + 13, yw - 5), (cx + 18, yw + 1)], "#CFF4EE", .8)
        p.tekst(cx - sz / 2 + 10, y + h - 26, a, BIEL, 13, "SemiBold", "lm")
        p.tekst(cx + sz / 2 - 10, y + h - 26, b, K["cichy"], 12, "Regular", "rm")


def ikona(p, x, y, co):
    c, w = BIEL, 1.7
    l = lambda *pts: p.linia([(x + a, y + b) for a, b in pts], c, w)
    if co == "stozek":
        l((3, 7), (5, -1), (10, -8), (15, -1), (17, 7), (3, 7))
    elif co == "ladunek":
        p.poly([(x + 10, y - 7), (x + 15, y + 6), (x + 5, y + 6)], c)
    elif co == "przyrzady":
        p.kolo(x + 10, y, 7.5, line=c, lw=w); p.kolo(x + 10, y, 2.6, c); l((2, 0), (18, 0))
    elif co == "stale":
        p.rect(x + 4, y - 8, 12, 13, 2, line=c, lw=w); p.rect(x + 6.6, y - 5.4, 2.2, 8, 0, c); p.rect(x + 11.2, y - 5.4, 2.2, 8, 0, c); p.poly([(x + 8, y + 5), (x + 12, y + 5), (x + 14, y + 9), (x + 6, y + 9)], c)
    elif co == "ciekle":
        p.kolo(x + 10, y - 4, 4.6, line=c, lw=w); p.kolo(x + 10, y + 5, 4.6, line=c, lw=w)
    elif co == "lacznik":
        l((3, -6), (17, -6)); l((3, 6), (17, 6)); l((5, -6), (10, 6), (15, -6))
    elif co == "stery":
        l((10, -8), (10, 8)); p.poly([(x + 8.5, y), (x + 2, y + 8), (x + 8.5, y + 8)], c); p.poly([(x + 11.5, y), (x + 18, y + 8), (x + 11.5, y + 8)], c)
    elif co == "dysza":
        p.poly([(x + 6, y - 8), (x + 14, y - 8), (x + 11.5, y - 2), (x + 17, y + 8), (x + 3, y + 8), (x + 8.5, y - 2)], None, line=c, w=w)
    elif co == "korekta":
        p.kolo(x + 10, y, 3, c)
        for a, b in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            l((10 + a * 5, b * 5), (10 + a * 9, b * 9))
    elif co == "rura":
        l((4, -8), (4, 8), (16, 8), (16, -8))
    elif co == "pokrywa":
        l((3, 6), (17, 6)); l((4, 5), (14, -7))
    elif co == "membrana":
        l((3, -8), (3, 8)); l((17, -8), (17, 8)); p.d.arc([(x + 3) * SS, (y - 5) * SS, (x + 17) * SS, (y + 8) * SS], 180, 360, fill=p.k(CYJAN), width=int(2 * SS))
    elif co == "uszczelka":
        p.kolo(x + 10, y, 8, line=c, lw=3)
    else:
        projekt.ikona(p, x, y, co)


def lewy(p):
    y = 80
    for grupa, el in [("Rakieta", [("stozek", "Osłona"), ("ladunek", "Ładunek"), ("przyrzady", "Przyrządy"), ("stale", "Silnik na paliwo stałe"), ("ciekle", "Silnik na paliwo ciekłe"), ("lacznik", "Łącznik członów")]),
                      ("Sterowanie", [("dysza", "Dysza ruchoma"), ("stery", "Stateczniki"), ("korekta", "Silniczki korekcyjne")]),
                      ("Wyrzutnia", [("rura", "Rura"), ("pokrywa", "Pokrywa"), ("membrana", "Membrana"), ("uszczelka", "Uszczelka")]),
                      ("Wyrzut", [("gaz", "Generator gazu"), ("powietrze", "Sprężone powietrze")])]:
        p.tekst(21, y, grupa, K["cichy"], 13); y += 32
        for ik, n in el:
            ikona(p, 23, y, ik); p.tekst(57, y, n, BIEL, 14, "SemiBold"); y += 32
        y += 6
    y += 6
    p.tekst(21, y, "Twoje rakiety", K["cichy"], 13); y += 18
    for n, op, on in [("R-1 Rybitwa", "odpala tylko z powierzchni", False), ("R-2 Mewa", "do 37 m pod wodą", True), ("Nowa rakieta", None, False)]:
        h = 42 if op else 34
        p.rect(10, y, 205, h, 4, K["glebia"], 1, AKCENT if on else K["brzeg"], 1.5 if on else 1.2)
        p.tekst(22, y + (14 if op else 17), n, BIEL, 14, "SemiBold")
        if op:
            p.tekst(22, y + 30, op, K["cichy"], 12, "Regular")
        y += h + 6


def prawy(p, d):
    x, xr = W - PRAWY + 20, W - 20
    p.tekst(x, 86, "Zasięg", K["cichy"], 13)
    z = f"{round(d['zasieg'], -1):,.0f}".replace(",", " ")
    p.tekst(x, 122, z, BIEL, 50, "SemiBold"); p.tekst(x + p.szer(z, 50, "SemiBold") + 12, 131, "km", K["cichy"], 20)
    y = 172
    for c, s in [(ZIELEN, "Mieści się w wyrzutni"), (ZIELEN, "Wyjdzie z wody z 32 m"), (ZIELEN, "Ciąg podnosi rakietę 2,1 razy"), (AKCENT, "Pokrywa zamyka się za wolno dla salwy co 4 s")]:
        ls = lamac(s, 214, 13, "Medium")
        p.kolo(x + 5, y, 5, c)
        for i, l in enumerate(ls):
            p.tekst(x + 20, y + i * 17, l, BIEL, 13)
        y += 25 + (len(ls) - 1) * 17
    y += 10
    p.linia([(x, y), (xr, y)], K["brzeg"], 1.2); y += 26
    p.tekst(x, y, "Człon 1", BIEL, 17, "SemiBold"); p.tekst(xr, y, "z 2", K["cichy"], 13, "Regular", "rm"); y += 34
    for n, v, k in [("Średnica", "1,96 m", .62), ("Długość", "4,95 m", .55), ("Czas pracy", "62 s", .48), ("Rozwarcie dyszy", "11 : 1", .35)]:
        p.tekst(x, y, n, K["cichy"], 13); p.tekst(xr, y, v, BIEL, 14, "SemiBold", "rm")
        p.linia([(x, y + 20), (xr, y + 20)], K["glebia"], 2.6); p.linia([(x, y + 20), (x + 238 * k, y + 20)], AKCENT, 2.6); p.kolo(x + 238 * k, y + 20, 6.5, AKCENT)
        y += 50
    y += 2
    for n, v in [("Ciąg", "610 kN"), ("Impuls właściwy", "240 s"), ("Przyrost prędkości", f"{d['dv1'] / 1000:.1f} km/s".replace(".", ","))]:
        p.tekst(x, y, n, K["cichy"], 13, "Regular"); p.tekst(xr, y, v, BIEL, 14, "SemiBold", "rm"); y += 26
    y += 12
    p.tekst(x, y, "Skąd ta liczba?", AKCENT, 14, "SemiBold")
    y = akapit(p, x, y + 24, "Przyrost prędkości = impuls × g × ln(masa przed / masa po)", BIEL, 238, 13, 18)
    akapit(p, x, y + 2, f"240 × 9,81 × ln(30,0 / 10,4) = {d['dv1']:.0f} m/s", K["cichy"], 238, 13, 18)
    p.tekst(x, 944, "Koszt sztuki", K["cichy"], 13, "Regular"); p.tekst(xr, 944, "9,4 mln zł", BIEL, 14, "SemiBold", "rm")
    przycisk(p, x - 1, 962, 240, 34, "Próba silnika na lądzie", K)
    p.rect(x - 1, 1004, 240, 50, 4, AKCENT)
    p.tekst(x + 119, 1030, "Załaduj do okrętu", TUSZ, 19, "Medium", "mm")


def main():
    d = liczby()
    print({k: v for k, v in d.items() if k != "tor"})
    p = Plotno(K["tlo"])
    x0, y0, x1, y1 = POLE
    siatka(p, x0, y0, x1, y1, CX, YR, SK / 2, 4)
    rysunek(p)
    kx, kw = 846, 1642 - 846 - 16
    tor(p, d, kx, 70, kw, 336)
    wyjscie(p, kx, 420, 452, 280)
    masa(p, kx + 466, 420, kw - 466, 204)
    karta(p, kx + 466, 420 + 216, kw - 466, 64, "Celność")
    p.tekst(kx + kw - 18, 420 + 216 + 24, "1,8 km", BIEL, 15, "SemiBold", "rm")
    p.tekst(kx + 466 + 18, 420 + 216 + 45, "odległość od celu po całym locie", K["cichy"], 12, "Regular")
    przebieg(p, kx, 714, kw, 324)
    panele(p, K)
    pasek_gorny(p, K, "Rakieta", "R-2 Mewa, dwa człony", [("Zapisane", K["cichy"])])
    lewy(p)
    prawy(p, d)
    p.gotowe().save(TU / "d_rakieta.png")


if __name__ == "__main__":
    main()
