"""Makieta (b): Proba, okret w zanurzeniu, przekroj, szasowanie dziobowego balastu."""
import sys
import numpy as np
from wspolne import *
from swiat import *
from wnetrze import okret_w_przekroju
import morze as mo
import okret as o

S, OX, OY = 6.1, 131.0, 306.0
POW = 66.0                       # wiersz spokojnej powierzchni


def babelki(col, sciezka, n, rozrzut, ziarno, moc=1.0, duze=.12):
    """Babelki wzdluz lamanej: gesciej u wylotu, wieksze i rzadsze ku gorze."""
    g = np.random.default_rng(ziarno)
    pts = np.array(sciezka, float)
    dl = np.r_[0, np.cumsum(np.hypot(*np.diff(pts, axis=0).T))]
    for _ in range(n):
        t = g.random() ** 1.25
        q = t * dl[-1]
        x, y = np.interp(q, dl, pts[:, 0]), np.interp(q, dl, pts[:, 1])
        w = rozrzut * (.25 + t * 1.2)
        kl = np.sin(q * .09 + ziarno) * w * .5
        x, y = int(x + kl + g.normal() * w * .55), int(y + g.normal() * 3)
        if not (2 <= x < SW - 3 and 2 <= y < SH - 3):
            continue
        a = moc * (.35 + .65 * g.random())
        c = lin("#BFF3F0")
        if g.random() < duze * (.4 + t):
            for dx, dy, z in ((0, 0, 1), (1, 0, .9), (0, 1, .5), (1, 1, .28), (-1, 0, .5), (-1, 1, .3), (0, -1, .7), (1, -1, .6)):
                col[y + dy, x + dx] = col[y + dy, x + dx] * (1 - a * z) + c * a * z * 1.05
        else:
            col[y, x] = col[y, x] * (1 - a * .8) + c * a * .8


def swiat_b():
    gl = (YY + .5 - POW) / S
    fal = mo.fala((XX[0] - OX) / S, S, .55, 1.3)
    glf = gl + fal[None]                      # glebokosc z falami
    m = Mapy()
    balast = lambda x: 1.35 if x < 12 else -99 if x < 91 else -99
    q = okret_w_przekroju(m, OX, OY, S, balast=balast, zalane=(0,))
    slx = 640
    maska = (m.kryje > 0)
    cien = mo.cien_pod(maska, .42)
    tlo, sl = mo.morze(np.maximum(glf, 0), S, slx, cien, 1.0)
    mo.ryby(tlo, glf, 700, 150, 60, 5, False, roz=(48, 14))
    mo.ryby(tlo, glf, 250, 132, 26, 9, True, roz=(34, 8), sila=.4)
    mo.ryby(tlo, glf, 560, 430, 40, 12, False, c="#4E8590", roz=(60, 14), sila=.45)
    mo.drobiny(tlo, glf, ile=1000)
    # niebo nad falami
    nb = mo.niebo(POW, "dzien", None, chmury=.6)
    pow_ = glf < 0
    col = np.where(pow_[..., None], nb, tlo)
    # linia wody: jasna kreska, pod nia pas swiatla
    k = (glf >= 0) & (glf < 1.1 / S)
    col[k] = lin("#E9FBF6") * 1.05
    k = (glf >= 1.1 / S) & (glf < 3.4 / S)
    col[k] = col[k] * .6 + lin("#8FE6DC") * .5
    pia = (szum(XX * .10, YY * .5) > .74) & (glf > 0) & (glf < 7 / S)
    col[pia] = col[pia] * .4 + lin("#DDF6F0") * .6

    # material w swietle
    L, kx, ky = swiatlo(m)
    rim = np.maximum(m.nx * kx + m.ny * ky, 0)
    lampy = L * (.75 + 1.5 * rim)[..., None] * 2.1
    otocz = np.where(m.wn[..., None], lin("#6F8496") * .62 + lin("#E6EEFA") * m.dod[..., None], lin("#4FA3B4") * (.75 + .7 * np.exp(-np.maximum(gl, 0) / 60))[..., None])
    otocz = np.where((~m.wn & (m.dod > 0))[..., None], otocz + lin("#FFE2B8") * m.dod[..., None], otocz)
    otocz = np.where(m.ciety[..., None], np.maximum(otocz, .55), otocz)
    kaust = .6 + 1.5 * step(.52, .8, szum(XX * .09 + 3, YY * .02) * .6 + szum(XX * .23, YY * .05 + 4) * .4)
    slon = np.where(m.wn, 0, sl * np.maximum(-m.ny, .22) * kaust)[..., None] * lin("#A8F2E4") * 1.7
    mat = m.alb * ton_swiatla(otocz + lampy + slon) + m.em
    # woda w zbiornikach: jasniejsza od morza, z linia lustra i kilkoma tonami
    fala_t = pasma(.7 * szum(XX * .035, YY * .16) + .3 * szum(XX * .12, YY * .4), 6)
    zb = (m.mokre > .9)
    wod = lin("#2486A6") * (.55 + .22 * fala_t)[..., None] * (.55 + .8 * np.exp(-np.maximum(gl, 0) / 60))[..., None]
    mat = np.where(zb[..., None], mat * .30 + wod, mat)
    ws = (m.mokre > .5) & (m.mokre < .9)
    mat = np.where(ws[..., None], mat * .6 + lin("#2E9AD0") * (.10 + .14 * fala_t)[..., None], mat)
    lustro = (m.mokre > .5) & ~np.roll(m.mokre > .5, 1, 0) & (np.roll(m.kryje, 1, 0) > 0) & (np.roll(m.blok, 1, 0) < .3)
    mat[lustro] = lin("#A9ECEE") * .8
    col = np.where(maska[..., None], mat, col)

    # szasowanie dziobu: strugi z zaworow dennych, babelki po poszyciu i ku powierzchni
    g = np.random.default_rng(2)
    for x, kier in ((3.2, -.35), (5.6, -.12)):
        X0, Y0 = q.X(x), q.Y(float(o.dol(x)))
        for _ in range(420):
            t = g.random() ** 1.6
            d = t * 46
            sz = 1.0 + d * .20
            px, py = int(X0 + kier * d + g.normal() * sz), int(Y0 + 1 + d)
            if 0 < py < SH and 0 < px < SW:
                a = (.55 * (1 - t) ** 1.3 + .05) * (.5 + .5 * g.random())
                col[py, px] = col[py, px] * (1 - a) + lin("#8FE0E2") * a
    obr = [(q.X(x), q.Y(float(o.dol(x))) + 2) for x in (5.6, 3.2, 1.6, .5, .1)] + [(q.X(-.7), q.Y(-1.0)), (q.X(-.6), q.Y(-5)), (q.X(.6), q.Y(-14)), (q.X(-.5), q.Y(-26)), (q.X(1), POW + 3)]
    babelki(col, obr, 1500, 9, 4)
    babelki(col, obr[4:], 700, 17, 8, .7, .05)
    # kipiel na powierzchni w miejscu wyjscia gazu
    wz = np.exp(-((XX - q.X(0)) / 24) ** 2)
    k = (glf > -.9 * wz) & (glf < 1.4 * wz + .1) & (fbm(XX * .16, YY * .2, 3) < .35 + .45 * wz) & (wz > .06)
    col[k] = lin("#E9FBF6") * (.75 + .3 * ht(XX, YY)[k])[:, None]
    # kilwater sruby
    for _ in range(900):
        d = g.random() ** .8 * 150
        px, py = int(q.X(103.6) + d), int(q.Y(-.7) + g.normal() * (6 + d * .10) + np.sin(d * .12) * 4)
        if 0 < px < SW and 0 < py < SH:
            a = .42 * np.exp(-d / 60) * g.random()
            col[py, px] = col[py, px] * (1 - a) + lin("#A5E6E6") * a
    return na_ekran(col, .42, .30)


def ui(im):
    p = Plotno(im)
    K = NOC
    X = lambda x: (OX + x * S) * 2
    Y = lambda y: (OY + y * S) * 2
    x0, y0, x1, y1 = POLE
    # podpisy przedzialow pod kadlubem
    for n, a, b in [("Balast", 0, 8)] + o.PRZEDZIALY[:-1] + [("Ster i balast", 88, 104)]:
        p.tekst((X(a) + X(b)) / 2, Y(8.7), n, "#D3E6F2", 14, "Medium", "mm")
    # skala glebokosci przy prawej krawedzi pola
    gx = x1 - 26
    G = lambda d: (POW + d * S) * 2
    p.rect(gx - 44, G(0) + 6, 60, G(70) - G(0) - 2, 4, K["glebia"], .62)
    for d in range(0, 71, 5):
        dl = 10 if d % 10 == 0 else 5
        if d and abs(d - 39.3) > 3:
            p.linia([(gx + 10 - dl, G(d)), (gx + 10, G(d))], K["cichy"], 1.2, .9)
        if d % 10 == 0 and d and abs(d - 39.3) > 3:
            p.tekst(gx - 8, G(d), str(d), K["cichy"], 12, "Medium", "rm")
    y = Y(0)
    p.poly([(gx + 10, y), (gx + 1, y - 6), (gx + 1, y + 6)], AKCENT)
    p.rect(gx - 82, y - 12, 78, 24, 4, AKCENT)
    p.tekst(gx - 43, y, "39 m", TUSZ, 14, "SemiBold", "mm")
    # plakietki z liczbami
    plakietka(p, X(4.9), Y(-9.3), "Szasowanie 68%", K)
    p.linia([(X(4.9), Y(-8.3)), (X(4.9), Y(-6.2))], K["cichy"], 1.2, .8)
    plakietka(p, X(68.05), Y(-11.2), "Reaktor 84%", K)
    p.linia([(X(68.05), Y(-10.2)), (X(68.05), Y(-7.9))], K["cichy"], 1.2, .8)
    plakietka(p, X(82.0), Y(-9.4), "18 MW", K)
    p.linia([(X(82), Y(-8.4)), (X(82), Y(-5.6))], K["cichy"], 1.2, .8)
    r = o.RURY[0]
    plakietka(p, X(r) + 8, Y(-13.0), "Rura 1 zalana, 4,0 bar", K)
    p.linia([(X(r), Y(-12)), (X(r), Y(-10.5))], K["cichy"], 1.2, .8)

    panele(p, K)
    pasek_gorny(p, K, "Próba", "Projekt 3, okręt rakietowy", [("00:13:42", K["tekst"])])
    x = W - 74 - p.szer("00:13:42", 15) - 26
    for s, on in [("60×", False), ("10×", False), ("1×", True), ("Pauza", False)]:
        w = p.szer(s, 14, "SemiBold") + 24
        x -= w
        przycisk(p, x, 13, w, 28, s, K, on)
        x -= 6
    # lewy panel: sterowanie
    y = 80
    p.tekst(21, y, "Zanurzenie", K["cichy"], 13)
    y += 16
    for n, st, on in [("Szasuj dziób", "powietrze 214 bar", True), ("Szasuj śródokręcie", "zamknięte", False), ("Szasuj rufę", "zamknięte", False), ("Odpowietrzniki", "zamknięte", False), ("Automat trymu", "trzyma pochylenie", True)]:
        p.rect(10, y, 205, 41, 4, K["glebia"], line=K["brzeg"], lw=1.2)
        p.tekst(22, y + 14, n, K["tekst"], 14, "SemiBold"); p.tekst(22, y + 30, st, K["cichy"], 12, "Regular")
        przelacznik(p, 172, y + 12, on, K)
        y += 46
    y += 16
    for n, v, k in [("Głębokość zadana", "30 m", .22), ("Prędkość", "4 w.", .28), ("Moc reaktora", "84%", .84)]:
        p.tekst(21, y, n, K["cichy"], 13); p.tekst(204, y, v, K["tekst"], 14, "SemiBold", "rm")
        p.linia([(21, y + 21), (204, y + 21)], K["brzeg"], 2.4); p.linia([(21, y + 21), (21 + 183 * k, y + 21)], AKCENT, 2.4)
        p.kolo(21 + 183 * k, y + 21, 6.5, AKCENT)
        y += 50
    p.rect(10, y - 4, 205, 44, 4, CZERWIEN)
    p.tekst(112, y + 18, "Szasuj wszystko", "#FFFFFF", 16, "SemiBold", "mm")
    y += 66
    p.tekst(21, y, "Rakiety", K["cichy"], 13)
    y += 16
    st = ["zalana"] + ["gotowa"] * 7
    for i in range(8):
        a, b = 10 + (i % 4) * 52, y + (i // 4) * 52
        on = i == 0
        p.rect(a, b, 48, 47, 4, K["glebia"], line=AKCENT if on else K["brzeg"], lw=1.5 if on else 1.2)
        p.tekst(a + 11, b + 13, str(i + 1), K["tekst"], 13, "SemiBold", "mm")
        p.poly([(a + 24, b + 40), (a + 24, b + 18), (a + 28, b + 9), (a + 32, b + 18), (a + 32, b + 40)], "#DCE4EE" if not on else CYJAN)
    y += 112
    przycisk(p, 10, y, 205, 32, "Wyrównaj ciśnienie", K); y += 38
    przycisk(p, 10, y, 205, 32, "Otwórz pokrywę 1", K); y += 38
    p.rect(10, y, 205, 40, 4, K["glebia"], line=K["brzeg"], lw=1.2)
    p.tekst(112, y + 20, "Odpal 1", K["cichy"], 16, "SemiBold", "mm")
    p.tekst(112, y + 56, "Najpierw otwórz pokrywę", K["cichy"], 12, "Regular", "mm")
    przycisk(p, 10, 1030, 98, 32, "Od nowa", K); przycisk(p, 116, 1030, 98, 32, "Awarie", K)

    # prawy panel: odczyty
    x, xr = W - PRAWY + 20, W - 20
    p.tekst(x, 86, "Głębokość", K["cichy"], 13)
    p.tekst(x, 122, "39", K["tekst"], 50, "SemiBold")
    p.tekst(x + p.szer("39", 50, "SemiBold") + 12, 131, "m", K["cichy"], 20, "Medium")
    p.tekst(xr, 131, "wynurza się 0,4 m/s", ZIELEN, 13, "Medium", "rm")
    y = 176
    g = np.linspace(0, 1, 60)
    dane = [("Pływalność", "+118 t", AKCENT, .55 - .5 * step(.55, 1, g)), ("Pochylenie", "1,2° na rufę", CYJAN, .55 - .35 * step(.6, 1, g) + .04 * np.sin(g * 22)),
            ("Sprężone powietrze", "214 bar", "#A9D3FF", .1 + .5 * step(.5, 1, g)), ("Ciśnienie za burtą", "4,0 bar", "#B79BE8", .35 + .1 * np.sin(g * 3)),
            ("Naprężenie kadłuba", "12%", ZIELEN, .5 + .06 * np.sin(g * 5)), ("Prędkość", "4,1 w.", "#F2A6C8", .4 + .2 * g), ("Hałas", "cichy", "#C8E45A", .6 - .15 * np.sin(g * 9) * g)]
    for n, v, c, k in dane:
        p.tekst(x, y, n, K["tekst"], 14, "Medium"); p.tekst(xr, y, v, K["tekst"], 15, "SemiBold", "rm")
        p.linia([(x + 238 * a, y + 17 + 18 * float(b)) for a, b in zip(g, np.broadcast_to(k, g.shape))], c, 2)
        y += 62
    y += 8
    p.tekst(x, y, "Co się dzieje", K["tekst"], 17, "SemiBold")
    y = akapit(p, x, y + 26, "Sprężone powietrze wypycha wodę z dziobowego balastu przez zawory denne. Dziób robi się lżejszy, więc okręt idzie w górę.", "#C9D5EA", 238, 14, 19)
    p.tekst(x, y + 14, "Skąd ta liczba?", AKCENT, 14, "SemiBold")
    y = akapit(p, x, y + 38, "Wypór = objętość wypchniętej wody × jej gęstość", K["tekst"], 238, 13, 18)
    akapit(p, x, y + 2, "115 m³ × 1,025 t/m³ = 118 t", K["cichy"], 238, 13, 18)
    p.rect(x - 1, 1004, 240, 50, 4, AKCENT)
    p.tekst(x + 119, 1030, "Wynurz się", TUSZ, 19, "Medium", "mm")
    return p.gotowe()


if __name__ == "__main__":
    im = swiat_b()
    if "swiat" in sys.argv:
        im.save(sys.argv[2])
    else:
        ui(im).save(TU / "b_proba.png")
