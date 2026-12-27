# Głębia: projekt gry

Budujesz atomowy okręt podwodny z rakietami, oglądany z boku w przekroju. Potem wypływasz i sprawdzasz, czy się zanurzy, czy wytrzyma głębokość i czy rakieta wyleci nad wodę.

Ten plik jest zadaniem dla programisty. Znaczki przy liczbach:

- **[W]**: wynika ze wzoru z tego dokumentu, policzone skryptem.
- **[P]**: publiczna dana o prawdziwym okręcie albo rakiecie.
- **[G]**: przyjęte dla gry. Wolno stroić, byle wszystkie testy z części 4.10 nadal przechodziły (albo zmienić test razem z liczbą).

Model jest na poziomie podręcznika szkolnego. Głowica to w grze wyłącznie „ładunek”: jedna liczba, masa w kilogramach. Cele to puste kwadraty morza na poligonie.

---

## 0. Pięć decyzji, na których stoi reszta

1. **Kadłub to pociąg z przedziałów.** Przedziały wypełniają cały przekrój i stoją jeden za drugim. Gracz zmienia ich kolejność, długość i wspólną średnicę. Dzięki temu widok z boku mówi całą prawdę o objętości, a trym wynika z kolejności.
2. **Rakieta stoi pionowo w kadłubie i jest linijką całego projektu.** Od jej długości zależy średnica albo garb, od średnicy grubość poszycia, od grubości masa, od masy długość.
3. **Odpalenie jest sceną główną.** Trwa kilka sekund, więc gra sama zwalnia czas i zaraz potem daje powtórkę. Najwięcej pracy nad cząstkami idzie właśnie tu.
4. **Wzory prowadzą, cząstki pokazują.** Liczby (siły, przepływy, ciśnienia) liczy model. Cząstki dostają od niego źródła i prędkości i nigdy nie zmieniają wyniku.
5. **Projekt ma decydować o tym, co gracz robi w próbie.** Elektrownia miała z tym kłopot: tani, zwykły i drogi blok dawały ten sam dyżur (`elektrownia/docs/recenzja-4.md`). Tu każde zlecenie musi mieć co najmniej dwa różne projekty, które je zaliczają, i każdy ma się inaczej prowadzić.

---

## 1. Pętla gry

**Zlecenie → Projekt → Próba morska → Raport → poprawka albo następne zlecenie.** Całość trwa 8–15 minut, a jedna poprawka z ponowną próbą 2–4 minuty.

| Czas | Co robi gracz |
|---|---|
| 0:00 | Czyta kartę zlecenia: 3–5 celów w liczbach, budżet, jedno zdanie, co jest nowe. |
| 0:30 | Zaczyna od gotowca, swojego ostatniego okrętu albo pustej kartki. Pierwsza rzecz to rakieta: zasięg wymusza długość. |
| 2:00 | Wstawia wyrzutnie. Rakieta wystaje z kadłuba. Grubszy kadłub, garb czy krótsza rakieta z lepszym paliwem? |
| 4:00 | Kadłub wytrzymuje głębokość, ale okręt jest za ciężki. Wydłuża go, zdejmuje blachę albo bierze lżejszą maszynę. |
| 6:00 | Równoważy: przesuwa przedziały, żeby nie wozić ołowiu na dziobie. Wciska **Wypłyń**. |
| 6:30 | Zanurza się. Na próbnej głębokości kadłub trzeszczy. |
| 8:00 | Ustawia głębokość i prędkość do odpalenia. Odlicza, odpala. Czas zwalnia. |
| 9:00 | Okręt robi się cięższy albo lżejszy i nurkuje dziobem. Gracz ratuje trym i odpala następną. |
| 11:00 | Raport: co zaliczone, co ograniczało, ile zostało zapasu. Medale. „Popraw i spróbuj jeszcze raz” prowadzi prosto do winnego elementu. |

### 1.1. Konflikty, z których bierze się zabawa

| Konflikt | Dlaczego nie ma jednej odpowiedzi |
|---|---|
| **Długość rakiety, średnica, poszycie** | Kadłub 12,8 m mieści długą rakietę, ale na 200 m próbnej głębokości potrzebuje 35 mm stali B, a kadłub 8 m tylko 22 mm [W]. Garb pozwala zostać przy wąskim kadłubie, ale hałasuje i hamuje. |
| **Głębokość a masa** | Udział poszycia w masie **nie zależy od średnicy**, tylko od głębokości i stali. Dla stali B to ok. 12% na 200 m i 24% na 400 m [W]. Każde dodatkowe 100 m próby zabiera ok. 6% masy okrętu. |
| **Miejsce a masa** | Krótki okręt bywa za ciężki, długi ma za dużo wolnego miejsca i wozi ołów, za który płaci w oporze i cenie. |
| **Cisza a masa** | Lekka maszyna oszczędza kilkaset ton i 10% ceny, ale słychać ją dwa razy dalej. |
| **Prędkość a cisza** | Opór rośnie z kwadratem prędkości, moc z sześcianem, a hałas opływu z szóstą potęgą. Powyżej pewnej prędkości śruba kawituje, chyba że płyniesz głębiej. |
| **Głębokość odpalenia** | Głębiej jest trudniej wypchnąć rakietę, a prąd dłużej ją przekręca. Płycej okręt widać i buja nim fala. |
| **Sprężone powietrze** | Te same butle wypychają rakiety i wynurzają okręt w awarii. |
| **Sucha czy zalana wyrzutnia** | Sucha strzela od razu, ale po każdym strzale nalewa się do niej kilka ton wody. Zalana prawie nie zmienia masy, ale trzeba ją wcześniej napełnić i to słychać. |
| **Kolejność salwy** | Od dziobu do rufy jest prosto, ale okręt się przechyla. Od środka na zmianę jest równo, ale tylko wtedy, gdy wyrzutnie stoją blisko środka okrętu. |
| **Paliwo** | Ciekłe pierwszej generacji jest tanie i psuje się w rurze. Stałe czeka latami. Ciekłe drugiej generacji jest lżejsze, ale wyciek w wyrzutni to prawdziwa awaria. |

### 1.2. Dlaczego jeszcze raz

- **Trzy medale na każde zlecenie**, zdobywane osobno i najlepiej różnymi projektami:
  - **Zaliczone**: wszystkie cele,
  - **Oszczędny**: cena niższa od progu na karcie,
  - **Popis**: jeden trudny wyczyn, inny w każdym zleceniu, na przykład „odpal z 45 m” albo „cała salwa z przechyłem poniżej 1°”.
- **Rekordy własne** na karcie: najniższa cena, najcichszy, najszybsza salwa.
- **Oszczędność coś daje.** 30% różnicy między budżetem a najniższą ceną zaliczonego projektu dochodzi do następnego budżetu, najwyżej 15% tego budżetu. To samo rozwiązanie sprawdziło się w Elektrowni.
- **Porażka jest widowiskiem i lekcją.** Raport pokazuje powtórkę, jedno zdanie o przyczynie i liczbę: „Rakieta wyszła z wody z prędkością 10 m/s i zaczęła spadać. Zabrakło 0,2 MPa ciśnienia wyrzutu”.
- Porażka nic nie kosztuje. Nie ma czekania ani utraty okrętu.

---

## 2. Tryb Projekt

Trzy zakładki: **Okręt**, **Rakieta**, **Wyrzutnia**. Układ ekranu jak w Elektrowni: elementy po lewej, rysunek w środku, Sprawdzenie projektu po prawej. Pod rysunkiem stoi pasek równowagi (2.4).

### 2.1. Rysowanie i edycja

- Jednostka rysunku to **1 metr**. Długości skaczą co 0,5 m, średnica co 0,1 m, grubość co 1 mm. Dziób jest po lewej.
- **Kadłub** jest na kartce zawsze. Uchwyt na górnej krawędzi zmienia średnicę, uchwyt na rufie długość. Dziób i stożek rufowy liczą się same.
- **Przedział** przeciąga się z listy między inne przedziały; reszta się rozsuwa. Kreska pokazuje, gdzie wejdzie. Złapany przedział przestawia się w ten sam sposób.
- Krawędź przedziału zmienia jego długość. Przedziały o stałej potrzebie (reaktor, maszynownia, centrala) mają długość wyliczoną i gracz jej nie rusza. Załodze i wyrzutniom wolno dać więcej, niż potrzebują, nigdy mniej.
- **Urządzenia w zęzie** (zbiorniki, bateria, butle, ołów) kładzie się w dolnym pasie kadłuba i przesuwa tylko w poziomie. Pas ma wysokość 0,225 średnicy i 16,8% objętości [W]. Pod reaktorem i maszynownią zęzy nie ma.
- Szerokości w głąb ekranu gracz nie ustawia. Wszystko zajmuje pełną szerokość kadłuba. Wyjątek to wyrzutnie: jeden albo dwa rzędy.
- Cofanie, usuwanie, kopiowanie i skróty jak w Elektrowni. Wszystko ma działać też jednym palcem.
- Przycisk **Równoważ** ustawia ołów, żeby okręt był neutralny i poziomy. Nie zmienia niczego poza ołowiem. Gdy się nie da, mówi dlaczego.
- **Duch poprzedniej wersji**: cienki obrys okrętu z ostatniej próby. Od razu widać, co się zmieniło.

### 2.2. Elementy

`P` to moc na wale [MW], `Pt` moc cieplna reaktora [MW], `D` średnica kadłuba mocnego [m], `N` liczba rakiet. Ceny w milionach koron. Wszystkie liczby [G], dobrane tak, żeby bilans prawdziwych okrętów wychodził w części 4.9.

**Kadłub**

| Element | Parametry i zakres | Masa [t] | Cena |
|---|---|---|---|
| Kadłub mocny | średnica 6–14 m, część walcowa 30–150 m, grubość 12–80 mm, stal | 1,4 · ρ_s · S_p · t (1,4 to wręgi) | 1,5 · masa · cena stali |
| Kadłub lekki | odstęp od mocnego 0–2 m; większy to większy balast główny | 0,088 na m² powierzchni | 0,03 na tonę |
| Gródź | 2–10 sztuk (dwie końcowe obowiązkowe) | 0,04 · ρ_s · A · D/10 | 0,03 na tonę |
| Garb | liczy się sam, gdy wyrzutnia nie mieści się w kadłubie | w kadłubie lekkim | opór i +4 dB |
| Kiosk | położenie; wzmocniony do lodu +30 t | w osprzęcie | wzmocniony 6 |
| Osprzęt | nie do ruszenia: rury, kable, pokłady | 0,2 na m³ kadłuba mocnego | 0,02 na tonę |

| Stal | Granica plastyczności [MPa] | Gęstość [t/m³] | Cena [mln/t] | Od zlecenia |
|---|---|---|---|---|
| A zwykła | 340 | 7,85 | 0,03 | 1 |
| B okrętowa | 550 | 7,85 | 0,05 | 6 |
| C wysokiej wytrzymałości | 690 | 7,85 | 0,08 | 10 |
| Tytan | 800 | 4,5 | 0,25 | 12 |

**Przedziały** (liczone na pełny przekrój, chyba że „nad zęzą”: wtedy mają 83,2% przekroju)

| Element | Parametry i zakres | Masa [t] | Objętość [m³] | Cena |
|---|---|---|---|---|
| Reaktor lekki | Pt 30–200 | 200 + 6·Pt | masa / 1,2 | 1,0·Pt |
| Reaktor zwykły | Pt 30–200 | 300 + 11·Pt | masa / 1,2 | 1,3·Pt |
| Reaktor cichy (od 11) | Pt 60–250; do 30% mocy bez pomp | 400 + 13·Pt | masa / 1,2 | 1,8·Pt |
| Maszynownia lekka | sprawność na wale 0,15 | 100 + 18·P | masa / 0,6 | 0,8·(20 + 3·P) |
| Maszynownia zwykła | 0,15 | 250 + 25·P | masa / 0,6 | 20 + 3·P |
| Maszynownia cicha na tratwie (od 11) | 0,13 | 400 + 40·P | masa / 0,6 | 1,6·(20 + 3·P) |
| Załoga, nad zęzą | ludzie = (40 + 2,5·N + 0,4·Pt) · k | 5 na osobę | 12 na osobę | 0,05 na osobę |
| Centrala, nad zęzą | jedna | 120 | 300 | 35 |
| Wyrzutnie, nad zęzą | 1–2 rzędy, 1–12 kolumn | z zakładki Wyrzutnia | długość = kolumny · (1,6·D_w + 0,8) | z zakładki Wyrzutnia |
| Sonar, w dziobie | mały 30 t, duży 100 t | 30 albo 100 | poza kadłubem mocnym | 0,25 na tonę |

`k` (automatyzacja): 1,0 do zlecenia 9, 0,9 od 10, 0,8 od 11.

**Zęza i balast**

| Element | Parametry i zakres | Masa | Cena | Po co |
|---|---|---|---|---|
| Zbiornik kompensacyjny | 20–300 m³, pompa 0,1–1,0 t/s | woda w środku | 2 + 8 na t/s | wyrównuje masę po strzale, trzyma głębokość |
| Zbiorniki trymowe (para) | 10–80 m³ każdy, położenie, pompa 0,03–0,2 t/s | woda w środku | 2 + 20 na t/s | przelewają wodę między dziobem a rufą |
| Butle sprężonego powietrza | 5–80 m³ przy 250 bar | 1,3 na m³ | 0,2 na m³ | szasowanie i wyrzut |
| Bateria | 40–300 t, 0,03 MWh na tonę | tyle | 0,15 na tonę | praca po wyłączeniu reaktora, cicha godzina |
| Ołów | 0–25% masy okrętu | tyle | 0 | domyka masę, trym i stateczność |
| Automat zawisu (od 6) | jest albo nie ma | 5 t | 12 | trzyma głębokość bez prędkości |
| Śruba zwykła / skośna (od 5) | wybór | 15 / 25 t | 5 / 15 | późniejsza kawitacja |

Balast główny nie jest elementem. Jego objętość wynika z kadłuba lekkiego (4.1).

**Prąd okrętowy:** `P_el = 0,5 + 0,01·załoga + 0,3 (duży sonar) + 0,5 · suma wydatków pomp w t/s` [MW]. W normalnej pracy daje go maszynownia, po awarii bateria.

### 2.3. Zakładka Rakieta

Rakieta leży na boku na własnej kartce, a pod nią w tej samej skali przekrój kadłuba z wyrzutnią. Od razu widać, czy się zmieści. Zmiana długości członu przesuwa obrys w okręcie na żywo.

| Parametr | Zakres |
|---|---|
| Średnica | 0,8–2,4 m, wspólna dla całej rakiety |
| Człony | 1–3 |
| Długość paliwa w członie | 0,3–9 m |
| Czas palenia członu | 30–130 s; krótszy to większy ciąg |
| Ładunek | 300–3000 kg, minimum podaje zlecenie |
| Ciśnienie wyrzutu | w zakładce Wyrzutnia |

| Paliwo [G] | Gęstość [kg/m³] | Wypełnienie | Impuls właściwy [s] | Masa sucha / paliwo | Trwałość τ [lata] | Cena | Od |
|---|---|---|---|---|---|---|---|
| Ciekłe I | 1250 | 0,90 | 230 | 0,16 | 0,5 | 0,8 | 1 |
| Stałe I | 1700 | 0,80 | 240 | 0,15 | 5 | 1,0 | 3 |
| Ciekłe II (zamknięte fabrycznie) | 1200 | 0,90 | 280 | 0,075 | 12 | 1,2 | 7 |
| Stałe II | 1750 | 0,88 | 265 | 0,11 | 15 | 1,4 | 10 |
| Stałe III | 1800 | 0,94 | 285 | 0,07 | 25 | 2,0 | 11 |

Cena rakiety: `1 + 0,15 · masa[t] · mnożnik paliwa pierwszego członu`.

Na żywo widać: masę, długość, zapas prędkości (delta-v), zasięg na pasku poligonu i ciąg do ciężaru. Ciekłe I ma przełącznik **Tankuj w porcie / Tankuj przed startem**. Pierwsze psuje się w rurze, drugie kosztuje 8 minut na rakietę na powierzchni.

### 2.4. Zakładka Wyrzutnia

| Rodzaj | Od | Jak działa | Granica |
|---|---|---|---|
| **Winda** | 1 | Okręt wynurzony. Rakieta wyjeżdża nad kiosk i startuje z własnego silnika. | 4 min na rakietę, przechył okrętu przy starcie do 1,5°, fala do 3 m |
| **Powietrzna** | 3 | Butle wypychają rakietę. Silnik rusza nad wodą. | nadciśnienie 0,1–0,9 MPa, zużywa powietrze z butli |
| **Gazowo-parowa** | 8 | Ładunek gazowy i woda chłodząca, osobny dla każdej rury. | 0,1–2,0 MPa, nie rusza butli, +2 t i +1,5 mln na rurę |

- Średnica wyrzutni `D_w = D_r + 0,3`, wysokość `L_w = L_r + 1`. Masa `0,94 · D_w · L_w` ton (blacha rury z mocowaniem). Cena `2 + 0,2 · L_w · D_w`.
- Wybór **sucha / zalana** jest wspólny dla całego okrętu.
- **Nadciśnienie wyrzutu** to suwak. Obok wykres: prędkość u wylotu, przy powierzchni i w chwili zapłonu.

### 2.5. Wskaźniki na żywo

**Pasek równowagi** pod okrętem to najważniejszy wskaźnik całego trybu:

- po lewej waga: masa okrętu i masa wypartej wody, różnica w tonach,
- pod kadłubem dwa znaczniki, środek masy i środek wyporu; linia między nimi pokazuje kąt, pod jakim okręt zawiśnie, a rysunek okrętu lekko się o ten kąt przechyla,
- linia wody pokazuje, jak okręt leży na powierzchni.

**Po prawej, zawsze:** zanurzenie próbne, prędkość największa, słyszalność przy wybranej prędkości, cena i budżet. Obok każdej liczby cel zlecenia i nazwa elementu, który ją ogranicza („ogranicza: grubość poszycia”). Kliknięcie liczby otwiera **Skąd ta liczba?** ze wzorem i podstawionymi wartościami.

**Uwagi.** Czerwone blokują wypłynięcie tylko wtedy, gdy próba nie ma sensu. Resztę wolno zignorować i zobaczyć, co się stanie.

| Uwaga | Warunek | Blokuje |
|---|---|---|
| Przedziały się nie mieszczą. Brakuje 6,6 m kadłuba | suma długości > część walcowa | tak |
| Okręt jest za ciężki o 140 t. Zatonie w porcie | masa > wypór kadłuba z pustym balastem | tak |
| Zanurzony będzie za ciężki o 40 t | masa > wypór kadłuba bez balastu głównego | nie |
| Za lekki, nie zanurzy się | masa z pełnym balastem < wypór | nie |
| Zawiśnie dziobem w dół o 9° | kąt trymu > 1° | nie |
| Może się przewrócić | BG < 0,15 m; blokuje poniżej 0 | częściowo |
| Kadłub wytrzyma 219 m, zlecenie chce 300 | próbna < cel | nie |
| Po salwie okręt będzie o 122 t cięższy, a zbiornik ma 80 | N·ΔW > zbiornik | nie |
| Rakieta nie wyjdzie z wody z 30 m | wynik 4.7 | nie |
| Wyrzut za mocny dla rakiety: 11,6 g | przyspieszenie > 10 g | nie |
| Rakieta nie oderwie się od wody | ciąg/ciężar < 1,3 | nie |
| Powietrza starczy na 9 strzałów z 16 | bilans butli | nie |
| Z próbnej głębokości powietrze nie wyniesie okrętu | wypór z szasowania < 1% masy | nie |

---

## 3. Tryb Próba morska

Widok z boku. Kamera trzyma okręt, można ją odsunąć. Po lewej krawędzi stoi **skala głębokości** z zaznaczonym zanurzeniem próbnym i zgniecenia. Czas: pauza, 1×, 5×, 20×. Gra sama wraca do 1×, gdy coś się dzieje, a do 0,35× od wyrzutu do ustabilizowania rakiety. Przełącznik Schemat / Realistyczny jak w Elektrowni.

### 3.1. Sterowanie

| Sterowanie | Klawisz | Działanie |
|---|---|---|
| Prędkość zadana | A / D, suwak | 0 do największej; okręt rozpędza się z bezwładnością |
| Głębokość zadana | W / S, kliknięcie na skali | automat używa sterów i zbiornika kompensacyjnego |
| Balast główny | B | napełnij / opróżnij niskim ciśnieniem (tylko na powierzchni) |
| **Szasowanie awaryjne** | przytrzymaj Spację 1 s | powietrze z butli do balastu, bez odwrotu |
| Trym | Q / E | przelewa wodę między zbiornikami trymowymi |
| Automat głębokości i trymu | T | wyłączony daje stery w ręce |
| Zalej wyrzutnie | F | 90 s na dwie rury, tylko wyrzutnia zalana |
| Kolejność i odstęp salwy | karta Salwa | klikanie rur w kolejności, odstęp 10–120 s |
| **Odpal** | Enter, potem drugi raz | otwarcie pokrywy 5 s, wyrzut |
| Wstrzymaj salwę | X | następna rura czeka |

Odpalić wolno zawsze. Przy złych warunkach przycisk jest pomarańczowy i mówi, co jest nie tak, ale działa.

### 3.2. Przebieg próby

Zlecenie składa się z 2–5 punktów na trasie, które gracz widzi na pasku u góry i płynie do nich po kolei:

1. **Wodowanie.** Okręt spuszczony na wodę osiada, kołysze się i pokazuje, czy leży równo.
2. **Zanurzenie.** Odpowietrzniki, gejzery nad balastem, 60 s.
3. **Próba głębokości.** 30 s na zadanym zanurzeniu. Kadłub trzeszczy od 70% zgniecenia.
4. **Cieśnina z bojami nasłuchowymi.** Trzeba przejść w limicie czasu i nie dać się usłyszeć. Boje pokazują okrąg, z którego okręt słychać teraz. Boje należą do własnego Urzędu Prób, nikt do nikogo nie strzela.
5. **Rejs.** Przeskok o 30–90 dni z krótką listą, co się w tym czasie zużyło.
6. **Odpalenie albo salwa.**
7. **Lot.** Kamera idzie za rakietą do 2 km, potem pasek poligonu pokazuje tor i kwadrat celu. 10 s, można pominąć.

Pogoda (wysokość i okres fali) i prąd są podane na karcie i w kolejnych podejściach **takie same**.

### 3.3. Co liczy model, a co pokazują cząstki

Komórka cząstek to ok. 0,25 m, a okno symulacji jedzie z kamerą. Morze poza oknem jest tłem. Model wysyła do silnika listę źródeł: rodzaj, miejsce, prędkość, ilość na sekundę.

| Model liczy | Cząstki pokazują |
|---|---|
| Napełnianie i szasowanie balastu | Woda w zbiornikach w przekroju, gejzery z odpowietrzników, chmura bąbli z dna zbiorników; bąble rosną w drodze do góry, bo ciśnienie spada |
| Wyrzut: ciśnienie i ruch rakiety w rurze | Pęcherz gazu wychodzący za rakietą, obłok pary w wyrzutni gazowej |
| Droga przez wodę | Bąbel wokół rakiety, warkocz piany, zawirowana woda; na powierzchni kopuła wody, która pęka, i słup spadających kropel |
| Zapłon | Płomień, dym ścielący się po wodzie, para z miejsca, gdzie płomień dotyka fali, iskry |
| Woda w pustej wyrzutni | Woda spada do rury, wypiera powietrze, wychodzi wielki bąbel |
| Prędkość i kawitacja | Bąble za śrubą dopiero po przekroczeniu progu, coraz gęstsze |
| Przeciek | Strumień o prędkości √(2gh): na 200 m tnie jak nóż i rozpyla się o przeciwną ścianę; woda zbiera się na dole przedziału i przelewa przy przechyle |
| Zgniecenie | Od najsłabszego przedziału: wgniecenie, błysk rozgrzanego powietrza, bąbel, który się zapada i odbija, odłamki, olej i powietrze idące ku górze. Kolejne przedziały zgniata co 1,5 s, licząc od pierwszego, aż do obu końców okrętu |
| Fala i lód | Powierzchnia z komórek, kra pęka na kawałki, które pływają |

Ruch powierzchni daje model fali (4.7), a silnik dokłada rozbryzgi. Cząstki dostają prędkość wody z modelu, więc fala i prąd wyglądają tak, jak działają na rakietę.

### 3.4. Awarie wynikające z projektu

Skutek zawsze zależy od przyczyny. Nie ma jednego „wybuchu”.

| Przyczyna w projekcie | Co się dzieje | Co może zrobić gracz |
|---|---|---|
| Za cienkie poszycie | Trzeszczenie od 70%, krople od 90%, zgniecenie na 100% | Zatrzymać zanurzanie |
| Za duża masa bez zapasu | Nie wynurza się po szasowaniu z głębi | Rozpędzić się i wypłynąć na sterach |
| Szybka salwa z suchych rur i słaba pompa | Okręt tonie coraz szybciej. W przykładzie [W]: 16 strzałów co 15 s z pompą 0,3 t/s to 279 m w dół | Wstrzymać salwę, dać naprzód, szasować |
| Wyrzutnie daleko od środka okrętu | Przechył; następna rakieta wychodzi krzywo | Trym, kolejność od środka, dłuższy odstęp |
| Za słaby wyrzut | Rakieta zwalnia w wodzie, staje i tonie albo opada na pokład | Podejść płycej |
| Za duża prędkość okrętu | Prąd przewraca rakietę, silnik zapala się w bok | Zwolnić, użyć automatu zawisu |
| Za mocny wyrzut | Rakieta pęka w rurze, wyrzutnia zalana, okręt cięższy po jednej stronie | Zamknąć pokrywę, wyrównać |
| Za mało butli | Ostatnie rakiety bez ciśnienia albo brak powietrza na wynurzenie | Wybrać: strzelać czy mieć zapas |
| Zbyt wysoki środek masy | Na powierzchni kołysze się i kładzie; z windą start niemożliwy | Zanurzyć się |
| Ciekłe I po długim rejsie | Część rakiet niezdatna; wyciek wypełnia rurę brunatną chmurą | Zalać rurę i stracić rakietę |
| Mało grodzi | Przeciek zalewa pół okrętu | Zamknąć przedział, szasować |

### 3.5. Niespodzianki

Od zlecenia 6 w **drugim i następnym podejściu po medalu Zaliczone** oraz zawsze w zleceniu 12 zdarza się jedna awaria. Losowana jest z ziarna próby, więc da się ją powtórzyć. Gra zwalnia, mówi, co się stało, i nie mówi, co kliknąć.

| Zdarzenie | Od czego zależy dobry ruch |
|---|---|
| Reaktor się wyłączył na 3 min | Duża bateria: płyń dalej. Mała: pełne powietrze i na górę, póki jest prędkość |
| Przeciek w przedziale | Są grodzie i zapas w kompensacji: zostań i wypompuj. Nie ma: szasuj od razu |
| Rakieta nie zapaliła i spada | Cofnij okręt albo daj naprzód, zależnie od przechyłu, żeby nie spadła na pokład |
| Pokrywa się nie domyka | Rura zostaje zalana: wyrównaj trym i zmień kolejność |
| Zacięte stery na zanurzanie | Jest prędkość: cofnij śrubą. Nie ma: przelej trym na rufę |

**W grze są trzy** (`Trial::strike`, `tests/awarie.rs`), od zadania „Osiem w rzędzie”, w każdym podejściu po medalu Zaliczone, na zmianę:

- **Zacięta pokrywa:** przy pierwszym, drugim albo trzecim otwarciu w salwie jedna pokrywa staje na 60 s. Rakieta czeka, a pozostałe lecą dalej, a spóźniona trafia tuż obok innego strzału. Bez reakcji „Szesnaście” odchyla się o 4,7 m (limit 5 m), po wstrzymaniu salwy o 0,7 m, ale salwa trwa 25–55 s dłużej [W]. Rakiety bez zapłonu nie ma: przy celu „osiem z ośmiu” odbierałaby zadanie bez żadnej decyzji.
- **Przeciek:** dziura 15 cm, łatanie trwa 4 min. Na 35 m każdy sprawdzony okręt zostaje na głębokości. Na 100 m przy 5 węzłach „Osiem w rzędzie” bez reakcji opada na ok. 260 m, a „Szesnaście” stoi, bo ma mocniejszą pompę i większy zbiornik [W].
- **Stery zacięte na zanurzanie:** 90 s. Przy 20 węzłach ciągną ok. 65 m w dół, a po zatrzymaniu śruby o połowę mniej [W].

Awaria przychodzi po 30–90 s spokojnego pływania pod wodą, nigdy w czasie strzałów ani głębiej niż na 60% zgniecenia. Szasowanie po 8 s ratuje każdy gotowiec, z dziurą w dowolnym przedziale.

Reaktor wyłączony na 3 min odpada w tej postaci: silnik awaryjny daje ok. 7 węzłów, a bateria 60 t starcza na ponad 4 godziny, więc gracz nie miałby o czym decydować [W].

**Warunek odbioru tej części:** dla każdego zdarzenia istnieją dwa zaliczone projekty, które wymagają innego ruchu, i każdy zaliczony projekt da się uratować. To ma być test, a nie zapewnienie.

---

## 4. Model

Kod: `src/model/` bez grafiki. Jednostki w kodzie: metry, sekundy, **tony**, kiloniutony, radiany; ciśnienie w kPa. Stały krok 0,02 s dla okrętu i 0,001 s dla rakiety w wodzie. Ten sam projekt, ziarno i sterowanie dają zawsze ten sam wynik.

**Stałe:** g = 9,81 m/s², woda morska ρ = 1,025 t/m³, ciśnienie powietrza p₀ = 101,3 kPa, promień Ziemi R_Z = 6371 km.

Oznaczenia: `D` średnica kadłuba mocnego, `L_c` długość części walcowej, `a` odstęp kadłuba lekkiego, `t` grubość, `A = πD²/4`, `D_o = D + 2a`, `A_o = πD_o²/4`.

### 4.1. Objętość, masa, wypór

```
objętość kadłuba mocnego      V_p = A·L_c + π·D³/12               (denka o głębokości D/4)
długość całkowita             L   = L_c + 3,5·D_o                 (dziób 1,3·D_o, rufa 2,2·D_o)
powierzchnia opływana         S   = π·D_o·(L_c + 2,53·D_o)
powierzchnia poszycia mocnego S_p = π·D·L_c + 2,76·A
końce poza kadłubem mocnym    V_k = 1,967·A_o·D_o − π·D³/12
balast główny                 V_b = 0,6·V_k + 0,75·(A_o − A)·L_c
objętość rzeczy na zewnątrz   V_z = m_lekkiego/7,85 + N·(π·D_w²/4)·h_garbu + V_butli
wypór w zanurzeniu            W   = ρ·(V_p + V_z)                 [t]
garb                          h_garbu = max(0; L_w − 0,95·D)
```

- Zanurzony okręt jest neutralny, gdy masa całkowita **bez wody w balaście głównym** równa się `W`. Woda w pełnym balaście ani nie pomaga, ani nie szkodzi: otacza ją taka sama woda.
- **Zapas pływalności** = `V_b / (V_p + V_z)`. Przy pustym balaście okręt wynurza się, aż nad wodą zostanie tyle objętości.
- „Wyporność podwodna” w opisie okrętu to `ρ·(V_p + V_z + V_b)`, a nawodna to `W`.
- Zanurzenie na powierzchni liczy się z odcinka koła, bisekcją: część koła poniżej wody = `1/(1 + zapas)`.

### 4.2. Środek masy, środek wyporu, trym

Oś x od środka części walcowej, dodatnia **ku dziobowi** (na ekranie w lewo, rysunek odbija znak); z od osi kadłuba, dodatnia w górę.

```
x_G = Σ m_i·x_i / Σ m_i          z_G = Σ m_i·z_i / Σ m_i
środek wyporu: (0; 0) dla symetrycznego kadłuba      BG = −z_G
kąt w zanurzeniu:  tan θ = x_G / BG
```

Położenia z_i [G]: reaktor −0,05·R, maszynownia −0,1·R, przedziały nad zęzą +0,15·R, wyrzutnie h_garbu/2, urządzenia w zęzie −0,78·R, ołów −0,85·R, poszycie i osprzęt 0. R = D/2.

- Na powierzchni kadłub okrągły ma metacentrum w swojej osi, więc poprzeczna stateczność to **ta sama liczba BG**. Jeden wskaźnik mówi o obu stanach.
- Na powierzchni okręt prawie się nie przegłębia, bo trzyma go długa linia wody. Pod wodą tej podpory nie ma i już 10 t na złym końcu przechyla go o kilka stopni. To jedna z głównych niespodzianek dla gracza.
- Reaktor i maszynownia na rufie wymagają ołowiu na dziobie. W przykładach z części 5 wypada on ok. 20–24 m przed środkiem.

### 4.3. Balast i sprężone powietrze

```
ciśnienie na głębokości h      p = p₀ + ρ·g·h                    [kPa]; w barach dzielić przez 100
napełnianie balastu            60 s do pełna przy otwartych odpowietrznikach
powietrze w butlach            zapas = 250 bar · V_butli         [bar·m³]
szasowanie objętości V na h    zużycie = p(h)[bar] · V
tempo szasowania               do 60 bar·m³/s na każdy m³ butli przy pełnym ciśnieniu, maleje z ciśnieniem w butli
strzał z wyrzutni powietrznej  zużycie = p_wyrzutu[bar] · V_wyrzutni
```

Powietrze w balaście rozpręża się w drodze do góry: `p·V = const`, nadmiar uchodzi dołem. Dlatego wynurzanie samo przyspiesza. Sprężarka na powierzchni uzupełnia 250 bar·m³ na minutę.

### 4.4. Głębokość zgniecenia

```
p_zgn = 2·σ·t / D            (naprężenie w ściance rury)
h_zgn = p_zgn / (ρ·g)        h_próbna = h_zgn / 1,5
```

Wyboczenia między wręgami nie liczymy; masa wręg (mnożnik 1,4) zakłada, że są dość gęste. Zgniata się przedział z najmniejszym zapasem: domyślnie najdłuższy odcinek między grodziami, i tam zaczyna się obraz.

Wniosek pokazywany graczowi: `udział poszycia = 1,4 · 2 · (ρ_s/ρ) · p_zgn/σ`. Średnicy w tym wzorze nie ma.

### 4.5. Opór, prędkość, stery, bateria

```
opór            F = ½·ρ·C·S·v²          C = 0,0033
garb            dolicz do C·S:  C·2·h·L_wyrzutni + 0,05·h·0,7·D
moc na wale     P = F·v / 0,75          v_max = (2·0,75·P / (ρ·C_S))^(1/3)       C_S = C·S z garbem
moc             P = sprawność · Pt      (0,15; cicha maszynownia 0,13)
stery           F_s ≤ ½·ρ·30 m²·0,6·v²   na każdą parę, dziobową i rufową
bateria         0,03 MWh na tonę; silnik awaryjny 0,4 MW
```

Na powierzchni prędkość największa to 0,7 podwodnej [G], bo okręt robi falę.

### 4.6. Hałas i wykrycie

Skala jest umowna i dobrana do gry [G]. To nie są dane prawdziwych okrętów.

```
pompy reaktora   lekki 128, zwykły 120, cichy 108   + 10·log₁₀(część mocy, najmniej 0,2)
                 cichy powyżej 30% mocy: +12
maszynownia      lekka 141, zwykła 135, cicha 123   + 10·log₁₀(max(P; 0,5)/10 MW)
opływ            120 + 60·log₁₀(v / 5 m/s) + 10·log₁₀(S / 3000 m²)   garb powyżej 1 m: +4
kawitacja        gdy v > v_k:  145 + 60·log₁₀(v / v_k)
                 v_k = √( p(h) / (½·ρ·K) )            K: śruba zwykła 31, skośna 14
zdarzenia        zalewanie rur 135 przez 90 s; wyrzut 165 przez 5 s; pompa kompensacyjna 125
razem            L = 10·log₁₀( Σ 10^(Lᵢ/10) )
słyszalność      r = 10^((L − 70)/20)  metrów
```

Co 6 dB mniej to dwa razy mniejsza odległość. Najgłośniejszy składnik jest zawsze nazwany na ekranie, bo wyciszanie czegokolwiek innego nic nie da.

### 4.7. Wyrzut i droga przez wodę

`m` masa rakiety, `A_r` jej przekrój, `L_r` długość, `V_r = 0,92·A_r·L_r`, `h` głębokość pokrywy, `Δp` nadciśnienie ponad wodę przy pokrywie, `u` prędkość okrętu względem wody.

```
w rurze          a = Δp·A_r/m − g           v_wylot = √(2·a·L_r)
ciśnienie gazu   p_wyrzutu = p₀ + ρ·g·h + Δp
w wodzie         1,05·m·dv/dt = −½·ρ·0,15·A_r·v²·f₁ − m·g + ρ·g·V_r·f
                 f = część rakiety pod wodą, f₁ = min(1; 2f); start: środek rakiety na h − L_r/2
bok              u_b = u + (π·H/T)·e^(−k·z)     k = (2π/T)²/g      z: głębokość środka rakiety
obrót            I·dω/dt = 0,04·ρ·V_r·u_b·v·f       I = m·L_r²/12     dθ/dt = ω
zapłon           0,4 s po wyjściu ogona:  v_z = v_ogon − 0,4·g     θ_z = θ + 0,4·ω
sterowanie       α = 6·(ciąg/ciężar)·g·sin(6°)/L_r        θ_max = θ_z + ω²/(2α)
kąt początkowy   θ₀ = przechył okrętu w chwili strzału
```

**Udany start:** rakieta wyszła, `v_z ≥ 5 m/s`, `θ₀ + θ_max ≤ 25°` (30° od zlecenia 8, 40° od 11), przyspieszenie w rurze ≤ 10 g. W próbie ruch po zapłonie liczy się dalej w 2D, z dyszą odchylaną do 6°, i to on decyduje. Wzory służą Sprawdzeniu projektu.

Mnożnik 0,04 to przyjęte osłonięcie rakiety bąblem gazu [G]. Publicznych liczb do sprawdzenia nie znalazłem, więc ta część jest strojona tak, żeby typowe odpalenia z 30–50 m przy małej prędkości się udawały, jak u prawdziwych okrętów.

**Fizyka sama zawsze woli płycej.** Powód, by zejść głębiej, dają cele zlecenia i dwie rzeczy: przy pokrywie płycej niż 15 m okręt widać z powietrza (próba odejmuje medal Popis), a fala przechyla go mocniej.

```
fala            λ = g·T²/(2π)
przechył okrętu na powierzchni   θ_f = (π·H/λ)·|sin(π·L/λ)/(π·L/λ)|       pod wodą razy e^(−k·h)
```

Długi okręt na krótkiej fali prawie się nie kołysze. Start z windy: gracz łapie chwilę, gdy pokład jest poziomo.

### 4.8. Masa po strzale i ruch okrętu

```
V_w = (π·D_w²/4)·L_w
sucha:    ΔW = ρ·V_w − m                         (rura napełnia się cała)
zalana:   ΔW = ρ·V_r − m                         (woda wokół rakiety już była)
          przed salwą trzeba dolać do rury ρ·(V_w − V_r) ze zbiornika kompensacyjnego
odrzut    ped = m·v_wylot, w dół, w miejscu rury
```

Dodatnie ΔW: okręt jest cięższy. Prawie każda rakieta w grze jest cięższa od swojej wody, więc zalana rura po strzale zostawia okręt lżejszy o 1–8 t.

```
pion      2·M·dw/dt = (ΣΔW − B)·g + F_sterów − ½·ρ·0,85·L·D·w·|w|         w > 0: w dół
obrót     I = 2·M·L²/16      I·dω/dt = (M_ład − M_trym)·g − M·g·BG·sin θ − c·ω     c = 0,5·√(I·M·g·BG)
zbiornik  B dąży do: ΣΔW + 0,3·z + 15·w   (z, w: odchyłka głębokości i prędkość), najwyżej ±40 t poprawki,
          nie szybciej niż pompa [t/s]. Bez automatu zawisu: B dąży do ΣΔW
stery     F = −(0,02·z + 0,6·w)·0,05·M·g, ograniczone siłą sterów
trym      M_trym dąży do M_ład + M·BG·(sin θ + 20·ω), nie szybciej niż pompa · odległość zbiorników [t·m/s]
```

`M_ład = Σ ΔW_i·x_i`. Zbiornik kompensacyjny stoi w środku okrętu albo ma własne x i wtedy też wchodzi do momentu.

### 4.9. Rakieta w locie, trwałość, przeciek, lód

```
człon             m_p = ρ_p·wyp·A_r·l     m_suchy = ε·m_p
masa u góry       ładunek + 200 kg + 30·D_r²  kg
długość           L_r = D_r + Σ(l_i + 0,5·D_r)
delta-v           Δv = Σ I_sp·g·ln(m_start/m_koniec)         liczone od góry rakiety
ciąg              T = m_p·I_sp·g / czas
straty            0,5·g·Σ czasów + 150 m/s
prędkość końcowa  v = Δv − straty
zasięg            ν = v²/(g·R_Z)      zasięg = 2·R_Z·arcsin( ν/(2−ν) )       dla ν < 1; dalej pół obwodu Ziemi
sprawne po czasie n = zaokr( N·e^(−czas/τ) )
przeciek          Q = 0,6·A_dziury·√(2·g·h)      gdy przedział nabiera ciśnienia, h maleje
lód               siła potrzebna do przebicia = 100 t · grubość[m]²   [G]
```

Zasięg to wzór na najdalszy rzut na kuli, z prędkością nadaną od razu przy ziemi. W próbie lot powyżej 2 km jest animacją toru o tym zasięgu.

### 4.10. Testy kontrolne

Policzone skryptem, nie w głowie. Wstawić do `tests/model.rs`.

| Nr | Wejście | Wynik | Tolerancja |
|---|---|---|---|
| K1 | Kadłub D 10 m, L_c 77 m | V_p = 6309 m³ | 0,1% |
| K2 | Ten kadłub, stal B 30 mm: zgniecenie | 3,30 MPa, 328 m; próbna 219 m | 0,5% |
| K3 | Stal A, D 4,7 m, t 18,5 mm: zgniecenie | 266 m | 0,5% |
| K4 | Udział poszycia, stal B, próbna 200 m i 400 m | 0,118 i 0,235 | 1% |
| K5 | Grubość na próbną 200 m, stal B, D 8 / 10 / 12,8 m | 21,9 / 27,4 / 35,1 mm | 1% |
| K6 | Część przekroju poniżej z = −0,55·R | 0,168 | 1% |
| K7 | Trym: 10 t przesunięte o 5 m i 30 m, M 6500 t, BG 0,30 m | 1,47° i 8,75° | 1% |
| K8 | Kadłub na powierzchni, 88% objętości pod wodą | zanurzenie 0,822·D | 1% |
| K9 | Szasowanie 784 m³ na 30 m i na 200 m | 3160 i 16 550 bar·m³ | 1% |
| K10 | Prędkość: S 3050 m², 11 MW i 22 MW | 22,7 i 28,6 węzła | 1% |
| K11 | Próg kawitacji na 50 m i 100 m: śruba zwykła; skośna | 12,0 i 16,2 w.; 17,8 i 24,1 w. | 1% |
| K12 | Słyszalność przy 110, 130, 150 dB | 100 m, 1 km, 10 km | 1% |
| K13 | Przeciek, dziura 10 cm, 200 m | 303 kg/s | 1% |
| K14 | Zasięg dla v = 1500, 3000, 5000, 7000 m/s | 234, 990, 3220, 8928 km | 0,5% |
| K15 | Człon: I_sp 240 s, masa 14,4 t → 6,18 t | Δv 1992 m/s | 0,5% |
| K16 | **Rakieta wzorcowa „Szczupak”**: D 1,4 m, Stałe I 4,1 m/55 s i 1,8 m/60 s, ładunek 500 kg | 14,96 t; 8,70 m; Δv 5179 m/s; 2432 km; ciąg/ciężar 2,50 | 0,5% |
| K17 | Szczupak z ładunkiem 300 i 1000 kg | 2903 i 1700 km | 1% |
| K18 | Szczupak: wyrzut z 30 m, Δp 0,9 MPa, u 1 m/s, fala 2 m/7 s | wylot 38,0 m/s; dziób na powierzchni 31,5; ogon 28,4; zapłon na 24,5 m/s; θ_max 10,4°; 8,4 g; gaz 13,0 bar | 2% |
| K19 | To samo, Δp 0,30 MPa | wychodzi, v_z 6,1 m/s | 5% |
| K20 | To samo, Δp 0,20 MPa | **nie wychodzi** | – |
| K21 | K18 przy u = 0, 2, 4 m/s | θ_max 2,45°; 18,9°; 37,8° | 5% |
| K22 | K18 z 15, 30, 45 m przy fali 5 m/12 s | θ_max 4,9°; 15,1°; 29,2° | 5% |
| K23 | Fala T 10 s, H 3 m: λ; przechył okrętu 84 m i 157 m | 156 m; 2,03°; 0,02° | 3%; ±0,05° |
| K24 | ΔW Szczupaka: sucha i zalana | +7,6 t i −2,3 t | ±0,1 t |
| K25 | Sucha rura 20 m od środka, M 6532 t, BG 0,64 m | 2,1° po ustaleniu | 2% |
| K26 | Prędkość wynurzania, nadmiar wyporu 102,5 t, L 112 m, D 10 m | 1,44 m/s | 2% |
| K27 | Sprawne po 90 dniach, z 8: Ciekłe I, Stałe I, Ciekłe II | 5, 8, 8 | dokładnie |
| K28 | Bateria: 0,4 MW na wale zamiast 11, okręt z K10 | 7,5 węzła | 1% |
| K29 | Salwa 16 z okrętu nr 8 (patrz niżej), sucha, co 30 s, pompa 0,8 t/s | najgłębiej 5,5 m poniżej zadanej | 15% |
| K30 | Ta sama salwa co 15 s, pompa 0,3 t/s | spada o ponad 200 m | – |
| K31 | Ta sama salwa, zalana, co 30 s | odchyłka poniżej 1 m | – |

Do K29–K31: M 6532 t, L 112 m, D 10 m, BG 0,64 m, rury w 8 kolumnach co 3,47 m symetrycznie wokół x = −0,55 m, `m·v_wylot` = 570 t·m/s, trym 6 t·m/s, u 1,5 m/s, automat zawisu włączony, kolejność od dziobu, wynik po 180 s od końca salwy.

### 4.11. Czy to przypomina prawdziwe okręty i rakiety

Wymiary i masy z angielskiej Wikipedii. Średnice kadłuba mocnego, grubości i moce cieplne są moim założeniem, bo dobrych danych publicznych nie ma.

| Okręt | Publicznie [P] | Model [W] |
|---|---|---|
| George Washington (1959) | 6055 t na powierzchni, 6817 t pod wodą, 116 m, 22 w., próbna 210 m | wypór 6118 t, z balastem ok. 6920 t, 106 m, 23,2 w., próbna 210 m przy 29 mm; na ołów zostaje 11% masy |
| Projekt 658 (1960) | ok. 4080 t i 5345 t, 114 m, 26 w. | 3963 t, 115 m, 27,9 w.; **brakuje 8% masy** |
| Projekt 667A (1967) | 7700 t i 9300–9600 t, 128–132 m, 27 w. | 7665 t, 143 m, 29,5 w., ołów 7% |
| Ohio (1981) | 16 764 t i 18 750 t, 170 m, 20–25 w., ponad 240 m | 17 020 t, 167 m, 23,3 w., ołów 20% |
| Typ VIIC (1940), tylko kadłub | 4,7 m, 18,5 mm, zgniecenie obliczone na 250 m | 266 m (stal A) |

Wielkie okręty z kilkoma kadłubami obok siebie (Tajfun) do tego modelu nie pasują i w grze ich nie ma.

| Rakieta | Publicznie [P]: masa, długość, zasięg | Model [W] |
|---|---|---|
| R-13 | 13,7 t, 11,8 m, 600 km | 14,0 t, 9,0 m, 681 km |
| Polaris A-1 | 13,1 t, 8,7 m, 2200–2600 km | 14,4 t, 8,6 m, 2371 km |
| R-27 | 14,2 t, 8,9 m, 2400 km | 14,3 t, 8,8 m, 2978 km |
| Polaris A-3 | 16,2 t, 9,9 m, 4600 km | 18,6 t, 9,8 m, 4545 km |
| R-29 | 32,8 t, 13,2 m, 7700 km | 30,4 t, 13,4 m, 5323 km |
| Trident II | 59 t, 13,6 m, 7600 km | 56,3 t, 13,7 m, 5949 km |
| R-39 | 84 t, 16,1 m, 8300 km | 83,2 t, 15,8 m, 10 640 km |

Masa zgadza się do 15%, zasięg do ok. 30%. Masy ładunku i podział na człony są przyjęte, a paliwo ma tylko pięć rodzajów. Test w repo: masa ±20%, zasięg ±35%. Nie dostrajać dokładniej: gra ma uczyć zależności, a nie odtwarzać konkretne rakiety.

---

## 5. Postęp

Archipelag **Morena**, zmyślone państwo na pustym oceanie. Zleca **Urząd Prób Morskich**, gracz prowadzi **biuro Głębia**. Rakiety lecą na Poligon Północny, siatkę pustych kwadratów z pływającymi tarczami. Przeciwnika, wojny i mapy świata nie ma.

Nowy element jest dostępny **od** podanego zlecenia, bo jest w nim potrzebny. Wszystkie zlecenia można powtarzać z późniejszą techniką, ale medal Oszczędny liczy się tylko z techniką z epoki.

Projekt wzorcowy policzony jest modelem (masa, miejsce, cena). Budżet to jego cena z zapasem 6–10%, razem ze śrubą, zbiornikami, pompami, automatem zawisu i ładunkami gazowymi.

### Epoka I: Na powierzchni

| # | Zlecenie | Cele | Wzorzec → budżet | Nowe | Czego uczy |
|---|---|---|---|---|---|
| 1 | **Pierwsze zanurzenie** | Napraw gotowy okręt. Zejdź na 60 m, wróć, wystrzel 1 rakietę na 300 km | 183 → 200 | winda, Ciekłe I, stal A | Masa = wyparta woda. Trym |
| 2 | **Trzy z kiosku** | 3 rakiety po 600 km, ładunek 1000 kg, wszystkie w 15 min od wynurzenia, fala 3 m/10 s, próba 140 m | 243 → 265 | garb i kiosk, tankowanie | Rakieta dyktuje kadłub. Powierzchnia jest niebezpieczna |

W zleceniu 1 startowy okręt ma część walcową 43 m, a przedziały potrzebują 49,6 m [W]. Gracz chwyta za rufę, wydłuża do 50 m i widzi, jak masa i wypór się zrównują. Pierwsza rakieta leci po ok. 5 minutach.

W zleceniu 2: 12 min zajmują same windy (3 × 4), więc na złapanie poziomu na fali zostają 3 minuty, a tankowanie przed startem się nie mieści. Popis: cała trójka w 13 minut.

### Epoka II: Spod wody

| # | Zlecenie | Cele | Wzorzec → budżet | Nowe | Czego uczy |
|---|---|---|---|---|---|
| 3 | **Korek** | Wypchnij makietę z 15 m tak, żeby wyskoczyła 10 m nad wodę. Trzy udane próby z rzędu | 186 → 205 | wyrzutnia powietrzna, Stałe I, sucha i zalana | Ciśnienie, praca gazu, opór wody |
| 4 | **Spod fali** | Pierwsza prawdziwa rakieta z pokrywą na 25 m, 1000 km, fala 2,5 m. Drugi strzał w ciągu 5 min | 237 → 255 | zapłon nad wodą | Prędkość okrętu przewraca rakietę |
| 5 | **Cisza w cieśninie** | 20 km między bojami w 75 min, słyszalność poniżej 600 m. Potem 1 rakieta z 25 m | 307 → 330 | nasłuch, śruba skośna, zwykła maszynownia | Hałas i kawitacja |

Makieta 12,6 t z 15 m [W]: przy 0,15 MPa nie wychodzi, przy 0,2 wystaje i chlapie z powrotem, przy 0,3 skacze 8 m, przy 0,4 skacze 14 m. To najlepsza zabawka w całej grze i ma być dostępna też osobno, jako **Basen prób**.

W zleceniu 5 lekka maszyna daje 887 m słyszalności przy potrzebnych 8,6 węzła, a zwykła ok. 460 m, ale jest o ok. 40 mln droższa i wymaga dłuższego kadłuba [W].

### Epoka III: Salwa

| # | Zlecenie | Cele | Wzorzec → budżet | Nowe | Czego uczy |
|---|---|---|---|---|---|
| 6 | **Osiem w rzędzie** | 8 rakiet po 1400 km z 25 m w 6 min, przechył do 3°, głębokość ±5 m, próba 200 m | 393 → 425 | stal B, dwa rzędy, automat zawisu, karta Salwa | Masa po strzale, środek masy, kolejność |
| 7 | **Dziewięćdziesiąt dni** | 20 węzłów na 150 m, rejs 90 dni, potem 7 rakiet po 2500 km z 25 m | 402 → 430 | Ciekłe II, trwałość | Paliwo, które czeka |
| 8 | **Szesnaście** | 16 rakiet po 2200 km z 30 m w 10 min, głębokość ±5 m, 20 węzłów, próba 210 m | 534 → 575 | wyrzutnia gazowo-parowa | Wszystko naraz |

Zlecenie 6 ma dwie drogi za tę samą cenę [W]: rakieta dwustopniowa 8,5 m w kadłubie 9 m (2153 km) albo jednostopniowa 8 m w kadłubie 8,6 m (1493 km). Zlecenie 7 [W]: gotowiec ma Stałe I w kadłubie 9,5 m za 402 mln, a najtańszy znaleziony okręt Ciekłe II za 238 mln. Zasięg to 2500 km, bo 2000 km spełniał bez zmian okręt nr 6. Popis to 8 rakiet po 180 dniach: ze Stałego I zostaje wtedy 7 z 8, więc trzeba trwalszego paliwa albo zapasowych rur. Ciekłe I przechodzi samo zaliczenie dopiero z 12 rurami.

Rejs to przycisk w próbie: okręt musi wisieć w zanurzeniu i nic nie może lecieć. Każde naciśnięcie dodaje 90 dni. Zegar próby stoi, a niesprawne rakiety są przekreślone. Które rury zawiodą, zależy tylko od ich numeru, więc ta sama próba daje ten sam wynik. Wycieku ciekłego paliwa jeszcze nie ma.

Zlecenie 8 ma trzy [W]:

| Projekt | Cena | Ołów | Prędkość | Słychać przy 8 w. |
|---|---|---|---|---|
| D 10 m, L_c 77 m, zwykła maszyna | 534 | 13,5% | 22,7 w. | 460 m |
| D 9 m, L_c 92 m, garb 1,2 m | 529 | 12,4% | 22,3 w. | 515 m |
| D 9,4 m, L_c 73 m, lekka maszyna | 483 | 17,8% | 23,4 w. | 890 m |

To samo da się zrobić na wyrzutni powietrznej, o 24 mln taniej: 16 strzałów zużywa ok. 4590 z 5000 bar·m³ w butlach 20 m³ [W]. Powietrza na awaryjne wynurzenie już wtedy nie ma. Bez powiększania butli to świadome ryzyko.

Trzeci projekt z tabeli zdobywa medal Oszczędny, a Popis („przez cieśninę z 600 m słyszalności”) tylko dwa pierwsze.

### Epoka IV: Daleko i cicho

| # | Zlecenie | Cele | Wzorzec → budżet | Nowe | Czego uczy |
|---|---|---|---|---|---|
| 9 | **Pod lodem** | Przebij 1 m lodu, wystrzel 4 rakiety na 2500 km w 6 min, wróć pod lód na 50 m | 324 → 350 | wzmocniony kiosk, lód | Siła wyporu |
| 10 | **Daleki kwadrat** | 16 rakiet po 4500 km z 40 m w 10 min, głębokość ±5 m, próba 300 m | 638 → 690 | stal C, Stałe II | Zapas prędkości, udział masy |
| 11 | **Cichy olbrzym** | 24 rakiety po 7500 km z 40 m w 12 min, 10 km w 66 min słyszalne najwyżej z 160 m, próba 280 m | 987 → 1065 | reaktor cichy, Stałe III, trzy człony | Skala |
| 12 | **Rejs mistrzowski** | Jedna trasa: 20 km w 75 min słyszalne najwyżej z 500 m, lód 1 m między 30. a 34. km, 16 rakiet po 7000 km z 40 m w 10 min przy fali 5 m, zawsze dwie awarie | 767 → 825 | — | Egzamin i tablica rekordów |

Zasady rejsu mistrzowskiego po przeglądzie z 27.12.2026:

- Okręt nie ma biegu wstecz, więc 1,5 km przed końcem lodu gra ostrzega i zatrzymuje przewijanie. Kto minie lód, dowiaduje się, że musi zacząć od nowa.
- Salwa liczy się tylko przy pełnej fali. Przy lodzie fala gaśnie, a strzał przez przerębel omijałby najtrudniejszą część zadania.
- Szybki przycisk nie proponuje wynurzenia, dopóki okręt nie jest pod lodem, bo przerwałby cichy odcinek.
- W zadaniu „Pod lodem” wolno strzelać przez przerębel także spod wody.

Wzorce 1–8, 10 i 11 mieszczą się i ważą tyle, ile trzeba. Samą salwę symulowałem tylko w nr 6 i 8. W nr 6 pompa 0,3 t/s gubi 6,9 m głębokości, a 0,5 t/s tylko 3,0 m, przy suchych rurach i odstępie 45 s [W]. Nr 9 jest w grze [W]: osobny, mniejszy okręt z 4 rakietami w suchych rurach. Jego zbiornik kompensacyjny (54 t) nie wystarcza na 100 t potrzebne do złamania lodu, więc trzeba szasować; zbiornik 200 m³ przebija lód samymi pompami (Popis). Zwykły kiosk łamie lód, ale się gniecie i cel przepada. Próba zaczyna się 40 m pod lodem, a przerębel zostaje w miejscu przebicia. Nr 12 jest w grze [W]: `tests/zlecenia.rs` przepływa całą trasę sześć razy z różnymi parami awarii i gotowiec zalicza każdy rejs. Popis (330 m) wymaga kadłuba 11,5 m bez garbu za 661 mln, najtańszy sprawdzony okręt kosztuje 594 mln.

Nr 11 jest w grze po nr 10 [W], bez tratwy: 160 m wymaga cichego reaktora i cichej maszynowni razem. Popis (125 m) wymaga kadłuba 11,5 m bez garbu za 909 mln, a Oszczędny wąskiego kadłuba 9,5 m ze stali B za 830 mln, więc to dwa różne okręty.

Nr 10 jest w grze zaraz po nr 8 [W]: okręt z krótką rakietą na Stałym III, kadłubem 9 m ze stali B i lekką maszyną zalicza go za 410 mln, a Popis (salwa w 3 min, pochylenie do 0,3°) wymaga ok. 10 węzłów i strzelania na zmianę z obu końców.

Do każdego wzorca trzeba w repo testu: zalicza zlecenie w modelu, a **drugi, inny projekt też**.

### Okręt nr 8 w całości (do gotowca i testów)

D 10 m, L_c 77 m, stal B 30 mm, bez odstępu, 6 grodzi, 16 suchych rur ze Szczupakiem. Wypór 6532 t, balast główny 770 m³, garb 0,2 m, próbna 219 m, 111 ludzi.

| Od dziobu | Długość [m] | Masa [t] | Środek x [m] |
|---|---|---|---|
| Załoga | 20,4 | 555 | 28,3 |
| Centrala | 4,6 | 120 | 15,8 |
| Wyrzutnie 8 × 2 z rakietami | 28,2 (z luzem) | 488 | −0,6 |
| Reaktor zwykły, 78 MW | 12,3 | 1158 | −20,8 |
| Maszynownia zwykła, 11,7 MW | 11,5 | 542 | −32,7 |

Do tego poszycie 869, grodzie 148, osprzęt 1262, kadłub lekki 283, sonar 100, bateria 100, butle 26. Z 80 t wody w kompensacji zostaje 801 t ołowiu ze środkiem 23,8 m przed środkiem kadłuba, a BG wychodzi 0,64 m [W]. Do suchej salwy woda w kompensacji musi mieć co najmniej 16 × 7,6 = 122 t, więc ołowiu jest wtedy ok. 760 t.

### Samouczki

Krótkie, osobne od zadań i zawsze dostępne nad ich listą (`src/screens/lesson.rs`). Nie blokują zadań i nie dają medali.

- Gracz dostaje pożyczony okręt i spokojne morze. Jego projekt, zadanie i próba czekają z boku i wracają po samouczku.
- Jeden krok to jedna czynność i jej powód. Krok kończy się sam, gdy gracz ją zrobi; „Dalej” jest tylko tam, gdzie wystarczy przeczytać.
- Następna karta zaczyna się od skutku z liczbą z modelu, na przykład „Zasięg wzrósł z 1374 do 2523 km”. Gracz widzi, co dała jego zmiana.
- Błąd, który uczy, pokazujemy celowo: kadłub pęka za głęboko, a rakieta odpalona w biegu się przewraca. Zaraz potem gracz go naprawia.
- Ramka pokazuje właściwy przycisk. Gdy jest on poza widoczną częścią panelu, strzałka mówi, w którą stronę przewinąć.
- Na telefonie trzymanym pionowo karta przechodzi na górę, gdy zasłoniłaby okręt. W czasie lotu rakiety stoi na dole.
- Nieudana próba nie kończy samouczka: karta podaje przyczynę i prosi o „Od nowa”. Samouczek cofa się tylko do początku tego wyjścia w morze, a poprawki w projekcie zostają.
- O wyniku mówi karta samouczka, więc zwykła karta wyniku próby się nie pokazuje.
- Na końcu jest karta „Samouczek zaliczony”: wynik gracza, trzy rzeczy, które już umie, i zadanie, w którym się przydadzą. Samouczek zalicza się, gdy ta karta się pojawi. Stąd można iść do następnego, powtórzyć go albo wrócić do listy.
- Liczby w tekstach sprawdza `tests/samouczki.rs`. Ten sam test przechodzi każdy samouczek na dużym ekranie i na telefonie trzymanym pionowo i poziomo.

| Samouczek | Czego uczy |
|---|---|
| Zanurz się i wróć | głębokość, przewijanie, wskaźniki z rachunkiem, start z windy |
| Wzmocnij kadłub | co się dzieje za głęboko, poszycie, równoważenie ołowiem, powrót na tę samą głębokość |
| Strzał spod wody | głębokość pokrywy, prąd wody a rakieta, wyrzut i zapłon nad falą, zapas powietrza |
| Taniej, a tak samo dobrze | mniejszy reaktor, krótszy kadłub, koszt, sprawdzenie na próbie |
| Rakieta na dwa człony | zasięg, drugi człon, długość rakiety, dopasowanie okrętu, własny strzał |
| Płyń po cichu | kawitacja, głębokość i prędkość a hałas |
| Osiem strzałów z rzędu | kolejność i odstęp salwy, zapowiedź, prędkość a trzymanie głębokości |

---

## 6. Zakres i kolejność

### Co jest najważniejsze dla frajdy

1. **Dziesięć sekund od „Odpal” do zapłonu.** Pęcherz gazu, kopuła wody, rakieta wisi w powietrzu i dopiero wtedy ogień. Jeśli to nie cieszy za dwudziestym razem, reszta nie pomoże.
2. **Okręt reaguje.** Po strzale kiwa się, tonie, wypuszcza powietrze. Gracz czuje, że to jego projekt.
3. **Natychmiastowy powrót do poprawki.** Od raportu do ponownego strzału poniżej 30 sekund; próbę można zacząć od dowolnego punktu, który już się raz zaliczyło.
4. **Zrozumiała porażka** z jedną liczbą.

### Wersja 1

- Zlecenia **1, 3, 4** i **Basen prób**. Przeskok „wynurz się, żeby strzelić” → „strzel spod wody” jest już w pierwszej godzinie. Zlecenie 2 wchodzi zaraz potem.
- Projekt: kadłub, stal A, wszystkie przedziały w odmianie lekkiej, butle, bateria, zbiorniki, ołów z przyciskiem Równoważ, 1–3 rury w jednym rzędzie, garb.
- Rakieta: jeden człon, Ciekłe I i Stałe I, ładunek. Wyrzutnia: winda i powietrzna, sucha i zalana.
- Próba: wodowanie, zanurzenie, głębokość, odpalenie, powtórka, raport, trzy medale.
- Cząstki: balast, wyrzut, przebicie powierzchni, zapłon, przeciek, zgniecenie.
- Widok Realistyczny jest główny, Schemat prosty. Dźwięk liczy na bieżąco `src/sound.rs`, bez nagrań: fale, maszyny, śruba, powietrze, przeciek i silnik rakiety idą za wartościami z próby, a zdarzenia mają własne odgłosy. Wyłącza go przycisk w próbie albo klawisz M. Ping sonaru oznacza zrobiony cel. Gra jest po polsku i po angielsku. Napisy powstają po polsku, a tuż przed rysowaniem tłumaczy je tabela `src/lang/en.txt`. Nowy napis trzeba tam dopisać, inaczej nie przejdzie test `tests/angielski.rs`. Język bierze się z przeglądarki, a przycisk na liście zadań go zmienia.
- **Nie ma:** hałasu, nasłuchu, dwóch rzędów, rejsów, niespodzianek, lodu.

### Kolejność prac

| Etap | Co | Gotowe, gdy |
|---|---|---|
| 0 | Model okrętu, wyrzutu i rakiety bez grafiki | przechodzą K1–K28 |
| 1 | **Basen prób**: okręt na sztywno, suwak ciśnienia i głębokości, przycisk Odpal, cząstki | film z odpalenia podoba się bez tłumaczenia; 0,15 / 0,2 / 0,4 MPa wyglądają wyraźnie inaczej |
| 2 | Edytor okrętu i rakiety, Sprawdzenie projektu, pasek równowagi | okręt nr 8 złożony ręcznie daje liczby z części 5 |
| 3 | Próba morska: ruch, balast, głębokość, zgniecenie, raport | zlecenie 1 od początku do końca |
| 4 | Zlecenia 3 i 4, medale, zapis = **wersja 1** | ktoś nowy strzela spod wody w pierwszej godzinie |
| 5 | Zlecenie 2, hałas i zlecenie 5 | lekka i zwykła maszyna dają różny wynik |
| 6 | Dwa rzędy, salwa, kompensacja, zlecenia 6 i 8 | przechodzą K29–K31; trzy projekty nr 8 zaliczają |
| 7 | Rejs i trwałość, zlecenie 7, **niespodzianki** | test z 3.5 |
| 8 | Człony 2–3, lód, zlecenia 9–12, angielski, przeglądarka | |

Etap 1 jest przed edytorem celowo: najpierw sprawdzić, czy jest zabawa.

---

## 7. Dane

Zapis w JSON, `serde`. Nieznane pola pomijamy, brakujące mają wartość domyślną, żeby stare projekty się wczytywały. Projekt przechowuje tylko to, co ustawił gracz. Wszystko wyliczone jest w `Sheet`.

```rust
#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub boat: Boat,
    pub rocket: Rocket,
    pub salvo: Salvo,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Boat {
    pub hull: Hull,
    /// Od dziobu do rufy. Kolejnosc wyznacza polozenie.
    pub sections: Vec<Section>,
    /// Zeza: polozenie tylko w poziomie.
    pub bilge: Vec<Device>,
    pub sail_x: f32,
    pub sail_ice: bool,
    pub propeller: Propeller,
    pub sonar: Sonar,
    pub hover: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Hull {
    pub diameter: f32,      // m, kadlub mocny
    pub length: f32,        // m, czesc walcowa
    pub plate: f32,         // m, grubosc
    pub steel: Steel,
    pub gap: f32,           // m, odstep kadluba lekkiego
}

pub enum Steel { A, B, C, Titanium }
pub enum Propeller { Plain, Skewed }
pub enum Sonar { Small, Large }

#[derive(Clone, Serialize, Deserialize)]
pub struct Section {
    pub id: u32,
    pub kind: SectionKind,
    /// Dodatkowa dlugosc ponad potrzebna, m.
    #[serde(default)]
    pub slack: f32,
    /// Grodz za tym przedzialem.
    pub bulkhead: bool,
}

pub enum SectionKind {
    Reactor { kind: ReactorKind, heat: f32 },   // MW
    Engine { kind: EngineKind },                // moc wynika z reaktora
    Crew,                                       // liczba ludzi wynika z projektu
    Control,
    Tubes { rows: u8, columns: u8, tube: Tube },// najwyzej jeden taki przedzial
}
pub enum ReactorKind { Light, Standard, Quiet }
pub enum EngineKind { Light, Standard, Quiet }

#[derive(Clone, Serialize, Deserialize)]
pub struct Tube {
    pub launch: Launch,
    pub wet: bool,
    pub pressure: f32,      // kPa ponad wode przy pokrywie
}
pub enum Launch { Lift, Air, Gas }

#[derive(Clone, Serialize, Deserialize)]
pub struct Device { pub id: u32, pub x: f32, pub kind: DeviceKind }
pub enum DeviceKind {
    Compensation { volume: f32, pump: f32 },    // m3, t/s
    Trim { volume: f32, pump: f32, arm: f32 },  // para: x ± arm/2
    Air { volume: f32 },
    Battery { mass: f32 },
    Lead { mass: f32 },
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Rocket {
    pub diameter: f32,
    /// Od dolu do gory, 1-3.
    pub stages: Vec<Stage>,
    pub payload: f32,       // kg, wylacznie masa
    pub fuel_at_sea: bool,  // tylko Ciekle I
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Stage { pub fuel: Fuel, pub length: f32, pub burn: f32 }
pub enum Fuel { Liquid1, Liquid2, Solid1, Solid2, Solid3 }

#[derive(Clone, Serialize, Deserialize)]
pub struct Salvo { pub order: Vec<u8>, pub gap: f32 }

/// Wyliczone z projektu, nigdy nie zapisywane. Jedno zrodlo liczb dla panelu, proby i raportu.
pub struct Sheet {
    pub parts: Vec<Part>,               // nazwa, masa, x, z, cena, objetosc
    pub mass: f32, pub lift: f32, pub main_ballast: f32,
    pub center: [f32; 2], pub bg: f32, pub trim: f32,
    pub room: f32, pub crew: u32, pub hump: f32,
    pub crush: f32, pub test_depth: f32,
    pub drag_area: f32, pub speed: f32,
    pub rocket: RocketSheet, pub shot: Shot,
    pub price: f32,
    pub notes: Vec<Note>,               // tekst, waga, id winnego elementu
}

/// Stan proby. `step(&Sheet, &Orders, dt)` jest deterministyczny.
pub struct Trial {
    pub time: f64, pub seed: u64,
    pub x: f32, pub depth: f32, pub pitch: f32,
    pub v: f32, pub w: f32, pub spin: f32,
    pub ballast: f32,                   // 0-1 wody w balascie glownym
    pub ballast_air: f32,               // bar*m3
    pub air: f32,                       // bar*m3 w butlach
    pub comp: f32, pub trim_moment: f32,
    pub charge: f32,                    // MWh
    pub rooms: Vec<Room>,               // woda i cisnienie w kazdym przedziale
    pub tubes: Vec<TubeState>,          // Ready, Flooding, Open, Fired, Broken, Spoiled
    pub flights: Vec<Flight>,
    pub noise: Noise,                   // skladniki w dB i najglosniejszy
    pub events: Vec<Event>,             // do raportu i powtorki
}

/// Model -> czastki. Silnik nic nie odsyla.
pub struct Emit { pub kind: Matter, pub at: [f32; 2], pub vel: [f32; 2], pub rate: f32, pub spread: f32 }
pub enum Matter { Water, Foam, Air, Steam, Smoke, Flame, Spark, Oil, Ice, Debris, Fume }

pub struct Order {
    pub id: u8, pub budget: f32, pub thrifty: f32,
    pub sea: Sea,                       // wysokosc i okres fali, prad, lod
    pub legs: Vec<Leg>,                 // Depth, Strait, Patrol, Launch, Ice
    pub goals: Vec<Goal>, pub feat: Goal,
    pub unlocks: Vec<Tech>,
}
```

Projekt modułów: `model/boat.rs`, `model/rocket.rs`, `model/shot.rs` (wyrzut), `model/motion.rs`, `model/noise.rs`, `sheet.rs`, `trial.rs`, `order.rs`. Bez zależności od `wgpu`. `silnik` dostaje `Emit`, kształt okrętu i pole prędkości wody.

---

## 8. Co jest niepewne

- **Obrót rakiety w wodzie** stoi na jednej przyjętej liczbie (0,04). Kierunek zależności jest prawdziwy, wielkość nie jest sprawdzona.
- **Skala hałasu** jest umowna.
- **Prędkość** każdego sensownego okrętu wychodzi 22–25 węzłów, więc cel „20 węzłów” rzadko boli. Jeśli testy to potwierdzą, podnieść go albo podrożyć reaktor.
- **Różnice cen** między dobrymi projektami bywają małe (1–10%). Próg medalu Oszczędny trzeba ustawić po przebiegach, a nie z tabeli.
- **Małe okręty z lekką maszyną** są w modelu trochę za ciężkie w porównaniu z prawdziwymi.
- **Zalana wyrzutnia** może okazać się po prostu lepsza od suchej. Jeśli tak, wydłużyć zalewanie albo ograniczyć czas, przez jaki rakieta może stać w wodzie.
- Tempo szasowania nie było symulowane osobno.
- Zasięg podanych rakiet zgadza się tylko do ok. 30%.

Źródła danych publicznych: angielska Wikipedia, artykuły George Washington-class, Hotel-class, Yankee-class, Ohio-class, Typhoon-class submarine, German Type VII submarine, S8G reactor, UGM-27 Polaris, UGM-133 Trident II, R-13, R-21, R-27, R-29, R-39; FAS (667A) i russianships.info (projekt 658).
