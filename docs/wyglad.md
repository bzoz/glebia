# Głębina: wygląd

Dokument dla osoby, która pisze shadery i interfejs. Wzorem jest Elektrownia (`docs/wzor`). Makiety leżą w `docs/makiety`:

| Plik | Co pokazuje | Skrypt |
|---|---|---|
| `a_projekt.png` | ekran Projekt, okręt jako schemat | `projekt.py` |
| `b_proba.png` | ekran Próba, okręt w zanurzeniu, szasowanie dziobu | `proba.py` |
| `c_wyrzut.png` | salwa spod wody o zmierzchu | `wyrzut.py` |
| `d_rakieta.png` | ekran Rakieta | `rakieta.py` |

Wspólne moduły: `okret.py` (sylwetka w metrach), `wnetrze.py` (malowanie przekroju), `morze.py` (woda i niebo), `swiat.py` (światło, gaz, poświata), `wspolne.py` (interfejs). Potrzebne są `numpy`, `scipy` i `Pillow`, uruchamia się je zwykłym `python proba.py`.

Teksty i liczby w makietach są przykładowe. Gdy różnią się od `projekt.md`, rację ma `projekt.md`.

---

## 1. Pięć zasad

1. **Dwa światy, jedna granica.** Interfejs jest wektorowy, płaski i czysty. Świat pod nim jest pikselowy, oświetlony i bogaty. Nic z jednego nie wchodzi do drugiego: panele nie mają faktury, a świat nie ma ramek ani ikon.
2. **Sylwetka czyta się pierwsza.** Po zmrużeniu oczu ma być widać dziób, kiosk, garb, stery i śrubę. Dlatego kiosk i stery mają pełne poszycie i jasną górną krawędź, a przekrój zaczyna się dopiero na kadłubie.
3. **Kolor światła mówi, gdzie jesteś.** Każdy przedział ma własną barwę lamp. Gracz rozpoznaje przedział bez czytania podpisu.
4. **Ogień jest tylko tam, gdzie coś się dzieje.** Pomarańcz i biel powyżej 1,0 są zarezerwowane dla silnika, wybuchu i lamp. Dzięki temu start rakiety jest najjaśniejszą chwilą w grze.
5. **Metal jest zadbany.** Bez rdzy, zacieków i brudu. To nowy okręt przed próbami. Widoczne zużycie pojawia się tylko po uszkodzeniu.

---

## 2. Piksel świata

- Pole świata przy 1920x1080 ma 1417 x 1026 px (od x = 225 do 1642, od y = 54 do dołu).
- W makietach piksel świata to **2 x 2 piksele ekranu**. Do tej wielkości dobrane są wszystkie faktury i postacie.
- W grze silnik ma oczka 0,25 m, a obrazy okrętu (`Art`) i gaz 0,125 m. Przy widoku całego okrętu 104 m (12,2 px/m) piksel sztuki to 1,5 px, a oczko wody 3 px. To jest w porządku i odpowiada Elektrowni.
- Rysuj sztukę zawsze w siatce 0,125 m i dopiero potem skaluj. Nie licz faktur w pikselach ekranu, bo zaczną pływać przy zbliżaniu.
- Skalowanie: ostry środek piksela, wygładzona tylko granica, czyli wzór z `compose.wgsl` w Elektrowni:
  `uv = (floor(t) + 0.5 + clamp((fract(t) - 0.5) * max(scale, 1.0) + 0.5, 0, 1)) / SIZE`, gdzie `t = w - 0.5`.
- Poświatę licz osobno i nakładaj **gładko**, w rozdzielczości ekranu. Ostry piksel i miękka poświata razem dają wygląd z makiet.
- Najmniejszy ważny szczegół ma 2 piksele świata. Pojedynczy piksel wolno dać tylko diodom, bąbelkom, kroplom i drobinom.
- Człowiek ma 1,8 m, czyli 11 pikseli świata: głowa 3x3, tułów 3x4, nogi 4. Przy widoku poniżej 5 px świata na metr rysuj go w 2 x 7 pikselach.

### Schodki i raster

Przejścia tonalne mają skończoną liczbę odcieni. Raster Bayera 4x4 pojawia się tylko na wąskiej granicy między nimi:

```wgsl
fn bands(v: f32, n: f32, p: vec2i) -> f32 { return floor(v * n + 0.5 + (bayer(p) - 0.5) * 0.35) / n; }
```

| Co | Odcieni `n` |
|---|---|
| Niebo | 40 |
| Woda (po `sqrt(głębokość)`) | 90 |
| Blask pod powierzchnią | 40 |
| Promienie słońca | 18 |
| Światło na materiale | 3 na każde podwojenie jasności |
| Krycie dymu | 8 |
| Płomień | 6 |

Siła rastra to 0,35, dla dymu i płomienia 0,6, dla światła na materiale 0,8. Przy małej liczbie odcieni i sile 0,8 na dużej powierzchni nieba lub wody widać szachownicę. Sprawdziłem to i odrzuciłem.

---

## 3. Paleta

Wszystkie wartości są w sRGB. Shader liczy w świetle liniowym, więc najpierw `lin()`.

### 3.1. Interfejs

| Rola | Ekrany projektowe | Próba |
|---|---|---|
| Tło pola | `#1D4C9E` | świat |
| Siatka cienka, krycie 50% | `#3363B4` | brak |
| Siatka co piąta, krycie 55% | `#5C86CC` | brak |
| Panel | `#17408A` | `#101F3F` |
| Pole przycisku | `#123472` | `#0B1730` |
| Obrys | `#3D68B4` | `#263A63` |
| Tekst | `#F1F5FF` | `#EEF3FC` |
| Tekst cichy | `#A9C0EA` | `#93A5C6` |
| Wypełnienie elementu na schemacie | `#2A5DB4`, jaśniejsze `#3B6CC4` | nie dotyczy |

| Wspólne | Kolor | Kiedy |
|---|---|---|
| Akcent | `#FFD23F` | wybór, włączone, główny przycisk, wybrany element |
| Tekst na akcencie | `#0B1730` | zawsze |
| Dobrze | `#5FD6A0` | kropka przy uwadze, stan gotowy |
| Źle | `#E5484D` | szasowanie awaryjne, przerwanie salwy, błąd |
| Woda na schemacie | `#63D2E0` | kreski wody, membrana |

Kolor nigdy nie jest jedynym nośnikiem. Kropka stoi przy zdaniu, a wykres ma podpis przy linii.

Linie odczytów w Próbie: pływalność `#FFD23F`, pochylenie `#63D2E0`, powietrze `#A9D3FF`, ciśnienie `#B79BE8`, kadłub `#5FD6A0`, prędkość `#F2A6C8`, hałas `#C8E45A`, ciąg `#FF9A5A`. Każda wielkość ma swój kolor na stałe i własny wiersz z nazwą.

### 3.2. Woda według głębokości

Interpolacja w sRGB, potem `lin()`.

| Głębokość | Dzień | Zmierzch |
|---|---|---|
| 0 m | `#3FB4BC` | `#2F6880` |
| 5–6 m | `#2894A6` | `#1D5471` |
| 15–18 m | `#176F8C` | `#11405F` |
| 35–40 m | `#0D4A6B` | `#0A2C48` |
| 70–80 m | `#082E4C` | `#061C32` |
| 140–160 m | `#051A30` | `#041120` |
| 400 m | `#020A16` | `#020912` |

W nocy pomnóż kolumnę Zmierzch przez 0,45. W sztormie zmieszaj kolumnę Dzień w 35% z `#3A5A5E` i skróć zasięg promieni o połowę.

| Inne kolory wody | Wartość |
|---|---|
| Promienie, dzień / zmierzch | `#8FF0E0` / `#8FC6D0` |
| Linia wody, dzień / zmierzch | `#E9FBF6` / `#F2B08A` |
| Pas tuż pod linią | `#8FE6DC`, mieszany w 50% |
| Woda w balaście | `#2486A6`, lustro `#A9ECEE` |
| Bąbelki | `#BFF3F0`, smuga po gazie `#CDEFEA` |
| Pęcherz gazu, cień i światło | `#3D93A8` i `#CFF4EE`, brzeg `#A5E4E2`, góra `#F2FFFB` |
| Drobiny w wodzie | `#9FE0DC` |

Dno, od dalekiego grzbietu do bliskiego: `#0C4058`→`#08293F`, `#082C42`→`#051B2D`, `#041A2A`→`#020D18`.

### 3.3. Niebo

Kolejne barwy od góry do horyzontu, w nawiasie wysokość jako ułamek.

| Pora | Rampa |
|---|---|
| Dzień | `#2F6FB4` (0), `#6FA9D6` (0,45), `#B4D6E6` (0,8), `#E3EEEA` (1) |
| Świt | `#23365F` (0), `#6B6E9A` (0,4), `#D59A92` (0,7), `#F6C79A` (0,9), `#FFE3B4` (1) |
| Zmierzch | `#0E1838` (0), `#27305F` (0,35), `#6A4470` (0,6), `#C2605A` (0,8), `#F2924E` (0,93), `#FFC46A` (1) |
| Noc | `#050A1C` (0), `#0B1C3C` (0,5), `#16395A` (0,85), `#24566E` (1) |
| Sztorm | `#1C2831` (0), `#3A4C57` (0,5), `#6C8087` (0,85), `#8E9F9F` (1) |

| Pora | Chmura w cieniu | Chmura w świetle | Słońce lub księżyc |
|---|---|---|---|
| Dzień | `#8FB2CC` | `#FFF6DC` | `#FFF3D0` x 3,2 |
| Świt | `#5A5A86` | `#FFD9A6` nisko, `#5A4478` wysoko | `#FFF3D0` x 3,2 |
| Zmierzch | `#2E2A52` | `#FF9A4A` nisko, `#5A4478` wysoko | `#FFF3D0` x 3,2 |
| Noc | `#0B1530` | `#CFE4F2` | `#E6EEE4` x 1,0 |
| Sztorm | `#26343D` | `#B9C6C8` | brak |

Wysokie chmury o zmierzchu muszą stygnąć do fioletu. Gdy całe niebo jest pomarańczowe, płomień rakiety przestaje być widoczny.

### 3.4. Stal i wnętrza

| Materiał | Kolor | Uwagi |
|---|---|---|
| Kadłub sztywny w przekroju | `#9AACB7`, zewnętrzny piksel `#D3DEE4` | grubość 0,37 m na ekranie, co najmniej 2 piksele |
| Kadłub lekki w przekroju | `#6F828F`, góra `#C2D0D8` | 1 piksel |
| Spód kadłuba | `#8A4B42` | 1 piksel, farba podwodna |
| Poszycie kiosku i sterów | `#40515D`, brzeg `#6B7F8C`, góra `#A3B6C0` | płyty 9 x 7 pikseli, spoiny ciemniejsze o 22% |
| Wnętrze pustego balastu | `#22343F` | wręgi co 1,55 m, ciemniejsze o 30% |
| Grodzie i ściany wyrzutni | `#9AACB7` / `#8295A1` | lewa krawędź `#C2D0D8` |
| Pokłady | `#4B575F`, góra `#93A2A8` | 2 piksele |
| Śruba | łopaty bliższe `#F0A64A`, dalsze `#8A5526`, piasta `#EFA24A` | dostaje własne ciepłe światło 0,55, inaczej woda barwi ją na zielono |
| Rakieta | `#E4E6DE`, nos `#E2602C`, pasy `#59636E` i `#2A333D`, znak `#C93B34` | |

Ściana przedziału ma dwa pasy: jasny u góry i ciemniejszy do wysokości 1,25 m nad pokładem. Wręgi stoją co 1 m.

| Przedział | Ściana, dolny pas | Lampy |
|---|---|---|
| Torpedowy | `#66736F`, `#3C5552` | biała `#E8F0E6`, niżej ciepła `#FFD9A0` |
| Centrala | `#54656F`, `#2E4553` | niebieska `#8FD0FF` i czerwona `#FF4A38`, ekrany `#36D6C8` `#4DB8FF` `#5FE08A` |
| Załoga | `#8A7A62`, `#5B4A3A` | ciepła `#FFD9A0` |
| Rakietowy | `#4C5A66`, `#33414D` | sodowa `#FFB45E` między rurami, w rurach równe światło `#E6EEFA` |
| Reaktor | `#5B6670`, `#3D4853` | biała i błękit rdzenia `#2FA0FF` |
| Maszynownia | `#6A6F66`, `#41504A` | sodowa `#FFB45E` |
| Ster | `#5A6569`, `#37454A` | ciepła |
| Zęza | `#39454A`, `#2A3438` | brak, tylko diody `#58F08A` |

### 3.5. Ogień, dym, para, piana

| Co | Kolor i jasność |
|---|---|
| Rdzeń płomienia | `#FFF1C4` x 5,5 |
| Płaszcz | `#FF9A2E` x 2,6 |
| Brzeg | `#E2401A` x 0,55 |
| Gorący dym, słabszy i mocniejszy żar | `#FF7A24` x 1,7 i `#FFD98A` x 2,2 |
| Dym | `#B9B2B6` |
| Para | `#E6EEF0` |
| Piana w dzień | `#E9FBF6` |
| Piana o zmierzchu | `#C9DDE4` x 0,62, przy ogniu dochodzi `#FFB568` x 1,25 |
| Krople przy starcie | 62% `#FFC98A` x 1,15 i 38% `#B9CBE0` x 0,7 |
| Lampa ognia | `#FFA850` |

---

## 4. Okręt

### 4.1. Sylwetka

Wzory są w `okret.py`. Oś x idzie od dziobu do rufy, y w dół od osi kadłuba, R to promień kadłuba lekkiego.

| Część | Kształt |
|---|---|
| Dziób, długość `Ld = 2,2 R` | `r = R * pow(1 - pow(u, 2.25), 0.52)`, `u = (Ld - x) / Ld`. Tępy i pełny, nie szpic |
| Środek | walec |
| Rufa, długość `Lr = 4 R` | `r = R - (R - 0.95) * (1.45 t^1.9 - 0.45 t^3.4)`. Oś unosi się o `0.7 t²` metra |
| Garb | wysokość z rakiety. Wznosi się na 8 m pod tylną częścią kiosku i opada na 17 m za ostatnią rurą, oba końce przez `smoothstep` |
| Kiosk | wysokość ok. R, przód pochylony o 1 m, górne rogi zaokrąglone 1,5 i 0,9 m, tył przechodzi w garb |
| Stery rufowe | trapez 1,2 m ponad kadłub, spód nieco krótszy niż góra |
| Ster głębokości | widziany z krawędzi: cienka soczewka 0,8 m |
| Śruba | 7 szablastych łopat, promień 0,5 R, 3 łopaty z tyłu ciemniejsze |

Długi okręt o stosunku 12:1 zajmuje na ekranie bardzo niski pasek. Makiety mają 7,6:1. Gdy kadłub miałby na ekranie mniej niż 120 px wysokości, kamera pokazuje tylko część okrętu, a całość zostaje na małym podglądzie w rogu, jak w Elektrowni.

### 4.2. Przekrój

- Przekrój ma tylko kadłub. Kiosk, stery i śruba mają poszycie.
- Stal w przekroju jest zawsze czytelna. Dostaje najmniejszą jasność 0,55 bez względu na głębokość.
- Między kadłubami widać balast: wodę, lustro i powietrze. Garb jest zawsze zalany.
- Rura ma jasną lewą ścianę `#A9BAC3` i ciemną prawą `#5C6E7A`. Zalana zmienia tylko tło, rakieta zostaje biała.
- Otwarta pokrywa stoi pionowo za rurą, ma 2,75 m i kolor `#DCE6EA`. To znak, który gracz ma zobaczyć z daleka.
- Walec (torpeda, turbina, rakieta) cieniuje się wzorem `ton = clamp(1.18 - 0.75 * pow(abs(t + 0.25), 1.8), 0.3, 1.3)`, gdzie `t` to położenie w poprzek od -1 do 1.
- Skrzynia ma górny piksel jaśniejszy o 45%, dolny ciemniejszy o 45%, prawy o 28%.

---

## 5. Światło

**Słońce w wodzie.** Zanika jak `exp(-głębokość / 42)`. Na stal trafia tylko z góry: `max(-n.y, 0.22)`. Mnoży je siatka jasnych plam (kaustyka), najsilniejsza do 20 m. Do wnętrza kadłuba nie dochodzi.

**Promienie.** Ukośne pasy o nachyleniu 0,42 w dzień i 0,7 o zmierzchu. Okręt rzuca w nich cień wzdłuż tego samego nachylenia. Cień zanika co wiersz o 1,2% i jest rozmyty o 3 piksele.

**Lampy.** Dają kałużę światła, której zasłaniają ściany i pokłady. Dobre wartości: moc 2,4, zasięg 5,2 m, świecący pasek 1,1 m o jasności 3,2. Silnik ma do tego kaskady radiancji, wtedy lampa jest zwykłym źródłem w `glow`.

**Otoczenie.** Wnętrze ma stałe światło `#6F8496` x 0,62. Poszycie w wodzie `#4FA3B4` x `(0.75 + 0.7 * exp(-gł / 60))`. Dzięki temu na 300 m kadłub jest ciemny, ale widoczny, a wnętrza stają się najjaśniejszą rzeczą na ekranie.

**Silnik rakiety:**

- W powietrzu to dwa światła przy dyszy, `#FFA850` o mocy 6,5 i zasięgu ok. 75 m oraz `#FF8A38` niżej. Dym zasłania światło, więc kłęby mają jasną stronę od płomienia i fioletową po drugiej.
- W wodzie światło zmienia barwę z odległością, bo woda zjada najpierw czerwień:
  `#FFB35A * 1.5 * exp(-r/3 m) + #5FD0A8 * 0.62 * exp(-r/7.4 m) + #2E8FA6 * 0.40 * exp(-r/18 m)`.
  Pomarańcz znika po kilku metrach, dalej zostaje zieleń i błękit.
- Zapłon trwa 3 klatki z jasnością x 2, potem wraca do 1.

**Głębiej niż 150 m** promieni nie ma. Zostają lampy, diody, świecące drobiny i światła, które gracz sam zapali.

---

## 6. Kluczowe chwile

**Szasowanie balastów** (`b_proba.png`). Lustro w zbiorniku opada, nad nim jest ciemne, puste wnętrze. Z zaworów dennych biją krótkie, jasne smugi wody na 7 m. Gdy powietrze dojdzie do dna, bąble idą pod kadłubem i wzdłuż dziobu do góry. Wstęga rośnie od 2 do 8 m szerokości, bo bąble się rozprężają. Na powierzchni gotuje się biały krąg.

**Zanurzanie.** Z odpowietrzników na górze zbiorników biją gejzery mgły na 6–8 m, po jednym na zbiornik, z odstępem 0,4 s od dziobu. Gdy garb schodzi pod wodę, po bokach zamykają się dwie fale piany.

**Wynurzenie.** Najpierw kopuła wody nad kioskiem, wysoka na 1–2 m i gładka. Potem pęka, a kiosk wychodzi z niej z białymi strugami. Woda spływa z garbu przez 4 s cienkimi pasami. Mokra stal ma górną krawędź jaśniejszą o 60% i wysycha przez 20 s. Przy wynurzeniu awaryjnym dziób wyskakuje pod kątem do 30° i opada, a uderzenie daje ścianę kropel z obu stron.

**Start z powierzchni.** Winda wynosi rakietę nad kiosk. Przy starcie z ciekłego paliwa z dyszy leci najpierw biała para, potem ogień. Dym nie ma gdzie uciec: odbija się od pokładu, spływa po burtach i ścieli się po wodzie w obie strony. Stal przy wylocie żarzy się na `#FF7A24` i stygnie przez 6 s. Załogi na zewnątrz nie ma.

**Wyrzut spod wody** (`c_wyrzut.png`), po kolei:

1. **Pokrywa** wstaje w 5 s. Z rury uchodzi kilka dużych bąbli.
2. **Wyrzut.** Błysk `#CFF4EE` na dnie rury przez 2 klatki. Obraz drga o 2 piksele świata w dół, okręt siada o 0,3 m.
3. **Pęcherz.** Rakieta idzie w srebrzystej osłonie szerszej od niej o 1,5–2 m z każdej strony. Kształt to suma metakul z szumem, a nie elipsa. Ma jasną górę, cienki brzeg i przezroczysty środek. Za rakietą zwęża się i rozpada na osobne bąble.
4. **Kopuła.** Gdy nos jest 4 m pod powierzchnią, woda nad nim puchnie na 2,6 m.
5. **Wyjście.** Kopuła pęka, słup kropel idzie 15–25 m w górę. Rakieta wychodzi z niego czysta i biała.
6. **Cisza.** Rakieta zwalnia i przez pół sekundy prawie wisi. To najważniejsza pauza w grze. Nie dodawaj tu żadnych efektów.
7. **Zapłon** 8–15 m nad wodą. Płomień ma długość 1,5 rakiety. Strumień odgniata wodę na 0,7 m, a dym rozlewa się po falach i zawija na końcach.
8. **Ślad.** W wodzie zostaje jasna, poszarpana smuga, która gaśnie przez 15 s. Do rury wpada woda i wychodzi jeden wielki bąbel.

Nieudany wyrzut wygląda inaczej już od punktu 3: pęcherz odrywa się od rakiety, ta kładzie się na bok, a punkt 7 nie następuje.

**Zalewanie przedziału.** Strumień jest prosty i prawie biały `#E9FBF6`. Przy przeciwnej ścianie rozbija się na mgłę. Woda w środku ma kolor wody z balastu, na górze 2 piksele piany, i przechyla się razem z okrętem. Lampy gasną od dołu, kiedy dosięgnie ich woda: migają przez 0,5 s i nikną. Zostaje jedna czerwona awaryjna `#FF4A38` pod sufitem. Ludzie wychodzą z przedziału przed zamknięciem grodzi.

**Zgniecenie kadłuba.** Od 70% granicy wręgi w najsłabszym przedziale uginają się o 1 piksel, a z sufitu lecą pojedyncze krople. Potem w 3 klatki poszycie idzie do środka, a w powietrzu wewnątrz pojawia się krótki błysk `#FFD98A` x 4 (sprężone powietrze się grzeje). Następnie woda wypełnia przedział, bąbel wychodzi, zapada się i odbija jeszcze dwa razy, coraz słabiej. Kolejne przedziały idą co 0,3 s. Na koniec zostają odłamki, które opadają, i wstęga bąbli ku górze. Bez ciał i bez krwi. Światła gasną w pierwszej klatce.

---

## 7. Ekrany przy 1920x1080

Wspólne: pasek górny 54 px, lewy panel 225 px, prawy panel 278 px, między nimi pole. Na pasku od lewej: nazwa gry, nazwa projektu, przycisk Okręty. Na środku przełącznik ekranów (4 x 104 px, od x = 752). Po prawej stan zapisu albo czas i tempo.

| Ekran | Lewy panel | Pole | Prawy panel |
|---|---|---|---|
| **Projekt** | elementy w grupach, wiersz co 32 px, na dole Szablony i Warstwy | okręt w górnej połowie, pod nim wymiary przedziałów i wykres ciężaru i wyporu w tej samej skali poziomej | wyporność i ciężar, uwagi, wytrzymałość, ustawienia wybranego elementu, koszt, **Wypłyń** |
| **Rakieta** | części rakiety, sterowanie, wyrzutnia, wyrzut, lista rakiet | po lewej rakieta w rurze jako przekrój połówkowy, po prawej karty: tor lotu, prędkość wyjścia, masa, przebieg startu | zasięg, uwagi, ustawienia wybranego członu, skąd ta liczba, **Załaduj do okrętu** |
| **Próba** | sterowanie zależne od chwili: Zanurzenie albo Odpalanie, rakiety, czerwony przycisk awaryjny | świat, plakietki z liczbami, pasek faz startu u góry, skala głębokości | duża liczba, odczyty z liniami, co się dzieje, skąd ta liczba, **Wynurz się** |
| **Zlecenia** | epoki I–IV, przy każdej liczba medali | siatka kart 3 x 2, każda 455 x 300 px: rysunek okrętu wzorcowego z ekranu Projekt na granacie, tytuł, 3 cele, budżet, medale | wybrane zlecenie: cele, co nowego, własne rekordy, **Przyjmij** |

Zlecenia nie mają jeszcze makiety. Ekran używa kolorów z kolumny Projekt.

- Skala głębokości w makietach stoi przy prawej krawędzi pola, a `projekt.md` mówi o lewej. Polecam prawą, bo dziób i bąble z szasowania są po lewej. Najgłębsze zanurzenie próbne zaznacz żółtą kreską, zgniecenie czerwoną.
- Przy odpalaniu kamera odsuwa się do 8–9 px/m i ustawia powierzchnię w połowie wysokości pola.
- Rozmiary: przycisk 28 px na pasku i 32 px w panelu, główny 240 x 50, przełącznik 32 x 18, wiersz sterowania 41 px co 46 px. Zaokrąglenie 4 px, karty 6 px. Obrys 1,2 px.
- Na schemacie kontur ma 1,6 px, szczegół 1 px, gródź 3,5 px. Wybrany element jest cały żółty i ma cztery uchwyty 7 px.
- Plakietka nigdy nie leży na okręcie. Stoi nad nim, a łączy ją cienka kreska.
- Oś rakiety na przekroju połówkowym to linia kreska, kropka, kreska. Lewa strona to wygląd z zewnątrz, prawa to wnętrze.

---

## 8. Typografia

Tylko Barlow, trzy grubości z `assets/font`.

| Użycie | Rozmiar i grubość |
|---|---|
| Duża liczba | 50 SemiBold, jednostka 20 Medium |
| Nazwa gry | 21 SemiBold |
| Główny przycisk | 19 Medium |
| Nagłówek w panelu | 17 SemiBold |
| Tytuł karty | 16 SemiBold |
| Zakładki | 15 SemiBold |
| Element listy, przycisk, wartość | 14 SemiBold |
| Podpis na rysunku | 14 Medium |
| Etykieta wartości | 13 Regular, cichy kolor |
| Dopisek, oś wykresu | 12 Regular, cichy kolor |

12 px to najmniejszy rozmiar. Żadnych wersalików i rozstrzelenia. Liczby z przecinkiem i odstępem przed jednostką: `11,4 m`, `13 200 t`. Zdania w panelach mają najwyżej 238 px szerokości.

---

## 9. Czego unikać

- Rdzy, brudu, zacieków, żółtych nalepek ostrzegawczych na wszystkim. Pasy ostrzegawcze są tylko nad reaktorem.
- Faktur, gradientów, poświat i cieni w interfejsie.
- Plamistej wody w balastach. Szum ma mieć małą siłę, inaczej kadłub wygląda jak malowany w kamuflaż.
- Mocnej punktowej lampy tuż przy rakiecie. Wypala na niej białe kule. W rurach działa równe światło.
- Pomarańczowego nieba od brzegu do brzegu.
- Rastra widocznego na dużych powierzchniach.
- Idealnych okręgów w bąblach i idealnej elipsy wokół rakiety.
- Dymu, który świeci cały. Żar odejmij o 0,32, zanim go narysujesz.
- Kopiowania istniejących klas okrętów, flag, oznaczeń i wyglądu innych gier. Znak na rakiecie to prosty czerwony prostokąt.
- Migania całego ekranu. Najjaśniejszy błysk trwa do 3 klatek i zajmuje mniej niż jedną czwartą pola.

---

## 10. Przepis na shader

Wszystko w liniowym HDR, 1,0 to biel papieru. `p` to piksel świata, `gl` to głębokość w metrach pod powierzchnią (z falą), `n` to nachylenie powierzchni.

### 10.1. Kolejność warstw

1. Niebo, chmury, słońce.
2. Dalekie morze: pas 10 pikseli świata między horyzontem a linią wody.
3. Woda w przekroju: rampa, blask, promienie z cieniem okrętu, dno, ryby, drobiny.
4. Światło silnika w wodzie (dodawane).
5. Pęcherz gazu i bąble za okrętem.
6. Okręt i rakieta: `albedo * światło + żar`, potem woda w zbiornikach.
7. Bąble i smugi przed okrętem.
8. Piana i linia wody.
9. Dym i para.
10. Płomień (dodawany).
11. Krople i iskry.
12. Poświata, winieta, kolano tonów.
13. Interfejs, bez poświaty.

### 10.2. Fala

```wgsl
// a: wysokość, l: długość [m], f: faza. Drugi wyraz wyostrza grzbiety.
fn wave(x: f32, t: f32) -> f32 {
    let a = array(vec3f(0.75, 38.0, 0.3), vec3f(0.42, 21.0, 1.9), vec3f(0.24, 11.5, 4.0), vec3f(0.13, 6.1, 2.2), vec3f(0.07, 3.2, 0.7));
    var h = 0.0;
    for (var i = 0; i < 5; i++) {
        let q = 6.2832 * x / a[i].y + a[i].z + t * sqrt(6.2832 * 9.81 / a[i].y);
        h += a[i].x * (cos(q) + 0.22 * cos(2.0 * q));
    }
    return h;
}
```

Ta fala służy morzu poza oknem symulacji. W oknie powierzchnię daje silnik, a wzór tylko dopasowuje się na brzegu. Makiety używają dowolnej fazy, bo są nieruchome.

### 10.3. Woda

```wgsl
fn sea(p: vec2i, gl: f32, shade: f32) -> vec3f {
    let k = bands(sqrt(clamp(gl, 0.0, 400.0)) / 20.0, 90.0, p) * 20.0;
    var c = lin(ramp_water(k * k));                                  // tabela 3.2
    let r = vec2f((f32(p.x) - sun_x) / 260.0, gl / 34.0);
    c += RAY * bands(0.5 * exp(-1.3 * dot(r, r)), 40.0, p) * power;    // blask wokół słońca
    let a = (f32(p.x) + f32(p.y) * slant - sun_x) / (1.0 + gl * 0.004);
    var s = vnoise(vec2f(a * 0.013, time * 0.06)) * 0.6 + vnoise(vec2f(a * 0.041, 9.5 - time * 0.09)) * 0.4;
    s = smoothstep(0.42, 0.82, s) * (0.75 + 0.5 * vnoise(vec2f(a * 0.17, f32(p.y) * 0.012)));
    s *= 1.0 - 0.92 * shade;
    c += RAY * bands(s * exp(-gl / 42.0), 18.0, p) * 0.22 * power;
    return c * (1.0 - 0.45 * shade * exp(-gl / 150.0));
}
```

`power` to 1,0 w dzień, 0,26 o zmierzchu, 0,06 w nocy. `RAY` to liniowy kolor promieni z 3.2.

`shade` to cień okrętu. Licz go w teksturze o ćwiartce rozdzielczości, krokami po masce ciał wzdłuż promienia w stronę słońca: `shade = max(maska * pow(0.988, wiersze))`, potem rozmycie o 3 piksele.

### 10.4. Światło na materiale

```wgsl
let rim = max(dot(n, light_dir), 0.0);
var amb = select(SEA_AMB * (0.75 + 0.7 * exp(-gl / 60.0)), INNER_AMB * 0.62, inside);   // #4FA3B4, #6F8496
if (cut_steel) { amb = max(amb, vec3f(0.55)); }
let caustic = 0.6 + 1.5 * smoothstep(0.52, 0.8, vnoise(q * vec2f(0.09, 0.02) + time * 0.2) * 0.6 + vnoise(q * vec2f(0.23, 0.05) - time * 0.3) * 0.4);
let sun = select(exp(-gl / 42.0) * max(-n.y, 0.22) * caustic * 1.7 * lin(A8F2E4), vec3f(0.0), inside);
var l = amb + light * (0.75 + 1.5 * rim) * 2.1 + sun;
let j = max(lum(l), 0.004);
l *= exp2(bands(log2(j), 3.0, p)) / j;                            // schodki w skali logarytmicznej
col = albedo * l + glow;
```

Stała 2,1 zależy od skali lamp. W silniku dobierz ją raz tak, by ściana 1 m pod lampą miała jasność ok. 0,45.

**Stal:** `albedo = kolor * (1 + 0.06 * (hash(p) * 2 - 1))`. Płyty poszycia: ciemniej o 22%, gdy `x % 9 == 0` albo `y % 7 == 0`. Górna krawędź maski ma `n = (0, -1)` i jaśniejszy kolor z tabeli 3.4.

**Woda w zbiorniku:**

```wgsl
let v = bands(0.7 * vnoise(q * vec2f(0.035, 0.16) + drift) + 0.3 * vnoise(q * vec2f(0.12, 0.40) - drift), 6.0, p);
col = col * 0.30 + lin(2486A6) * (0.55 + 0.22 * v) * (0.55 + 0.8 * exp(-gl / 60.0));
if (powietrze_nad) { col = lin(A9ECEE) * 0.8; }                   // lustro, 1 piksel
```

### 10.5. Linia wody i piana

- `0 <= gl < 1 piksel`: linia wody z tabeli 3.2 x 1,05.
- Następne 2 piksele: `mix(col, #8FE6DC, 0.5)`.
- Piana z silnika to kanał `matter.g`. Zamień ją na próg, nie na przezroczystość:

```wgsl
let m = matter.g;                                                  // 0..1, napowietrzenie
let f = fbm(vec2f(p) * vec2f(0.13, 0.20) - flow * time);
let depth = gl / (1.0 + 4.6 * m);
if (gl > 0.0 && depth < 1.0 && f > 0.60 - 0.26 * m + 0.20 * depth) {
    col = (FOAM_AMB + lin(FFB568) * 1.25 * exp(-od_ognia / 16.0)) * (0.75 + 0.4 * bands(f, 5.0, p));   // metry
}
```

`FOAM_AMB` w dzień to `#E9FBF6`, o zmierzchu `#C9DDE4` x 0,62.

### 10.6. Pęcherz gazu pod wodą

`f` to pole ciśnienia i braku wody z silnika przeskalowane tak, że 1,0 jest granicą, albo suma metakul `0.5 r² / d²` w makiecie.

```wgsl
let g = f + (vnoise(q * 0.22) - 0.5) * 0.7 + (vnoise(q * 0.5) - 0.5) * 0.35;
if (g > 1.0) {
    let side = clamp((left(g) - right(g)) * 0.35, -1.0, 1.0);      // próbki 2 piksele obok
    let tone = bands(clamp(0.42 + 0.5 * side + 0.35 * vnoise(q * vec2f(0.16, 0.10)) + 0.25 * exp(-gl / 38.0), 0.0, 1.2), 5.0, p);
    col = mix(col, mix(lin(3D93A8), lin(CFF4EE), tone), select(0.46, 0.72, g < 1.5));
    if (na_brzegu)  { col = lin(A5E4E2) * 0.85; }
    if (gorny_brzeg) { col = lin(F2FFFB) * 1.05; }
}
```

### 10.7. Dym i para

```wgsl
let thick = smoke * 2.0 + steam * 1.7;
let g = grad(thick, 1.2 px) * 3.0 + grad(thick, 4.5 px) * 12.0;    // drobne i duże kłęby, zwrot od gęstego do rzadkiego
let m = g / (length(g) + 0.35);
var l = light * (0.45 + 0.95 * max(dot(m, light_dir), 0.0))
      + SKY_AMB * (0.50 - 0.34 * m.y)                              // o zmierzchu #6A6496
      + SUN_COL * 1.05 * max(dot(m, sun_dir), 0.0);                // o zmierzchu #FF9E66
l = schodki(l, 2.6);
let a = bands(1.0 - exp(-thick * 2.1), 8.0, p);                    // raster 0.6
col = mix(col, albedo * l, a);
```

Dym musi zasłaniać światło w mapie przesłony: 0,030 na piksel przy gęstości 1, para 0,018. Bez tego kłęby są płaskie.

### 10.8. Płomień

`v` to odległość od dyszy wzdłuż strumienia w pikselach, `u` w poprzek, `t = v / L`, `L` to ok. 1,5 długości rakiety.

```wgsl
let wob = (vnoise(vec2f(f32(p.x) * 0.35, f32(p.y) * 0.10 - time * 12.0)) - 0.5) * 5.0 * t;
let core = max(1.0 - abs(u + wob * 0.5) / (2.0 + 3.6 * t), 0.0) * (1.0 - smoothstep(0.45, 0.85, t));
let coat = max(1.0 - abs(u + wob) / (3.6 + 10.0 * t), 0.0) * (1.0 - smoothstep(0.55, 1.0, t + 0.25 * ragged));
let rhomb = 0.72 + 0.5 * cos(v / 8.2 * 6.2832) * exp(-v / 40.0);   // romby uderzeniowe
col += lin(FFF1C4) * 5.5 * bands(core * rhomb, 6.0, p)
     + lin(FF9A2E) * 2.6 * bands(pow(coat, 0.8), 6.0, p)
     + lin(E2401A) * 0.55 * bands(pow(coat, 0.4), 5.0, p);
let z = bands(clamp(ember * 1.35 - 0.32, 0.0, 1.0), 8.0, p);       // żar unoszony przez dym
col += lin(FF7A24) * 1.7 * pow(z, 1.4) + lin(FFD98A) * 2.2 * pow(z, 4.0);
```

Liczby 2,0, 3,6, 10 i 8,2 są dla rakiety szerokiej na 9 pikseli świata. Skaluj je z jej szerokością.

### 10.9. Poświata i ekran

- Próg: `min(max(col - 0.85, 0), 6)`.
- Cztery rozmycia Gaussa o promieniu 1,5, 4, 11 i 30 pikseli świata, wagi 0,30, 0,28, 0,22, 0,20. W silniku wystarczy łańcuch zmniejszeń.
- Siła 0,42 w dzień, 0,50 przy starcie.
- Winieta: `1 - 0.35 * dot(q, q)`, `q` od -0,5 do 0,5.
- Kolano osobno dla każdego kanału: do 0,5 bez zmian, powyżej `0.5 + 0.5 * (1 - exp(-(c - 0.5) / 0.5))`. Dzięki temu ogień idzie w żółć i biel, a nie w róż.

---

## 11. Jak sprawdzić, czy jest dobrze

1. Zmniejsz zrzut do 480 px szerokości. Dalej widać dziób, kiosk, rury, śrubę i linię wody.
2. Zamień zrzut na odcienie szarości. Najjaśniejsze są kolejno: płomień, linia wody, lampy i ekrany. Rakiety odcinają się od rur.
3. Zakryj podpisy. Każdy przedział da się rozpoznać po świetle i urządzeniach.
4. Na 300 m kadłub jest nadal czytelny, a woda prawie czarna.
5. Obejrzyj wyrzut klatka po klatce. Między wyjściem z wody a zapłonem jest pusta, cicha chwila.
