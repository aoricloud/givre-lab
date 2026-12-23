# Étape P5 : les valeurs attendues (les six bras du métal)

Fiche des valeurs que les tests `tests/etape_p5_*.rs` attendent : pour chacune, sa source (un calcul exact écrit ici, un
simulateur naïf écrit dans les tests, un second code, ou une mesure du juge dite comme telle), sa tolérance et sa raison.
**Aucune valeur publiée n'entre dans cette étape** : le modèle à six bras est le champ de phase de P2 avec un autre `a(n)`,
et ses preuves sont des réductions exactes, des symétries et une mesure. Aucun article n'a été lu pour l'ordre 6.

## Les critères, écrits avant les calculs

1. **Le schéma au bit près** : la bibliothèque donne les bits d'un naïf écrit dans les tests d'après la doc, et ceux d'un
   second code d'une autre forme ; aucune tolérance.
2. **Les ancres exactes** : à `ε = 0`, les bits de P2 ; les deux miroirs au bit près ; la transposition avec `−ε` au bit
   près ; le quart égal au quart du domaine entier ; les deux fronts droits à la vitesse exacte de P1, à l'ordre 2 en `dx`
   (tolérance : de 1,1 à 1,3 fois l'écart observé, comme P2).
3. **L'écart des bras** (le critère du pilote, écrit avant sa mesure, resserré par le juge) : la page n'offre que des réglages
   où `(oblique − axe) / axe` reste **sous 5 % à l'arrêt, mesuré le long du rayon à 60° ET le long de la direction de la
   pointe**, avec au moins 0,3 point de marge. Un test en borne deux cas à ±15 % (une régression) ; le reste est un repère.
4. **Le mur** : la limite n'est gardée que si, à l'arrêt, les deux pointes sont celles d'un quart de côté double à `1e-3`
   près au pire, aux côtés et aux `ε` offerts.
5. **La vitrine** : au bit près contre la bibliothèque jouée à part ; aucune tolérance. Le métal à quatre bras : ses bits
   d'avant, dont une empreinte écrite par P4.
6. **La page** : la forme, et `lecture.js` sous Node sur un faux module et sur le vrai ; le chiffre de l'écart que la page
   écrit est celui de la table mesurée.

## Le modèle et son facteur (`tests/etape_p5_exact.rs`)

| identifiant | valeur | source | tolérance |
|---|---|---|---|
| V-P5-H-01 | `C6(1,0) = 1`, `C6(0,1) = −1`, `C6(1,1) = 0`, `C6(3,1) = −64`, `C6(1,3) = 64`, `C6(2,5) = 333` ; avec `ε = 1/64` : le long de `x`, `H6(1,0) = 4225/4096`, `H6(0,1) = 6237/4096`, `H6(1,1) = 29/32`, `H6(3,1) = 3969/4096`, `H6(1,3) = 4225/4096` ; le long de `y` (`−e`, `−k`) : `3969/4096`, `1885/4096`, `35/32`, `4225/4096`, `3969/4096` ; la garde stricte à `1e-24` ; `H6 = 1` à `ε = 0` | calcul exact à la main : `C6 = s³ − 15 s² t + 15 s t² − t³` ; `a = 1 + ε cos 6θ` ; `b = −a' tan θ` avec `a' = −6 ε sin 6θ` : à 0°, `(1+ε)²` ; à 90°, `(1−ε)(1+35ε)` ; à 45°, `1·(1 − 6ε)` ; à 30°, `(1−ε)²` ; à 60°, `(1+ε)²` ; tout est dyadique | exacte |
| V-P5-H-02 | `C6/r³ = cos 6θ` ; le flux le long de `x` est `a² φx − a a' φy`, le long de `y` `a² φy + a a' φx` | les fonctions trigonométriques de la bibliothèque standard, dans le test (2000 tirages) | `1e-12` et `1e-9` (l'arrondi de `cos`, `sin` et du polynôme ; observé hors du test : 8,6e-10 sur les dérivées par différences finies) ; l'antisymétrie de `C6` : exacte |
| V-P5-ZERO-01 | à `ε = 0` : les bits de `Dendrite` (P2), de son naïf, de sa borne ; l'écriture canonique à six octets près | la bibliothèque de P2 (tenue par ses tests) et le naïf de `tests/etape_p2_commun` | exacte |
| V-P5-AXE-01 | la vitesse des deux fronts droits : `c W0 / (τ0 (1 ± ε))`, `c` de la fiche de P1 (V-P1-ONDE : 0,112 975 044 459 pour `λΔ = 0,1`, 1,020 609 388 452 pour `λΔ = 1`) | la vitesse exacte du front poussé de P1 (tir dans le plan de phase, fiche de P1) | observé (normale `x`, puis `y`) : −4,8877e-2 ; −8,0691e-3 ; −1,9662e-3 et −5,3408e-2 ; −1,3625e-2 ; −3,1670e-3 ; −5,4525e-2 ; −8,8302e-3 ; −2,1169e-3 et −5,5226e-2 ; −1,3990e-2 ; −3,4424e-3 ; tolérances 1,15 à 1,17 fois l'observé ; le rapport d'ordre 2 entre 3,7 et 4,6 (observé 4,06 à 4,30) ; les deux écarts à `dx = 0,25` à moins de `6e-4` l'un de l'autre (observé 1,5e-4 et 2,8e-4) |

## Le naïf, les pointes, l'écriture (`tests/etape_p5_naif.rs`)

| identifiant | valeur | source | tolérance |
|---|---|---|---|
| V-P5-NAIF-01 | les bits de la bibliothèque sur 24 graines, `ε` des deux signes | le naïf `naif_six` des aides, écrit d'après la doc | exacte |
| V-P5-NAIF-02 | la graine ronde : celle de P2 | `graine_ronde_naive` (P2) et `Dendrite::graine_ronde` | exacte |
| V-P5-POINTE-01 | sur le champ linéaire `(R − c)/R` le long du rayon : oblique `= R dx`, axe `= (2R − √3/2) dx` ; sur des états réels : le naïf des aides ; l'écart `(oblique − axe)/axe` | calcul exact (l'interpolation bilinéaire d'un champ linéaire est exacte) ; `pointe_oblique_naive` | `1e-12` pour le champ linéaire (l'arrondi) ; exacte ailleurs |
| V-P5-EMP-01 | l'écriture canonique `P5SIX\n` + `n` + pas + domaine + mode + `φ` + `u` | recalculée octet par octet dans le test | exacte |

## Les symétries (`tests/etape_p5_symetrie.rs`) et les fautes (`tests/etape_p5_fautes.rs`)

| identifiant | valeur | source | tolérance |
|---|---|---|---|
| V-P5-SYM-01 | 0 défaut aux deux miroirs et à leur composée ; la transposition perdue pour `ε ≠ 0`, tenue à `ε = 0` | la symétrie du schéma (la doc, « Pourquoi les deux miroirs tiennent ») | exacte |
| V-P5-SYM-02 | le transposé de l'état joué avec `ε` = l'état transposé joué avec `−ε` | `cos 6(90° − θ) = −cos 6θ` ; `C6(t, s) = −C6(s, t)` au bit près | exacte |
| V-P5-SYM-03 | 0 défaut sur la graine ronde, `m` = 10, 13, 24 | idem | exacte |
| V-P5-SYM-04 | sans paires : les miroirs perdus sur au moins 6 couples sur 8 | le naïf fautif | — |
| V-P5-QUART-01 | le quart = le quart de l'entier de côté double | les deux miroirs exacts | exacte |
| V-P5-FAUTE-01 | la table des treize fautes (bits, miroirs, transposition, fronts) | écrite à la main d'après ce que chaque faute change, puis observée : deux lignes corrigées par le juge après le calcul (`CentreSigneFaux` et `SansPairesGt` gardent la transposition : leur faute est la même des deux côtés), la raison écrite dans le test | — |

## La borne, les refus (`tests/etape_p5_refus.rs`)

| identifiant | valeur | source | tolérance |
|---|---|---|---|
| V-P5-REF-01 | `ε = 1/64`, réglages unité, `U = 0` : `dt_borne = 0,5 · 7938/58088` ; avec 15 : `0,5 · 7938/48008` ; `D = 50` : `0,5 / (200 + 1/(4 · 3969/4096))` | calcul exact : `s_max = (63/64)(99/64)`, `tau_min = (63/64)²` | exacte (les bits) |
| V-P5-REF-02 | les refus des réglages et leur ordre ; `ε` refusé à `±1/35` et au-delà, accepté juste en dessous | la doc (« Les erreurs ») ; la raideur `1 − 35 ε cos 6θ > 0` | — |
| V-P5-REF-03, 04 | les états de départ refusés et leur ordre ; les réglages démesurés | la doc | — |
| V-P5-STAB-01 | 320 états tirés à `dt = dt_borne` : 0 erreur, `|φ| ≤ départ + 1e-12` | une mesure sur notre schéma (régression) ; observé 0 | `1e-12` |
| V-P5-MARGE-01 | le pas fautif refusé avec l'état d'avant | le naïf dit le pas fautif | exacte |

## Les bras, le mur, les empreintes (`tests/etape_p5_bras.rs`)

| identifiant | valeur | source | tolérance |
|---|---|---|---|
| V-P5-BRAS-01 | côté 128 : `ε = 0,02` : 9 489 pas, écart 0,021309 ; `ε = 0,0275` : 10 208 pas, 0,018757 | notre code (régression), mesuré par le juge | le nombre de pas exact ; l'écart à ±15 % |
| V-P5-MUR-01 | quart de 96 contre 192, à l'arrêt du petit : écart des pointes | notre code (régression) ; observé 1,6e-5 et 7,8e-6 (axe), 3,0e-6 et 1,4e-6 (oblique) | `1e-4` (6 fois le pire) |
| V-P5-EMP-02 | S1 `2479e536…8c73`, pointes `401b736031427983` et `401b978f8980023f` ; S2 `58415af5…e10b` ; S3 `9a2dc992…912f`, `4015c6b0305ee3c9`, `4015ffbb3adfbb24` | le second code, en Python (`six_ref.py`, gardé avec le rapport du juge), écrit d'après la doc, d'une autre forme | exacte |
| V-P5-EMP-03 | `(0,025 ; 128 ; 1 000)` : `9f203c42…cec3` ; `(0,02 ; 131 ; 750)` : `77743336…f9c2` ; `(0,0275 ; 256 ; 300)` : `d26f071f…ebc9` | notre code (régression) ; le natif de Windows et le module WebAssembly (dans le navigateur intégré du poste du juge) rendent les mêmes | exacte |

## La vitrine (`tests/etape_p5_vitrine.rs`, `etape_p5_neuf.rs`) et le module (`etape_p5_module.rs`)

| identifiant | valeur | source |
|---|---|---|
| V-P5-V-01 | `ε` de 20 000 à 27 500 millionièmes ; les constantes du métal de P4 | la doc ; la plage : V-P5-MES-01 |
| V-P5-V-02 | les codes 1, 2, 0 et leur ordre ; un refus ne change rien | la doc |
| V-P5-V-03 | la vitrine = le six bras natif (`SixNatif`), au bit près | la bibliothèque jouée à part ; `dt` recalculé à la main |
| V-P5-V-04 | les relevés aux pas 0, 500, 1 000 ; les deux vitesses par le quotient écrit à la main | la doc |
| V-P5-V-05 | l'arrêt au mur à 10 208 et 9 489 pas (côté 128) ; la mesure 2 à l'instant | la boucle de la doc ; V-P5-BRAS-01 |
| V-P5-V-06 | ce que les fonctions d'avant rendent | le tableau de la doc |
| V-P5-V-07 | les lecteurs de P4 `NaN` pour un six bras et inversement ; le métal à quatre bras = `MetalNatif` ; son empreinte `041aa5a3c6fe28ecaa44071e46612419cef3de46e84588813d65c754a58393a4` (`ε` 0,05, côté 128, 1 000 pas) | la doc ; l'empreinte : écrite par P4 (`tests/etape_p4_vitrine.rs`) |
| V-P5-V-08, 09, 10 | les bornes des lecteurs ; jamais de panique ; avant tout démarrage | la doc |
| V-P5-M-01 à 05 | les quarante-deux exportations et leurs signatures ; le module = le natif sous Node ; les scripts | la doc ; la bibliothèque |

## La page (`tests/etape_p5_page.rs`)

| identifiant | valeur | source |
|---|---|---|
| V-P5-P-01 | les six identifiants, le choix `4` / `6` | la consigne de la page |
| V-P5-P-02 | la table des douze scénarios joués ; le curseur sur cette grille ; « 1,9 % » et « 4,1 % » dans la légende | V-P5-MES-01 |
| V-P5-P-03 | ce que la légende dit et ne dit pas | le cadre de l'étape |
| V-P5-P-04, 05 | `lecture.js` : ses huit fonctions, leurs textes, sur un faux module | la doc de `lecture.js`, recalculée dans le test |

## Les mesures du juge, hors des tests (des repères)

Aux réglages de la page (`Δ = 0,65`, `d0 = 0,5`, `D = 1`, `W0 = 1`, graine de rayon 15, `dx = 0,8`, `dt` = la borne, quart,
`u` joué), par des outils à part qui appellent la bibliothèque du prototype.

**V-P5-MES-01, l'écart des bras à l'arrêt** (`(oblique − axe)/axe`, le bras d'axe à 55 % du côté), 42 scénarios :

| côté | ε = 0 | 0,005 | 0,01 | 0,015 | 0,0175 | 0,02 | 0,0225 | 0,025 | 0,0275 | 0,0285 |
|---|---|---|---|---|---|---|---|---|---|---|
| 128 | 2,38 % | 2,49 % | 2,47 % | 2,33 % | 2,23 % | **2,13 %** | **2,04 %** | **1,95 %** | **1,88 %** | 1,85 % |
| 192 | 4,60 % | 4,89 % | 4,60 % | 4,09 % | 3,80 % | **3,53 %** | **3,30 %** | **3,10 %** | **2,92 %** | 2,85 % |
| 256 | 7,84 % | 7,10 % | 5,84 % | 4,81 % | 4,41 % | **4,07 %** | **3,80 %** | **3,58 %** | **3,38 %** | 3,32 % |

(en gras, ce que la page offre). Les pas jusqu'au mur des douze scénarios offerts : 9 489 ; 9 713 ; 9 952 ; 10 208 (côté
128) ; 19 741 ; 20 120 ; 20 563 ; 21 062 (192) ; 30 807 ; 31 409 ; 32 121 ; 32 927 (256). Le long de la direction de la
pointe (le plus grand rayon entre 40° et 80°, par 0,25°) : la pointe est à 58,5° à 59,25°, et l'écart y vaut de 2,21 % à
4,65 % sur les douze scénarios (4,95 % à `ε = 0,0175` au côté 256 ; 5,32 % à 0,015 : d'où la borne basse à 0,02). À
`ε = 0`, l'écart n'est pas nul (jusqu'à 7,8 %) : c'est la grille seule qui déforme le cristal rond.

**V-P5-MES-02, la borne du pas sur la dendrite pleine** : les 42 scénarios s'arrêtent au mur, sans divergence ; aux relevés
(tous les 500 pas), `|φ| − 1` vaut 0.

**V-P5-MES-03, le mur** (le quart de côté `c` contre le quart de côté `2c`, `ε` = 0,02 et 0,0275, relevés tous les 50 pas) :

| côté | ε | écart du bras d'axe à 55 % | écart du bras à 60° | `y` de la pointe à 60° / côté | l'écart du bras d'axe passe `1e-3` à | `1e-2` à |
|---|---|---|---|---|---|---|
| 128 | 0,02 | 3,4e-5 | 6,0e-6 | 0,484 | 60,4 % du côté | 65,9 % |
| 128 | 0,0275 | 1,8e-5 | 3,0e-6 | 0,483 | 61,8 % | 67,4 % |
| 192 | 0,02 | 9,0e-6 | 2,0e-6 | 0,490 | 63,7 % | 69,5 % |
| 192 | 0,0275 | 3,0e-6 | < 1e-6 | 0,488 | 65,2 % | 71,0 % |
| 256 | 0,02 | 1,0e-6 | < 1e-6 | 0,493 | 67,0 % | 72,8 % |
| 256 | 0,0275 | 1,0e-6 | < 1e-6 | 0,490 | 68,5 % | 74,3 % |

(les relevés sont écrits à six décimales : `1e-6` est leur grain). La limite de P4 (55 %) est gardée, sur le bras d'axe seul.

**V-P5-MES-04, le régime** : sur les douze scénarios offerts, la vitesse du bras d'axe (la moyenne des quatre derniers
relevés contre celle des quatre d'avant, soit 76 à 87 unités de temps) baisse encore de 6,1 % à 8,4 % au côté 128, de 1,0 %
à 1,8 % au côté 192 et de 1,1 % à 1,5 % au côté 256 : le régime n'est pas établi. À l'arrêt, le bras à 60° va de 4,0 % à
6,5 % plus vite que le bras d'axe.

**V-P5-MES-05, la grille fine** (`dx = 0,4`, le même domaine physique, donc un côté double) : domaine du côté 128 : 0,51 %
(`ε = 0,02`) et 0,47 % (0,0275), contre 2,13 % et 1,88 % ; domaine du côté 192 : 0,83 % et 0,71 %, contre 3,53 % et 2,92 % ;
domaine du côté 256 : 0,97 % et 0,84 %, contre 4,07 % et 3,38 % : **l'écart est divisé par 4,0 à 4,3 quand le pas est divisé
par deux** ; la pointe du bras à 60° est alors à 59,75°.

**V-P5-MES-06, le coût** (le module, dans le navigateur intégré du poste du juge, V8 sous Windows ; pas sous Node sur la VM) :
un pas à six bras : 0,32 ms (côté 128), 0,66 ms (192), 1,14 ms (256) ; à quatre bras au même moment : 0,29 ; 0,64 ; 1,14 ms.
