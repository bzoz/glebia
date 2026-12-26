"""Makieta (c): salwa spod wody o zmierzchu. Rakieta 6 idzie w babelku gazu, rakieta 3 odpala silnik nad falami."""
import sys
import numpy as np
from wspolne import *
from swiat import *
from wnetrze import okret_w_przekroju
import morze as mo
import okret as o

S, OX, OY = 4.35, 146.0, 418.0
POW, HOR = 278.0, 268
AX, AY, AK = 352.0, 96.0, math.radians(-3.0)      # nos rakiety w locie i pochylenie
RS_, RD = o.RAK_R * S * 1.08, o.RAK_L * S
WODA_ZM = [(0, "#2F6880"), (5, "#1D5471"), (15, "#11405F"), (35, "#0A2C48"), (70, "#061C32"), (140, "#041120"), (400, "#020912")]
BX = OX + o.RURY[5] * S
BY = 302.0                                         # nos rakiety w babelku


def rakieta_w_ruchu(m, nx, ny, kat):
    """Nos w (nx, ny), os odchylona o kat. Zwraca maske i wspolrzedne u (w poprzek), v (wzdluz, w metrach)."""
    dx, dy = XX + .5 - nx, YY + .5 - ny
    v = (dx * -math.sin(kat) + dy * math.cos(kat)) / S
    u = (dx * math.cos(kat) + dy * math.sin(kat)) / RS_
    n = 3.3 * o.RAK_R
    pr = np.where(v < n, np.sqrt(np.clip(1 - (1 - np.clip(v / n, 0, 1)) ** 2, 0, 1)) ** 1.1, 1.0)
    mk = (np.abs(u) < pr) & (v > 0) & (v < o.RAK_L)
    ton = np.clip(1.12 - .55 * np.abs(u + .2) ** 1.7, .3, 1.2)
    m.maluj(mk, "#E4E6DE", .4, (np.clip(u, -1, 1), 0 * u), .03, ton)
    for a, b, c in ((-.1, 1.6, "#E2602C"), (3.2, 3.45, "#59636E"), (5.2, 5.7, "#2A333D"), (8.5, 8.8, "#59636E"), (o.RAK_L - .7, o.RAK_L + .1, "#46515C")):
        z = mk & (v >= a) & (v < b)
        m.alb[z] = lin(c) * ton[z][:, None]
    z = mk & (v > 6.4) & (v < 7.6) & (np.abs(u) < .35)
    m.alb[z] = lin("#C93B34")
    # dysza
    dz = (v >= o.RAK_L) & (v < o.RAK_L + .75) & (np.abs(u) < .38 + .22 * (v - o.RAK_L) / .75)
    m.maluj(dz, "#5E6872", .3)
    return mk, u, v


def dym_i_ogien(kroki=230):
    """Plyn 2D nad woda: strumien z dyszy bije w fale i rozlewa sie na boki, z morza wstaje para."""
    h, w = int(POW), SW
    g = Gaz(h, w)
    r = np.random.default_rng(5)
    os_x = lambda y: AX - math.tan(AK) * (y - AY)
    y_k = AY + (RD + .75 * S) * math.cos(AK)
    y_p = POW - 14
    for i in range(kroki):
        t = i / kroki
        y = y_p + (y_k - y_p) * (t ** 1.25)
        x = os_x(y)
        dt = .55
        ry, rx = slice(max(0, int(y)), min(h, int(y) + 9)), slice(int(x) - 14, int(x) + 15)
        d = np.exp(-((g.X[ry, rx] - x + .5) / (2.6 + .16 * (g.Y[ry, rx] - y))) ** 2)
        g.v[ry, rx] = g.v[ry, rx] * (1 - d) + 11.5 * d
        g.u[ry, rx] = g.u[ry, rx] * (1 - d) + (r.normal() * .9) * d
        g.q[0][ry, rx] = np.maximum(g.q[0][ry, rx], .85 * d)
        g.q[1][ry, rx] = np.maximum(g.q[1][ry, rx], 1.0 * d)
        # para i mgla z uderzenia w wode
        pas = slice(h - 4, h - 1)
        z = np.clip(np.abs(g.u[pas]) * .012 + g.q[1][pas] * .12, 0, .10) * (.5 + r.random((3, w)))
        g.q[2][pas] = np.minimum(g.q[2][pas] + z, 1.1)
        # szum, zeby kleby sie zawijaly
        if i % 6 == 0:
            g.v += (ndi.gaussian_filter(r.normal(size=(h, w)), 6) * 7 * np.minimum(g.q[0] + g.q[2], 1)).astype(np.float32)
            g.u += (ndi.gaussian_filter(r.normal(size=(h, w)), 5) * 6 * np.minimum(g.q[0] + g.q[2], 1)).astype(np.float32)
        g.krok(dt, wypor=.11, wir=.34, gas=(.9985, .945, .997), tlum=.9965, wiatr=-.5)
    return g


def babel(sx, ziarno):
    """Pole gazu wokol rakiety: kapsula wzdluz osi, ogon do pokrywy, osobne babelki. >1 to gaz."""
    r = np.random.default_rng(ziarno)
    f = np.zeros((SH, SW), np.float32)

    def kula(x, y, rr, sy=1.0):
        nonlocal f
        d2 = (XX + .5 - x) ** 2 + ((YY + .5 - y) * sy) ** 2
        f += np.where(d2 < (3.2 * rr) ** 2, (rr * rr) / (d2 + .3), 0) * .5
    dno = OY + float(o.gora(o.RURY[5])) * S - 2
    y = BY - 5
    while y < dno:
        t = (y - BY) / (dno - BY)
        rr = 6.6 * step(-.12, .10, t) * (1.0 - .30 * step(.35, 1, t)) + 1.2 * math.sin(y * .33) + r.normal() * .8
        kula(sx + r.normal() * (.6 + 2.6 * t), y, max(3.0, rr))
        y += 4
    for _ in range(46):
        t = r.random() ** .7
        yy = BY + 26 + t * (dno - BY - 24)
        bok = r.choice((-1, 1)) * (8 + abs(r.normal()) * (4 + 9 * t))
        kula(sx + bok, yy, .8 + 2.4 * r.random() ** 2)
    f += (szum(XX * .22, YY * .22) - .5) * .7 + (szum(XX * .5 + 5, YY * .5) - .5) * .35
    return f


def swiat_c():
    fazy = 2.1
    x_m = (XX[0] - OX) / S
    wzn = 2.6 * np.exp(-((XX[0] - BX) / 15.0) ** 2)                               # garb wody nad babelkiem
    lej = -.7 * np.exp(-((XX[0] - AX) / 26.0) ** 2) * (1 + .5 * np.sin(XX[0] * .5))  # dolek pod strumieniem
    fal = mo.fala(x_m, S, .85, fazy) + wzn + lej
    gl = (YY + .5 - POW) / S
    glf = gl + fal[None]

    m = Mapy()
    wl = [0, 0, 1, 0, 0, 1, 0, 0]
    q = okret_w_przekroju(m, OX, OY, S, balast=lambda x: -99, wlazy=wl, brak=(2, 5), zalane=(2, 5), swiatla=.85)
    okr = m.kryje > 0
    ma, ua, va = rakieta_w_ruchu(m, AX, AY, AK)
    mb, ub, vb = rakieta_w_ruchu(m, BX, BY, 0.0)
    rak = (m.kryje > 0) & ~okr
    y_d = AY + (RD + .75 * S) * math.cos(AK)
    x_d = AX - math.tan(AK) * (y_d - AY)

    # tlo: niebo, dalekie morze, woda w przekroju
    nb = mo.niebo(HOR, "zmierzch", (604, HOR - 5, 13), faza=2.6, chmury=.30)
    dal = YY >= HOR
    t = np.clip((YY - HOR) / 12, 0, 1)
    dm = rampa(t, [(0, "#8E5A66"), (.5, "#4A4A6C"), (1, "#274A66")])
    bl = (ht(XX / 3, YY) > .55 + .4 * np.clip(np.abs(XX - 604) / 70, 0, 1)) & dal
    dm[bl] += lin("#FFB25E") * .8
    nb = np.where(dal[..., None], dm, nb)
    tlo, sl = mo.morze(np.maximum(glf, 0), S, 640, mo.cien_pod(okr, .7), .26, WODA_ZM, kat=.7, faza=1.7, barwa_promieni="#8FC6D0")
    mo.ryby(tlo, glf, 640, 330, 34, 3, True, roz=(44, 10), sila=.4)
    mo.drobiny(tlo, glf, 8, 900, .8)

    # swiatlo silnika w wodzie: pomarancz gasnie, zostaje zielen
    dx, dy = (XX - AX), np.maximum(YY - POW, 0)
    r = np.hypot(dx * .62, dy)
    mig = .75 + .55 * szum(XX * .10 + 4, YY * .02) * step(0, 30, dy)
    osw = (np.exp(-r / 13)[..., None] * lin("#FFB35A") * 1.5 + np.exp(-r / 32)[..., None] * lin("#5FD0A8") * .62 + np.exp(-r / 80)[..., None] * lin("#2E8FA6") * .40) * mig[..., None]
    tlo = tlo + osw * (dy > 0)[..., None]
    pow_ = glf < 0
    col = np.where(pow_[..., None], nb, tlo)

    g = dym_i_ogien()
    dym, zar, para = [np.zeros((SH, SW), np.float32) for _ in range(3)]
    dym[:g.h], zar[:g.h], para[:g.h] = g.q

    # lampy ognia: rzucaja cien przez dym
    m.lampa(x_d, y_d + 9, "#FFA850", 6.5, 330)
    m.lampa(x_d, y_d + 34, "#FF8A38", 3.2, 260)
    m.lampa(AX, POW - 8, "#FF9A48", 1.6, 170)
    blok0 = m.blok.copy()
    m.blok = np.maximum(m.blok, np.where(YY < POW, dym * .030 + para * .018, .012))
    L, kx, ky = swiatlo(m)
    m.blok = blok0

    # material: okret i rakiety
    rim = np.maximum(m.nx * kx + m.ny * ky, 0)
    wod_ = np.exp(-np.maximum(gl, 0) / 38)
    pod = glf > 0
    otocz = np.where(m.wn[..., None], lin("#6F8496") * .62 + lin("#E6EEFA") * m.dod[..., None], lin("#4F9AB0") * (.55 + .7 * wod_)[..., None])
    otocz = np.where((~m.wn & (m.dod > 0))[..., None], otocz + lin("#FFE2B8") * m.dod[..., None], otocz)
    otocz = np.where(m.ciety[..., None], np.maximum(otocz, .5), otocz)
    otocz = np.where((rak & ~pod)[..., None], lin("#B9B4DA") * .80 + lin("#FF9A5A") * (1.5 * np.maximum(ua, 0))[..., None], otocz)
    otocz = np.where((rak & pod)[..., None], lin("#E6FFFA") * 1.25, otocz)
    lampy = L * (.75 + 1.4 * rim)[..., None] * np.where(pod, 2.1, 1.0)[..., None]
    lampy = np.where((~m.wn & pod)[..., None], lampy * lin("#8FE0D0"), lampy)
    mat = m.alb * ton_swiatla(otocz + lampy) + m.em
    ft = pasma(.7 * szum(XX * .035, YY * .16) + .3 * szum(XX * .12, YY * .4), 6)
    zb = m.mokre > .9
    wod = lin("#1F6C90") * (.55 + .25 * ft)[..., None] * (.55 + .8 * wod_)[..., None] + osw * .35
    mat = np.where(zb[..., None], mat * .30 + wod, mat)

    # babel gazu: pod rakieta, przed morzem
    f = babel(BX, 3)
    f = np.where(glf > -.1, f, 0)
    f = np.where(okr & ~(np.abs(XX + .5 - BX) < o.RURA_R * S - 1), 0, f)
    ga = f > 1.0
    gora_ = ga & ~np.roll(ga, 1, 0)
    kr = ga & ~ndi.binary_erosion(ga)
    lew = np.clip((np.roll(f, 2, 1) - np.roll(f, -2, 1)) * .35, -1, 1)
    ton = pasma(np.clip(.42 + .5 * lew + .35 * szum(XX * .16, YY * .10) + .25 * wod_, 0, 1.2), 5)
    gz = lin("#3D93A8") * (1 - ton[..., None]) + lin("#CFF4EE") * ton[..., None]
    a = np.where(ga, .46 + .26 * (f < 1.5), 0)
    col = np.where(ga[..., None], col * (1 - a[..., None]) + gz * a[..., None] * .95, col)
    col[kr] = lin("#A5E4E2") * .85
    col[gora_] = lin("#F2FFFB") * 1.05
    # material na wierzch, poza lufa rury 6, z ktorej idzie gaz
    maska = m.kryje > 0
    w_rurze = okr & ga & (m.mokre > .9)
    pokaz = maska & ~w_rurze & (~rak | (glf > -99))
    col = np.where(pokaz[..., None], mat, col)
    # smugi piany po poszyciu rakiety w babelku
    z = mb & (szum(XX * .5, YY * .12) > .70)
    col[z] = col[z] * .5 + lin("#DDF6F0") * .5

    rr = np.random.default_rng(11)
    J = lin("#CDEFEA")

    def krop(x, y, c, a):
        x, y = int(x), int(y)
        if 0 <= x < SW and 0 <= y < SH:
            col[y, x] = col[y, x] * (1 - a) + c * a
    # wzburzona smuga po rakiecie 3: chmura babelkow stygnie od rury ku powierzchni
    r3 = OX + o.RURY[2] * S
    dno = OY + float(o.gora(o.RURY[2])) * S
    for _ in range(5200):
        t = rr.random() ** .75
        y = dno - t * (dno - POW)
        x = r3 + (AX - r3) * t + math.sin(t * 9 + 1) * 4 * t + rr.normal() * (3.0 + 15 * t ** 1.3)
        if szum(np.array(x * .12), np.array(y * .12)) > .36:
            krop(x, y, J, (.22 + .5 * t) * rr.random())
    # piana: pas przy powierzchni, najgrubszy przy wyjsciu rakiety i na garbie
    moc = .10 + 1.0 * np.exp(-((XX - AX) / 46) ** 2) + .55 * np.exp(-((XX - BX) / 15) ** 2)
    gr = 1.0 + 4.6 * moc
    pp = fbm(XX * .13, YY * .20, 4)
    pia = (glf > 0) & (glf < gr) & (pp > .60 - .26 * moc + .20 * glf / gr)
    osw_p = np.exp(-np.abs(XX - AX) / 70)[..., None]
    col = np.where(pia[..., None], (lin("#C9DDE4") * .62 + lin("#FFB568") * 1.25 * osw_p) * (.75 + .4 * pasma(pp, 5))[..., None], col)
    # linia wody: niebo odbite w grzbietach
    k = (glf >= 0) & (glf < 1.1 / S)
    col[k] = (lin("#F2B08A") * .95 + lin("#FFC46A") * 1.4 * osw_p)[np.broadcast_to(k, osw_p.shape[:2])] if osw_p.shape[:2] == k.shape else lin("#F2B08A")

    # gaz nad woda: grubosc, normalna z gradientu, swiatlo ognia i zachodu
    th = dym * 2.0 + para * 1.7
    gs = [ndi.gaussian_filter(th, s) for s in (1.2, 4.5)]
    gx = -(np.gradient(gs[0], axis=1) * 3 + np.gradient(gs[1], axis=1) * 12)
    gy = -(np.gradient(gs[0], axis=0) * 3 + np.gradient(gs[1], axis=0) * 12)
    n = np.sqrt(gx * gx + gy * gy) + .35
    gx, gy = gx / n, gy / n
    zach = np.maximum(gx * .85 - gy * .35, 0)                                    # slonce nisko z prawej
    l = L * (.45 + .95 * np.maximum(gx * kx + gy * ky, 0))[..., None] * 1.0 + lin("#6A6496") * (.50 - .34 * gy)[..., None] + lin("#FF9E66") * (1.05 * zach)[..., None]
    l = ton_swiatla(np.maximum(l, .02), 2.6)
    alb = (lin("#B9B2B6") * (dym * 2.0)[..., None] + lin("#E6EEF0") * (para * 1.7)[..., None]) / (th + 1e-3)[..., None]
    a = pasma(1 - np.exp(-th * 2.1), 8, .6) * (glf < .4)
    # strumien: rdzen, plaszcz, romby
    vj = (YY + .5 - y_d) / math.cos(AK)
    uj = XX + .5 - (x_d - math.tan(AK) * (YY - y_d))
    dl = 74.0
    tj = np.clip(vj / dl, 0, 1)
    drg = (szum(XX * .35, YY * .10 + 3) - .5) * 5 * tj
    sz1, sz2 = 2.0 + 3.6 * tj, 3.6 + 10.0 * tj
    rdz = np.clip(1 - np.abs(uj + drg * .5) / sz1, 0, 1) * (vj > 0) * (1 - step(.45, .85, tj))
    pl = np.clip(1 - np.abs(uj + drg) / sz2, 0, 1) * (vj > -1) * (1 - step(.55, 1, tj + .25 * (szum(XX * .3, YY * .12) - .5)))
    romb = .72 + .5 * np.cos(vj / 8.2 * 2 * np.pi) * np.exp(-vj / 40)
    plom = lin("#FFF1C4") * (pasma(rdz * romb, 6) * 5.5)[..., None] + lin("#FF9A2E") * (pasma(pl ** .8, 6) * 2.6)[..., None] + lin("#E2401A") * (pasma(pl ** .4, 5) * .55)[..., None]
    zz = pasma(np.clip(zar * 1.35 - .32, 0, 1), 8, .6)
    plom2 = (lin("#FF7A24") * (1.7 * zz ** 1.4)[..., None] + lin("#FFD98A") * (2.2 * zz ** 4)[..., None]) * (glf < 0)[..., None]
    przed = np.where(ma, .10, 1.0)
    col = col * (1 - (a * przed)[..., None]) + alb * l * (a * przed)[..., None]
    col = col + (plom + plom2 * .8) * (glf < .5)[..., None] * np.where(ma, 0, 1)[..., None]

    # rozbryzgi: slup po rakiecie 3 opada, krople lapia swiatlo ognia; drobna korona nad garbem 6
    for _ in range(2600):
        t = rr.random() * 2.6
        vx, vy = rr.normal() * 15, abs(rr.normal(46, 15))
        x, y = AX + rr.normal() * 9 + vx * t, POW - 4 - vy * t + 26 * t * t
        if y < POW - 1 and not (abs(x - x_d) < 7 and y > y_d):
            c = lin("#FFC98A") * 1.15 if rr.random() < .62 else lin("#B9CBE0") * .7
            a_ = .55 + .45 * rr.random()
            krop(x, y, c, a_)
            if rr.random() < .22:
                krop(x, y + 1, c, a_ * .6)
    for _ in range(330):
        t = rr.random()
        x, y = BX + rr.normal() * (6 + 10 * t), POW - 11 - rr.random() ** 2 * 16
        if glf[int(np.clip(y, 0, SH - 1)), int(np.clip(x, 0, SW - 1))] < 0:
            krop(x, y, lin("#DCE8F0") * .9, .4 + .5 * rr.random())
    return na_ekran(col, .50, .38), (x_d, y_d)


def ui(im):
    p = Plotno(im)
    K = NOC
    x0, y0, x1, y1 = POLE
    X = lambda x: (OX + x * S) * 2
    Y = lambda y: (OY + y * S) * 2
    # pasek faz odpalenia
    fz = [("Wyrzut", 1), ("Bąbel", 1), ("Wyjście", 1), ("Zapłon", 2), ("Lot", 0)]
    sz, bx, by = 104, x0 + 18, y0 + 16
    p.rect(bx, by, sz * 5 + 96, 40, 6, K["panel"], .92)
    p.tekst(bx + 14, by + 20, "Rakieta 3", K["tekst"], 14, "SemiBold")
    for i, (n, st) in enumerate(fz):
        a = bx + 90 + i * sz
        if st == 2:
            p.rect(a + 4, by + 6, sz - 8, 28, 4, AKCENT)
        else:
            p.kolo(a + 16, by + 20, 4.5, ZIELEN if st else K["brzeg"])
        p.tekst(a + (sz / 2 if st == 2 else 27), by + 20, n, TUSZ if st == 2 else K["tekst"] if st else K["cichy"], 14, "SemiBold", "mm" if st == 2 else "lm")
    plakietka(p, AX * 2 + 100, AY * 2 + 60, "31 m, 24 m/s", K)
    p.linia([(AX * 2 + 48, AY * 2 + 60), (AX * 2 + 20, AY * 2 + 60)], K["cichy"], 1.3, .8)
    plakietka(p, BX * 2 + 112, BY * 2 + 60, "Rakieta 6, 19 m/s", K)
    p.linia([(BX * 2 + 44, BY * 2 + 60), (BX * 2 + 24, BY * 2 + 60)], K["cichy"], 1.3, .8)
    # skala: wysokosc i glebokosc
    gx = x1 - 26
    G = lambda d: (POW + d * S) * 2
    p.rect(gx - 44, y0 + 14, 60, y1 - y0 - 28, 4, K["glebia"], .62)
    for d in range(-50, 60, 5):
        yy = G(d)
        if not y0 + 26 < yy < y1 - 22 or abs(d - 32) < 2:
            continue
        dl = 10 if d % 10 == 0 else 5
        p.linia([(gx + 10 - dl, yy), (gx + 10, yy)], CYJAN if d == 0 else K["cichy"], 1.2, .9)
        if d % 10 == 0:
            p.tekst(gx - 8, yy, str(abs(d)), K["tekst"] if d == 0 else K["cichy"], 12, "Medium", "rm")
    y = Y(0)
    p.poly([(gx + 10, y), (gx + 1, y - 6), (gx + 1, y + 6)], AKCENT)
    p.rect(gx - 82, y - 12, 78, 24, 4, AKCENT)
    p.tekst(gx - 43, y, "32 m", TUSZ, 14, "SemiBold", "mm")

    panele(p, K)
    pasek_gorny(p, K, "Próba", "Projekt 3, okręt rakietowy", [("00:21:07", K["tekst"])])
    x = W - 74 - p.szer("00:21:07", 15) - 26
    for s, on in [("60×", False), ("10×", False), ("1×", False), ("¼×", True), ("Pauza", False)]:
        w = p.szer(s, 14, "SemiBold") + 24
        x -= w
        przycisk(p, x, 13, w, 28, s, K, on)
        x -= 6
    y = 80
    p.tekst(21, y, "Odpalanie", K["cichy"], 13); y += 16
    for n, st, on in [("Automat salwy", "co 4 s", True), ("Wyrównanie ciśnienia", "4,2 bar", True), ("Trzymanie głębokości", "32 m", True), ("Woda za rakietę", "dolewa 74 t", True)]:
        p.rect(10, y, 205, 41, 4, K["glebia"], line=K["brzeg"], lw=1.2)
        p.tekst(22, y + 14, n, K["tekst"], 14, "SemiBold"); p.tekst(22, y + 30, st, K["cichy"], 12, "Regular")
        przelacznik(p, 172, y + 12, on, K); y += 46
    y += 16
    p.tekst(21, y, "Rakiety", K["cichy"], 13); y += 16
    st = ["gotowa", "gotowa", "lot", "gotowa", "gotowa", "wyrzut", "gotowa", "gotowa"]
    for i in range(8):
        a, b = 10 + (i % 4) * 52, y + (i // 4) * 52
        on = i in (2, 5)
        p.rect(a, b, 48, 47, 4, K["glebia"], line=AKCENT if on else K["brzeg"], lw=1.5 if on else 1.2)
        p.tekst(a + 11, b + 13, str(i + 1), K["tekst"], 13, "SemiBold", "mm")
        ks = [(a + 24, b + 40), (a + 24, b + 18), (a + 28, b + 9), (a + 32, b + 18), (a + 32, b + 40)]
        if on:
            p.linia(ks + ks[:2], K["cichy"], 1.2)
            p.poly([(a + 38, b + 30), (a + 41.5, b + 24), (a + 45, b + 30)], AKCENT if i == 2 else CYJAN)
        else:
            p.poly(ks, "#DCE4EE")
    y += 114
    for n, v, k in [("Gaz w wyrzutniku", "72%", .72), ("Odstęp w salwie", "4 s", .3)]:
        p.tekst(21, y, n, K["cichy"], 13); p.tekst(204, y, v, K["tekst"], 14, "SemiBold", "rm")
        p.linia([(21, y + 21), (204, y + 21)], K["brzeg"], 2.4); p.linia([(21, y + 21), (21 + 183 * k, y + 21)], AKCENT, 2.4); p.kolo(21 + 183 * k, y + 21, 6.5, AKCENT)
        y += 50
    p.rect(10, y - 2, 205, 44, 4, CZERWIEN)
    p.tekst(112, y + 20, "Przerwij salwę", "#FFFFFF", 16, "SemiBold", "mm")
    przycisk(p, 10, 1030, 98, 32, "Od nowa", K); przycisk(p, 116, 1030, 98, 32, "Awarie", K)

    x, xr = W - PRAWY + 20, W - 20
    p.tekst(x, 86, "Rakieta 3, wysokość", K["cichy"], 13)
    p.tekst(x, 122, "31", K["tekst"], 50, "SemiBold")
    p.tekst(x + p.szer("31", 50, "SemiBold") + 12, 131, "m", K["cichy"], 20)
    p.tekst(xr, 131, "silnik pracuje", ZIELEN, 13, "Medium", "rm")
    y, g = 176, np.linspace(0, 1, 60)
    for n, v, c, k in [("Prędkość", "24 m/s", AKCENT, .75 - .5 * step(0, .25, g) + .32 * step(.3, .75, g) - .55 * step(.78, 1, g)), ("Ciąg", "610 kN", "#FF9A5A", 1 - step(.76, .84, g)),
                       ("Pochylenie", "3,0°", CYJAN, .6 - .25 * step(.4, .8, g)), ("Ciśnienie w rurze", "9,1 bar", "#A9D3FF", .9 - .8 * step(.02, .12, g) + .7 * step(.14, .5, g)),
                       ("Masa okrętu", "−1 t", ZIELEN, .5 - .45 * np.exp(-((g - .3) / .06) ** 2) - .4 * np.exp(-((g - .85) / .05) ** 2)), ("Głębokość okrętu", "32 m", "#B79BE8", .5 + .06 * np.sin(g * 9))]:
        p.tekst(x, y, n, K["tekst"], 14); p.tekst(xr, y, v, K["tekst"], 15, "SemiBold", "rm")
        p.linia([(x + 238 * a, y + 17 + 18 * float(b)) for a, b in zip(g, np.broadcast_to(k, g.shape))], c, 2)
        y += 62
    y += 8
    p.tekst(x, y, "Co się dzieje", K["tekst"], 17, "SemiBold")
    y = akapit(p, x, y + 26, "Gaz wypchnął rakietę z rury i osłonił ją bąblem. Silnik zapalił się dopiero nad falami, więc ogień nie dotknął okrętu.", "#C9D5EA", 238, 14, 19)
    p.tekst(x, y + 14, "Skąd ta liczba?", AKCENT, 14, "SemiBold")
    y = akapit(p, x, y + 38, "Prędkość wyjścia zależy od ciśnienia gazu, drogi w rurze i masy rakiety", K["tekst"], 238, 13, 18)
    akapit(p, x, y + 2, "Przy wodzie na 32 m potrzeba co najmniej 17 m/s", K["cichy"], 238, 13, 18)
    p.rect(x - 1, 1004, 240, 50, 4, AKCENT)
    p.tekst(x + 119, 1030, "Śledź rakietę", TUSZ, 19, "Medium", "mm")
    return p.gotowe()


if __name__ == "__main__":
    im, _ = swiat_c()
    ui(im).save(TU / "c_wyrzut.png")
