# Givre Lab : le modèle

Ce document nomme, pour chaque mécanisme, sa référence publiée, ses choix et ses limites. Une section par étape ; chaque
section finit par ce que ses tests n'établissent pas.

## Étape 0 : le socle (générateur, grilles, arithmétique, empreinte, image)

Rien ne simule encore de cristal : l'étape pose ce dont toutes les suivantes se servent et qui doit être identique, au
bit près, sous Linux et sous Windows. Les valeurs attendues de ses tests, chacune avec sa source, sont dans
`references/etape-0-valeurs.md`.

### Le générateur pseudo-aléatoire : `alea`

PCG32 (variante XSH-RR 64/32) de Melissa O'Neill, *PCG: A Family of Simple Fast Space-Efficient Statistically Good
Algorithms for Random Number Generation*, rapport HMC-CS-2014-0905 (2014), et la page de référence pcg-random.org.
`Alea::avec_flux(graine, flux)` est exactement `pcg32_srandom_r` de la référence ; `Alea::new(graine)` prend le flux 54.
Les sorties de la graine 42 et du flux 54 sont celles de la démonstration officielle (`pcg32-demo`). `borne(n)` suit
`pcg32_boundedrand_r` (tirage sans biais par rejet).

### Les grilles : `reseau`

La grille carrée (indice par lignes, voisinages à 4 et à 8 dans un ordre fixe, disque en entiers) et l'hexagone en
coordonnées axiales (q, r), s = −q−r, avec ses six voisins dans un ordre fixe et la rotation de 60° exacte en entiers
(q, r, s) → (−r, −s, −q). La rotation exacte en entiers est ce qui rendra la symétrie d'ordre 6 des flocons (étape 3)
exacte au bit près. Référence pour les coordonnées hexagonales : Red Blob Games, *Hexagonal Grids* (Amit Patel).

### L'arithmétique écrite dans le dépôt : `math`

Aucune fonction de `f64` du système (`sin`, `exp`, `ln`, `powf`…) : elles passent par la bibliothèque mathématique du
système et peuvent différer d'un système à l'autre, donc d'une empreinte à l'autre. À la place : une racine carrée
entière exacte ; un logarithme népérien écrit avec `+ - * /` seulement (réduction par l'exposant, série de l'argument
hyperbolique), exact à 5e-16 en relatif, mesuré à 2,95e-16 contre la valeur exacte ; la table `EXP_NEG` de
`round(2^32 · e^(−k/16))` (probabilités d'Arrhenius de l'étape 4, lues dans une table, sans exponentielle), recalculée
en entiers de précision arbitraire ; et la virgule fixe `Fixe` (Q31.32, arrondi à l'unité du dernier chiffre, documenté),
pour que les sommes de l'étape 3 soient des sommes d'entiers.

### Le scénario, l'empreinte, l'image, le lancement

- Le scénario : un fichier d'une directive par ligne. L'étape 0 n'interprète que la forme (`boite` ou `hexagone`) ; les
  autres directives sont gardées dans l'ordre, pour les étapes suivantes, et `lancer` refuse celles qu'il ne comprend
  pas.
- L'empreinte : SHA-256 de NIST FIPS 180-4, sur l'écriture canonique de l'état, décrite octet par octet dans la doc de
  `lancer`. Les vecteurs de test sont ceux du NIST (exemples de FIPS 180-4 et fichiers du CAVP).
- L'image : un écrivain PNG (spécification W3C PNG, ISO/IEC 15948 ; zlib, RFC 1950 ; deflate, RFC 1951), RVB 8 bits, blocs
  deflate stockés, CRC-32 et Adler-32 écrits dans le dépôt ; sa sortie est relue avec `zlib` et un décodeur indépendant.
- Le lancement : `givre lancer <scénario> --graine <n> --sortie <dossier>` écrit l'empreinte, les mesures en CSV et
  l'aperçu (la graine seule, pour l'œil).

### Ce que cette étape n'établit pas

- L'égalité entre Linux et Windows n'est établie que pour le logarithme (au bit, sur 38 402 points mesurés sous les deux
  systèmes) et par la suite de tests, verte des deux côtés. Que l'empreinte de référence
  (`references/vide-graine-1.empreinte`) soit la même sous les deux systèmes n'est prouvé que par la CI, qui la rejoue :
  une empreinte figée prouve que rien n'a bougé, pas que c'est juste.
- La garde des sources (`tests/etape_0_regles.rs`) lit le texte de `src/` : elle ne voit ni une macro, ni un `include!`,
  ni une fonction du système atteinte sans que son nom soit écrit dans `src/`. Elle refuse le type `HashMap` en entier,
  ce qui est plus strict que la règle du dépôt.
- Le test du logarithme compare à la fonction `ln` du système où il tourne : une bibliothèque mathématique future moins
  exacte que 2e-16 pourrait le faire échouer sans faute du code (marge mesurée : 1,56).
- Le générateur n'est éprouvé que par ses vecteurs officiels et par `borne` ; son uniformité statistique n'est pas
  mesurée ici. Les vecteurs « Monte Carlo » du CAVP ne sont pas joués.
- Aucun lecteur d'images réel n'a ouvert un aperçu : le PNG est relu par `zlib` et par le décodeur du test.

## Étape 2s : la croissance de surface en bande (dépôt aléatoire, relaxation, balistique, Eden)

Quatre modèles font croître un front sur une bande de L colonnes périodique en x, et on mesure l'exposant de croissance β
de sa rugosité, w(t) ~ t^β, avec w² = (1/L) Σ (h − moyenne)², calculée exactement en entiers. Les règles, le hasard consommé
appel par appel et l'écriture canonique de l'état sont dans la doc de `src/surface.rs` ; les valeurs attendues des tests,
chacune avec sa source, dans `references/etape-2s-valeurs.md`.

### Références

- Dépôt aléatoire : aucune corrélation entre colonnes, β = 1/2. Solution exacte démontrée dans ce dépôt (loi multinomiale
  de N = tL particules sur L colonnes) : E[w²] = t (1 − 1/L) et Var(w²) = 2n(n − 1)(L − 1)/L⁴ ; la source publiée ne donne
  que W² = t (Chou et Pleimling ; Kardar, cond-mat/9507019, éq. 2), le facteur 1 − 1/L est un calcul.
- Relaxation de surface : Family, J. Phys. A 19 (1986) L441 ; échelle de Family et Vicsek, J. Phys. A 18 (1985) L75, w(L, t) ~
  L^α f(t / L^z) avec z = α / β ; classe d'Edwards-Wilkinson (1982), β = 1/4. Le texte de 1986 n'a pas pu être lu : la règle
  (la particule ne quitte sa colonne que pour un voisin strictement plus bas) est la lecture majoritaire de quatre sources
  ouvertes (Mal et Ray, arXiv:1005.3513 ; Mal, Ray et Shamanna, arXiv:0805.0647 ; Chou et Pleimling, arXiv:1007.2380 ;
  Raychaudhuri et al., arXiv:cond-mat/0105483).
- Dépôt balistique : h_i(n + 1) = max(h_{i−1}(n), h_i(n) + 1, h_{i+1}(n)), Farnudi et Vvedensky, Phys. Rev. E 83 (2011)
  020103(R), éq. 2 ; classe KPZ (Kardar, Parisi et Zhang, Phys. Rev. Lett. 56 (1986) 889), β = 1/3.
- Eden : une particule s'ajoute à un site du périmètre tiré uniformément (Eden 1961, texte non lu) ; classe KPZ. L'ordre du
  périmètre et celui des voisins sont des conventions de ce dépôt, pas de la littérature : elles fixent le hasard.

### Ce qui est mesuré, et l'écart à la valeur publiée

À L = 1024, sur les instants de 16 à 512 couches, une pente par groupe de graines (60 groupes) : dépôt aléatoire
0,5004 ± 0,0018 ; relaxation 0,2463 ± 0,0036 ; balistique 0,2825 ± 0,0028 ; Eden 0,3030 ± 0,0041. Un second simulateur
indépendant (autre générateur, autre code) donne 0,4998, 0,2461, 0,2830 et 0,3040.

**Valeur publiée non atteinte** : le balistique et Eden sont sous 1/3 (de 0,05 et de 0,03). Ce n'est pas une faute de règle ni de
mesure : Farnudi et Vvedensky publient β = 0,280 ± 0,002 pour le balistique à L = 1024 (0,302 à 4096, 0,308 à 8192, 0,334 à
524 288), contre 0,283 ici. L'exposant effectif ne monte vers 1/3 que lentement avec la taille. Les tests figent ce que le
modèle fait à cette taille et sur cette fenêtre, avec des tolérances de quatre à six écarts-types mesurés ; ils n'affirment
pas que β tende vers 1/3.

### Ce que cette étape n'établit pas

- Que β tende vers 1/3 : on l'a vu monter pour le balistique (0,283 à L = 1024, 0,307 à L = 8192 sur une fenêtre tardive),
  mais aucun test ne le vérifie ; pour Eden on ne l'a pas vu.
- Que la fenêtre soit dans le régime de croissance pur : elle déborde sur l'approche de la saturation (w² est déjà 10 % sous la
  valeur d'une bande huit fois plus large à t = 512).
- Que la convention de la relaxation soit exactement celle de Family (1986) : les trois conventions plausibles donnent 0,246,
  0,239 et 0,2425, toutes dans la tolérance ; seuls les tests exacts les distinguent.
- Le temps d'une implémentation honnête mais lente : la doc dit qu'un pas d'Eden doit coûter un temps constant ; aucun test
  ne borne le temps.

## Étape 1 : l'agrégat de Witten et Sander (DLA sur grille carrée)

Un germe occupe le site (0, 0) ; des marcheurs sont lancés un à un sur un anneau autour de l'amas, marchent au hasard sur la
grille, sont abandonnés s'ils s'éloignent trop, et collent au premier contact : dès qu'un des quatre voisins du marcheur est
dans l'amas, il s'arrête et son site s'ajoute. Les règles, le hasard consommé appel par appel (un tirage par lancement, un par
pas de marche) et l'écriture canonique de l'état sont dans la doc de `src/dla.rs` ; les mesures dans celle de `src/mesures.rs` ;
les valeurs attendues des tests, chacune avec sa source, dans `references/etape-1-valeurs.md`.

### Références

- T. A. Witten et L. M. Sander, *Diffusion-limited aggregation, a kinetic critical phenomenon*, Phys. Rev. Lett. 47, 1400
  (1981), et *Diffusion-limited aggregation*, Phys. Rev. B 27, 5686 (1983). Le texte intégral de l'article de 1981 n'a pas pu
  être lu ici : ce que le plan de ce dépôt disait de sa valeur de D (« un peu plus basse que 1,71 ») n'est pas vérifié, et
  aucun test ne s'y appuie.
- La convention de lancement à « rayon de l'amas + 5 » et d'abandon à deux fois le rayon est celle des premières simulations
  sur grille (Y. L. Loh, arXiv:1407.2586, 2014, qui cite Witten et Sander). Un abandon suivi d'un nouveau tirage uniforme sur
  l'anneau n'est pas le retour exact du marcheur : c'est une approximation connue, mesurée sans effet sur D ni sur β à
  l'erreur-type près (0,007 environ) à 4000, 10 000 et 30 000 sites.
- La valeur admise de la dimension fractale en 2D, environ 1,71, vient de grands amas : Meakin (1983), Tolman et Meakin
  (1989), Ball et Witten (1984), Sander (2000) ; Loh (2014) montre qu'au-delà d'environ 10⁵ sites l'anisotropie de la grille
  l'emporte. Meakin et Tolman et Meakin n'ont été lus que par leur résumé.
- Le rayon de giration croît comme N^(1/D) (Witten et Sander). Les dimensions de masse-rayon et de boîtes se mesurent sur des
  images synthétiques dont la réponse est connue (segment → 1, carré plein → 2, fractale de Vicsek → ln 5 / ln 3, tapis de
  Sierpinski → ln 8 / ln 3), d'où l'exactitude des mesures : les images se fabriquent dans les tests.

### Ce qui est mesuré, et l'écart à la valeur publiée

Sur 24 à 40 graines par taille, avec un simulateur écrit à part (autres structures de données, mêmes sites que la
bibliothèque aux réglages de la doc) ; chaque valeur est une moyenne ± son erreur-type :

| Taille de l'amas | masse-rayon, de 6 à R/2 | 1/β, exposant du rayon de giration |
|---|---|---|
| 4000 sites | 1,663 ± 0,007 | 1,697 |
| 10 000 sites | 1,682 ± 0,006 | 1,714 |
| 30 000 sites | 1,689 ± 0,006 | 1,723 |

**Valeur publiée non atteinte (masse-rayon)** : à 4000 sites la dimension de masse-rayon vaut 1,66, soit 0,04 sous 1,71. Ce n'est
pas une faute de règle : elle est la même, à l'erreur-type près, avec la règle de ce dépôt, un abandon cinq fois plus loin, une
marge quatre fois plus grande ou le retour exact sans abandon ; elle monte avec la taille de l'amas (effet de taille finie de
l'estimateur). L'exposant du rayon de giration, lui, donne 1/β entre 1,70 et 1,72 à toutes ces tailles, comme la valeur
publiée ; c'est le test « juste » de l'étape, le test de masse-rayon étant une « régression » de ce que fait ce modèle à 4000
sites. La dimension de boîtes de l'amas (environ 1,49) n'est que rapportée : aucune valeur publiée ne la fixe.

### Ce que cette étape n'établit pas

- Que la DLA sur grille carrée a la dimension 1,71 : l'exposant de giration la donne (1,70 à 1,72), la masse-rayon depuis le
  germe donne 1,66 à 1,69 et monte avec la taille. Au-delà d'environ 10⁵ sites l'anisotropie de la grille l'emporterait : rien
  n'est testé à ces tailles.
- Que l'abandon suivi d'une relance uniforme est sans effet : mesuré sans effet à l'erreur-type près ; un biais plus petit ne
  se verrait pas.
- Que le modèle est exactement celui de l'article de 1981 : son texte n'a pas été lu.
- Que la dimension de boîtes de l'amas a un sens : elle n'est que rapportée.
- Qu'une implémentation qui boucle sans fin échoue vite : elle n'échoue qu'au délai de la CI.
- Le comportement de `lancer` sur de très grandes boîtes (4095 × 4095, mémoire du réseau) : aucun test à cette taille.

## Étape 3 : les flocons de Reiter (modèle cellulaire local, grille hexagonale, virgule fixe)

Le modèle de C. A. Reiter, *A local cellular model for snow crystal growth*, Chaos, Solitons & Fractals 23 (2005) 1111-1119, sur
l'hexagone de `reseau` (coordonnées axiales), sans aucun hasard, en virgule fixe `Fixe` (Q31.32) : la symétrie d'ordre 6 (rotations
de 60° et réflexion) de tout l'état est donc exacte au bit près. Chaque cellule porte une masse d'eau ; elle est gelée si sa masse
vaut au moins 1, de bord si elle touche une cellule gelée, réceptive dans ces deux cas. Un pas : la masse des cellules non
réceptives diffuse (poids 1 − α/2 au centre, α/12 aux six voisines), celle des cellules réceptives ne diffuse pas vers ses voisines et reçoit γ (elle reçoit, comme toute cellule, la diffusion
venue de ses voisines non réceptives) ; le
bord est remis à β à chaque pas (la couronne extérieure de l'hexagone par défaut, ou le cercle de l'auteur avec `Bord::Circulaire`, voir « Le bord
circulaire » plus bas) ; l'état initial vaut β partout, sauf le germe à 1. Les règles, l'ordre et
l'arrondi de chaque opération en virgule fixe, l'écriture canonique et le contrat de `lancer` sont dans la doc de `src/flocon.rs` ;
les valeurs attendues des tests, chacune avec sa source, dans `references/etape-3-valeurs.md`.

### Références

- Reiter 2005 : préimpression (texte lu) et page auxiliaire de l'auteur, dont le script J `sfn.ijs` (page `sfn.html`) qui donne
  la table du temps de croissance en fonction de β et γ pour une région de rayon 100. Les règles de la doc sont celles du script (la table de
  240 cases est retrouvée exactement par un modèle écrit à part avec ces règles et la géométrie de l'auteur), sauf la géométrie du
  bord (voir ci-dessous) et les flottants (Q31.32 ici).
- « β = 0, γ = 0 : no growth » et « β = 0, γ > 0 : plates » (préimpression) : la plaque est un test « juste » (forme close).
- Gravner et Griffeath, Physica D 237 (2008) 385 (lu), reprennent le modèle ; Libbrecht 2005 et Gravner et Griffeath 2009 n'ont pas
  été relus : aucun test n'en dépend. Les figures de la préimpression n'ont pas été lues (des images).
- Le jeu « dendrite » (β = 0,4, γ = 0,001) est celui de la vignette `h0o4_x0o001` de la table de l'auteur et des exemples de sa page
  et de la figure 5 ; le jeu « étoile » (β = 0,45, γ = 0,1) est celui de la vignette `h0o45_x0o1` de la même table (une étoile
  pleine à six pointes), la préimpression ne disant que « stellar or more abstract forms » pour un γ élevé : le nom de classe
  « étoile » est le nôtre, pas celui de l'auteur. Les tests de classe de forme (compacité, pointes) et la vitesse radiale sont des
  « régressions », pas des preuves.

### Le bord circulaire (étape 3c)

Un flocon a un bord au choix (`Bord`) : `Hexagonal` (la couronne de l'hexagone, le défaut de `Flocon::new`, inchangé) ou `Circulaire`
(`Flocon::avec_bord`) : les cases de l'hexagone dont `4 · (q² + q r + r²) >= 3 R²`, c'est-à-dire hors du cercle de rayon `R sin 60°`, le bord du
script de l'auteur (`ocir` de `sfn.ijs` ; pour `R = 100` : `d² >= 7500`). L'entier `q² + q r + r²` est le carré exact de la distance euclidienne au
centre (deux cases voisines à 1) : tout reste en entiers, sans flottant ni racine, et la symétrie d'ordre 6 reste exacte au bit près. La couronne est toujours dans le bord circulaire
(une preuve de quelques lignes dans la doc de `src/flocon.rs`) ; le bord circulaire est la couronne pour `R <= 7` et en a davantage dès `R = 8` (54 cases contre 48).
`Flocon::distance2_cristal` est la mesure d'arrêt de l'auteur (`d² >= 7203` pour une région de rayon 100). L'écriture canonique garde l'étiquette `GIVRE003`
et change l'octet de forme : 1 (hexagonal, comme avant) ou 2 (circulaire). Seule la bibliothèque change : ni `lancer`, ni la vitrine, ni la page n'emploient encore le bord circulaire.
L'en-tête de `tests/etape_3_publie.rs` (gelé à l'étape 3, laissé tel quel) parle du seul bord hexagonal : les 59 cases qu'il écarte sont désormais testées
avec `Bord::Circulaire` par `tests/etape_3c_table.rs`.

### Ce qui est mesuré, et l'écart à la valeur publiée

**La table de Reiter (région de rayon 100, α = 1) est retrouvée en entier avec le bord circulaire : 240 cases sur 240** (`tests/etape_3c_table.rs`) : les 219 numéros
non plafonnés sont égaux, et pour les 21 cases plafonnées à 9999 aucun arrêt n'a lieu avant le 10000e pas (la table ne distingue pas un arrêt exactement au 10000e pas).
**Avant** (le bord hexagonal, l'arrêt à `d² >= 7203` ou au rayon hexagonal 85, c'est la même chose ici) : **181 sur 240** (160 non plafonnées et les 21 plafonnées) ; les 59
autres, les « dendrites lentes » (`β` de 0,05 à 0,5 et `γ <= 0,05`), ont 0,1 à 4,9 % de pas en plus (au pire `β = 0,2`, `γ = 0` : numéro 9435 contre 8994 publié). Le script J de l'auteur
(`sfn.ijs`) fixe à `β` les cases à distance euclidienne `d >= 100 sin 60° ≈ 86,6` du germe, un cercle à 1,6 case des pointes quand elles atteignent 85, alors que la couronne
de l'hexagone de rayon 100 en est à 15 cases : la vapeur maintenue à `β` arrive plus vite chez l'auteur. Ni une règle, ni un arrondi, ni la lecture du numéro n'y sont pour quelque chose.
Le bord hexagonal reste le défaut (rien de ce qui existait ne change, à l'octet) ; `Bord::Circulaire` est l'option qui retrouve la table.

### Ce que cette étape n'établit pas

- La table de Reiter de rayon 100 est retrouvée en entier avec `Bord::Circulaire` (240 cases sur 240, α = 1) ; le bord hexagonal, lui, n'en retrouve que 181. Mais :
  les 21 cases plafonnées à 9999 ne disent que « pas d'arrêt avant le 10000e pas » ; les tables de rayon 200 et 400 de l'auteur ne sont pas testées ; seule la
  bibliothèque a le bord circulaire (pas `lancer`, ni la vitrine, ni la page) ; la table complète (467 245 pas de simulation) est un test ignoré par défaut.
- Le script qui a produit la table (seul celui de l'animation est publié).
- Que les classes étoile, secteur et dendrite soient les « vraies » : aucune valeur publiée ne les chiffre.
- Les tables de rayon 200 et 400, et tout ce que montrent les figures de la préimpression, non lues.
- Le temps d'exécution sur la CI de GitHub (estimé, non mesuré).

## Étape 4 : attachement et détachement thermiques (le modèle « solide sur solide », Metropolis)

Le modèle SOS (« solid on solid », de Kossel) d'une face cristalline : une face carrée L × L périodique de hauteurs entières, de
hamiltonien H = J Σ |h_i − h_j| − Δμ Σ h_i (la somme des écarts de hauteur porte sur chaque paire de plus proches voisins une
fois ; Δμ est la différence de potentiel chimique qui pousse la croissance). Un essai : une colonne au hasard, « ajouter » ou
« ôter » une particule avec une chance sur deux, acceptation avec la probabilité min(1, exp(−ΔH/kT)) lue dans la table
`math::EXP_NEG` (J/kT et Δμ/kT en seizièmes entiers : aucune exponentielle dans le code). Le temps se compte en balayages (L²
essais). Les règles, le hasard consommé appel par appel, l'écriture canonique et le contrat de `lancer` sont dans la doc de
`src/cinetique.rs` ; les valeurs attendues des tests, chacune avec sa source, dans `references/etape-4-valeurs.md`.

**Ce n'est pas la cinétique de Gilmer et Bennema** : c'est un Metropolis à une particule, qui a le même état d'équilibre que leur
modèle mais pas leur loi de taux ; les vitesses de croissance de cette étape ne se comparent donc à aucune valeur publiée. Le nom
« Monte-Carlo cinétique » de la feuille de route doit se lire ainsi.

### Références

- M. Hasenbusch et K. Pinn, J. Phys. A 30, 63 (1997), arXiv cond-mat/9605019 (lu) : le modèle SOS absolu (ASOS), H = K Σ |h_x − h_y|
  sur les paires de plus proches voisins, la température de transition rugueuse K_R = 0,80608(2), la largeur qui diverge en ln L du
  côté rugueux et reste finie du côté lisse ; arXiv hep-lat/9710079 (lu) recoupe la convention (J par liaison, chaque liaison une fois).
- La pente 1/π² de la largeur contre ln L à la transition : Hasenbusch, Meyer et Pütz, arXiv hep-lat/9601011 (lu, pour l'interface
  d'Ising 3D ; appliquée au SOS par universalité, ce que la fiche dit).
- Libbrecht, Rep. Prog. Phys. 68, 855 (2005) (texte lu) : la vitesse v = α v_cin σ ; une face rugueuse a α ≈ 1, une face lisse croît
  par nucléation bidimensionnelle, α ≈ A exp(−σ_crit/σ). Gilmer et Bennema, J. Appl. Phys. 43, 1347 (1972) : résumé seul. Weeks et
  Gilmer (1979), Burton, Cabrera et Frank (1951) et van Beijeren (1977) n'ont pas été lus.
- K_R = 0,806 vaut environ 12,9 seizièmes : les faces dites lisses des tests (J/kT = 1, 1,25, 1,5, 2) sont du côté lisse, les rugueuses
  (J/kT = 0,375, 0,5, 0,75) du côté rugueux.

### Ce que les tests établissent, et ce qu'ils n'établissent pas

Sont « justes » : le simulateur naïf écrit dans les tests (mêmes hauteurs, au bit) ; le cas J = 0, où la vitesse moyenne par balayage
vaut exactement (1 − p)/2 avec p = EXP_NEG[Δμ en seizièmes] / 2³² ; la distribution de Boltzmann exacte d'une face 3 × 3 (par
énumération) ; la pente de w² contre ln L, qui passe par 1/π² entre J/kT = 0,75 et 0,875 : le modèle encadre K_R = 0,806 au seizième
près (avec 12 à 29 % d'excès de pente à J/kT = 0,8125, des corrections en 1/ln L que la source annonce). Sont des « régressions »
(la forme décrite par les sources, à des tailles et des durées écrites) : la nucléation à bas T, la linéarité à haut T, la
rugosité qui croît avec T.

- Aucune vitesse de croissance publiée n'est reproduite, et aucune ne peut l'être avec cette dynamique : seules les propriétés
  d'équilibre (Boltzmann sur 3 × 3, K_R, la pente 1/π²) se comparent à la littérature.
- K_R n'est encadré qu'au seizième (0,75 < K_R < 0,875) ; le mesurer demanderait une autre grille de J ou de bien plus grandes faces.
- Il n'y a pas de seuil de nucléation au sens strict : « quasi nulle » dépend de la taille et de la durée ; ni la loi exp(−σ_crit/Δμ)
  ni σ_crit ne sont testées.
- La linéarité à haut T est mesurée à un seul J, une seule taille, sur une plage de Δμ ; la mobilité n'est comparée à rien de publié.
- L'égalité entre Linux et Windows est établie sur 40 faces et sur la suite entière ; la CI la rejoue par la référence d'empreinte.

## Étape 2d : les variantes de la DLA (probabilité de collage et réduction du bruit)

Deux variantes de la DLA de l'étape 1, chacune d'un paramètre, dans `src/dla_variantes.rs` : le **collage partiel** (un marcheur
qui touche l'amas ne colle qu'avec la probabilité p) et la **réduction du bruit** (un site au contact de l'amas ne se remplit
qu'après avoir été touché m fois ; m = 1 est la DLA de l'étape 1, et p = 1 aussi : `AmasVariante` redonne alors `Amas` site pour
site). La dynamique, le hasard consommé appel par appel, l'écriture canonique et le contrat de `lancer` sont dans la doc de
`src/dla_variantes.rs` ; les valeurs attendues des tests, chacune avec sa source, dans `references/etape-2d-valeurs.md`. Deux
mesures propres aux variantes : la densité N / Rg² et l'anisotropie S4 = Σ (x⁴ − 6x²y² + y⁴) / Σ (x² + y²)² autour du germe (+1
pour des bras sur les axes, −1 sur les diagonales, 0 pour un disque).

### Références

- **Collage partiel** : Witten et Sander, Phys. Rev. B 27, 5686 (1983), p. 5691 (texte lu) : le marcheur colle « only during a
  fraction s of its encounters », 1/s joue le rôle d'une longueur capillaire, et la figure 5 montre l'épaississement des branches
  pour s = 0,5. **La règle exacte sur réseau carré n'est écrite nulle part** : celle de ce dépôt (le pas vers l'amas refusé, la
  position inchangée, un nouveau tirage au contact suivant) est une convention, différente dans le détail du modèle à une
  dimension de leur équation 11.
- **Réduction du bruit** : Tang, Phys. Rev. A 31, 1977 (1985), Kertész et Vicsek, J. Phys. A 19, L257 (1986), Nittmann et Stanley,
  Nature 321, 663 (1986) n'ont pas été lus ; la règle de ce dépôt (un compteur par site de périmètre, qui persiste ; le marcheur
  qui touche est retiré et un nouveau est lancé ; le site se remplit quand son compteur atteint m) est celle que décrivent Meakin
  (dans Pietronero, *Fractals' Physical Origin and Properties*, extrait lu) et Stanley. Une autre variante, où tous les compteurs
  repartent à zéro après chaque croissance, est attribuée à Kertész et Vicsek par une seule source secondaire (Lam) : c'est un
  autre modèle, que la doc nomme et exclut.
- Alves et Ferreira (2006, texte lu) : l'anisotropie axiale augmente avec le paramètre de réduction du bruit ; leur figure 1 montre
  aussi que, dans une même boîte, moins de particules s'agrègent quand le bruit est plus réduit (la densité baisse).

### Ce qui est mesuré

Densité N / Rg² (N = 1000) : 1,31, 1,61, 2,16 et 3,42 pour p = 1, 0,5, 0,2 et 0,05 : l'amas est plus dense quand le collage baisse.
Anisotropie S4 (N = 400) : 0,15, 0,47, 0,74 et 0,89 pour m = 1, 2, 4 et 8 : elle croît avec la réduction du bruit, jusqu'à
des bras presque tous sur les axes. Ces deux tendances sont des « régressions » : la littérature en publie le sens, aucun nombre à
ces tailles. Constats non testés : le collage partiel épaissit l'amas sans accroître S4 (0,16, 0,21, 0,16 puis 0,09 pour p = 1,
0,5, 0,2 et 0,05, à N = 1000 sur 200 graines) ; la densité ne croît pas avec m (1,56, 1,67, 1,61 et 1,44 pour m = 1, 2, 4 et 8).

### Ce que cette étape n'établit pas

- Qu'une valeur publiée est reproduite : aucune ; les deux tendances ne sont que des directions publiées.
- Que la règle du bruit est mot pour mot celle de Tang ou de Nittmann et Stanley : elle est celle que décrivent Meakin et Stanley.
- Que la variante de Kertész et Vicsek (remise à zéro globale, si c'est bien la leur) est couverte : c'est un autre modèle.
- Que le collage partiel suit Witten et Sander dans le détail : le pas refusé est une convention.
- Que le collage partiel mène aux quatre bras : à N = 1000 il n'accroît pas S4 ; à très grand N, non mesuré.
- Le contrat de `lancer` pour des scénarios qui mêlent `surface` et les directives de la DLA : seuls trois cas de refus le fixent.
- Qu'une implémentation qui boucle échoue vite : elle échoue au bout de 120 s (le délai des simulations des tests).

## Étape 5 : la vitrine (la DLA et les flocons de Reiter dans une page web, en WebAssembly)

La vitrine fait tourner dans un navigateur le code des étapes 1 et 3, sans le réécrire : `src/vitrine.rs` est compilé deux fois,
en natif (les tests l'appellent comme n'importe quelle fonction Rust) et en WebAssembly (`docs/givre.wasm`, cible
`wasm32-unknown-unknown`, module sans importation). Onze fonctions exportées `givre_*`, qui ne prennent et ne rendent que des
nombres : démarrer l'un de quatre modèles (0 la DLA, 1 la plaque, 2 l'étoile, 3 la dendrite, avec les réglages des scénarios
d'exemple), avancer, lire le temps, la durée, la taille de l'image et ses pixels (`0x00RRGGBB`, `u32::MAX` hors de l'image), le
nombre de sites, le rayon, la compacité et les huit mots de l'empreinte. La page (`docs/index.html`, `docs/app.js`,
`docs/lecture.js`) les appelle, dessine l'image sur un canvas et affiche l'empreinte. Les règles, le temps, l'état avant tout
démarrage et les valeurs « hors de portée » sont dans la doc de `src/vitrine.rs` ; les valeurs attendues des tests, chacune avec
sa source, dans `references/etape-5-valeurs.md`.

La preuve de l'étape est la phrase de la feuille de route : **l'empreinte d'une graine, lue dans la page, est celle du code
natif**. Pour la DLA de graine 1 jouée jusqu'au bout, c'est le contenu de `references/dla-graine-1.empreinte`.

### Références

- MDN, `WebAssembly.instantiate()` (lu) : `instantiate(bufferSource, importObject)` rend `{ module, instance }` ; l'objet
  d'importations est facultatif ; une importation non fournie donne `LinkError`. MDN, `ImageData()` (lu) : `new ImageData(dataArray,
  width, height)` attend un `Uint8ClampedArray` de `4 × largeur × hauteur` octets.
- La spécification de l'interface JavaScript de WebAssembly (lue) : un `i32` rendu est lu comme un nombre signé (d'où le
  `>>> 0` qui le relit non signé) ; un `i64` serait un `BigInt` ; un `f64` NaN devient `NaN`. Le format binaire du module (lu) :
  `\0asm`, version 1, sections, exportations ; c'est ce que lit le petit lecteur de `tests/etape_5_commun/mod.rs`.
- La référence de Rust (lue) : `#[unsafe(no_mangle)]` est obligatoire dès l'édition 2024 ; une panique qui atteint une fonction
  `extern "C"` devient un abandon du processus : aucune fonction de la vitrine ne panique, en natif comme en WebAssembly. Node,
  « process I/O » (lu) : les écritures sur un tube sont asynchrones sous POSIX et synchrones sous Windows, d'où `process.exitCode`
  dans les scripts de test. Non lu : un exemple officiel de `cdylib` pour `wasm32-unknown-unknown` (la commande de construction
  est éprouvée par six reconstructions identiques).

### Ce que les tests établissent

Tout est comparé à l'état du code natif par une **égalité exacte** (entiers, octets, mots, bits de `f64`) ou à un calcul fermé
(couleurs d'un flocon au temps 0, tailles d'image, indépendants du code) : aucune tolérance statistique, aucun hasard à mesurer.
Le module commité, lu sous Node, redonne l'empreinte, les accesseurs et l'image du code natif (huit cas dont des morceaux
inégaux, la DLA de graine 1 jusqu'au bout, un morceau qui dépasse la durée) ; `docs/lecture.js` (l'empreinte affichée, l'image
dessinée, la graine du champ) est éprouvé sous Node contre le natif. Ce qu'aucun test ne joue mais que le juge a mesuré : le module se reconstruit identique à l'octet par la commande de la
doc (six constructions, trois dossiers de travail, deux de cible).

### Ce que cette étape n'établit pas

- **Que la page marche dans un navigateur.** `lecture.js` est éprouvé sous Node contre le natif ; le reste de la page (que
  l'empreinte soit bien écrite dans `#empreinte`, que l'image soit bien dessinée, que la graine du champ soit passée, l'animation,
  le curseur de vitesse, l'arrêt au bout) n'est éprouvé que par sa forme (des tests de texte, étiquetés `forme`) et par un coup
  d'œil humain, une fois, dans Chromium. Jamais Firefox, Safari ni un téléphone.
- **Que `docs/givre.wasm` soit le module de la dernière source** : les tests comparent son **comportement** au code natif, pas
  ses octets. Un changement voulu de l'état ou des couleurs de `dla`, `flocon` ou `vitrine` rend le test du module rouge tant
  qu'il n'est pas reconstruit ; un changement sans effet de comportement laisse un module différent à l'octet mais égal par le
  comportement.
- **Que la construction soit reproductible ailleurs que sur la machine virtuelle** (six constructions identiques, chaîne 1.99.1) ni
  que le module se comporte de même sur un autre moteur WebAssembly que Node 20 (V8).
- **Node sous Windows** : les scripts ont tourné sous Linux ; la CI de `windows-latest` est le premier essai.
- **Un amas de DLA qui sortirait du réseau** (`givre_avancer` s'arrête alors sans panique ; impossible pour 3000 sites), **l'état
  avant tout démarrage en natif** (l'état est global : seul Node, sur un module neuf, le lit), **un accesseur de largeur échangé avec
  celui de hauteur** (les images sont carrées), **les performances sur un téléphone**.
- **La justesse physique des images** : celle des étapes 1 et 3, reprise telle quelle.

## Étape Z1 : la corrélation densité-densité (la troisième mesure de D, et le zinc en repère)

La DLA de l'étape 1 se mesure par la masse-rayon et par le rayon de giration. Cette étape ajoute la mesure de Matsushita et coll. : la **corrélation
densité-densité** `C(r)`. Pour un amas de `n` sites, `C(r)` est le nombre de paires ordonnées de sites à distance `<= r`, divisé par `n` et par le nombre de
cases d'un disque plein de rayon `r`, centre exclu ; elle vaut exactement 1 sur un plan plein et varie comme `r^(D-2)` pour un amas fractal. La pente de `ln C`
contre `ln r`, plus 2, donne `D`. Tout le comptage se fait en entiers (distances au carré, comptes en `u64`, dénominateur en `u128`) ; les seules fonctions de
`f64` sont `+ - * /`, `sqrt` et `math::logarithme` : **la règle des nombres d'`AGENTS.md` ne change pas**. Le module est `src/correlation.rs` (fonctionnalité
`etape-z1`) ; les règles, la formule et l'ordre exact des opérations sont dans sa doc ; la page (bouton « Mesurer D », courbe log-log, repère du zinc) et les
quatre fonctions de mesure de `src/vitrine.rs` sont décrites dans la doc de ce fichier et dans `tests/etape_z1_page.rs` ; les valeurs attendues des tests,
chacune avec sa source, dans `references/etape-z1-valeurs.md`.

La **forme cumulée** (paires à distance `<= r`) est celle du module. Matsushita et coll. comptent, d'après leur résumé, « la corrélation densité-densité » des
photographies numérisées sans que la forme exacte (par couronne ou cumulée) ait été lue. Sur le prototype, la forme par couronne (paires à distance dans
`]r-1, r]`, divisées par les cases de la couronne) est **moins bonne** sur une grille carrée : sur sept formes à solution connue l'erreur absolue à la dimension
exacte est en moyenne de 0,045 pour la forme cumulée et de 0,077 pour la couronne (la diagonale donne même `NaN` à la couronne : des couronnes sans aucune
paire), et sur la DLA l'écart-type d'une graine est de 0,018 contre 0,029 à 4000 sites et de 0,013 contre 0,024 à 10 000 sites (30 graines). La pente moyenne est
la même à 0,01 près (1,645 contre 1,644 à 4000 sites ; 1,653 contre 1,659 à 10 000).

### La fenêtre d'ajustement

La pente se mesure sur **tous les rayons entiers de 4 à `étendue / 8`** (division entière ; l'étendue est le plus long côté de la boîte qui contient l'amas, en
nombre de pas), au moins 6 rayons (donc une étendue d'au moins 72 : pour la DLA de 465 à 774 sites). Elle ne dépend que de l'étendue de l'amas : ni de l'ordre
des sites, ni de leur position, ni de la valeur que la mesure donne. C'est la fenêtre que le plan suggérait (de 4 au quart du rayon de l'amas environ) ; **ce
n'est pas la meilleure sur les formes** (voir la table), seulement dans le palier des fenêtres raisonnables.

Sensibilité mesurée sur le prototype (dimension pour chaque fenêtre ; les cinq formes sont des images à solution connue, la DLA est la moyenne de 120 graines
à 4000 sites et de 90 graines à 10 000 sites) :

| fenêtre | trait de 243 sites (1) | carré plein 243² (2) | Vicsek en croix, niveau 5 (1,465) | Vicsek en X, niveau 5 (1,465) | tapis, niveau 5 (1,893) | DLA 4000 sites | DLA 10 000 sites |
|---|---|---|---|---|---|---|---|
| 4 à `étendue / 12` | 0,967 | 1,964 | 1,472 | 1,548 | 1,850 | 1,639 | 1,649 |
| 4 à `étendue / 10` | 0,966 | 1,959 | 1,451 | 1,532 | 1,848 | 1,643 | 1,654 |
| **4 à `étendue / 8` (la fenêtre de la doc)** | 0,962 | 1,951 | 1,444 | 1,509 | 1,841 | **1,649** | **1,661** |
| 4 à `étendue / 6` | 0,956 | 1,939 | 1,465 | 1,476 | 1,824 | 1,655 | 1,667 |
| 4 à `étendue / 4` | 0,943 | 1,916 | 1,456 | 1,488 | 1,799 | 1,657 | 1,670 |
| 4 à `étendue / 3` | 0,930 | 1,892 | 1,426 | 1,476 | 1,780 | 1,647 | 1,661 |
| 6 à `étendue / 2` | 0,893 | 1,827 | 1,423 | 1,423 | 1,712 | 1,596 | 1,615 |
| 2 à `étendue / 8` | 0,966 | 1,960 | 1,459 | 1,488 | 1,850 | 1,638 | 1,651 |
| 6 à `étendue / 8` | 0,956 | 1,945 | 1,441 | 1,468 | 1,832 | 1,655 | 1,667 |
| 8 à `étendue / 8` | 0,955 | 1,939 | 1,432 | 1,484 | 1,827 | 1,660 | 1,672 |

Lecture : tant que le haut de la fenêtre est entre `étendue / 12` et `étendue / 4` et le bas entre 2 et 8, la DLA donne de 1,638 à 1,660 à 4000 sites et de 1,649 à
1,672 à 10 000 sites (une dispersion de 0,02 ; l'écart-type d'une graine est 0,015 à 0,02). Une fenêtre qui monte jusqu'à `étendue / 2` mord sur le bord de l'amas
et fait chuter la valeur de 0,05 (1,596) : c'est l'effet de bord, présent aussi sur le carré plein (1,83 au lieu de 2). Sur les formes, l'écart moyen à la
dimension exacte (13 formes pour les fenêtres qui existent sur toutes) est 0,044 pour la fenêtre de la doc, 0,039 pour `4 à étendue / 6`, 0,031 pour
`2 à étendue / 8` et 0,109 pour `6 à étendue / 2`.

### Les trois mesures de la dimension de la DLA, avant et après

Avant l'étape : deux mesures (masse-rayon depuis le germe sur les rayons 6 à `R / 2`, et `1/β` du rayon de giration). Après : trois. Moyennes sur 12 à 120 graines (Rust,
amas de la bibliothèque, `Amas::new(graine, 400)` ou 800), avec l'écart-type d'UNE graine entre parenthèses :

| taille (graines) | corrélation (nouvelle) | masse-rayon | 1/β (giration) |
|---|---|---|---|
| 4000 sites (120) | **1,6486** (0,022) | 1,6737 (0,047) | 1,7101 (0,060) |
| 10 000 sites (120) | **1,6587** (0,015) | 1,6803 (0,035) | 1,7127 (0,054) |
| 30 000 sites (12) | **1,6665** | 1,6828 | 1,7079 |

Les trois s'ordonnent `corrélation < masse-rayon < 1/β` à chaque taille, dans tous les blocs de 24 graines essayés, avec des écarts moyens de 0,02 à 0,03 (corrélation
et masse-rayon) et de 0,05 à 0,06 (corrélation et `1/β`) ; la corrélation est la plus régulière d'une graine à l'autre. Elles s'accordent donc à un dixième près, pas
à la précision d'une graine ni au centième. Les mesures de l'étape 1 sont retrouvées (la masse-rayon à 4000 sites : 1,6737 sur 120 graines contre 1,670 sur 250).

### Les valeurs publiées, dites telles quelles

- **1,713 ± 0,003** (B. Davidovitch, A. Levermann et I. Procaccia, arXiv:cond-mat/0008053, 2000 ; Phys. Rev. E 62, R5919) est la dimension asymptotique de la DLA
  **calculée** par une renormalisation du premier coefficient de Laurent d'une application conforme, sur de petits amas de 1 à 20 particules (le texte donne ±0,005 pour
  sa forme révisée) : ce n'est ni une mesure de corrélation ni une mesure de masse sur un grand amas. La corrélation du banc est **0,064 en dessous** à 4000 sites
  (1,649), 0,054 à 10 000 (1,659) et 0,046 à 30 000 sites (1,667) : elle monte lentement avec la taille et **n'atteint pas** 1,713, à aucune des tailles essayées. On dit
  « compatible avec une dimension qui monte vers 1,7 », jamais « retrouvé ». Aucun test ne s'appuie sur cette valeur.
- **1,66 ± 0,03** (M. Matsushita, M. Sano, Y. Hayakawa, H. Honjo et Y. Sawada, Phys. Rev. Lett. 53, 286, 1984, feuilles de zinc électrodéposées, « dimension de
  Hausdorff moyennée sur de nombreux exemples », mesurée par la corrélation densité-densité des photographies numérisées) est un **repère**, jamais un test : à 4000 et
  à 10 000 sites la corrélation du banc (1,65 et 1,66) tombe dans la barre `1,63 à 1,69`, et la masse-rayon aussi (1,67 et 1,68), alors que `1/β` (1,71) est au-dessus. Cela ne
  prouve rien : le texte intégral de l'article n'a pas été ouvert, **la taille d'amas du zinc n'a pas été relevée** (la page dit « taille d'amas du zinc non relevée »), pas
  plus que la fenêtre de `r` du 1,66 ni la forme de `C(r)` ; et un amas de zinc n'est pas un amas de DLA sur grille carrée. Après une mesure, la page dit « compatible, ce qui ne prouve pas
  que le zinc suit la DLA » si `|D - 1,66| <= 0,03`, et « hors de la barre du zinc » sinon ; avant toute mesure, ni l'une ni l'autre.

### Le plafond de la page

La mesure est en `O(n²)`. Temps natif (profil `release`, une graine, le meilleur de trois) : 0,008 s à 2000 sites, 0,018 s à 3000, 0,025 s à 4000, 0,040 s à 5000, 0,17 s à 10 000,
0,69 s à 20 000, 1,67 s à 30 000. La DLA de la page s'arrête à 3000 sites : le plafond (`vitrine::MESURE_SITES_MAX = 10 000`) n'est atteint par aucun modèle de la page ; il garde la
page vive si un modèle plus grand s'y ajoute. Le module WebAssembly est plus lent d'un facteur **non mesuré** (ni Node ni la cible `wasm32-unknown-unknown` n'étaient disponibles) ; le
plafond se relève sur une mesure du module.

### Références

- M. Matsushita, M. Sano, Y. Hayakawa, H. Honjo et Y. Sawada, *Fractal Structures of Zinc Metal Leaves Grown by Electrodeposition*, Phys. Rev. Lett. 53, 286 (1984) : le
  résumé de l'éditeur seulement (lu) : 1,66 ± 0,03, corrélation densité-densité des photographies numérisées, accord avec la DLA 2D.
- B. Davidovitch, A. Levermann et I. Procaccia, *Convergent Calculation of the Asymptotic Dimension of Diffusion Limited Aggregates: Scaling and Renormalization of Small
  Clusters*, arXiv:cond-mat/0008053 (2000) : lu (résumé et texte) ; le détail des équations n'est pas relu.
- OEIS A000328, « Number of points of norm <= n^2 in square lattice » (lue) : le nombre de cases du disque plein, bord compris.
- Les dimensions de similarité de la fractale de Vicsek (`ln 5 / ln 3`) et du tapis de Sierpinski (`ln 8 / ln 3`) sont celles de l'étape 1 (Wikipedia, non relues ici).

### Ce que cette étape n'établit pas

- **Que la DLA a la dimension 1,713, ou que son amas du banc la mesure** : la corrélation donne 1,65 à 1,67 de 4000 à 30 000 sites et monte lentement ; rien n'est testé au-delà.
  Les trois mesures s'accordent à un dixième près, pas davantage : le test est un contrôle croisé (une « régression » de ce modèle), pas une preuve de la dimension.
- **Que le zinc suit la DLA** : le repère 1,66 est un résumé d'article ; sa taille d'amas, sa fenêtre et la forme exacte de sa corrélation n'ont pas été lues, et aucun test
  n'y compare le banc.
- **Que la fenêtre `4 à étendue / 8` soit la bonne** : elle est dans un palier (de 1,64 à 1,67 pour la DLA, de 0,03 à 0,045 d'écart aux formes) mais n'est pas la meilleure sur les
  formes (`2 à étendue / 8` fait mieux) ; elle ne se règle pas sur la DLA.
- **Que la forme cumulée soit celle de Matsushita** (non lu), ni que la mesure vaille au-delà de la grille carrée (la DLA sur grille carrée devient anisotrope au-delà d'environ 10⁵
  sites, Loh 2014 ; non essayé).
- **Que la mesure marche dans le module WebAssembly et dans la page** : le module n'a pas pu être reconstruit ici ; les tests de Node (`tests/etape_z1/correlation-wasm.mjs`) n'ont
  pas été exécutés ; la page (bouton, courbe, barre) n'a pas été vue dans un navigateur ; Firefox, Safari et un téléphone : jamais essayés. Les tests de forme ne disent pas que le
  DOM est bien relié.
- **Le temps du module** (non mesuré) ; **un amas au-delà du plafond dans la page** (la DLA de la vitrine s'arrête à 3000 sites : aucun test ne l'atteint).
- Que la mesure est sûre pour des coordonnées de l'ordre de `2^31` en dehors des cas testés (deux sites aux extrémités de l'`i32`).

## Étape D1 : le claquage diélectrique (le champ de Laplace et la croissance en `φ^η`)

Le modèle de **claquage diélectrique** de L. Niemeyer, L. Pietronero et H. J. Wiesmann (Phys. Rev. Lett. 52, 1033, 1984) : le potentiel `φ` autour d'un amas vérifie l'équation de
Laplace (`φ = 0` sur l'amas, `φ = 1` sur une frontière extérieure, chaque site libre est la moyenne de ses voisins) ; l'amas croît d'un site voisin tiré avec une chance
proportionnelle à `φ^η`, `η` entier. `η = 0` : toutes les candidates à égalité, un amas plein (modèle d'Eden) ; `η = 1` : la chance de coller est le potentiel (dans le continu, la
probabilité qu'un marcheur arrive là en premier ; sur la grille, ce n'est pas la DLA de l'étape 1 : voir plus bas) ; plus `η` monte, plus l'amas est fin. Le module est `src/claquage.rs` (fonctionnalité `etape-d1`) ; la dynamique, la consommation du
hasard appel par appel, l'écriture canonique et la directive `claquage <eta> <particules>` y sont écrites, et une implémentation fidèle donne EXACTEMENT les mêmes sites, les mêmes
potentiels (bit pour bit) et le même générateur. Les valeurs attendues des tests, chacune avec sa source, sont dans `references/etape-d1-valeurs.md`. **La règle des nombres
d'`AGENTS.md` ne change pas** : le potentiel est un `f64` calculé avec `+ - * /`, `abs`, `max` et `clamp` ; `φ^η` par multiplications répétées (jamais `powi`) ; les comptages et
les coordonnées en entiers ; aucune `HashMap`.

**La méthode de 1984 (grille, bord, calcul du potentiel) n'a pas été lue** (le résumé de l'éditeur est lu et n'en dit rien ; le texte intégral est derrière un accès payant). Les choix
ci-dessous sont donc **à nous**, et aucune valeur publiée n'en dépend à cette étape : la courbe `D(η)` contre Hastings (2001) est l'étape D2, qui ne se lit pas ici.

### Les choix à nous

| Choix | Valeur | Pourquoi |
|---|---|---|
| frontière | le cercle `x² + y² > d²` (`d` = `demi_cote`), `φ = 1` ; l'amas qui la touche s'arrête | une électrode extérieure ronde, sans effet de coin ; le germe seul est à égale distance de tous ses bords |
| voisinage | quatre cases (jamais les diagonales) | comme la DLA de l'étape 1 |
| calcul du champ | sur-relaxation **rouge-noir**, `ω = 2 - 6 / (d + 6)`, bornée à `[0, 1]` (`clamp`), arrêtée à un écart de passe `< 2^-20`, départ = le champ du pas précédent (`1` au départ) | voir « Pourquoi une sur-relaxation rouge-noir » |
| garde | une relaxation qui n'a pas convergé après `PASSES_MAX = 100 000` passes panique (mesuré : 354 passes à froid à `d = 60`, 1316 à `d = 255`) | un code qui ne converge pas (un voisin diagonal) échoue au lieu de tourner sans fin ; aucun bit ne change |
| `η = 0` | aucun champ n'est calculé (`potentiel` rend `None`) | les poids sont tous 1 : le résultat n'en dépend pas ; coût nul |
| candidates | les sites libres touchant l'amas par un côté, dans l'ordre `y` croissant puis `x` croissant | l'ordre fixe le hasard |
| tirage | un seul `suivant_f64` par site ajouté, `u = t W`, première somme cumulée `> u` | une règle sans cas du dernier site (`u < W` toujours) |

**Quand l'amas s'arrête** : dès qu'un de ses sites a un voisin hors du domaine (la décharge a rejoint l'autre électrode) ; ce site est ajouté, le pas suivant rend `None`. Un `None` ne
consomme aucun tirage.

### Pourquoi une sur-relaxation rouge-noir (la suggestion du brief, Jacobi, est fausse)

Le brief suggérait une relaxation de Jacobi. **Mesurée, elle est trop chère** : un balayage de Gauss-Seidel (le schéma voisin, deux fois plus rapide que Jacobi) demande **4358 passes
par site ajouté** à `d = 60` (300 sites, graine 1, seuil `2^-30` : 1,3 million de passes, 61 s) parce que le mode lent du domaine, qu'un site de plus excite à chaque pas, se
relaxe en `d²` passes ; Jacobi n'a pas été mesuré jusqu'au bout (arrêté après une minute, durée que Gauss-Seidel met à finir un amas). La sur-relaxation rouge-noir (`ω` proche de 2) le fait en `d`
passes : 272 passes par site au même seuil (avec `ω = 2 - 6 / d` à l'époque), soit **16 fois moins**, et un balayage sans dépendance entre les sites d'une même couleur (l'ordre à l'intérieur d'une couleur ne change aucun
bit : une main peut la découper à sa guise). Elle reste un schéma que le test naïf écrit en dix lignes et qui donne les mêmes bits. Les itérés peuvent sortir de `[0, 1]` quand
`ω > 1` : le `clamp` y remédie sans changer la limite (le champ rendu vérifie `0 <= φ <= 1`, ce qu'un test lit).

`ω = 2 - 6 / (d + 6)` : un facteur trop bas coûte beaucoup plus qu'un facteur trop haut. Passes par site ajouté (graine 1, 300 sites, seuil `2^-20`, `ω = 2 - a / d`) :

| `a` | 2,5 | 3,5 | 5 | 7 | 9 | 12 | 16 |
|---|---|---|---|---|---|---|---|
| `d = 60` | 187 | 135 | **104** | 124 | 155 | 199 | |
| `d = 100` | | | **164** | | 194 (`a = 8`) | 258 | 315 |

La formule retenue vaut `a ≈ 5,5` à `d = 60` et `a ≈ 5,7` à `d = 100`, un peu au-dessus de l'optimum (`ω` optimal `≈ 2 - 3,4 / R` sur un disque de rayon `R`, et plus bas encore quand l'amas
réduit la couronne). Elle ne dépend de rien d'autre que de `d` et vaut 1 pour `d = 0`.

### Le coût (mesuré)

Temps natif, un fil, un processus, profil `dev` à `opt-level = 3` (Ryzen 5 5500U), une graine (la 1), `η = 1` sauf mention, `d` à peu près 2,5 fois le rayon final :

| `η` | sites | `d` | rayon final | temps total | par site ajouté |
|---|---|---|---|---|---|
| 1 | 200 | 50 | 19 | 0,47 s | 2,3 ms |
| 1 | 500 | 85 | 30 | 4,6 s | 9,1 ms |
| 1 | 1000 | 110 | 45 | 17 s | 17 ms |
| 1 | 2000 | 150 | 74 | 87 s | 44 ms |
| 1 | 3000 | 185 | 83 | 211 s | 70 ms |
| 0 | 1000 | 60 | 22 | 0,03 s | 0,03 ms |
| 2 | 1000 | 200 | 74 | 98 s | 98 ms |
| 3 | 1000 | 255 | 108 | 210 s | 210 ms |

Le coût suit `d³ × sites` (chaque pas relaxe les `π d²` sites en un nombre de passes d'ordre `d`, une centaine de passes à `d = 45`) : **il domine tout**, et il est **de deux à trois ordres de grandeur
au-dessus d'une marche de DLA** (la DLA de 300 sites : 0,005 s, de 1000 sites : 0,05 s). Il fixe les tailles des tests : de 100 à 300 sites pour `η` = 1, 2, 3 (`d = 40` à 45 : 0,25 à 0,4 s par amas) et 2000 sites à `η = 0`.
**À ces tailles la dimension est bien en dessous de sa valeur limite** (la DLA mesurée par la corrélation y est à 1,60 à 300 sites, contre 1,65 à 4000) : les tests de forme ne prouvent que l'ordre
et la compacité, pas une dimension. Un amas fin (`η = 3`) de 1000 sites atteint déjà le rayon 108 (il tient dans `d = 255` ; au-delà de quelques milliers de sites, extrapolation non mesurée, il n'y tiendrait plus) ; la
courbe `D(η)` (D2) coûtera des minutes par amas dans la page et dans les tests.
**Les passes par site** à `η = 1`, 300 sites, `d = 45` : 80 (seuil `2^-20`) ; à `2^-14`, `2^-17`, `2^-24` et `2^-30` : 39, 59, 111 et 161.

### La sensibilité aux choix à nous (mesurée, `η = 1`)

**Le rayon de la frontière** (300 sites ; la DLA de même taille a un rayon moyen de 27,6 ; corrélation sur les rayons 2 à 8 ; 60 graines sauf mention) :

| `d` | 41 | 45 (120 graines) | 55 | 60 | 82 | 110 |
|---|---|---|---|---|---|---|
| `d` / rayon DLA | 1,5 | 1,6 | 2,0 | 2,2 | 3,0 | 4,0 |
| corrélation | 1,679 | 1,677 | 1,680 | 1,674 | 1,669 | 1,671 |
| masse-rayon | 1,630 | 1,614 | 1,658 | 1,646 | 1,641 | 1,618 |
| `1/β` | 1,820 | 1,800 | 1,833 | 1,812 | 1,807 | 1,804 |
| rayon moyen de l'amas | 23,9 | 23,5 | 23,4 | 23,6 | 23,2 | 23,6 |
| temps par amas (8 fils en même temps) | 0,6 s | 0,8 s | 1,4 s | 1,9 s | 4,6 s | 16 s |

Les trois estimateurs ne bougent pas avec `d` au-delà du bruit (l'écart-type de la moyenne de 60 graines est `0,005` pour la corrélation, `0,02` pour la masse-rayon et `0,02` pour `1/β`) :
de 1,5 à 4 fois le rayon DLA, la corrélation reste entre 1,669 et 1,680. On prend **`d = 45`** pour les tests (0,4 s par amas). Pour `η` plus grand, l'amas est plus étendu : `d` doit suivre (le
rayon passe de 13 à 23 de `η = 1` à `η = 3` à 100 sites).

**Le seuil d'arrêt** (24 graines, 300 sites, `d = 45` ; outil `d1_schema.rs`, qui refait le schéma de la doc et dont l'amas de la graine 1 est celui du module) :

| seuil | `2^-14` | `2^-17` | **`2^-20`** | `2^-24` | `2^-30` |
|---|---|---|---|---|---|
| amas identiques à ceux de `2^-20` | 19 / 24 | 23 / 24 | 24 / 24 | 24 / 24 | 24 / 24 |
| corrélation moyenne | 1,6753 | 1,6748 | 1,6756 | 1,6756 | 1,6756 |
| passes par site | 39 | 59 | 80 | 111 | 161 |

Les amas sont **identiques à ceux de `2^-20` au-dessous de `2^-20`** et ne changent qu'à partir de `2^-17` : le choix `2^-20` est conservateur et n'est pas ce qui décide d'un amas. **Le facteur `ω`**
ne change que le chemin vers la limite (le même amas pour `a` de 2,5 à 12 sur la graine 1, les passes de 104 à 199).

### Ce qui est mesuré (et que les tests figent, étiquetés « régression »)

**`η = 0` : un amas plein.** 2000 sites, `d = 50`, 120 graines : la dimension de masse-rayon (rayons 6 à rayon/2) vaut `2,0084` (σ `0,0031`), à `-0,0020` (σ `0,0023`) de celle du disque plein de mêmes rayons ;
le disque de rayon 10 est rempli à `0,9999` (au moins `0,9968`), celui de rayon 16 à `0,998` (au moins `0,986`). La corrélation sur les rayons 2 à 4 vaut `1,958` (une borne basse : le disque fini la
fait baisser) ; `1/β` sur `N/8` à `N` vaut `2,14` (les premiers sites ne sont pas encore un disque). Seule la masse-rayon et le remplissage sont testés.

**`η = 1` contre la DLA de l'étape 1.** Le claquage est **plus compact que la DLA** à ces tailles, de façon **stable** : mêmes estimateurs, mêmes fenêtres pour les deux modèles :

| sites (graines claquage / DLA) | corrélation, claquage | DLA | écart | `1/β`, claquage | DLA | rayon, claquage | DLA |
|---|---|---|---|---|---|---|---|
| 300 (120 / 120), `d = 45`, rayons 2 à 8 | 1,677 | 1,603 | **+0,074** | 1,800 | 1,687 | 23,5 | 27,6 |
| 600 (24 / 60), `d = 90`, rayons 3 à 12 | 1,665 | 1,630 | **+0,035** | 1,785 | 1,697 | 34,4 | 40,6 |
| 1000 (12 / 40), `d = 130`, rayons 4 à 12 | 1,680 | 1,631 | **+0,049** | 1,778 | 1,691 | 42,8 | 56,3 |

Le claquage `η = 1` n'est **pas la DLA** sur ces tailles : l'écart de corrélation est de `+0,04` à `+0,07` (de 4 à 20 fois l'écart-type de la différence des moyennes), celui du rayon de `-4` à `-13` sites (le rayon du claquage
croît moins vite : de 23,5 à 42,8 pour 300 à 1000 sites contre 27,6 à 56,3). **Ce n'est pas un effet de la frontière** (voir la table de `d` ci-dessus : aucun effet au-delà du bruit jusqu'à 4 fois le rayon).
**La cause est mesurée (le juge, 09/11)** : le marcheur de l'étape 1 colle dès qu'un de ses voisins est dans l'amas, donc son ensemble absorbant est l'amas `C` **et ses sites
périmètre** `P` (les candidates), et sa chance d'arriver en `p` est la mesure harmonique de `p` dans `C ∪ P` ; le claquage met `φ = 0` sur `C` seul et lit `φ` au site candidat. Dans le
continu les deux coïncident, pas sur la grille : `P` absorbant écrante davantage les fonds de fjords. Le juge a écrit deux variantes (outil `juge_mesures.rs`, hors du module, même
frontière `d`, même relaxation, graines 5001 et suivantes) :

| modèle (300 sites, `d = 45` ; 600 sites, `d = 90` ; corrélation rayons 2 à 8) | corrélation 300 | rayon 300 | corrélation 600 | rayon 600 |
|---|---|---|---|---|
| DLA de l'étape 1 (100 / 50 graines) | 1,6085 (σ 0,039) | 27,4 | 1,6194 (σ 0,032) | 40,3 |
| claquage `η = 1` de la doc (100 / 50) | 1,6797 (σ 0,044) | 23,5 | 1,6954 (σ 0,030) | 33,7 |
| `C ∪ P` absorbant, poids = flux `Σ φ(voisins)` (60 / 50) | **1,6129** (σ 0,040) | **27,6** | **1,6179** (σ 0,030) | **40,3** |
| `C` absorbant, poids = `φ(p) ×` nombre de voisins dans l'amas (60) | 1,6863 (σ 0,032) | 22,2 | | |

Avec `C ∪ P` absorbant la croissance **redonne la DLA** (écart `+0,004 ± 0,006` à 300 sites, `-0,002 ± 0,006` à 600, rayons égaux) ; compter les liens vers l'amas ne change rien. À 1000 sites
(`d = 110`, 50 graines) : claquage `1,6993`, DLA `1,6169` (`+0,082`), rayons 45,8 et 54,0. **Le modèle de la doc n'est pas changé** (`φ` au site candidat est le choix de la publication) :
le claquage `η = 1` sur la grille est un modèle voisin de la DLA, plus compact, et l'écart ne diminue pas de 300 à 1000 sites. Le plan parlait de « statistiques de la DLA retrouvées dans une tolérance » :
**la tolérance mesurée est de 0,07 sur la corrélation**, pas de quelques centièmes. (L'équivalence `η = 1 ↔ DLA` est celle du plan et du continu ; elle n'a pas été relue dans l'article de 1984, dont le texte intégral n'est pas lu.)

**Plus `η` monte, plus l'amas est fin** (100 sites, `d = 40`, 120 graines, corrélation sur les rayons 2 à 6) :

| `η` | corrélation | `1/β` | rayon moyen |
|---|---|---|---|
| 1 | 1,606 (σ 0,056) | 1,767 | 13,1 |
| 2 | 1,455 (σ 0,068) | 1,503 | 17,1 |
| 3 | 1,337 (σ 0,062) | 1,314 | 23,0 |

Un seul amas de 1000 sites par `η` (graine 1) : `η = 2` : `1/β = 1,40` et rayon 74 ; `η = 3` : `1/β = 1,21` et rayon 108 ; un seul amas de 1000 sites à `η = 1` : `1/β = 1,63` (une graine :
l'écart-type d'une graine est de l'ordre de 0,13 : ces trois nombres sont de l'ordre des valeurs de Hastings, ils ne les confirment pas).

### Les valeurs publiées, dites telles quelles

- **Hastings (Phys. Rev. Lett. 87, 175502, 2001), tableau II** (lu, par ar5iv) : `η = 2` : `D = 1,433` ; `η = 3` : `D = 1,263` (ajusté sur le jeu entier ; sur la dernière moitié, le dernier quart et le dernier huitième : `1,4256`, `1,435`,
  `1,4522` et `1,264`, `1,262`, `1,243`). Méthode : **applications conformes itérées, pas un réseau**, sans barres d'erreur dans le tableau. **Le prototype ne les atteint pas et ne les teste pas** : à 100 sites la corrélation
  sur les rayons 2 à 6 donne `1,455` et `1,337` (et `1/β` `1,50` et `1,31`), à 1000 sites une graine donne `1/β = 1,40` et `1,21` ; ces estimateurs, ces tailles et ce réseau ne sont pas ceux de la publication. L'accord avec la
  courbe publiée est l'objet de D2.
- **La DLA à 1,71** (Mathiesen, Jensen, Bakke, arXiv:0712.1739, section IV, lu ; Davidovitch et coll. 2000 : 1,713 ± 0,003, un résultat de calcul sur de petits amas) : repère non testé ; le banc donne `1,60` (corrélation,
  300 sites) à `1,65` (4000 sites, étape Z1).
- **Eden** : « de 2 (`η = 0`, le modèle d'Eden) à environ 1,7 (`η = 1`, DLA) à 1 » (Hastings 2001, introduction, lu). La compacité de l'amas d'Eden et la rugosité de sa frontière : **à vérifier dans l'article d'Eden (1961, non lu)**.

### Références

- L. Niemeyer, L. Pietronero, H. J. Wiesmann, *Fractal dimension of dielectric breakdown*, Phys. Rev. Lett. 52, 1033 (1984), https://doi.org/10.1103/PhysRevLett.52.1033 (résumé lu ; texte intégral non lu).
- M. B. Hastings, *Fractal to nonfractal phase transition in the dielectric breakdown model*, Phys. Rev. Lett. 87, 175502 (2001), arXiv:cond-mat/0103312 (lu : introduction et tableau II).
- J. Mathiesen, M. H. Jensen, J. Ø. Bakke, *Dimensions, maximal growth sites and optimization in the dielectric breakdown model*, arXiv:0712.1739 (section IV et figure 4 lues ; la revue et l'année ne sont pas lues).
- M. Eden, *A two-dimensional growth process*, Proc. Fourth Berkeley Symp. Math. Stat. Prob. 4, 223 (1961) (non lu).

### Ce que cette étape n'établit pas

- **Que le claquage `η = 1` redonne la DLA** : à 300, 600 et 1000 sites il est plus compact de `0,04` à `0,08` en corrélation ; la cause (l'ensemble absorbant `C` contre `C ∪ P`) est mesurée
  par une variante hors du module, que les tests ne contiennent pas ; que l'écart tende vers 0 aux grandes tailles n'est pas établi (il ne baisse pas jusqu'à 1000 sites).
- **Aucune dimension publiée** : ni `D(η = 2) = 1,433`, ni `D(η = 3) = 1,263`, ni la DLA à 1,71 ne sont atteintes ou testées ; à 100 sites la dimension mesurée est bien en dessous de sa valeur limite. C'est l'étape D2.
- **Que la méthode de 1984 soit celle-ci** (grille, bord, calcul du potentiel : non lus), ni que le résultat ne dépende pas de la frontière pour `η >= 2` (la sensibilité à `d` n'est mesurée qu'à `η = 1`).
- **La valeur du champ au-delà de la tolérance de la doc** : le champ est à `2 SEUIL (d + 1)²` de la solution exacte (mesuré : cinquante à cent fois moins) ; un autre schéma de relaxation donnerait des champs différents de l'ordre du seuil, donc, parfois,
  un autre amas : c'est pourquoi la doc fixe le schéma bit pour bit.
- **Un `W = 0`** (tous les poids nuls : le seul `None` qu'aucune graine n'atteint) et un arrêt faute de candidates : fixés par la doc, non atteints par un test.
- **Le coût dans la page** (D3) : jamais mesuré dans le navigateur ; à 100 sites et `d = 40` le temps natif est de 0,25 s par amas, et `η = 3` à 1000 sites coûte 210 s natifs.
- **Les amas au-delà de 3000 sites**, `η` non entier, la 3D, la transition `η = 4` (hors de D1).
- **Que `etape-d1` laisse la page et le module web inchangés** n'est pas testé ici (ni Node ni la cible `wasm32` sur ce PC) : `claquage` n'est lu que par `lancer` ; ajouter `etape-d1` à `default` change pourtant les octets du module compilé (règle 12 d'`AGENTS.md`).

## Étape D2 : la courbe D(η) du claquage, à côté des points publiés

La dimension fractale `D` des amas du claquage de l'étape D1 (`src/claquage.rs`), mesurée par la corrélation densité-densité de l'étape Z1 (`src/correlation.rs`) sur une **fenêtre faite pour les petits amas**, moyennée
sur des graines, avec son erreur-type, pour `η = 0, 1, 2, 3` (`η = 0` : l'amas plein, en repère) à une taille d'amas fixée ; puis mise **à côté** des points publiés (Hastings 2001, le rappel de la DLA), sans qu'aucun test
les leur compare jamais. Le module est `src/courbe.rs` (fonctionnalité `etape-d2`) : la fenêtre, la dimension d'un amas, la moyenne et l'erreur-type (leur formule et leur ordre d'accumulation), le demi-côté, les repères,
le CSV et l'image y sont écrits à la lettre ; l'exemple `examples/courbe_d2.rs` écrit `apercus/etape-d2-courbe.png` et `apercus/etape-d2-courbe.csv`. Les valeurs attendues des tests, chacune avec sa source, sont dans
`references/etape-d2-valeurs.md`. **La règle des nombres d'`AGENTS.md` ne change pas** : `+ - * /`, `sqrt`, `round`, et `math::logarithme` par `correlation` ; les comptages en entiers ; aucun fil d'exécution dans le module
(les tests en emploient pour aller plus vite, sans changer un bit).

**La limite acceptée (André, 09/11).** À nos tailles (100 à 300 sites ; le coût du champ de Laplace interdit mieux, voir D1), la dimension mesurée est **loin de sa valeur limite** : D2 ne dit que **l'ordre et la baisse** de
`D(η)`, jamais un accord avec les valeurs de Hastings. Les points publiés sont des repères affichés avec l'écart mesuré.

### La mesure

- **La fenêtre des petits amas** (`fenetre_petit_amas`) : les rayons entiers de **2 à `max(4, e / 6)`**, `e` l'étendue de l'amas (division entière), vide si ce dernier rayon dépasse `e / 2` ou 4096 (`RAYON_MAX`). Elle ne dépend
  que de l'étendue. La fenêtre de Z1 (4 à `e / 8`, au moins 72 d'étendue) ne mesure rien ici : un amas de 100 sites a une étendue de 11 (`η = 0`) à 49 (`η = 3`), un amas de 300 sites de 22 à 114 : seuls des amas de `η = 3` à 300 sites atteignent 72.
- **La dimension d'un amas** (`dimension_d_un_amas`) : `2 + pente(ln r, ln C(r))` sur cette fenêtre, par `correlation::dimension_correlation` ; `None` si la fenêtre est vide ou si une `C(r)` est nulle.
- **Le point** (`point_de_la_courbe`) : pour chaque graine, dans l'ordre donné, un `Claquage` jusqu'à `taille` sites et sa dimension ; la moyenne (somme de gauche à droite, division par `n`), la variance **corrigée** (`n - 1`)
  et l'**erreur-type** `sqrt(variance / n)` (celle de la moyenne, pas l'écart-type d'une graine). Un amas qui touche la frontière avant `taille`, une dimension indéfinie ou moins de deux graines : panique, dite.
- **Le demi-côté** (`demi_cote_de_la_courbe`, pris par `courbe`) : `min(255, A + B · taille / 100)` en entiers, `(A, B)` = `(30, 10)`, `(32, 8)`, `(22, 18)`, `(12, 36)` pour `η = 0` à 3 : 40, 40, 40, 48 à 100 sites et 60, 56, 76, 120 à 300.
  `η > 3` est refusé.
- **Les repères** : `HASTINGS_2001_TABLE_II` (`η = 2 → 1,433`, `η = 3 → 1,263`) et `DLA_RAPPEL` (`1,71`, pour `η = 1` : **pas une mesure de Hastings**, qui écrit « roughly 1.7 »), `ecart(point, publie) = moyenne - publie`.

### La fenêtre et sa sensibilité (mesurée)

**Choisie sur des formes à solution connue, pas sur le claquage.** Écart `D mesuré - D exact` pour la même formule de fenêtre sur 14 formes (trait de 50, 100 et 300 sites ; carrés de 10, 12, 17 et 25 de côté ; disques de rayon 6, 10 et 15 ;
Vicsek de niveaux 3 et 4, `ln 5 / ln 3 = 1,465` ; tapis de niveaux 2 et 3, `ln 8 / ln 3 = 1,893`) ; outil jetable `d2_mesures formes` :

| fenêtre | trait 100 | trait 300 | carré 12 | carré 25 | disque 10 | Vicsek 4 | tapis 3 | erreur absolue moyenne (14 formes) |
|---|---|---|---|---|---|---|---|---|
| 2 à 4 (fixe) | -0,020 | -0,011 | -0,225 | -0,101 | -0,124 | +0,039 | -0,093 | **0,123** |
| **2 à `max(4, e/6)` (la règle)** | **-0,049** | **-0,037** | **-0,225** | **-0,101** | **-0,124** | **+0,020** | **-0,093** | **0,128** |
| 2 à `max(4, e/8)` | -0,041 | -0,032 | -0,225 | -0,101 | -0,124 | -0,003 | -0,093 | 0,126 |
| 2 à `max(4, e/4)` | -0,061 | -0,049 | -0,225 | -0,134 | -0,153 | +0,002 | -0,133 | 0,138 |
| 2 à `max(4, e/3)` | -0,076 | -0,061 | -0,225 | -0,159 | -0,174 | -0,030 | -0,142 | 0,154 |
| 2 à `max(5, e/6)` | -0,049 | -0,037 | -0,273 | -0,121 | -0,153 | +0,020 | -0,127 | 0,155 |
| 2 à 6 (fixe) | -0,056 | -0,044 | -0,307 | -0,134 | -0,174 | +0,033 | -0,133 | 0,172 |
| 2 à 8 (fixe) | -0,033 | -0,018 | -0,376 | -0,159 | -0,216 | +0,003 | -0,142 | 0,197 |
| 3 à `max(6, e/6)` | -0,049 | -0,038 | -0,375 | -0,162 | -0,217 | +0,026 | -0,181 | 0,209 |

Lecture : la dimension d'un **petit objet compact** (carré de 12, disque de rayon 10) est sous-estimée de 0,10 à 0,30 **quelle que soit la fenêtre** (l'effet de bord : un voisinage qui sort de l'objet est vide), d'autant plus que
la fenêtre monte ; un trait est mesuré à 0,95 au lieu de 1 ; une fractale de Vicsek de 625 sites à 1,485 au lieu de 1,465. La règle est dans le palier des fenêtres qui commencent à 2 et dont le dernier rayon reste petit
(erreur moyenne de 0,123 à 0,138) ; elle n'est pas la meilleure (2 à 4 fixe fait 0,005 de mieux) mais elle **monte avec l'étendue** (un trait de 300 sites est mesuré jusqu'au rayon 49) et ressemble à la fenêtre de Z1 (`e / 8`)
un peu élargie parce que les amas sont petits. `k = 6` ou `8` ne se distinguent pas sur les formes (0,128 et 0,126) ; **le tableau du claquage ci-dessous avait déjà été vu quand `k = 6` a été retenu** : la fenêtre est jugée sur les formes, mais son choix final entre 6 et 8 ne s'est pas fait sans avoir vu ce que le claquage donne ; le tableau dit ce que chaque fenêtre aurait donné.

**Sensibilité de `D` du claquage à la fenêtre** (moyenne et, entre parenthèses, l'écart-type d'UNE graine ; 100 sites : 48 graines, demi-côtés 40, 40, 40, 48 ; 300 sites : 24 graines, demi-côtés 60, 56, 76, 120) :

| fenêtre | 100 sites : `η = 0` | `η = 1` | `η = 2` | `η = 3` | 300 sites : `η = 0` | `η = 1` | `η = 2` | `η = 3` |
|---|---|---|---|---|---|---|---|---|
| 2 à 4 (fixe) | 1,758 | 1,657 | 1,496 | 1,378 | 1,880 | 1,703 | 1,508 | 1,394 |
| 2 à 5 (fixe) | 1,702 | 1,622 | 1,468 | 1,342 | 1,855 | 1,687 | 1,481 | 1,360 |
| 2 à 6 (fixe) | 1,658 | 1,601 | 1,460 | 1,335 | 1,836 | 1,682 | 1,474 | 1,354 |
| 2 à 8 (fixe) | 1,566 | 1,559 | 1,444 | 1,326 | 1,796 | 1,674 | 1,466 | 1,351 |
| 2 à `max(4, e/4)` | 1,758 | 1,636 | 1,458 | 1,318 | 1,841 | 1,668 | 1,434 | 1,288 |
| 2 à `max(4, e/8)` | 1,758 | 1,657 | 1,496 | 1,372 | 1,880 | 1,699 | 1,471 | 1,333 |
| 2 à `max(4, e/12)` | 1,758 | 1,657 | 1,496 | 1,378 | 1,880 | 1,703 | 1,492 | 1,352 |
| **2 à `max(4, e/6)` (la règle)** | **1,758** (0,020) | **1,657** (0,060) | **1,490** (0,076) | **1,342** (0,066) | **1,880** (0,011) | **1,684** (0,038) | **1,456** (0,046) | **1,315** (0,049) |
| 3 à `max(6, e/6)` | 1,573 | 1,561 | 1,438 | 1,309 | 1,798 | 1,671 | 1,442 | 1,299 |

**Ce que la table dit.** (1) **L'ordre `D(0) > D(1) > D(2) > D(3)` tient pour toutes les fenêtres qui mesurent les quatre `η`** : 29 sur 34 à 100 sites (les cinq autres sont vides pour tous les amas d'un `η`, d'où les `NaN` de l'outil) et 31 sur 34 à 300 sites. Mais l'écart `D(0) - D(1)` n'est de 0,10 (100 sites) qu'avec une fenêtre qui reste petite : il tombe à **0,007** pour 2 à 8
et à 0,012 pour 3 à `max(6, e/6)`, parce que le dernier rayon atteint alors la moitié de l'étendue d'un amas d'Eden de 100 sites (14,8) : l'effet de bord d'un amas plein compact se confond avec la ramification de la DLA. (2) **Le choix de la
fenêtre déplace `D` de ±0,05** : à 300 sites, `D(2)` va de 1,41 à 1,51 et `D(3)` de 1,27 à 1,39 selon la fenêtre ; **c'est plus que l'écart mesuré à Hastings** (voir plus bas) : on peut faire « tomber » le banc sur 1,433 ou sur 1,263 (2 à `e / 4`
donne `D(2) = 1,434` à 300 sites) en choisissant la fenêtre. C'est la leçon du zinc, et la raison pour laquelle aucun test ne compare ces valeurs.

**Recoupement du juge, sur 100 graines neuves (7001 à 7050 et 9001 à 9050), 14 fenêtres, un second code écrit d'après la seule doc** (mêmes bits que le prototype).
À 100 sites, l'ordre strict `D(0) > D(1) > D(2) > D(3)` tient pour les 14 fenêtres, mais `D(0) - D(1)` vaut 0,099 (z = 17,5) pour la règle, 0,077 pour 2 à 5, 0,054 pour 2 à 6, **0,006 (z = 1,1) pour
2 à 8** et **0,011 (z = 1,6) pour 3 à `max(6, e/6)`** ; à **80 sites**, ces deux fenêtres **inversent** `D(0)` et `D(1)` (`-0,014` et `-0,009`), alors que toutes celles qui commencent à 2 et
dont le dernier rayon reste au plus `e / 4` gardent l'ordre avec z ≥ 14. L'ordre établi par D2 est donc celui des fenêtres **courtes qui commencent à 2** (le dernier rayon loin de la moitié de
l'étendue d'un amas d'Eden, 13 à 15 ici) : c'est une propriété du modèle ET de cette famille de fenêtres, pas de toute fenêtre.
**Le choix entre `e / 6` et `e / 8` n'est pas neutre pour l'écart** : à 100 sites il ne change que les amas d'au moins 30 d'étendue, donc `D(2)` de 0,005 et surtout `D(3)` : `1,359` avec `e / 6`
contre `1,390` avec `e / 8` (juge, 100 graines neuves) ; l'écart à Hastings pour `η = 3` serait `+0,127` au lieu de `+0,096`. Les formes ne départagent pas (0,128 et 0,126, `e / 8` un peu meilleur) et `k = 6` a été retenu après avoir
vu le tableau du claquage : **ce choix rapproche le banc du publié pour `η = 3` sans que les formes le justifient**. Aucun test ne compare `D` au publié, mais les bandes et le CSV figé de
`etape_d2_ordre.rs` figent ce choix (une fenêtre en `e / 8` en sort : le CSV figé la voit). Les 14 fenêtres et leurs valeurs : `essai-d2-juge-outils`
des notes de la session.

### Le demi-côté (mesuré)

Rayon moyen des amas (maximum), graines 1 à 48 à 100 sites et 1 à 24 à 300 sites, avec un demi-côté assez grand pour ne jamais toucher la frontière :

| sites | `η = 0` | `η = 1` | `η = 2` | `η = 3` |
|---|---|---|---|---|
| 100 | 9,6 (13) | 13,0 (17) | 16,9 (27) | 21,7 (33) |
| 300 | 15,5 (18) | 22,5 (25) | 36,0 (51) | 51,3 (69) |

(D1 : sur 120 graines à 100 sites, le maximum de `η = 3` est 35.) Pour `η >= 1` la règle donne un demi-côté de 2,1 à 3,1 fois le rayon moyen (`η = 0` : 3,9 à 4,2, sans conséquence, il n'y a pas de champ) ; sur les 170 graines à 100 sites **aucun amas n'a touché la frontière** (ni 24 graines à 300 sites).
**`D` ne dépend du demi-côté qu'à la marge** (100 sites, 48 graines, fenêtre de la règle ; erreur-type de la moyenne `0,009` à `0,012`) :

| `η` | demi-côté → `D` moyen |
|---|---|
| 1 | 25 → 1,670 ; 30 → 1,664 ; 40 → 1,657 ; 60 → 1,658 |
| 2 | 30 → 1,500 (1 amas sur 48 touche la frontière) ; 35 → 1,483 ; 40 → 1,490 ; 50 → 1,496 ; 70 → 1,483 |
| 3 | 35 → 1,330 (1 sur 48) ; 40 → 1,333 ; 45 → 1,341 ; **48 → 1,342** ; 60 → 1,351 ; 80 → 1,352 |

Pour `η = 1` et `2` rien au-delà du bruit. Pour `η = 3`, `D` monte de 0,02 entre 40 et 60 puis se stabilise : **le demi-côté de la règle (48) laisse `D(3)` environ 0,010 sous sa valeur à demi-côté 80** (une erreur-type). Le coût de 60 serait de 2
fois celui de 48 ; la règle ne le prend pas. `η = 0` : aucun champ n'est calculé, le demi-côté ne sert qu'à arrêter l'amas (coût nul, un demi-côté de 40 convient à 100 sites).

### Ce qui est mesuré

Dimension moyenne `D` de la courbe (fenêtre de la règle, demi-côtés de la règle), erreur-type de la moyenne entre parenthèses :

| sites (graines) | `η = 0` | `η = 1` | `η = 2` | `η = 3` |
|---|---|---|---|---|
| 100 (170 graines : 1 à 120 et 1001 à 1050) | 1,759 (0,002) | 1,662 (0,004) | 1,495 (0,005) | 1,349 (0,005) |
| 100 (graines 1 à 24, celles des tests) | 1,758 (0,0036) | 1,657 (0,0117) | 1,498 (0,0155) | 1,358 (0,0124) |
| 100 (graines 1 à 50, l'aperçu `etape-d2-courbe.png`) | 1,758 (0,0028) | 1,655 (0,0084) | 1,492 (0,0106) | 1,346 (0,0095) |
| 300 (graines 1 à 24) | 1,880 (0,0022) | 1,684 (0,0077) | 1,456 (0,0095) | 1,315 (0,0100) |

L'**ordre** : à 100 sites, `D(0) - D(1)`, `D(1) - D(2)` et `D(2) - D(3)` valent sur les 170 graines 0,097, 0,167 et 0,146, de 20 à 24 fois l'erreur-type de leur différence ; dans chacun des sept blocs de 24 ou 25 graines, de 6,1 à 11,7 fois (le juge, sur huit blocs de 24 graines neuves : de 4,2 à 10,3 fois, le minimum pour `D(2) - D(3)`) ; à 300 sites (24 graines)
0,196, 0,228 et 0,140 (de 10 à 24 fois). **Un amas plein de 100 sites mesure 1,76 et non 2**, un de 300 sites 1,88 : l'effet de bord d'un disque (rayon moyen 9,6 et 15,5). C'est le repère `η = 0`, qui n'a pas de point publié ici.

### L'écart aux points publiés, tel qu'il est (et pourquoi ce n'est pas un accord)

`écart = D du banc - repère` (`ecart`) :

| `η` | repère | 100 sites | 300 sites |
|---|---|---|---|
| 1 | 1,71 (le rappel de la DLA) | -0,048 (± 0,004) | -0,026 (± 0,008) |
| 2 | 1,433 (Hastings) | +0,062 (± 0,005) | +0,023 (± 0,010) |
| 3 | 1,263 (Hastings) | +0,086 (± 0,005) | +0,052 (± 0,010) |

(Le juge, sur 100 graines neuves à 100 sites, mesure `D` = 1,760 ; 1,662 ; 1,506 ; 1,359 (erreurs-types 0,002 ; 0,005 ; 0,007 ; 0,007) et les écarts **-0,048**, **+0,073** et **+0,096** :
le même signe, et pour `η = 2` et `3` un écart plus grand de 0,01 que celui des 170 graines de l'écrivain, à 1,1 et 1,2 erreur-type combinée près. L'écart est une mesure de NOS graines, pas une constante.)

**Le signe de l'écart n'est pas unique** : le banc est **au-dessus** de Hastings pour `η = 2` et `3` (de +0,06 et +0,09 à 100 sites, de +0,02 et +0,05 à 300 : l'écart baisse avec la taille ; les ± sont l'erreur-type de la moyenne du banc, Hastings n'en donne pas), et **au-dessous** du rappel de la DLA pour `η = 1`
(la DLA elle-même, mesurée par la corrélation, est à 1,60 à 300 sites et 1,65 à 4000, loin de 1,71 : Z1). Il ne faut donc pas écrire « le banc est au-dessus du publié ». **Ce n'est pas un accord, ni un désaccord** : (1) les amas sont petits
(100 à 300 sites contre 10 000 à 15 000 particules chez Hastings) et la dimension en dépend ; (2) la méthode est différente (une corrélation sur un réseau de côté entier contre l'inverse de la pente de `ln F_1` en fonction de `ln n`, sur la moyenne de 8 à 14 amas par applications
conformes) ; (3) **la fenêtre déplace `D` de ±0,05** (table ci-dessus), plus que l'écart ; (4) Hastings ne donne **aucune barre d'erreur** (seulement la fluctuation rms de `F_1`, `0,039` et `0,056`) ; (5) le claquage `η = 1` n'est pas la DLA à ces
tailles (D1 : `+0,07` de corrélation). Aucun test ne compare `D` à un repère.

### Le coût

Temps natif, un fil, un processus, profil `dev` à `opt-level = 3` (Ryzen 5 5500U, 12 fils ; temps de CPU, la machine étant partagée), **par amas**, avec les demi-côtés de la règle (moyenne de 8 amas à 100 sites, de 1 ou 2 à 300 sites) :

| sites | `η = 0` | `η = 1` | `η = 2` | `η = 3` |
|---|---|---|---|---|
| 100 | 0,003 s | 0,36 s | 0,38 s | 0,63 s |
| 300 | 0,1 s pour 24 amas (mur, 12 fils) | 2,3 s | 5,7 s | 21 s |

Une courbe de 24 graines coûte donc **33 s de CPU à 100 sites** (24 × (0,36 + 0,38 + 0,63)) et **de l'ordre de 12 minutes à 300 sites** (24 × 29 s) ; l'exemple (`η = 0` à 3, 50 graines, 100 sites) a pris 67 s de CPU, un fil. C'est le coût de D1 (le champ de Laplace à chaque
pas : `d³` par site) : `η = 3` coûte 33 fois plus à 300 sites qu'à 100. **La courbe à 300 sites n'est donc ni un test ni un calcul de page** (D3 bornera la taille) ; elle a été mesurée une fois, pour la table ci-dessus.
**Les tests** (`cargo test --features etape-d2`, ce PC, profil `dev`) : `etape_d2_exact` 2,3 s (4,3 s de CPU), `etape_d2_ordre` **16,8 s** (36,8 s de CPU : 24 graines × `η = 1` à 3 à 100 sites, un fil par `η`, le plus long est `η = 3` : 24 × 0,63 s), `etape_d2_exemple` 2,0 s (3,0 s de CPU),
`etape_d2_fautes` 0,1 s : **21 s au mur, 44 s de CPU**. Le plan disait « quelques secondes par fichier » : c'est faux pour `etape_d2_ordre`, que le coût du champ (24 graines à 100 sites) fixe à une quinzaine de secondes. Sur une CI de deux cœurs : de l'ordre de 30 s (non mesuré).

### Références

- M. B. Hastings, *Fractal to Nonfractal Phase Transition in the Dielectric Breakdown Model*, Phys. Rev. Lett. 87, 175502 (2001), arXiv:cond-mat/0103312v2 : **lu en entier** (PDF de l'arXiv v2, texte extrait le 09/11) : tableau II (colonne « full set » :
  `η = 2 → 1,433`, `η = 3 → 1,263`, sans barre d'erreur), méthode (applications conformes itérées, régression de `ln F_1` contre `ln n` sur la moyenne de 8 à 14 réalisations de 10 000 à 15 000 particules), introduction (« roughly 1.7 (η = 1, DLA) »).
  La référence de la revue (PRL 87, 175502) est celle que la page de l'arXiv donne (« Journal reference ») ; la version imprimée n'a pas été ouverte.
- J. Mathiesen, M. H. Jensen, J. Ø. Bakke, *Dimensions, maximal growth sites and optimization in the dielectric breakdown model*, arXiv:0712.1739, section IV (lue par ar5iv) : « the DLA value D=1.71 for η=1 » ; rien pour `η = 2` ou `3`.
- B. Davidovitch, A. Levermann, I. Procaccia, arXiv:cond-mat/0008053 (`1,713 ± 0,003`, un calcul sur de petits amas : lu à Z1, non relu).
- Les dimensions de similarité de Vicsek (`ln 5 / ln 3`) et du tapis de Sierpinski (`ln 8 / ln 3`) : celles de l'étape 1.

### Ce que cette étape n'établit pas

- **Aucun accord avec Hastings, ni avec la DLA à 1,71** : l'écart est écrit (+0,06 et +0,09 à 100 sites pour `η = 2` et `3`, -0,05 pour `η = 1`), jamais testé ; la fenêtre le déplace de ±0,05.
- **La dimension limite** : à 100 ou 300 sites on est loin de la limite (la dimension monte avec la taille pour `η = 0` et `1`, baisse pour `η = 2` et `3`) ; rien n'est dit au-delà de 300 sites.
- **Que la fenêtre soit la bonne** : elle est dans un palier (0,12 à 0,14 d'erreur moyenne sur les formes), pas la meilleure, et elle sous-estime un petit objet compact de 0,10 à 0,30 ; sur le claquage seul, l'ordre tient pour toutes les fenêtres
  essayées à 100 sites mais `D(0) - D(1)` s'effondre si le dernier rayon atteint la moitié de l'étendue de l'amas d'Eden, et **s'inverse à 80 sites** pour 2 à 8 et 3 à `max(6, e/6)` (juge) :
  l'ordre établi est celui des fenêtres courtes qui commencent à 2, pas celui de toute fenêtre.
- **La sensibilité au demi-côté au-delà de `η = 3` et de 300 sites** (la règle y est extrapolée, plafonnée à 255) ; le demi-côté de `η = 3` à 100 sites laisse `D` 0,01 sous sa valeur à demi-côté 80.
- **Que la méthode de 1984 soit celle-ci** (D1) ; `η` non entier, `η >= 4` (la transition à `η = 4` est un débat ouvert : non testée), la 3D.
- **L'exemple lui-même** n'est pas lancé par un test (le jeu gelé ne le livre pas, et un `cargo run` imbriqué serait fragile) : ce que les tests voient, ce sont `csv_de_la_courbe` et `png_de_la_courbe`, qu'il appelle.
- **L'aspect de l'image** (axes, grille, lisibilité) : seuls la taille, les marqueurs et les barres sont fixés ; la page et le curseur `η` sont D3. Que `etape-d2` laisse la page et le module web inchangés n'est pas testé ici (ni Node ni `wasm32` sur ce PC) ;
  ajouter `etape-d2` à `default` change pourtant les octets du module compilé (règle 12 d'`AGENTS.md`).
- **Les temps sur une CI** : mesurés ici seulement (voir « Le coût »).

## Étape D3 : la décharge sur la page (le claquage, le curseur η, la courbe D(η) à la demande)

D1 a le claquage diélectrique (`src/claquage.rs`), D2 sa courbe `D(η)` (`src/courbe.rs`) ; D3 les met **sur la page**, comme Z1 y a mis la corrélation. Le modèle « Claquage diélectrique » de la liste, un **curseur `η`** (0 à 3), « Mesurer D » sur l'amas
du moment avec le repère publié de ce `η`, et un bloc « Courbe D(η) » qui se calcule **un amas à la fois**. Deux promesses : **ce qui peut échouer ne plante pas la page** (une panique dans le module `wasm32` abandonne le module entier : la page se
figerait) et **la page borne la taille des amas** (le claquage coûte cher : D1). Les fichiers : `src/courbe.rs` (les entrées qui rendent une erreur, fonctionnalité `etape-d3`), `src/vitrine.rs` (les modèles 4 à 7, la mesure du claquage, huit exportations
de plus : vingt-trois en tout), `docs/index.html`, `docs/app.js`, `docs/lecture.js`, `docs/givre.wasm` (reconstruit). Les valeurs attendues des tests, chacune avec sa source, sont dans `references/etape-d3-valeurs.md`. **La règle des nombres d'`AGENTS.md`
ne change pas** (`+ - * /`, `sqrt`, `round`, `math::logarithme` par `correlation` ; aucun fil d'exécution ni horloge dans `src/`).

### Les entrées qui rendent une erreur

Les fonctions de D2 **paniquent** sur un cas absurde (c'est leur contrat, éprouvé par les tests gelés de D2, et il ne change pas). D3 **ajoute** des entrées jumelles qui rendent un `Result` : `essayer_demi_cote_de_la_courbe`,
`essayer_dimension_d_une_graine` (la dimension d'**un** amas : le pas du calcul de la page), `essayer_point_de_la_courbe` (composé des briques de D2 ; **même point, à `to_bits` près**, que `point_de_la_courbe` quand rien n'échoue) et
`mesure_petit_amas` (la fenêtre des petits amas, les `C(r)` et la dimension, pour la page). `ErreurCourbe` a six variantes (`GrainesInsuffisantes`, `EtaTropGrand`, `DemiCoteHorsBorne`, `TailleHorsBorne`, `FrontiereTouchee { graine }`, `FenetreVide { graine }`) et un
texte fixé (`Display`). **L'ordre des vérifications** : les graines, puis `eta` (au plus 8, 3 pour le demi-côté de la règle), `demi_cote` (au plus 255), `taille` (au plus 100 000 : `PARTICULES_MAX`), puis la croissance des graines dans l'ordre. Une `taille` de 0 ou 1, ou
trop petite pour une fenêtre (étendue de moins de 8), est une fenêtre vide, pas une erreur de paramètre. **Aucune borne de temps** : une taille permise peut coûter des heures à `η >= 1` (D1) ; la vitrine borne elle-même. Le débordement de `B × taille` que la
relecture de la PR 29 avait signalé dans `demi_cote_de_la_courbe` est une erreur (`TailleHorsBorne`) dans `essayer_demi_cote_de_la_courbe` ; la fonction de D2, elle, n'a pas bougé d'un octet (hors de portée de la page).

### Les modèles 4 à 7 et leurs bornes

Le modèle `4 + η` est le claquage d'exposant `η` à une **taille bornée** (germe compris) et au demi-côté de la règle de D2 :

| modèle | `η` | sites | demi-côté | durée | coût natif d'une croissance entière (`release`) |
|---|---|---|---|---|---|
| 4 | 0 | 400 | 70 | 399 | 0,02 s |
| 5 | 1 | 250 | 52 | 249 | 1,5 s en moyenne, 1,7 s au pire (24 graines) ; 3,3 s au pire sur 120 graines (machine chargée) |
| 6 | 2 | 150 | 49 | 149 | 0,7 s, 0,85 s au pire (24 graines) ; 2,1 s au pire sur 120 graines (machine chargée) |
| 7 | 3 | 100 | 48 | 99 | 0,5 s, 0,5 s au pire (24 graines) ; 1,9 s au pire sur 120 graines (machine chargée) |

**Les tailles viennent du coût** (D1 : le champ de Laplace est relaxé après chaque site, `d³` par site) : le brief suggérait « une dizaine de secondes pour `η = 3` » (le temps de la croissance entière) ; la mesure dit que `η = 3` à 150 sites coûte 3 à 5 s,
à 200 sites 7 s, à 300 sites 32 s (une graine, machine chargée) : **100 sites pour `η = 3`** garde la croissance entière autour de la demi-seconde en natif au calme (1 à 2 s quand la machine est chargée) et laisse de la marge au module WebAssembly, dont la vitesse n'est pas mesurée ici (voir « Ce que cette étape n'établit pas »).
La même idée pour les autres : 150 sites à `η = 2`, 250 à `η = 1` (de 1 à 3 s), 400 à `η = 0` (gratuit). **Le pire d'une unité** (un site ajouté, un appel de `givre_avancer(1)`) : 0,001 s à `η = 0` ; 0,026 s, 0,018 s, 0,013 s à `η = 1, 2, 3` (24 graines, machine au calme),
jusqu'à 0,09 s à 0,13 s sur 120 graines (machine chargée). C'est pourquoi la page joue ces modèles **unité par unité**, en s'arrêtant quand une trentaine de millisecondes sont écoulées, au lieu d'un appel de `vitesse` unités.

**La marge au bord** (120 graines par modèle, le demi-côté de la table, le rayon de l'amas à la fin ; `frontières` est le nombre d'amas qui ont touché le bord avant leur taille) :

| modèle | rayon moyen | rayon maximal | marge (demi-côté − rayon maximal) | frontières |
|---|---|---|---|---|
| 4 (`η = 0`) | 17,2 | 22 | 48 | 0 |
| 5 (`η = 1`) | 21,1 | 30 | 22 | 0 |
| 6 (`η = 2`) | 22,7 | 37 | **12** | 0 |
| 7 (`η = 3`) | 22,2 | 34 | 14 | 0 |

Aucun amas n'a touché la frontière sur 480 amas (graines 1 à 120) : la règle de D2 (« 2,1 à 3,1 fois le rayon moyen ») tient. Si une graine le faisait, `givre_avancer` s'arrêterait sans panique (`Claquage::essayer_ajouter` rend `None`) et la page dirait
« Scénario terminé » ; ce n'est pas une promesse que 4 milliards de graines ne le font jamais (non testé : voir plus bas).

**Mesure du juge (10/11, natif `release`, machine chargée par d'autres calculs : les temps sont des majorants)**, sur des graines plus nombreuses et sur des graines neuves (7001 à 7050) ; aucune frontière touchée, aucune panique :

| modèle | graines | rayon moyen | rayon maximal | marge | temps moyen (pire) d'une croissance | pire unité |
|---|---|---|---|---|---|---|
| 4 (`η = 0`) | 1 à 2000 | 17,2 | 24 | 46 | 0,03 s (0,12 s) | 0,04 s |
| 5 (`η = 1`) | 1 à 300 | 21,2 | 30 | 22 | 1,8 s (5,2 s) | 0,23 s |
| 6 (`η = 2`) | 1 à 500 | 22,8 | 37 | 12 | 1,6 s (2,8 s) | 0,17 s |
| 7 (`η = 3`) | 1 à 500 | 22,7 | **45** | **3** | 1,2 s (3,4 s) | 0,24 s |
| 4 à 7 | 7001 à 7050 | 16,8 ; 21,3 ; 22,4 ; 22,8 | 20 ; 30 ; 33 ; 31 | 50 ; 22 ; 16 ; 17 | 0,13 (0,25) ; 3,5 (5,2) ; 1,7 (3,3) ; 1,3 (1,8) s | 0,18 ; 0,13 ; 0,08 ; 0,09 s |

**La marge du modèle 7 n'est que de 3 sites sur 500 graines** (un amas de `η = 3` est presque un trait : son rayon maximal vaut deux fois le rayon moyen) : une graine parmi les 4 milliards qui touche le bord à `η = 3` est plausible ; la page dirait alors « Scénario terminé » avant 100 sites, sans panique (c'est le contrat). Relever le demi-côté du modèle 7 (la règle de D2 donne 48) serait un changement de la table (donc des empreintes) : à décider par le pilote, pas fait ici.

**La chaîne entière contre un autre programme** : la dimension de chacun des quatre modèles, joué jusqu'au bout avec la graine 1 et mesuré par la vitrine, est celle de `d2_ref.py amas` (Python : le claquage de `d1_ref.py`, écrit d'après la doc de D1 seule, puis la fenêtre, la corrélation en fractions exactes et la dimension en `decimal` à 60 chiffres de D2) à `1e-12`
près (1,89281132677495956025 ; 1,74493588341019327296 ; 1,59607404588882589411 ; 1,38303932787124472016) : le test `la_dimension_des_quatre_modeles_est_celle_de_python` la fige.

**L'image et l'empreinte** : l'image est `amas_colore(sites, COTE_APERCU)` de D1/Z1, la même que la DLA (un carré qui suit l'amas, 512 × 512 au temps 0) ; l'empreinte est `Claquage::empreinte()` (elle contient le demi-côté et `η` : deux modèles de claquage n'ont jamais la
même). **L'empreinte d'une graine sur la page est celle du code natif** (testé sous Node contre le natif pour les quatre modèles).

### Ce que la page mesure, avec le repère de `η`

« Mesurer D » marche pour ces modèles (`givre_mesurer` : la fenêtre des petits amas de D2, rayons de 2 à `max(4, étendue / 6)`, donc **3 à 5 points** pour ces tailles) et écrit le même texte « mesuré par le banc : D = … à N sites », la courbe `C(r)` en log-log avec la droite
ajustée, puis **le repère publié de `η`** lu dans le module (`givre_courbe_repere` = `courbe::publie`) : le rappel de la DLA pour `η = 1`, Hastings 2001 pour `η = 2` et `3`, rien pour `η = 0` ; **l'écart du banc au repère, signé** ; et la phrase « ce n'est pas un accord ».
Les phrases du zinc (Z1) ne s'affichent que pour la DLA. **La page n'écrit aucune valeur publiée ni aucune valeur de `D`** : les repères viennent du module (un test lit les fichiers de la page). `D` mesuré par la page sur les modèles à leur taille, graine 1 (moyenne
sur 120 graines, écart-type d'UNE graine) :

| modèle | sites | `D` (graine 1) | `D` moyen (120 graines) | σ | repère | écart du `D` moyen |
|---|---|---|---|---|---|---|
| 4 (`η = 0`) | 400 | 1,8928 | 1,8919 | 0,0136 | — | — |
| 5 (`η = 1`) | 250 | 1,7449 | 1,6905 | 0,0398 | 1,71 (rappel de la DLA) | -0,019 |
| 6 (`η = 2`) | 150 | 1,5961 | 1,4802 | 0,0627 | 1,433 (Hastings) | +0,047 |
| 7 (`η = 3`) | 100 | 1,3830 | 1,3496 | 0,0709 | 1,263 (Hastings) | +0,087 |

**Ces nombres ne sont pas ceux de la courbe de D2** : les tailles diffèrent (400, 250, 150 et 100 sites contre 100 pour la courbe), et `D` en dépend (la dimension monte avec la taille à `η = 0` et `1`, baisse à `η = 2` et `3`, D2). Le texte de la page dit « à N sites ». Une mesure sur un seul
amas (ce que fait « Mesurer D ») a l'écart-type d'une graine (0,014 à 0,071) : l'écart au repère d'une page est du bruit de cet ordre. **Ce n'est pas un accord** : amas petits, corrélation sur un réseau carré contre l'inverse de la pente de `ln F_1` sur des applications conformes,
fenêtre de 3 à 5 rayons (D2 : elle déplace `D` de ±0,05), Hastings sans barre d'erreur.

### La courbe `D(η)` à la demande

Huit exportations (`givre_courbe_demarrer`, `_pas`, `_fait`, `_total`, `_code`, `_moyenne`, `_erreur_type`, `_repere`) : un **travail** de quatre points (`η = 0` à 3) de `graines` amas de `taille` sites (graines 1, 2, …, dans l'ordre ; demi-côté de la règle), avancé **un amas par `givre_courbe_pas`**,
les `η` dans l'ordre 0, 1, 2, 3. Le point d'un `η` est, bit pour bit, celui de `essayer_point_de_la_courbe` ; la moyenne et l'erreur-type d'un `η` sont `NaN` tant que ses amas ne sont pas tous faits. **Les bornes** : `taille` de 1 à **100**, `graines` de 2 à **8**. Les **codes d'erreur** (table dans
la doc de `src/vitrine.rs`) : 0 aucune erreur ; 1 taille hors borne ; 2 graines hors borne ; 3 un amas a touché la frontière ; 4 un amas n'a pas de dimension (fenêtre vide) ; 5 aucun travail ; 6 une autre erreur de la bibliothèque. Un nouveau démarrage efface l'ancien travail, même refusé ;
`givre_demarrer` (le modèle) n'y touche pas. **Les codes 3 et 6 ne sont pas atteignables avec les bornes** (3 : aucun amas de 100 sites n'a touché la frontière avec la règle de D2, 170 graines à D2 ; 6 : le module ne passe jamais un `η` ou un demi-côté hors borne) ; le code 4 l'est :
à 32 sites la graine 1 de `η = 0` et la graine 5 de `η = 1` n'ont pas de fenêtre (étendue de moins de 8), à 30 sites aussi la graine 7 de `η = 0` ; **dès 34 sites les graines 1 à 8 des quatre `η` ont toutes une dimension**.
**Tout l'espace de la courbe de la page a été joué par le juge** (10/11, natif, par `essayer_dimension_d_une_graine` avec le demi-côté de la règle, ce que `givre_courbe_pas` appelle) : `η` de 0 à 3, graines 1 à 8, taille de 1 à 100, soit 3200 amas : **aucune frontière touchée, aucune autre erreur, aucune panique** ; le code 3 est donc inatteignable depuis la page (pas seulement « non observé »), et le code 4 ne l'est que jusqu'à 32 sites (toutes les 32 combinaisons sans dimension de 1 à 8 sites, 31 à 9 et 10, …, 3 de 27 à 31, 2 à 32, aucune à partir de 33). Le pire amas de cet espace a coûté 2,25 s (`η = 3`, graine 3, taille 90, machine chargée).

**Ce que la page calcule** : 100 sites, 6 graines (24 amas) ; le texte d'avancement dit « η = 2, graine 3 sur 6 » ; un `setTimeout` de 20 ms entre deux pas laisse la page se redessiner. Résultat (graines 1 à 6, mesuré) :

| `η` | `D` moyen ± erreur-type | repère | écart |
|---|---|---|---|
| 0 | 1,7601 ± 0,0060 | — | — |
| 1 | 1,6558 ± 0,0278 | 1,71 | -0,054 |
| 2 | 1,5123 ± 0,0407 | 1,433 | +0,079 |
| 3 | 1,3621 ± 0,0348 | 1,263 | +0,099 |

Même signe que D2 pour chaque `η` (au-dessous du rappel de la DLA pour `η = 1`, au-dessus de Hastings pour `η = 2` et `3`) ; les erreurs-types sont celles de 6 graines (de 0,006 à 0,041, de 2 à 4 fois celles de D2 sur 50 graines). **L'ordre `D(0) > D(1) > D(2) > D(3)` se voit ; l'écart au publié n'est pas un accord.** La limite est dite sur la page en clair : amas de 100 sites,
peu de graines, corrélation sur un réseau contre applications conformes, fenêtre.

### Le coût (mesuré)

Temps natif, `release`, un fil (Ryzen 5 5500U, 12 fils, **machine partagée : les temps varient du simple au double d'une série à l'autre, et les séries sont toutes dites**). Le temps d'**un amas de 100 sites** (le pas de la courbe), moyenne et, entre parenthèses, le pire :

| série | `η = 0` | `η = 1` | `η = 2` | `η = 3` |
|---|---|---|---|---|
| A : la croissance du modèle 7, 24 graines, machine au calme | | | | 0,47 s (0,52 s) |
| B : la courbe de la page, 6 graines, machine chargée | 0,002 s (0,003 s) | 0,41 s (0,64 s) | 0,35 s (0,41 s) | 0,92 s (**1,30 s**) |
| C : 24 graines, machine plus chargée encore | 0,004 s (0,017 s) | 0,98 s (1,44 s) | 0,73 s (0,94 s) | 1,09 s (**1,46 s**) |

(La série C redonne, aux quatre décimales, la ligne « graines 1 à 24 » de D2 : `D` = 1,7579 ; 1,6574 ; 1,4980 ; 1,3582, erreurs-types 0,0036 ; 0,0117 ; 0,0155 ; 0,0124 : la chaîne de D3 calcule les mêmes amas que celle de D2.)
La courbe de la page (24 amas à 100 sites) coûte 10 s en natif dans la série B (de l'ordre de 6 s au calme, par extrapolation de A : non mesuré). **« Aucun appel au-delà d'une seconde » n'est donc tenu qu'au calme en natif** : le pire pas (`η = 3`) vaut 0,5 s au calme et 1,3 à 1,5 s quand la machine est
chargée. Série D (le juge, 10/11, par les exportations `givre_courbe_*`, machine **très** chargée par deux autres calculs) : la courbe de la page (100 sites, 6 graines) 22,9 s en tout, pire pas par `η` 0,006 ; 0,72 ; 2,05 ; **2,98 s** ; à 8 graines 26,8 s, pire pas 0,006 ; 1,52 ; 0,95 ; 1,90 s (les mêmes moyennes aux quatre décimales). Sous Node sur la VM (pilote, 10/11) : le pas de `η = 3` à 100 sites coûte 0,75 s, celui de `η = 1` et `η = 2` 0,43 s ; le temps d'un pas dépend donc d'abord de la machine du visiteur : **la page gèle le temps d'un pas**, de moins d'une seconde au calme à trois secondes sur une machine occupée. Le module WebAssembly est plus lent d'un facteur non mesuré ici : si le pas de `η = 3` dépasse la seconde sous Node, `COURBE_TAILLE_MAX` (100) se baisse (à 80 sites un amas coûte à peu près 0,6 fois autant, D2) ou le pas se fait par tranches de sites. **Les tests** (`cargo test --features etape-d3`,
ce PC, profil `dev`) : voir le rapport de l'écrivain.

### Références

- M. B. Hastings, *Fractal to Nonfractal Phase Transition in the Dielectric Breakdown Model*, Phys. Rev. Lett. 87, 175502 (2001), arXiv:cond-mat/0103312v2 : tableau II, colonne « full set » (`η = 2 → 1,433`, `η = 3 → 1,263`) ; **lue à D2** (voir « Références » de l'étape D2) ; D3 ne la relit pas, la page la **lit dans la bibliothèque**.
- J. Mathiesen, M. H. Jensen, J. Ø. Bakke, arXiv:0712.1739, section IV (« the DLA value D=1.71 for η=1 ») : lue à D2.
- Aucune référence nouvelle : D3 est de la plomberie (la page, les erreurs, la borne) autour de D1 et D2.

### Ce que cette étape n'établit pas

- **Aucun accord avec Hastings, ni avec la DLA à 1,71** : la page écrit l'écart, signé, et « ce n'est pas un accord » ; aucun test ne compare un `D` à un repère. La courbe de la page est à 100 sites et 6 graines : l'ordre se voit, rien de plus.
- **Que la page marche dans un navigateur** : la page n'est éprouvée que par sa **forme** (des tests lisent les fichiers comme du texte) et par **Node** (`lecture.js`, sans DOM, contre le natif) ; le DOM, le canvas, les `setTimeout`, le curseur, l'animation et ce que la page montre ne sont éprouvés ni par un test ni par un navigateur
  ici. Un coup d'œil humain dans un navigateur reste nécessaire (Firefox, Safari, téléphone : jamais).
- **Le temps du module WebAssembly** : ni Node ni `wasm32` sur le PC de l'écrivain. Les bornes (100 sites, 8 graines, les quatre tailles des modèles, 30 ms par image) viennent du temps natif et sont **à relever sur la mesure du module**.
- **Que le module ne panique jamais** : tout appel du module est écrit sans `unwrap` ni indice hors de portée et les entrées `essayer_*` ne paniquent pas, mais deux paniques de la bibliothèque restent hors d'atteinte du module (`wasm32` n'attrape pas les paniques) : la garde de convergence de `Claquage::relaxer`
  (« la relaxation ne converge pas », jamais atteinte, D1 : le schéma converge) et `Claquage::essayer_ajouter` (`expect` d'une candidate qui existe toujours). Aucun test ne peut les provoquer. Le juge les a cherchées en natif sur 3300 amas des modèles 4 à 7 (graines 1 à 2000, 300, 500, 500 et 7001 à 7050) et sur les 3200 amas de
  tout l'espace de la courbe de la page : aucune ; et les vingt-trois exportations appelées avec des paramètres extrêmes dans tous les ordres n'ont pas paniqué. Ce n'est pas une preuve pour 4 milliards de graines.
- **Que 4 milliards de graines n'atteignent jamais le bord** : 480 amas de l'écrivain (graines 1 à 120 × quatre modèles) et 3300 du juge ne l'ont pas touché, mais la marge du modèle 7 tombe à **3 sites** sur 500 graines (« Les modèles 4 à 7 et leurs bornes ») : un `givre_avancer` qui s'arrête avant la durée (« Scénario terminé » avant 100 sites) est
  plausible pour quelque graine, sans panique ; le code 3 de la courbe, lui, est inatteignable depuis la page (tout l'espace joué).
- **Que la page ne gèle jamais plus d'une seconde** : un pas de la courbe est un amas entier, synchrone ; il coûte 0,75 s sous Node sur la VM et jusqu'à 3 s en natif sur une machine occupée (« Le coût ») ; borner ce gel demanderait un pas par tranches de sites (un autre contrat du module) ou une taille de 80 (une courbe qui n'est plus celle de D2).
- **Le comportement de la page quand les commandes et le modèle divergent** : la page garde l'état du dernier démarrage réussi (`claquageEnCours`, `etaDuModele`) pour le repère de `η`, le texte d'état et le jeu unité par unité ; une graine invalide laisse l'ancien modèle tourner. Ce n'est éprouvé par aucun test (le DOM n'est pas éprouvé).
- **Les modèles 5 et 6 jusqu'au bout** dans les tests (2 à 5 s chacun en natif) : leur durée est lue à la table au départ, leur état par morceaux jusqu'à 45 unités ; `η = 0` et `η = 3` sont joués jusqu'au bout.
- **`η` non entier, `η >= 4`** (la transition à `η = 4` est un débat ouvert), la 3D, un amas de plus de quelques centaines de sites dans la page (D1), une courbe à 300 sites (12 minutes).
- **Que l'activation dans `default` soit sans effet sur l'état** : elle ne change aucune empreinte (testé par les tests de l'étape 5 et le nouveau test « un claquage ne laisse rien derrière lui ») mais change les octets du module (règle 12 : reconstruire **après** l'activation).
- **L'image** (axes, grille, couleurs) de la courbe de la page : libre ; seule sa forme est lue.

## Étape G1 : la neige de Gravner et Griffeath (le cœur)

Le cousin riche de Reiter, sur la même grille hexagonale : le modèle mésoscopique de J. Gravner et D. Griffeath, **sans bruit** (`σ = 0`, donc sans aucun hasard). Trois masses par case (la vapeur `d` qui diffuse, une couche
« quasi-liquide » `b` au bord de la glace, la glace `c`) et un rattachement `a` ; un pas fait quatre sous-pas dans l'ordre de l'article (diffusion, gel, rattachement, fonte) ; sept réglages (`ρ`, `β`, `α`, `θ`, `κ`, `μ`, `γ`). En virgule fixe (Q31.32) et en entiers :
la symétrie des douze images de l'hexagone est **exacte au bit près**, et la masse est conservée à l'arrondi de la division par 7 près. Le module est `src/neige.rs` (la doc y est la spécification, bit pour bit), la directive de scénario est `neige`, et le **rendu net**
(des hexagones lisses sur fond blanc, calculés à haute résolution) est un module à part, `src/rendu_hex.rs`. **Rien de ce qui existait ne change** (aucune empreinte, ni la page, ni le module web : `neige` n'est appelé que par `lancer`).

### Le modèle, tel qu'on l'a lu

Source (`references/etape-g1-valeurs.md`, V-G1-00 à 04) : la préimpression de l'article (« Revised version, September 2007 »), sections 5 et 6 et annexe 8, avec les figures 9 et 13 vues. L'état au départ est « une masse cristalline 1 à l'origine, une masse diffusive `ρ` partout ailleurs ».
Les quatre sous-pas : (1) la diffusion, moyenne sur sept cases (la case et ses six voisines : un voisin du cristal est remplacé par la vapeur de la case, ce qui « réfléchit » au bord du cristal) ; (2) le gel, une part `κ` de la vapeur d'une case de bord devient glace, le reste masse de bord ;
(3) le rattachement, par le nombre `n` de voisines rattachées : `n = 1` ou 2 et `b >= β`, ou `n = 3` et (`b >= 1` ou (la vapeur du voisinage `< θ` et `b >= α`)), ou `n >= 4` sans condition ; (4) la fonte, une part `μ` de `b` et `γ` de `c` redevient vapeur.

### Les choix à nous (dits, et ce qu'ils changent)

- **Le mur est réfléchissant et fermé** (l'article : un hexagone avec raccord périodique, ou un carré périodique). Une case de la couronne traite un voisin absent comme l'article traite un voisin du cristal. La symétrie reste exacte (le mur est stable par les douze symétries) et la masse est conservée **comme dans l'article** (un domaine fermé).
  Le prototype a mesuré ce que cela change : **le domaine s'épuise**. À `R = 100`, `ρ = 0,5` (les réglages de la figure 9), le cristal s'arrête vers le rayon 88 (la vapeur du domaine est consommée) ; il faut un rayon de domaine d'au moins 1,5 fois celui du cristal (la règle de l'article : 1,5 fois le diamètre final pour une dendrite, 2 fois pour une plaque lente).
  `Neige::rayon_cristal() == R` dit que le cristal a touché le mur. Un bord à vapeur fixée (comme Reiter) aurait une réserve infinie : ce n'est pas le modèle de l'article, et il n'est pas offert.
- **L'arrondi** : la moyenne sur sept cases est la somme exacte de sept entiers divisée par 7 **au plus proche** (`Fixe::div_entier(7)` ; jamais de demi-cas, 7 étant impair). Les produits par `κ`, `μ`, `γ` sont les produits `Fixe` (au plus proche), et chaque « reste » est repris exactement (`b = d1 - g`, la fonte retire ce qu'elle rend) : seule la division par 7 perd ou crée de la masse.
- **La fonte ne touche que les cases non rattachées** (« plus de dynamique aux cases rattachées » : l'article) : une case qui vient de se rattacher ne fond pas. **La vapeur lue pour `θ`** est celle d'après le gel (un `d°` est la valeur au début du sous-pas) : sur une case de bord, elle est nulle.
- **Les plages des réglages** (l'article n'en dit pas) : `ρ, α, κ, μ, γ` dans `[0, 1]`, `β` dans `[1, 8]`, `θ` dans `[0, 8]`, bornes incluses ; chacune a sa raison dans la doc (une proportion, `β > 1` de l'article, rien ne déborde). Les réglages de l'article y sont tous.
- **Les lectures de la source** : la préimpression écrit `n >= 3` en (3b) et `n >= 4` en (3c) (même résultat) ; sa prose de l'instabilité échange `θ` et `α` par rapport à l'équation (3b), que ce module suit (avec l'ordre des colonnes de l'annexe : les valeurs de l'annexe sont cohérentes avec (3b)). **La version publiée dans *Physica D* n'a pas été lue** : si elle diffère de la préimpression, la doc est à corriger.
- **Un état et des entrées qui ne paniquent pas** : `Neige::essayer_new` et `essayer_depuis_cases` rendent un `Result` ; `pas` ne panique jamais sur un état permis (la masse totale est `< 2^56` au départ, donc aucune somme de sept masses ne dépasse `i64`, pour les 10^10 premiers pas).

### La masse, et sa dérive (mesurée)

La doc fixe la borne : à chaque pas `|M' - M|` est au plus `3 C / 7` unités du dernier chiffre (`C` : les cases non rattachées), et les sous-pas 2 à 4 sont exacts. **Les tests ne fixent aucune tolérance empirique** : la borne est déduite de la formule de l'arrondi (V-G1-MASSE-01), et la conservation est
exacte quand les vapeurs sont des multiples de 7 (V-G1-MASSE-02). **Mesuré** (`mesure-derive.txt` : `fig9` à `ρ = 0,5` et `0,4`, `fig13m`, `jeuC` ; rayons 20 et 60 ; 500 et 2000 pas) : la dérive totale va de `-2340` à `+9828` unités (une unité vaut `2^-32 ≈ 2,3e-10`), soit de `-0,9e-3` à `+1,7e-3` unité par case et par pas ; la borne est de 165 à 2640 fois plus grande
(par exemple 8 millions d'unités pour `R = 60` et 2000 pas, contre 5580 mesurées). La dérive est **de signe variable à petite échelle et le plus souvent positive** : de l'ordre de `+1e-3` unité par case et par pas ; sur un cristal de 20 000 pas à `R = 400` elle est de `+7,7e6` unités, soit `7e-9` de la masse totale. Négligeable.

### La précision de la virgule fixe (mesurée)

Q31.32 a un pas de `2,3e-10`. Les petits réglages (`γ = 5e-5`, `μ = 0,07`, `κ = 0,003` pour la figure 9 ; `γ = 1e-5` et `κ = 1e-4` pour la figure 13 au milieu) sont lus exactement par `lire_decimal` (`γ = 0,00005` donne `214748` brut : une erreur relative de `1,7e-6`). **Le prototype est comparé à une
référence en précision large** (`g1_ref.py precision` : les mêmes équations en `decimal`, 70 chiffres, avec les réglages exacts ou arrondis à Q31.32), `R = 22`, 400 pas, trois jeux (`ρ = 0,5` et `0,4` de la figure 9, la figure 13 au milieu) : **l'écart de chaque masse (`b`, `c`, `d`) à la précision large reste sous 13 unités du dernier chiffre (`3e-9`)** pendant les 400 pas
(l'écart dû à l'arrondi des réglages à Q31.32 est d'au plus 10 unités, celui de l'arithmétique d'au plus 13), et **les ensembles de cases rattachées sont identiques à chaque pas, pour les trois jeux** : les décisions de rattachement ne basculent pas. L'écart croît lentement avec le temps (de 1 à 5 unités vers 50 pas, de 5 à 13 unités à 400 pas). **Q31.32 suffit à ces échelles** ; ce qu'il en est à 10^5 pas
(l'écart ne se mesure pas aussi loin avec `decimal` : trop lent) n'est pas établi, et un cristal peut finir par prendre un autre chemin si une comparaison de seuil bascule (les dynamiques sont chaotiques) : si cela compte pour G2, passer à 128 bits est une décision du pilote ; **il n'est pas fait ici**.

**Mesure du juge, plus longue** (un autre outil, `juge_precision.py` : les mêmes équations en entiers à 128 bits après la virgule, réglages exacts) : 2000 pas, `R = 22` à 30, sept jeux (les deux de la figure 9, le milieu de la figure 13, les deux lectures de la droite de la figure 13, `JEU_D`, la ligne « 10 » de l'annexe) : **les ensembles de cases rattachées restent identiques à chaque pas pour les sept jeux**, et l'écart d'une masse atteint 24 à 505 unités du dernier chiffre à 2000 pas (au plus `1,2e-7` ; 10 à 22 unités à 400 pas) : il croît plus vite que le temps (les arrondis s'accumulent sur les cases de bord), et rien n'est mesuré au-delà.

### Le coût (mesuré)

Natif, profil `dev` à `opt-level = 3` (le même temps que `release`, à 10 % près), depuis l'état de départ (`ρ = 0,5`, figure 9). Environ **22 à 30 ns par case et par pas** (quatre sous-pas de boucles simples sur des tableaux ; pas de parallélisme ; **remesuré par le juge sur le même PC : 19 à 40 ns, et jusqu'à 67 ns sur une mesure à `R = 200`** : 5,7 s pour 5000 pas à `R = 100`, 24 s à `R = 200` ; prendre 1 s par 1000 pas à `R = 100` et 5 à 8 s à `R = 200`) :

| rayon | cases | 500 pas | 5000 pas | ms par pas |
|---|---|---|---|---|
| 20 | 1 261 | 0,014 s | 0,12 à 0,14 s | 0,028 |
| 50 | 7 651 | 0,09 s | 0,82 s | 0,17 à 0,19 |
| 100 | 30 301 | 0,41 s | 3,5 à 3,9 s | 0,71 à 0,85 |
| 200 | 120 601 | 1,5 à 1,8 s | 15,2 à 15,9 s | 3,0 à 3,2 |

**Un rayon de 100 coûte donc 0,8 s par 1 000 pas** (3,2 s pour un rayon de 200). **Un cristal de la taille de l'article** (un diamètre de 400 à 600 cases, 10 000 à 100 000 pas) : mesuré une fois, `R = 400` (481 201 cases), `ρ = 0,5`, 20 000 pas : **239 s** (24,8 ns par case et par pas ; le cristal a alors le rayon 351 et 101 371 cases : il approche du mur, un domaine plus grand serait
nécessaire) ; 100 000 pas, **extrapolés et non mesurés**, coûteraient de l'ordre de 20 minutes. Mémoire : de l'ordre de 60 octets par case (`R = 400` : 30 Mo ; `R = 2047` : 750 Mo). **La création** de la neige est négligeable (50 ms à `R = 400`). Les tailles des tests (de 3 à 30 de rayon, de 25 à 4000 pas) tiennent les 41 épreuves de G1 en moins de 3 secondes.

### Le rendu net (`src/rendu_hex.rs`)

Le constat d'André : les aperçus étaient pixelisés parce que le dépôt dessinait **un pixel par case puis agrandissait** (`image-rendering: pixelated`, `rendu.rs`, `apercus/*.png`). Ce module dessine la case pour ce qu'elle est :

- **chaque case est un hexagone à sa vraie géométrie** : à plat en haut (côtés haut et bas horizontaux), d'écart 1 entre voisines, le bras `(1, 0)` de la grille vers le haut (les figures de l'article ont un bras vertical). `√3` n'est jamais calculé : l'inverse `1/√3` est `1239850262 / 2147483647` (écart relatif `2,6e-10`, invisible), ce qui rend tout le calcul entier ;
- **une couleur continue tirée de la masse cristalline `c`** (`Neige::valeurs_du_cristal` : `c` des cases rattachées, 0 ailleurs) sur **un dégradé de bleus clair puis foncé**, **fond blanc** (la case sans glace est exactement `(255, 255, 255)`), cinq arrêts en entiers. **Pourquoi `c`** : c'est le champ que l'article dessine (« les gris dans le cristal représentent `c` »), il est déjà dans l'état,
  et il montre l'épaisseur de la glace (les plaques minces remplies après coup, `c` près de 0,1, sont claires ; les branches, `c` de 1 à 1,45, sont plus foncées). **Ce que le modèle offre de mieux** : « l'instant où la case a gelé » montrerait l'ordre d'apparition (les « ribs » de l'article) mais n'est pas dans l'état ; le garder coûte un tableau d'entiers de plus (4 octets par case, hors de l'écriture canonique et de l'empreinte) :
  **une décision pour G3**, pas faite ici ;
- **haute résolution et lissage** : `sur × sur` échantillons par pixel (4 dans les exemples : 16 niveaux de couverture au bord d'une case), la case d'un échantillon par un arrondi cubique **en entiers** (`i64`), la couleur du pixel la moyenne entière : les octets sont les mêmes sous Linux et sous Windows, l'image d'un état symétrique est **exactement** symétrique (miroirs et rotation de 180°), aucun agrandissement au plus proche voisin.

**Le coût** (natif, mesuré, `mesure-rendu.txt`) : environ **15 à 18 ns par échantillon**, quel que soit le rayon : une image de `1200 × 1200` pixels à `sur = 4` coûte **0,35 s** (R = 100) à 0,41 s (R = 200) ; `1600 × 1600` : 0,64 à 0,75 s ; `2400 × 2400` : 1,4 s ; `sur = 8` coûte quatre fois plus (2,4 à 2,6 s à `1600`). L'écriture du PNG de `ecrire_png` (**non compressé**) ajoute 0,03 à 0,1 s et
fait `3 * cote²` octets : 4,3 Mo à 1200 px, 7,7 Mo à 1600, 17 Mo à 2400 : **les aperçus du dépôt pèsent donc des mégaoctets** (un PNG compressé serait une autre étape).
**Les aperçus** (`examples/apercus_etape_g1.rs`, hors ligne ; réglages de la figure 9, relus à la source) : `apercus/etape-g1-cristal.png` (`ρ = 0,46`, 8 000 pas, rayon 100, 1200 px : 12 s de simulation + 0,4 s de dessin) et `apercus/etape-g1-planche.png` (`ρ` de 0,40 à 0,50 par 0,01 : **onze cristaux**, rayon cible 100 dans un
domaine de 150, 300 px chacun, 1800 × 600 px : **de 240 à 320 s de simulation** (4 à 5 minutes, selon que la machine est occupée) + 0,3 s de dessin ; `ρ = 0,40` et `0,41` n'atteignent pas le rayon cible et s'arrêtent à 40 000 pas, aux rayons 88 et 97). **On voit** la suite de la figure 9 : la plaque à secteurs (`ρ = 0,40`), l'étoile à plaques, puis des dendrites à branches latérales de plus en plus fines. **Ce qui n'est pas là** : la finesse du repère
(onze cristaux de 400 à 600 cases), le contraste de teinte du repère (ici `c` ne varie que de 1,0 à 1,45 sur les branches), et la ressemblance n'est pas une preuve.

### Ce qui est prouvé et comment

41 tests, tous étiquetés `juste` ou `régression`, avec leur ligne `Ne couvre pas` : le naïf du test contre la bibliothèque (états sans symétrie, 40 graines ; neuf trajectoires ; toutes les branches du rattachement exercées), le premier pas, le mur, les règles une à une, le rattachement synchrone et `θ` strict **calculés à la main**, huit trajectoires du code Python indépendant, la symétrie des douze images à chaque pas
et l'équivariance, la masse (borne et exactitude), des régimes, la directive et le binaire, et le rendu (un hexagone calculé à la main, un naïf de géométrie exacte, le dégradé, la symétrie de l'image, une empreinte de référence). **Fautes volontaires** : **58 des 59 fautes volontaires** (une moyenne sur six cases, la division par 7 vers le bas, une diffusion en place, l'ordre des sous-pas, chaque seuil `>` pour `>=` et `<=` pour `<`, `β`, `α` et `θ` échangés, `κ` pour `1 - κ`, la fonte de `c` au lieu de `b`, `γ` oublié, le mur à 0, une voisine oubliée, un rattachement lu après mise à jour, une case de bord comptée comme cristal, un germe décalé, de la masse créée ou perdue, et quatorze fautes du rendu : une grille décalée, des hexagones tournés, un dégradé inversé, un fond noir, une couverture comptée deux fois…) **font échouer au moins un test** ; la 59e (`rendu_sans_plafond`) est un mutant **équivalent** : le plafond de `t` est déjà porté par `t >= 1024`. Le tableau est dans `essai-g1-outils/table-fautes.md`.

### Les valeurs publiées, dites telles quelles

**Aucune valeur de forme n'est un test** : les figures 9 et 13 de l'article n'ont aucun nombre (des images et des réglages). Le jeu de la figure 9 (`β = 1,3`, `α = 0,08`, `θ = 0,025`, `κ = 0,003`, `μ = 0,07`, `γ = 0,00005`, `ρ` de 0,40 à 0,50) est une entrée relue à la source, sans contradiction ; le jeu du milieu de la figure 13 aussi. **Les deux autres cristaux de la figure 13 ont un jeu que le texte et l'annexe donnent
différemment** (`α` et `θ` échangés et `γ` d'un facteur 10 à gauche ; `γ = .00006` ou `.0006` à droite) : ils ne sont pas employés comme ceux de l'article. À `R = 400`, 20 000 pas, `ρ = 0,5`, le prototype donne une dendrite à branches latérales (vue, pas testée) ; à petit rayon (`R = 30`, 500 pas) le cristal est un astérisque à six pointes (V-G1-REG-07, régression).

### Références

- J. Gravner et D. Griffeath, « Modeling snow crystal growth II: A mesoscopic lattice map with plausible dynamics », *Physica D* 237 (2008) 385-404, https://doi.org/10.1016/j.physd.2007.09.008 : **lue** dans sa préimpression (« Revised version, September 2007 », `mk.bcgsc.ca/snowflakes/paper/modeling-snow-crystal-growth-2.pdf`), section 5 (équations (1) à (5)), section 6, annexe 8 (réglages des figures), figures 9 et 13 vues ; **non lue** : la version publiée, les figures 10 à 12 et 14 à 17.
- J. Gravner et D. Griffeath, « Modeling snow-crystal growth: A three-dimensional mesoscopic approach », *Phys. Rev. E* 79, 011601 (2009), arXiv:0711.4020 : lue seulement pour la diffusion (mêmes poids `1/7`, « reflecting boundary conditions at the crystal's edge ») et la définition du bord du cristal ; ses règles d'attachement sont celles de la 3D.
- C. A. Reiter, *Chaos, Solitons & Fractals* 23 (2005) 1111-1119 : le modèle de l'étape 3, dont ce module reprend la grille, la virgule fixe et la preuve de symétrie.

### Ce que cette étape n'établit pas

- **Que la neige ressemble à celle de l'article, ou à une vraie neige** : aucune forme publiée n'est testée, et l'article ne donne aucun nombre pour ses figures. Le prototype montre à grande taille une dendrite à branches latérales et, de `ρ = 0,40` à `0,50`, la suite plaque, étoile, dendrite de la figure 9 : c'est vu, pas démontré, et le détail n'est pas celui de la figure (la finesse des branches de l'article
  à 400 à 600 cases n'est pas montrée par la planche).
- **Ni la forme selon la température** (le diagramme de Nakaya : les auteurs disent eux-mêmes ne pas l'expliquer ; passer de (température, sursaturation) aux sept réglages est une question de recherche ouverte), **ni le bruit** (`σ`), **ni la 3D**.
- **Que le mur soit celui de l'article** (périodique) : le domaine fermé s'épuise (« Le mur est réfléchissant ») ; des cristaux qui touchent le mur ne sont pas ceux de l'article.
- **Que les versions publiée et préimprimée soient les mêmes** : la version de *Physica D* n'a pas été lue (ni par l'écrivain ni par le juge : l'éditeur refuse l'accès ; la copie du site de l'auteur, `math.ucdavis.edu/~gravner/papers/h2l.pdf`, est le même fichier que la préimpression lue, octet pour octet) ; les contradictions relevées (V-G1-03) ne sont pas arbitrées par la publication.
- **La précision de Q31.32 au-delà de 2000 pas** (`R = 22` à 30) ni à 10^5 pas : rien n'est mesuré (l'écart croît plus vite que le temps : une comparaison de seuil peut basculer à un pas lointain) ; la dérive de masse est mesurée jusqu'à 20 000 pas.
- **Le coût dans un navigateur** : jamais mesuré (ni Node ni `wasm32` sur ce PC) ; le natif donne 0,8 s par 1 000 pas à `R = 100`. **Le module web** : `neige` et `rendu_hex` ne sont appelés par aucune exportation de `vitrine.rs` (vérifié par lecture) ; ajouter `etape-g1` à `default` change pourtant les octets de `docs/givre.wasm` (la section des noms seulement, mesuré sur la VM : règle 12 d'`AGENTS.md`), que la vague du code reconstruit.
- **Que les images soient belles** : le rendu est jugé par des calculs exacts et une empreinte, jamais par l'œil ; la page (le canvas, la fin de `pixelated` pour la neige) est l'étape G3.

## Étape V7 : le rendu de la page (les flocons de Reiter en hexagones lisses)

Le constat d'André : la page montrait des images « pixelisées ». Pour les flocons de Reiter (modèles 1 à 3, rayons 30, 40 et 60), elle dessinait **un pixel par case** (une image de 61 à 121 pixels) et le navigateur l'agrandissait
(`image-rendering: pixelated`) en gros carrés. G1 a écrit le moteur qui dessine chaque case comme un **hexagone lisse** (`rendu_hex::rendre` : hexagones à leur vraie géométrie, dégradé de bleus clair puis foncé sur fond blanc,
suréchantillonnage en entiers, aucun pixel agrandi) ; **V7 le met dans la page**, pour les modèles sur la grille hexagonale. La DLA et le claquage (grille carrée) gardent leurs cases-carrés et leur `pixelated` : un pixel par case y est leur
vraie géométrie (André décidera s'il veut les adoucir : une autre étape). Les fichiers : `src/vitrine.rs` (quatre exportations de plus : **vingt-sept** en tout), `docs/index.html`, `docs/app.js`, `docs/lecture.js`, `docs/givre.wasm` (reconstruit
après l'activation de `etape-v7`), `MODELE.md`, `references/etape-v7-valeurs.md` (les valeurs attendues des tests, chacune avec sa source). **Rien de ce qui existe ne change** : les vingt-trois exportations d'avant et l'image d'un pixel par
case qu'elles rendent (les tests de l'étape 5 la lisent), l'état, l'empreinte affichée, les scénarios. **La règle des nombres ne change pas** (`+ - * /` sur des entiers ; `rendre` est tout en entiers : les octets sont les mêmes sous Linux
et sous Windows).

### Ce que la page montre

Deux canvas : `#vitrine` (un pixel par case : la DLA et le claquage ; **`image-rendering: pixelated` n'est écrit que pour lui**) et `#vitrine-nette` (les flocons : `image-rendering: auto`, un fond blanc, une légende qui dit « hexagone »).
La page demande **toujours** l'image nette (`lireImageNette` de `lecture.js`) : le module répond par un code, et le code 1 (« pas de grille hexagonale ») fait retomber la page sur l'image d'un pixel par case et son canvas carré. **La page ne sait donc pas
quels modèles sont hexagonaux** : la neige (G3) y entrera sans qu'on touche à la page. L'animation dessine à chaque image une **image légère** (384 pixels de côté, 2 × 2 échantillons par pixel) et, **quand le scénario s'arrête, une image plus fine**
(1024 pixels, 3 × 3 : réduite à l'écran par le navigateur, jamais agrandie en carrés). Le volet caché d'un navigateur fige `requestAnimationFrame` (c'est connu : l'animation attend qu'on le rouvre).

### Le champ dessiné (la décision de l'écrivain, à relire)

`rendre` veut une valeur entière par case, dans l'ordre canonique de `Hexagone`. **Pour un flocon de Reiter, la masse d'eau des cases gelées** (`Flocon::masses`, la seule grandeur du modèle : il n'y a ni température ni épaisseur) : une case gelée gagne `γ` à chaque
pas et ne reçoit rien d'autre (ses voisines sont réceptives : leur masse qui diffuse est 0), sa masse **suit donc son âge**, à ce qu'elle avait en trop en gelant près (le dégradé montre le cristal qui s'épaissit : le germe est foncé, la pointe d'une
branche est claire ; mais une case qui gèle peut dépasser 1 : dans la dendrite six cases gelées après lui atteignent ou dépassent la masse du germe, 1,8, et saturent comme lui : **la couleur est une masse, pas une date**, et la légende de la page le dit ainsi).
La doc de `src/vitrine.rs` fixe au bit près : `E = γ.brut × durée` (ce que le germe gagne pendant tout le scénario : `85 899 346 000`, `51 539 607 600`, `3 435 973 600` pour la plaque, l'étoile, la dendrite), `valeur = 0` pour une case de masse
inférieure à 1 (le fond, la vapeur, les cases de bord : **blanc** même pour `β = 0,45`), `valeur = 3 (brut − UN) + E` pour une case gelée, `plein = 4 E` : le dégradé `t = 256 + 768 (brut − UN) / E`, plafonné à 1024. **Une case tout juste gelée est au premier
arrêt (`t = 256`, un bleu clair visible sur le blanc), le germe à la fin du scénario au dernier (`t = 1024`, le bleu foncé)** ; la vue est le carré de `2 R + 1` cases centré sur la case `(0, 0)`.
**Ce qui a été essayé et refusé** (images regardées, `essai-v7-outils/champ-*.png`) : la masse brute avec `plein` = la masse du germe à la fin (`1 + γ T`) : le bord d'une plaque (`1 / 21` du plein) est presque blanc, le cristal « fond » dans le fond ;
une masse brute avec un `plein` fixe (2, 3 ou 5) : saturée pour la plaque et l'étoile, trop pâle pour la dendrite (masses de 1 à 1,84) ; la racine carrée de `masse − 1` (`math::racine_entiere`) avec un plancher : des bleus plus soutenus, mais deux
nombres de plus à fixer sans gain de lecture ; **un plancher d'un quart de l'échelle** (celui retenu : `3 (brut − UN) + E` revient à `t = 256` pour une case tout juste gelée) garde la loi affine (un calcul exact à la main, V-V7-11) et un bord visible pour les trois modèles.
**L'instant du gel** (le champ que G1 jugeait le plus parlant) n'est pas dans l'état : le garder demanderait un tableau de plus hors de l'empreinte ; **ce n'est pas fait**, et pour Reiter la masse en tient lieu (l'âge de la case, à `γ` près).
**Contre le repère d'André** (onze neiges de Gravner et Griffeath) : on retrouve des hexagones lisses, un dégradé de bleus et un fond blanc ; on ne retrouve ni la finesse (les cristaux de Reiter à 30, 40 et 60 de rayon n'ont que 1 000 à 2 300 cases :
une case fait 8 à 17 pixels sur une image de 1024) ni la variété de teintes (un seul champ, une seule loi).

### Les quatre exportations, les bornes et les codes

`givre_nette_preparer(cote, sur)` prépare l'image du modèle en cours dans un **tampon** et rend un code ; `givre_nette_largeur`, `givre_nette_hauteur` et `givre_nette_pixel(x, y)` (`0x00RRGGBB`, comme `givre_pixel`) le lisent sans rien recalculer. **Le tampon
appartient à l'état qu'il montre** : `givre_demarrer` qui réussit l'efface, `givre_avancer` l'efface dès qu'il joue une unité, une préparation qui échoue l'efface (jamais l'image d'un autre état). Les codes, vérifiés dans cet ordre : 2 rien n'est démarré, 1 le
modèle n'est pas sur la grille hexagonale (DLA, claquage), 3 `cote` impair ou hors de 2 à 2048, 4 `sur` hors de 1 à 4, 5 `cote × sur` au-delà de 4096, 6 `rendre` a refusé (jamais, avec ces bornes). **Aucune panique** (un code, y compris pour `u32::MAX`).
**Les bornes viennent du coût** : 4096 échantillons de côté (16,8 millions d'échantillons) coûtent 0,24 à 0,30 s en natif au calme, 0,7 s chargé, et une image de 2048 × 2048 pèse 12 Mio ; au-delà (`(2048, 4)` : 0,94 à 0,99 s) une préparation figerait la page
(D3 : « aucun appel au-delà d'une seconde environ »). **Le brief suggérait** « 15 à 18 ns par échantillon, 40 ms à 800 × 800 à `sur = 2` » (G1) : **mesuré ici** 15 à 18 ns par échantillon dès `sur >= 2` (**30 ns à `sur = 1`** : le coût d'un pixel s'ajoute) ;
800 × 800 à `sur = 2` coûte **44 à 47 ms** (pas 40) au calme.

### Le coût (mesuré) et ce que la page en fait

Natif, profil `dev` à `opt-level = 3` (`essai-v7-outils/v7_mesures.rs`, 7 essais, un poste de 12 fils **partagé : le même calcul coûte jusqu'à 1,5 fois plus quand il est chargé** ; les chiffres sont ceux du calme) : le rayon du flocon (30, 40, 60) ne change pas le coût.

| côté, `sur` | échantillons | temps natif |
|---|---|---|
| 256, 2 | 262 144 | 4,7 ms |
| **384, 2 (l'animation de la page)** | 589 824 | **10,3 à 10,8 ms** (17 à 27 ms chargé) |
| 512, 2 | 1 048 576 | 18,4 à 18,8 ms |
| 800, 2 | 2 560 000 | 44,7 à 46,6 ms |
| **1024, 3 (la fin de la page)** | 9 437 184 | **143 à 162 ms** |
| 1024, 4 et 2048, 2 (la borne) | 16 777 216 | 241 à 268 ms et 290 à 304 ms |
| 2048, 4 (hors borne) | 67 108 864 | 0,94 à 0,99 s |

La lecture pixel par pixel coûte en plus 1,8 ms pour 384² pixels et 13 ms pour 1024² (natif : 12 ns par appel). **Une image d'animation coûte donc de l'ordre de 12 ms en natif** (préparer et lire). Le juge a refait la mesure sur son poste (7 essais, la vitrine
elle-même) : `(384, 2)` 13 à 14 ms et 2,5 ms de lecture, `(1024, 3)` 190 ms et 18 ms, `(2048, 2)` 360 ms et 71 ms, 20 à 24 ns par échantillon, les trois flocons confondus ; un `givre_avancer(5)` coûte 0,4 à 1,8 ms : le rendu domine.
**Le module WebAssembly sous Node** (mesuré par le pilote sur la VM de preuve, Linux, Node 20, le module reconstruit avec le prototype) : **26 ms pour préparer l'image d'animation `(384, 2)`, 28 ms avec la lecture** ; **375 ms pour celle de la fin `(1024, 3)`,
388 ms avec la lecture** ; 770 ms pour la borne `(2048, 2)`. La borne de départ (une image d'animation sous 50 ms, la dernière sous 1 s) est donc tenue sous Node : une trentaine d'images par seconde au plus pour un flocon, et un arrêt de 0,4 s, une seule fois,
à la fin du scénario. Un appareil trois à cinq fois plus lent (un téléphone) ferait 7 à 12 images par seconde et une à deux secondes pour la dernière image : l'animation ralentit, elle ne fige pas (une image par `requestAnimationFrame`) ; **ce n'est pas mesuré**.
La page garde `BUDGET_IMAGE_MS` du claquage pour ses modèles carrés : l'image nette est un calcul court, non découpé.

### Ce qui est prouvé et comment

Tous les tests sont **exacts** (aucune tolérance). La vitrine : l'image est, octet pour octet, `rendre` appliqué au champ de la doc (recalculé dans le test d'après un `Flocon` construit en face), pour plusieurs états et réglages ; les bornes (4096 inclus) et les codes dans
leur ordre ; une préparation ne change rien à l'état ni à l'image d'un pixel par case ; le tampon appartient à l'état ; les modèles carrés n'ont pas d'image nette ; jamais de panique. Le rendu : un calcul à la main (le germe : quatre pixels `(241, 246, 251)`,
puis `(198, 219, 239)`, `(130, 185, 220)`, `(70, 144, 198)`, `(8, 48, 107)` à quatre instants), la couleur case par case le long d'un bras, et quatre empreintes de référence **recoupées par un second code Python** écrit d'après la doc seule (`régression`). Le module
(Node, une fois reconstruit) : les mêmes vérités lues par `lecture.js`. **Avant tout démarrage** (le code 2, le tampon vide) : en natif aussi, par un fichier d'un seul test (`tests/etape_v7_neuf.rs` : un processus neuf). Le champ d'un bras de la plaque à 400 pas
se calcule **à la main** (`β = 0` : rien ne diffuse, l'anneau `q` gèle au pas `20 q`, sa masse est `(420 − 20 q) γ`) et le test l'exige case par case. La page : `image-rendering: pixelated` n'est pas sur le canvas des hexagones (les règles CSS sont lues : une liste blanche de sélecteurs), `app.js` dessine l'image nette sur son canvas, les
réglages sont dans les bornes, et `lireImageNette` / `imagesCachees` sont éprouvés sous Node sur un **faux module non carré qui change d'état**. Les tests des étapes 5 et Z1 qui comptent les exportations sont **amendés** (sans `etape-v7` : l'ancien ensemble ou les
vingt-sept ; avec : les vingt-sept seulement).

### Références

- G1 (`src/rendu_hex.rs`, ci-dessus) : le moteur de rendu, sa géométrie, son dégradé et ses bornes ; aucune référence nouvelle n'est lue pour V7 (le rendu n'est pas une mesure).
- C. A. Reiter, *Chaos, Solitons & Fractals* 23 (2005) 1111-1119 : le modèle de l'étape 3 (la masse d'eau, les cases gelées, `γ`), déjà cité.

### Ce que cette étape n'établit pas

- **Que la page marche dans un navigateur** : seule sa forme (`index.html`, `app.js`, `lecture.js` lus comme du texte), `lecture.js` sous Node avec un faux module, et le module sous Node une fois reconstruit. Que le canvas des hexagones ne soit pas agrandi en carrés
  par le navigateur (`image-rendering: auto` sur un canvas réduit ou agrandi de moins de 2) **se voit, il ne se prouve pas** : un coup d'œil humain avec le vrai module reste nécessaire. L'animation (sa fluidité) ne se voit qu'avec le module reconstruit.
- **Le temps dans un navigateur, sur un appareil lent** : le module est mesuré sous Node sur la VM (voir « Le coût »), pas dans un navigateur ni sur un téléphone.
- **Que l'image soit belle, ou fidèle au repère** : le rendu est jugé par des calculs exacts, jamais par l'œil ; le champ (la masse d'eau des cases gelées) est un choix de l'écrivain, lisible mais pas celui de l'instant du gel ; les teintes sont moins variées que celles du repère.
- **Un champ lu dans un autre ordre de cases qui soit une symétrie de l'hexagone** (les douze symétries) : l'état d'un flocon est exactement symétrique, l'image est la même, aucun test ne peut voir cette faute-là. **Une largeur et une hauteur échangées** : l'image est carrée.
- **Un `>>> 0` oublié sur un pixel** (la couleur `0x00RRGGBB` est positive : la faute ne change rien) ; **le plancher et le plafond de `E`** (1 et `2^58` : aucun des trois modèles ne les atteint, aucun test ne peut les voir) ; **le code 6** (inatteignable).
- **Ce que les tests de forme de la page laissent passer** : un script qui poserait `pixelated` par une chaîne fabriquée en morceaux, un style venu d'ailleurs que des `<style>` de la page ; les tests lisent du texte, pas un navigateur.
- **Les modèles carrés lissés** (la DLA, le claquage), **la neige** (G3) ; **Firefox, Safari, un téléphone** : jamais vus.

## Étape G2 : les balayages de la neige (un réglage à la fois, des mesures entières, une étiquette à nous)

La neige de G1 a sept réglages. G2 **fait varier un seul réglage à la fois** et range chaque cristal obtenu par six **mesures en nombres entiers exacts** et par une **étiquette** (plaque, secteurs, dendrite, fougère). Trois balayages, ceux de l'article de Gravner et Griffeath : la vapeur de départ `ρ` (figure 9), le seuil `β` (figure 10), la fonte `μ` (figure 12), six cristaux chacun. Le module est
`src/balayage.rs` (la doc y est la spécification : les mesures, la table de l'étiquette, l'ordre des refus, les trois jeux, le CSV) ; l'exemple `examples/apercus_etape_g2.rs` dessine trois planches nettes (`apercus/etape-g2-rho.png`, `etape-g2-beta.png`, `etape-g2-mu.png`) et écrit `apercus/etape-g2-mesures.csv`.
**Rien de ce qui existait ne change** : `src/neige.rs`, `src/rendu_hex.rs`, l'état et l'empreinte d'un cristal de G1 sont à l'octet ce qu'ils étaient ; aucune exportation du module web, aucune page (G3). Tout est en entiers : aucun `f64`, aucune `HashMap`, aucun hasard.

**Ce que cette étape n'est pas : une preuve que notre neige ressemble à celle de l'article.** L'article ne donne, pour ces figures, que des images et des réglages, **aucun nombre** : aucune mesure d'ici n'est une valeur publiée, et **l'étiquette est un modèle à nous** (ses seuils sont les nôtres). Ce qui est établi : ce que **notre code** fait quand on balaie un réglage, avec des nombres exacts, et si l'**ordre** que les auteurs décrivent revient.

### Les réglages des trois balayages, et ce qui est lu ou déduit

| balayage | valeurs (légendes de la figure, vues) | autres réglages (annexe 8, page imprimée 36) | taille retenue |
|---|---|---|---|
| `ρ`, figure 9 (page 21) | `.40 .41 .42 .44 .46 .50` | ligne « 9 » : `β = 1.3`, `α = .08`, `θ = .025`, `κ = .003`, `μ = .07`, `γ = .00005` | domaine de rayon 100, 2000 pas |
| `β`, figure 10 (page 22) | `1.9 2.2 2.4 2.6 2.7 2.8` | ligne « 10 » : `ρ = .8`, `α = .004`, `θ = .001`, `κ = .05`, `μ = .015`, `γ = .0001` | domaine de rayon 100, 1300 pas |
| `μ`, figure 12 (page 24) | `.04 .05 .06 .07 .08 .09` | ligne « 12 » : `ρ = .5`, `β = 1.4`, `α = .1`, `θ = .005`, `κ = .001`, `γ = .001` | domaine de rayon 100, 2000 pas |

**Lu** (par l'écrivain des tests, puis relu par le juge de l'étape, chacun de son côté) : la préimpression de l'auteur (« Revised version, September 2007 », même fichier que celui du site de l'auteur, `sha256` `0b2ce753…`), section 5 (pages imprimées 20 à 23) et annexe 8, et **les figures 9, 10 et 12, vues** (les images extraites du PDF et regardées : six cristaux par figure, la légende de chacun lue). **Non lu** : la version publiée dans *Physica D* ; la figure 11 (`κ`). **Déduit** : dans les lignes « 9 », « 10 » et « 12 » de l'annexe, **la colonne du réglage qui varie est absente** (sept nombres au lieu de huit) ; l'attribution des sept nombres aux sept autres colonnes, dans l'ordre de l'en-tête `ρ β α θ κ μ γ σ`, est une déduction
(recoupée : la ligne « 10 » partage `κ μ γ` avec les lignes « 2tr » et « 6b » qui ont `ρ = .8` ; la ligne « 9 » est recopiée par « 15tr » ; les cristaux obtenus ont les traits des figures). La page de l'annexe n'a pas pu être vue en image (aucun rendu de PDF sur le poste, ni pour l'écrivain ni pour le juge) : l'ordre est celui du texte extrait. **Aucune contradiction n'a été trouvée** entre le texte, les légendes et l'annexe pour ces trois lignes (les contradictions de la préimpression, figure 13 et prose de l'instabilité, sont celles de G1 et ne les touchent pas).
Pas de bruit (`σ = 0`). La fiche `references/etape-g2-valeurs.md` donne chaque valeur avec sa source (V-G2-01 à V-G2-05).
**Deux précisions de lecture (le juge)** : (a) l'article dit que la figure 9 montre des cristaux « grown to comparable size » (menés à une taille comparable, donc à des temps différents) ; **nos balayages s'arrêtent au même nombre de pas** : à 2000 pas le cristal de `ρ = .40` a 26 cases de rayon et celui de `ρ = .50` en a 55 : on compare des cristaux de même âge, pas de même taille ; (b) le dernier cristal de la figure 12 (`μ = .09`) est appelé par le texte une « stellar plate » (une plaque étoilée : six bras larges à bouts hexagonaux), **pas** une « sectored plate » ; notre étiquette n'a pas de classe pour elle (elle la range `Secteurs`).

### Les mesures (six entiers) et celles qu'on a écartées

Sur l'ensemble `A` des cases rattachées (une voisine hors de l'hexagone n'est pas du cristal) : `rattachees` (le nombre de cases), `rayon` (la plus grande distance au centre), `compacite` (le remplissage du disque hexagonal de même rayon, en millièmes, partie entière), `pointes` (les cases à au moins trois voisines libres : coins et bouts), `aiguilles` (à au moins quatre voisines libres, donc au plus deux voisines rattachées : les bouts de branches d'une case de large)
et `hexagonalite` (la part de l'anneau extérieur, à la distance exacte `rayon`, qui est rattachée, en millièmes). Définitions au bit près dans la doc ; recomptées par un code Python indépendant (`mesures_g2.py`), par un calcul naïf écrit dans les tests, sur des cristaux faits à la main et sur 550 ensembles tirés, et par un second code Rust écrit par le juge d'après la doc seule (mêmes octets sur 47 109 lignes de sortie).
**Écartées (une mesure qui ne sépare rien ne reste pas)** : (a) **les trous** (les poches de vapeur enfermées) : zéro dans les dix-huit cristaux, dans ceux des trois balayages à plusieurs autres tailles (de 60 × 1500 à 100 × 5000), et dans 149 jeux de réglages tirés sur 150 (un seul en a eu, six poches au plus ; un trou de quelques cases se comble en un pas : une case entourée a `n >= 4` voisines rattachées) ; (b) **la ramification, le bord rapporté à la surface** : elle n'est monotone le long d'aucun des trois balayages
(à 84 × 2000, 117, 136, 199, 191, 183, 219 pour `ρ` ; 157, 173, 168, 165, 149, 124 pour `μ`) et redit la compacité. **Gardées** : `hexagonalite` (la figure 12 parle de pointes de plus en plus hexagonales) mais **elle est fragile** : un coin qui avance d'une case sur un hexagone plein la fait tomber de 1000 à 302 (`β = 2,8`, 3000 pas) ; elle ne sert à aucune règle, et l'ordre qu'on affirme d'elle est large (le dernier `μ` en a plus de quatre fois le premier).

### L'étiquette, et ses seuils (à nous)

Cinq valeurs : `Aucune`, `Plaque`, `Secteurs`, `Dendrite`, `Fougere`, par une table où **la première règle vraie s'applique** : `rayon < 10` : `Aucune` (un cristal de moins de 10 cases de rayon est un germe) ; `compacite >= 950` : `Plaque` (un hexagone presque plein) ; `compacite >= 700` : `Secteurs` ; `aiguilles >= 6` : `Fougere` ; sinon `Dendrite`.
**Les seuils (10, 950, 700, 6) sont à nous** : lus sur les dix-huit cristaux des trois balayages, regardés (les planches) et mesurés ; l'article dit lui-même que les frontières d'une classification sont arbitraires (page 23, à propos du cristal de `μ = .08`). Ils ne sont **pas des valeurs publiées**, et les tests ne les vérifient que comme une table (chaque règle des deux côtés de son seuil).
**Ce qui s'est passé pour la fougère** : l'écrivain a d'abord essayé « au moins 3,5 pointes par case de rayon » (le nombre de coins et de bouts rapporté au rayon) : le cristal de `ρ = 0,50` basculait de dendrite à fougère selon la taille (de 3,2 à 4,2 pointes par case de rayon, selon le domaine et le nombre de pas), et celui de `β = 1,9` de 2,6 à 4,5 : **aucun seuil sur les pointes ne sépare la fougère de la dendrite**. Les **aiguilles** (des bouts de branches d'une case de large : une case ne se rattache avec une ou deux voisines que si sa masse de bord atteint `β`, donc un `β` bas
les laisse naître) la séparent à toutes les tailles essayées : **12, 24 ou 36 aiguilles pour `β = 1,9` (huit tailles), 0 pour tous les autres cristaux** des trois balayages (sept ou huit tailles chacun). **Parmi les dix-huit cristaux, la coupure repose donc sur un seul** (celui de `β = 1,9`) : c'est le résultat, pas une règle établie ; une fougère de l'article a bien plus de ramifications que douze aiguilles. Une étoile de lignes d'une case est rangée `Fougere`, un seul long bras aussi.
**Ce que le juge a mesuré hors des dix-huit** (mêmes tailles, loin du mur : mêmes cases rattachées dans deux domaines) : le long de `β`, **36 aiguilles à `β = 1,7`, 24 à `1,8`, 12 à `1,9`, aucune à `2,0`** et au-delà : la coupure suit le réglage que l'article lie à la fougère ; le long de `μ`, **18 aiguilles à `μ = 0,03`** (une valeur que la figure 12 ne montre pas), aucune de `0,04` à `0,10` ; et le jeu de la ligne « 13r » de l'annexe (`ρ = .38`, `β = 1.06`) en a 12 à 100 × 1500 : l'étiquette `Fougere` n'est donc pas propre au balayage de `β`.
**Les marges aux seuils** (rien n'est aléatoire, mais un cristal proche d'un seuil change d'étiquette avec la taille, le temps ou un réglage voisin) : pour 950, le plus proche est `β = 2,4` (964) ; pour 700, `μ = 0,08` (739) et `ρ = 0,41` (758) au-dessus, `ρ = 0,42` (658) et `μ = 0,07` (650) en dessous ; à un pas de `ρ` plus fin la compacité frôle le seuil sans le franchir (`ρ = 0,405` : 719 ; `0,415` : 733).
**Les résultats à la taille retenue** (CSV de l'exemple) :

| balayage | cristaux : `(rayon, compacité, pointes, aiguilles, hexagonalité)` | étiquettes |
|---|---|---|
| `ρ` .40 .41 .42 .44 .46 .50 | (26, 800, 18, 0, 500) (28, 758, 30, 0, 535) (30, 658, 78, 0, 300) (35, 588, 78, 0, 314) (40, 551, 102, 0, 225) (55, 426, 174, 0, 90) | Secteurs Secteurs Dendrite Dendrite Dendrite Dendrite |
| `β` 1.9 2.2 2.4 2.6 2.7 2.8 | (62, 569, 234, 12, 241) (41, 803, 78, 0, 414) (33, 964, 18, 0, 818) (28, 1000, 6, 0, 1000) (26, 1000, 6, 0, 1000) (25, 1000, 6, 0, 1000) | Fougère Secteurs Plaque Plaque Plaque Plaque |
| `μ` .04 .05 .06 .07 .08 .09 | (59, 436, 150, 0, 84) (51, 494, 138, 0, 137) (44, 551, 102, 0, 204) (38, 650, 90, 0, 289) (33, 739, 66, 0, 575) (30, 791, 30, 0, 566) | Dendrite Dendrite Dendrite Dendrite Secteurs Secteurs |

### À d'autres tailles et à d'autres valeurs (mesuré)

L'ordre dépend de la taille et du temps : **les cristaux d'ici sont des stades précoces** (de 25 à 62 cases de rayon en 1300 à 2000 pas ; ceux de l'article font 400 à 600 cases de diamètre en 10 000 à 100 000 pas).
**Les mesures de l'écrivain** (`tailles_g2` ; certaines de ces tailles sentent le mur, voir « Le mur » : elles disent la tendance, pas des cristaux libres) :

| balayage | domaine × pas | rayons | étiquettes |
|---|---|---|---|
| `ρ` | 60 × 1500 ; 72 × 2000 ; 90 × 3000 ; 100 × 5000 | 22→43 ; 26→54 ; 33→74 ; 44→88 | SSDDDD aux trois premières tailles, SDDDDD à 100 × 5000 (compacité 902 à `ρ = .40` : une plaque à secteurs presque pleine) |
| `β` | 60 × 1500 ; 84 × 1000 ; 72 × 2000 ; 90 × 3000 ; 110 × 3000 ; 150 × 3000 | 54→27 ; 49→21 ; 66→33 ; 84→43 ; 104→43 ; 136→43 | FSPPPP ; FSPPPP ; FSSPPP ; **FDSPPP** ; **FDSPPP** ; **FDSPPP** (le cristal de `β = 1,9` y est contre le mur : 94 % et 91 % du rayon du domaine aux deux dernières) |
| `μ` | 60 × 1500 ; 72 × 2000 ; 90 × 3000 ; 100 × 5000 | 45→26 ; 58→30 ; 79→39 ; 90→52 | DDDDSS aux quatre ; DDDSSS à 84 × 1000 |

**Les mesures du juge, loin du mur** (chaque cristal a les mêmes cases rattachées dans deux domaines ; outil `explorer_juge_g2`) : (a) **`β` à 3000 pas** (domaines 130 et 150) : `β = 2,2` est une `Dendrite` (rayon 79, compacité 641), `2,4` est `Secteurs` (816), `2,6`, `2,7` et `2,8` sont `Plaque` (989, 1000, 968) : **l'étiquette dépend du temps** (à 1300 pas : `Secteurs`, `Plaque`, `Plaque`, `Plaque`, `Plaque`) ; la fougère de `β = 1,9` à 3000 pas n'a pas été mesurée loin du mur (elle demanderait un domaine de plus de 190 cases de rayon) ;
(b) **`β` à un pas plus fin, à 1300 pas** (domaines 130 et 160) : `1,7` `Fougere`, `1,8` `Fougere`, `1,9` `Fougere`, `2,0` **`Dendrite`** (compacité 653), `2,1` `Secteurs` (713), `2,2` `Secteurs` (803), `2,3` `Secteurs` (899), `2,4` `Plaque` (964), `2,5` `Plaque` (971), puis 1000 : **la suite fougère, dendrite, secteurs, plaque existe dans notre modèle à 1300 pas, décalée vers les `β` bas** (la dendrite est à `2,0`, pas à `2,2`) ; (c) **`ρ` à un pas plus fin** (domaines 100 et 120) : la compacité vaut 800, 719, 758, 733, 658, 644 à `ρ = .40, .405, .41, .415, .42, .43` : **elle n'est pas monotone** hors des six valeurs de la figure ;
(d) **`μ` à un pas plus fin** (domaines 100 et 120) : `0,03` `Fougere` (18 aiguilles, compacité 372), `0,045` `Dendrite` (473), `0,075` `Dendrite` (665), `0,085` `Secteurs` (727), `0,10` `Secteurs` (907).

**Le rayon à pas égal** croît strictement avec `ρ` et décroît strictement avec `β` et avec `μ` à toutes les tailles essayées ; **la compacité** décroît strictement avec `ρ` sur les six valeurs de la figure (sauf à 60 × 1500 : 778 puis 800) et croît strictement avec `μ` ; **la dendrite de `β = 2,2` apparaît à 3000 pas**, pas à 1300 : à 1300 pas, `β = 2,2` est encore une étoile à bras larges (compacité 803). À 3000 pas la compacité de `β = 2,8` (968) retombe sous celle de `β = 2,7` (1000) : les coins de l'hexagone avancent ; l'article note une non-monotonie de la repousse en lame de couteau entre `β = 2.7` et `2.8` (page 21) : **on ne sait pas si c'est la même chose**.

### Le coût (mesuré)

Profil `dev` à `opt-level = 3` (identique à `release` à 10 % près), un cœur, PC de développement : **un cristal coûte de 2 à 4 s** à la taille retenue (le domaine de rayon 100 a 30 301 cases ; de 30 à 65 ns par case et par pas, mesuré sur un PC chargé), un balayage de 12 à 24 s selon la charge de la machine ; l'exemple (trois planches et le CSV) **environ une minute** (51 et 52 s mesurés par le juge sur un PC chargé ; 25 à 30 s mesurés par l'écrivain quand le domaine avait 84 cases de rayon) ; le calcul de la planche est dominé par la simulation (le dessin d'un panneau de 300 × 300 pixels à 4 × 4 échantillons coûte une fraction de seconde). Les tests : `etape_g2_ordre` **de 19 à 28 s sur douze cœurs (62 s de calcul sur un seul)** (quatre calculs en parallèle : les trois balayages et deux cristaux de `β` à 130 × 3000), `etape_g2_exact` environ 3 s (un hexagone de 4,3 millions de cases, 550 Mo), les trois autres fichiers moins d'une seconde chacun.
Les planches pèsent 1,62 Mo chacune (`image.rs` n'écrit pas de compression : 900 × 600 pixels, trois octets par pixel) ; le calcul est reproductible (deux calculs, mêmes octets).

### Le mur (mesuré)

Le mur réfléchit (G1) : un cristal qui le sent n'est pas celui de l'article. **Le critère retenu est une égalité, pas une distance** : un cristal est « loin du mur » quand il a **exactement les mêmes cases rattachées** dans un domaine plus grand (même nombre de pas). **À la taille retenue (domaine de rayon 100), chacun des dix-huit cristaux a les mêmes cases rattachées que dans un domaine de rayon 120** (un condensé de l'ensemble des cases, comparé par l'outil du juge ; les quatre plus grands, `ρ = 0,50`, `β = 1,9`, `μ = 0,04` et `μ = 0,05`, aussi au domaine 140).
**Un domaine de rayon 84 ne suffisait pas** (le premier choix de l'écrivain) : deux des dix-huit cristaux y sentaient le mur, `β = 1,9` (6643 cases au lieu de 6679, hexagonalité 145 au lieu de 241, 246 pointes au lieu de 234 : il est à 73,8 % du rayon du domaine) et `μ = 0,05` (3943 cases au lieu de 3931, 162 pointes au lieu de 138 : il n'est qu'à 60,7 %) ; hors des dix-huit, `ρ = 0,43` aussi (2005 cases au lieu de 2041, alors que le cristal n'a que 32 cases de rayon, 38 % du domaine). **Un rapport de rayons ne dit donc pas si le mur compte** : la vapeur du domaine est finie (le mur est fermé), et un cristal lent
la sent s'épuiser bien avant de s'approcher du bord. Les mesures de l'écrivain, pour mémoire (le même cristal dans des domaines de plus en plus grands) : `ρ = 0,50`, 2000 pas : rayon 53 et 3769 cases au domaine 70, 54 et 3883 au domaine 80, 55 et 3937 aux domaines 100 et 130 ; `μ = 0,04`, 2000 pas : 4507, 4561, 4639 et 4639 aux domaines 70, 80, 100, 130 ; `β = 1,9`, 1300 pas : 6607, 6643, 6679 et 6679 aux domaines 72, 84, 100, 130 ; à 3000 pas, 17 935 cases au domaine 110 (rayon 104) contre 25 219 au domaine 150.
Le test `etape_g2_ordre::beta_a_un_temps_plus_long_retrouve_la_dendrite` emploie deux cristaux (`β = 2,2` et `2,4`, 3000 pas) dans un domaine de rayon 130, où ils ont les mêmes cases que dans un domaine de rayon 150 (au domaine 110, `β = 2,2` sentait le mur : 12 133 cases au lieu de 12 169).

### Ce que l'on retrouve de l'article

**Retrouvé** (nos mesures vont dans le sens que le texte décrit) : (a) **`ρ`, figure 9** : les cristaux croissent plus vite quand `ρ` augmente (le rayon à pas égal croît strictement : 26, 28, 30, 35, 40, 55) et passent de la plaque à secteurs à la dendrite (la compacité baisse de 800 à 426, les pointes montent de 18 à 174, `Secteurs` puis `Dendrite`) ; (b) **`μ`, figure 12** : le cristal se remplit et ses pointes s'élargissent quand la fonte augmente (la compacité croît de 436 à 791, le nombre de pointes décroît de 150 à 30, l'hexagonalité du dernier est plus de quatre fois celle du premier) ; la planche montre les bras effilés de `μ = .04` et `.05`, puis des bouts hexagonaux,
et les deux derniers cristaux sont six bras larges à bouts hexagonaux (l'article appelle le dernier une « stellar plate » ; notre étiquette dit `Secteurs`) ; (c) **`β`, figure 10** : de la fougère aux plaques : le rayon baisse (62 à 25), la compacité monte (569 à 1000), les pointes baissent (234 à 6) ; l'article dit que `β` retarde la première instabilité et que la plaque hexagonale centrale grandit : à 1300 pas, les `β` forts sont des hexagones pleins ; **à 3000 pas, `β = 2,2` devient une `Dendrite` et `β = 2,4` des `Secteurs`** (loin du mur), et **à 1300 pas la suite `Fougere`, `Dendrite`, `Secteurs`, `Plaque` existe à un pas de `β` plus fin** (la dendrite à `β = 2,0`).
**Ne revient pas, ou pas à cette taille** : (a) **la plaque de `ρ = .40`** de la figure 9 (un hexagone dont les concavités se remplissent mince) : à 2000 pas notre cristal est une étoile à six bras larges, de compacité 800 (aucune `Plaque` dans le balayage de `ρ` aux sept tailles essayées ; à 100 × 5000, 902 : presque) ; (b) **la dendrite de `β = 2,2` à 1300 pas** (elle apparaît à 3000) ; (c) **les trois `β` les plus forts** (2,6, 2,7, 2,8) : la figure 10 les montre à grande taille avec six bras larges ; les nôtres, à 1300 pas, sont des hexagones pleins qu'**aucune de nos mesures ne sépare** (compacité 1000, mêmes étiquettes) : il faut des cristaux bien plus grands ;
(d) **la finesse** : les branches latérales de la figure 9 à `ρ = .50` et de la figure 10 à `β = 1.9` sont bien plus fines et nombreuses que celles de nos cristaux de 25 à 62 cases de rayon ; (e) **la monotonie de l'hexagonalité** le long de `μ` (575 puis 566) ; (f) **la fougère de `β = 1,9` à 3000 pas, loin du mur** : non mesurée (les 3000 pas de l'écrivain la mettent contre le mur ; l'étiquette y reste `Fougere`, ce qui n'établit rien pour un cristal libre). Ces constats sont à notre taille : ils ne disent pas que l'article se trompe.
**L'étiquette contre l'œil (le juge, planches regardées contre les figures)** : la suite des formes se lit sur les trois planches, mais l'étiquette ne dit pas toujours ce que l'œil voit : (a) nos cristaux de `ρ = .42`, `.44` et `.46` sont des étoiles à six bras larges et crénelés, rangées `Dendrite` parce que leur compacité est sous 700 ; la figure 9 y montre des dendrites à branches latérales nettes, que seul notre `ρ = .50` commence à avoir ; (b) notre `β = 2,4` (964) est un hexagone à six encoches, rangé `Plaque` à quatorze millièmes du seuil ; (c) `Plaque` désigne chez nous un hexagone plein (un stade précoce), là où la figure 10 montre, pour les mêmes `β`, des étoiles à bras larges que l'article appelle « sectored plate » ;
(d) `Fougere` tient à douze cases (deux aiguilles par secteur) : c'est un indice de branches d'une case de large, pas le portrait d'une fougère. **L'étiquette est donc un rangement de nos mesures, utile pour dire un ordre, pas un nom de forme à opposer à ceux de l'article.**

### Ce qui est prouvé et comment

Des tests exacts (`juste`) : les mesures calculées à la main sur douze cristaux construits (germe, disques, bras, anneau, disque percé, deux composantes, étoile, mur, vide, une case) et recomptées par `mesures_g2.py` ; un hexagone de 4,3 millions de cases (aucun produit ne déborde) ; un calcul naïf du test sur 550 ensembles tirés et sur des cristaux de G1 ; seul `a` compte ; les douze symétries (écrites dans le test) ; chaque règle de la table des deux côtés de son seuil ; des formes synthétiques ; `Reglage::fixer` ; un balayage égal à ce que donnent une `Neige` faite à la main et les mesures appelées une à une, pour les sept réglages ; les refus et leur ordre ;
les valeurs extrêmes permises et les bornes maximales ; les trois jeux ; le CSV octet pour octet (le demi-cas compris). Des tests `régression` (`etape_g2_ordre`) : les dix-huit cristaux (mesures, étiquettes, empreintes de G1), l'ordre le long de chaque balayage, ce qui ne revient pas, les aiguilles, le mur, deux cristaux de `β` à un temps plus long, et la cohérence des fichiers de l'exemple (le CSV octet pour octet, la taille des trois planches). **99 fautes volontaires (58 de l'écrivain, 41 du juge), appliquées une à une au prototype, et deux codes nuls** : 98 font échouer au moins un test « juste » ; la 99e est un témoin, qui ne change aucun résultat ; les deux codes nuls (tout à zéro ; tout à zéro et toujours `Plaque`) font échouer 29 tests sur 30 (le trentième ne lit que les constantes de la doc).
**Un second prototype** des dix corps de `src/balayage.rs`, écrit par le juge d'après la doc seule et d'une autre forme, passe les tests et donne les mêmes octets que le prototype de l'écrivain sur 47 109 lignes de sortie (mesures de 3000 ensembles tirés et de 936 états de cristaux, 353 résultats de balayage et leurs lignes de CSV, 16 856 appels de la grille des refus, 20 539 étiquettes).

### Références

- J. Gravner et D. Griffeath, « Modeling snow crystal growth II: A mesoscopic lattice map with plausible dynamics », *Physica D* 237 (2008) 385-404, https://doi.org/10.1016/j.physd.2007.09.008 : **lu dans la préimpression de l'auteur** (« Revised version, September 2007 », `mk.bcgsc.ca/snowflakes/paper/modeling-snow-crystal-growth-2.pdf`, `sha256` `0b2ce753…`) : section 5 (pages imprimées 20 à 23), figures 9, 10 et 12 (**vues**), annexe 8 ; **non lu** : la version publiée, la figure 11.

### Ce que cette étape n'établit pas

- **Que notre neige ressemble à celle de l'article** : aucune image, aucun nombre publié n'est comparé ; les planches sont regardées à l'œil (par l'écrivain des tests, puis par le juge) contre les figures 9, 10 et 12 vues dans la préimpression ; elles n'ont ni la taille (25 à 62 cases de rayon contre 200 à 300) ni la finesse des figures, et elles comparent des cristaux de même âge là où la figure 9 compare des cristaux de taille comparable.
- **Que l'étiquette soit une classification des formes** : c'est un modèle à nous, ses seuils sont à nous, la coupure fougère / dendrite repose sur un cristal parmi les dix-huit, l'étiquette dépend de la taille et du temps (les mêmes réglages donnent d'autres étiquettes à d'autres tailles), et elle ne dit pas toujours ce que l'œil voit (« L'étiquette contre l'œil »).
- **Que les trois jeux soient ceux de l'article** à la lettre : les colonnes absentes des lignes « 9 », « 10 » et « 12 » de l'annexe sont déduites ; la version publiée n'est pas lue.
- **Que l'ordre mesuré tienne hors des six valeurs de chaque figure** : la compacité n'est pas monotone le long de `ρ` à un pas plus fin, l'hexagonalité ne l'est pas le long de `μ`.
- **La forme selon la température** (le diagramme de Nakaya : question ouverte, les auteurs le disent), **le bruit** `σ`, **la 3D**, **le réglage `κ`** (figure 11, non lue).
- **Le mur** (le domaine est fermé : celui de l'article ne l'est pas) et **les grands rayons de l'article** (400 à 600 cases, 10 000 à 100 000 pas : 239 s pour 20 000 pas à `R = 400`, mesuré à G1) ; **la précision de Q31.32 à ces temps** (G1 : mesurée jusqu'à 2000 pas seulement ; les balayages vont à 3000 pas ici dans un test, à 5000 dans une mesure : les ensembles de cases n'ont pas été comparés à une précision plus large).
- **Le coût dans un navigateur**, **que les mains écrivent le code d'après la doc** (le second prototype du juge dit que la doc suffit à un lecteur attentif, pas davantage), **que `docs/givre.wasm` soit reconstruit** (la vague du code, la VM).

## Étape G3 : la neige sur la page (la neige de Gravner et Griffeath dans le navigateur)

Jusqu'ici la neige de G1 et de G2 n'existait que dans la bibliothèque et en images : la page montrait la DLA, trois flocons de Reiter (dessinés net par V7) et le claquage. **G3 met la neige dans la page** : un modèle « Neige de Gravner » avec **quatre curseurs** (`ρ` la vapeur, `β` le seuil, `κ` le gel d'un coup, `μ` la fonte)
et **un menu de dix-neuf jeux de réglages nommés** (les dix-huit cristaux des figures 9, 10 et 12 de l'article, que G2 a balayés, et le cristal du milieu de la figure 13, que G1 a relu) ; le cristal pousse sous les yeux en hexagones lisses (le rendu net de V7) ; la page dit **ce que la neige a fait** (le temps, le rayon, six mesures
entières et l'étiquette de forme de G2, dite « **notre classement, pas celui de l'article** »). **La preuve** : « le même cristal partout » : le module (sous Node) rend les mêmes états, empreintes et images que la bibliothèque native, qui rend le tableau de G2 à l'octet de l'empreinte. **Ce qu'on ne prétend pas** : que la neige ressemble
à celle de l'article (nos cristaux ont de 25 à 65 de rayon, les siens de 400 à 600) ni qu'une forme soit « la bonne ». Les fichiers : `src/vitrine.rs` (cinq exportations de plus : **trente-deux** en tout), `docs/index.html`, `docs/app.js`, `docs/lecture.js`, `docs/givre.wasm` (reconstruit après l'activation de `etape-g3`), `MODELE.md`,
`references/etape-g3-valeurs.md`. **Rien de ce qui existe ne change** : les vingt-sept exportations d'avant, l'état et l'empreinte de chaque modèle (0 à 7), l'image d'un pixel par case, l'image nette des flocons de Reiter, `givre_demarrer` (qui n'a toujours que les modèles 0 à 7 : le 8 reste « inconnu »). **La règle des nombres ne change pas**
(la neige est en `Fixe` et en entiers ; le module n'échange que des `u32` et des `f64` que les autres fonctions rendaient déjà).

### La conception (à relire : ce que l'écrivain a choisi)

**Un état à côté ou un modèle de plus ?** Ni l'un ni l'autre tout à fait. Le brief proposait un « modèle 8 » de `givre_demarrer` (qui aurait demandé d'amender `tests/etape_5_vitrine.rs`, qui exige que `8, 9, 100, u32::MAX` soient inconnus) ou un état neuf comme la courbe de D3 (qui aurait obligé la page à une seconde boucle). **Retenu : la neige est
une variante de plus de `Modele` dans le même état global, démarrée par sa propre fonction** (`givre_neige_demarrer`), de sorte que `givre_avancer`, `givre_temps`, `givre_duree`, `givre_sites`, `givre_rayon`, `givre_empreinte_mot`, l'image d'un pixel par case et les quatre `givre_nette_*` la jouent et la lisent **sans changer de nom ni de forme** : la boucle
d'animation de la page, son `dessiner` de V7 (gardé **mot pour mot**, `etape_v7_page.rs` n'est pas amendé) et sa lecture de l'état sont ceux de Reiter. Le prix : cinq fonctions de plus, et huit endroits de `vitrine.rs` où un `match` gagne un bras (« À changer dans les fichiers existants » du rapport).

**Les réglages passent en millionièmes** (des entiers : `ρ = 0,40` s'écrit 400 000) et se convertissent par `Fixe::rapport(ppm, 1 000 000)`, au plus proche ; c'est ce que `Parametres::lire` fait d'un décimal de six chiffres au plus (les dix-neuf jeux n'en ont que cinq au plus). Quatre réglages seulement passent (`ρ β κ μ`, dans l'ordre de `Parametres`) :
`α`, `θ` et `γ`, le rayon du domaine (100) et le nombre de pas viennent du jeu nommé (le brief laissait « à confirmer »). **Les jeux nommés viennent de `balayage`** (`jeu_rho`, `jeu_beta`, `jeu_mu`) et, pour le milieu de la figure 13, de `Parametres::lire` des sept décimaux de G1 : **ni le module ni la page ne les recopient** ; le module les rend par
`givre_neige_jeu(jeu, champ)` (quatorze champs : la figure, le rang, le réglage qui varie, les sept réglages, le rayon, les pas, « déduit ») et la page remplit son menu **d'après le module** (`lireJeuxNeige`), sans écrire ni leur nombre ni un réglage. Les curseurs sont des entiers en millionièmes dont chaque jeu est sur la grille (un test le dit : `κ = 0,0001` demande un pas de 100).
**Lu ou déduit** : les jeux 6 à 17 (figures 10 et 12) sont déduits (la colonne du réglage qui varie manque à l'annexe et rien ne la recoupe en entier : G2) ; la page le dit (« Réglages déduits de l'annexe de l'article »). Les jeux 0 à 5 (figure 9) sont lus : la ligne « 9 » de l'annexe n'a pas non plus sa colonne `ρ`,
mais la ligne « 15tr » redonne les sept réglages avec `ρ = .5` et les légendes de la figure donnent les six `ρ` ; le jeu 18 est lu (le texte et la ligne « 13m »). La page dit pour eux « Réglages lus dans l'article (ses figures, son texte et son annexe se recoupent) » (le juge a relu la préimpression : les trois figures, le texte, l'annexe). **Le jeu 18 a 3000 pas** : un choix à nous (l'article demande plus de 100 000 pas) ; à 3000 pas, dans un domaine de rayon 100, le cristal a 35 de rayon et six bras qui finissent en plaques.

### Le mur

Le mur du domaine réfléchit (G1) : un cristal qui l'atteint n'est plus celui de l'article. **Le scénario d'une neige s'arrête donc au premier de la durée et du mur** : avant chaque pas, si le rayon du cristal est au moins `R · 65 / 100` (65 pour `R = 100`) on ne joue pas ce pas ; le rayon croît d'au plus 1 par pas, il vaut donc **exactement 65** à l'arrêt.
La page le dit (« Arrêté près du mur du domaine… »). **Mesuré** (`essai-g3-outils/g3_mur.rs`, `g3_mur2.rs`, `g3_mur3.rs` : un domaine de rayon 100 contre un domaine de rayon 140, au même nombre de pas, les mêmes cases rattachées ?) : les dix-huit cristaux des jeux nommés finissent à 25 à 62 de rayon (**aucun n'est au mur** : le plus grand finit à 62 % du rayon du domaine ; les
« 73 % » du brief ne se retrouvent pas pour le domaine de rayon 100) ; poursuivis, les trois plus rapides (jeux 5, 6 et 12) ont **exactement les mêmes cases jusqu'au rayon 65** (le jeu 5, `ρ = 0,50`, en diffère dès 70, le jeu 12, `μ = 0,04`, dès 75, le jeu 6, `β = 1,9`, dès 85) ; sur **trente tirages** de réglages libres sur la plage des curseurs (graine fixe), **six** atteignent 60 de rayon dans leurs pas et ont
**les mêmes cases jusqu'à 80** (les autres ne s'en approchent pas : leurs pas finissent avant). **La première idée de l'écrivain était 75** (G2 : « 73 % ») : la mesure des jeux poursuivis l'a baissée à 65, la plus haute limite qui ne coupe aucun jeu nommé (le plus grand finit à 62) et que les trois jeux les plus rapides tiennent. **La limite n'est
pas un certificat** : pour un réglage libre qui pousse vite dans un halo large, le cristal peut sentir le mur avant 65 (la page le dit : « pour certains réglages le cristal le ressent déjà ») ; mesuré seulement sur ces trente tirages et ces trois jeux.

### Ce que la page montre

Un panneau « Réglages de la neige » (le menu des jeux, quatre curseurs avec leur valeur, une phrase qui dit si les réglages sont lus ou déduits ou si les curseurs ont bougé, une légende qui dit que le mur est à nous et que ce sont des stades précoces) et un bloc « La neige » (les réglages **que le module a démarrés**, les six mesures, l'étiquette). **L'état suit le modèle
démarré, pas les curseurs** : `neigeEnCours` n'est posé qu'après un code 0 du module, ce que la page écrit de la neige vient de `lireReglagesNeige` et `lireMesuresNeige` (jamais d'un curseur), et les panneaux se montrent d'après `blocsNeige(neigeEnCours)` (le défaut que le juge de D3 avait trouvé). La neige se joue par **lots de 5 pas**, en s'arrêtant quand 30 ms sont écoulées (le budget du
claquage) : un curseur de vitesse élevé ralentit la page, il ne la fige pas. **L'empreinte de la neige** (huit SHA-256 de 750 Ko : de l'ordre de 25 à 28 ms en natif, plus de 50 ms sous Node) **n'est calculée qu'à l'arrêt** : pendant l'animation la page écrit « calculée à l'arrêt » (les autres modèles gardent leur lecture toutes les 500 ms). La légende de l'image nette de V7 (« la masse d'eau… ») est
réécrite pour dire aussi « pour la neige, sa masse cristalline ». La page n'écrit **aucun réglage d'un jeu nommé** (un test le vérifie par les décimaux), aucune valeur publiée de résultat, aucune adresse ; son poids reste sous 200 Ko.

### Le champ dessiné de la neige

`Neige::valeurs_du_cristal` (G1 : la masse cristalline `c` des cases rattachées, 0 ailleurs : l'article la dessine en gris « plus foncé pour une valeur plus haute ») avec `plein = 1,5` (comme les images de G1 et G2) et **une vue fixe de rayon 69** (`65 + 4`) : la neige arrêtée au mur y tient entière, et la vue ne « respire » pas pendant l'animation
(V7 avait fait le même choix pour Reiter). Images regardées (`essai-g3-outils/images/`) : la figure 9, la figure 10 (`β = 1,9` : `c` va de 0,03 à 2,13, les cases les plus épaisses saturent) et la figure 13 (`c` de 0,14 à 1,10) se lisent comme des cristaux de neige ; contre le repère d'André on retrouve les hexagones lisses, les bras et les plaques ; pas la finesse (cristaux de 1 700 à 6 700 cases contre 400 à 600 de diamètre).
**Mesuré par le juge** (dix jeux à la fin de leurs pas, `essai-g3-juge-outils/images.txt`) : pour les figures 9, 12 et 13, `c` ne dépasse pas 1,45 et la moitié des cases tient dans une bande étroite du dégradé (`t` de 700 à 870 sur 1024 : des bleus moyens, peu de contraste à l'intérieur du cristal) ;
pour la figure 10, `c` monte à 2,13 (`β = 1,9`), 2,68 (`β = 2,4`) et 3,07 (`β = 2,8`) : **18 à 52 % des cases y saturent au bleu le plus foncé** (les plaques de `β` fort sont presque unies). Et la vue fixe de rayon 69 laisse petits les cristaux lents : celui de `β = 2,8` (rayon 25) occupe un tiers du cadre. Rien de faux, mais c'est pauvre : un `plein` par figure ou une vue qui suit le cristal serait un autre choix (une étape à part).

### Le coût (mesuré) et ce que la page en fait

Natif, profil `dev` à `opt-level = 3`, poste de 12 fils partagé, **au calme** (`essai-g3-outils/g3_mesures2.rs`, la vitrine elle-même ; médiane de 7 essais ; les quatre jeux 5, 6, 12 et 18 donnent les mêmes temps à 1 % près) :

| ce que la page demande | coût natif |
|---|---|
| un pas de neige à `R = 100` (1000 pas en appels de 5) | **0,87 à 0,89 ms** (`givre_avancer(5)` : 4,4 ms) |
| un pas demandé seul (`givre_avancer(1)`) | 1,7 à 1,8 ms (chaque appel qui joue rafraîchit l'image d'un pixel par case : `Neige::apercu`, 0,9 ms) |
| préparer l'image nette `(384, 2)` (l'animation) + la lire | 15,2 ms + 1,5 ms |
| préparer `(1024, 3)` (la fin) + la lire | 214 ms + 10 ms |
| les huit mots de l'empreinte (huit SHA-256 de 750 Ko) | **25 à 28 ms** (3 à 3,5 ms le mot) |
| les huit champs de `givre_neige_mesure` | 1,1 à 2,8 ms (chaque appel recalcule les mesures) |
| un démarrage | 3,1 ms |

**Le brief disait** « ~0,8 s par 1 000 pas à `R = 100` (G1) » : **0,87 à 0,89 s mesuré au calme** (jusqu'à 1,4 à 1,8 ms par pas quand le poste est chargé : une première série, prise pendant d'autres campagnes, donnait 3,7 s pour 2000 pas) ; « 26 ms sous Node pour l'image » (V7) : le natif donne 15 ms, le module sous Node (deux fois : non mesuré pour la neige)
fait attendre de l'ordre de 30 ms. **Ce que cela donne pour la page** : une image de l'animation (5 pas, l'image nette `(384, 2)`, sa lecture, l'image d'un pixel par case) coûte de l'ordre de 22 ms en natif, **de l'ordre de 45 ms sous Node** (à mesurer) : une vingtaine d'images par seconde au vitesse 5 ; à une vitesse élevée la page joue des lots de 5 pas
jusqu'à 30 ms (de l'ordre de 15 pas par image sous Node) puis dessine : de l'ordre de 15 images par seconde, jamais figée. **Un cristal de 2000 pas se joue en ~14 s à la vitesse 5** (400 images), en moins de 10 s en vitesse maximale ; l'image de la fin (`(1024, 3)`, 0,4 s sous Node, une fois) ; **l'empreinte** (25 à 28 ms natifs, plus de 50 ms
sous Node, huit fois tout l'état) est la seule lecture de la page qui serait visible toutes les 500 ms : elle n'est calculée qu'à l'arrêt. Les mesures (6 ms au plus) se lisent toutes les 500 ms sans gêne. **Non mesuré** : le module sous Node (le pilote : `temps-wasm.mjs` de V7 à adapter), un navigateur, un téléphone (trois à cinq fois plus lent : l'animation ralentit, elle ne fige pas).

### Ce qui est prouvé et comment

Tous les tests sont **exacts** (aucune tolérance). **La vitrine** (natif) : les dix-neuf jeux sont, champ par champ, ceux d'une table **écrite à la main** d'après la source et ceux de `balayage` ; une neige démarrée est, pour les dix-neuf jeux et pour douze réglages tirés (graine fixe), à plusieurs temps, **celle de la bibliothèque** (temps, durée, sites, rayon, empreinte, image d'un pixel
par case, réglages, six mesures **recoupées par le calcul naïf de G2**, étiquette) ; trois jeux joués jusqu'au bout ont l'**empreinte du tableau de G2** (`apercus/etape-g2-mesures.csv`, une régression), le milieu de la figure 13 celle de la bibliothèque ; la conversion des millionièmes au plus proche (quelques valeurs calculées à la main, dont `1 → 4295`) ; les codes de refus dans leur
ordre et les bornes incluses ; **le mur** écrit en boucle simple dans le test, exact (rayon 65, nombre de pas, état), sans que le découpage des appels change rien ; le tampon de l'image nette (lire n'efface rien, démarrer efface, une préparation ne change rien à l'état) ; les cinq étiquettes ; les modèles 0 à 7 inchangés ; jamais de panique (plus de 12 000 démarrages absurdes).
**L'image nette** : égale à `rendre` appliqué au champ de la doc (vue, `plein` écrits à la main) et, **à la main**, le germe seul : douze pixels `(58, 133, 192)` (recoupé par un second code Python). **Avant tout démarrage** (le code 2, les lecteurs à `u32::MAX`) : en natif aussi, par un fichier d'un seul test (`tests/etape_g3_neuf.rs`). **Le module** (Node, une fois reconstruit) : les mêmes vérités
lues par `lecture.js`, dont un jeu joué jusqu'au bout et comparé au tableau de G2. **La page** : sa forme (le panneau, les curseurs et leur grille, le menu vide dans la page, l'état qui suit le module, les lots et le budget, aucun réglage écrit, rien de plus que le modèle) et, **sous Node sur un faux module qui change d'état**, les fonctions de `lecture.js` et leurs textes.
Les tests des étapes 5, Z1 et D3 qui comptent les exportations ou les options du choix du modèle sont **amendés** (sans `etape-g3` : l'ancien ensemble ou le nouveau ; avec : le nouveau seulement : trente-deux exportations, six options) ; ceux de V7 n'ont **rien** à amender (le `dessiner` est gardé).

### Ce que le juge a rejoué et ajouté

**Un second prototype d'après la seule doc** (une autre forme : le mur vérifié un pas à la fois, les conversions écrites à la main en `u128`) passe les seize tests natifs du premier coup et rend **les mêmes octets** que le premier sur 4 495 lignes de lectures (les dix-neuf jeux à neuf instants et jusqu'au bout, 240 démarrages tirés dont 201 refus, douze arrêts au mur par trois découpages, les suites d'appels dans le désordre ; `essai-g3-juge-outils/dump_g3j.rs`) ; les 1 439 lignes des modèles 0 à 7 sont aussi celles de `main` : rien de ce qui existait ne change.
**Ajouté aux tests** : la mesure gardée de corrélation ne survit pas au démarrage d'une neige (une neige qui gardait celle du claquage d'avant passait tout) ; et, pour la page, **les quinze fonctions de `app.js` qui portent la neige sont exigées mot pour mot aux espaces près**, avec l'ordre du chargement (`app_js_ecrit_la_neige_mot_pour_mot`) : onze fautes de page
plausibles passaient les tests de forme (le panneau du modèle d'avant resté à l'écran, le texte de fin qui suit le choix et non le modèle démarré, `κ` et `μ` posés l'un pour l'autre dans les curseurs, le menu jamais rempli…). **Le mur, sur soixante tirages de plus** pris sur la grille des curseurs (`juge_g3 mur 60`) : huit s'arrêtent au mur, tous avec les mêmes cases qu'un domaine de rayon 140 jusqu'à l'arrêt.
**Jamais de panique** : 1,24 million d'appels des trente-deux fonctions avec des arguments absurdes, avant tout démarrage, sur 209 neiges aux réglages extrêmes ou tirés, après la fin, après un modèle d'une autre famille (profil `dev`, débordements vérifiés) : aucune ; 32 805 démarrages absurdes, aucun code au-delà de 5.
**Le coût, refait** (`juge_g3 cout`, médiane de 7, au calme, les quatre jeux 5, 6, 12 et 18) : 1000 pas d'un seul appel 0,84 à 0,87 s ; un lot de la page (cinq pas et l'image d'un pixel par case) 5,5 à 5,6 ms ; l'image nette `(384, 2)` 18,5 à 20,8 ms et sa lecture 1,7 ms, `(320, 1)` 4,3 à 4,9 ms, `(1024, 3)` 265 à 272 ms ; les huit mots de l'empreinte 31 à 35 ms ; les huit mesures 1,2 à 2,9 ms ; un démarrage 3,5 ms : le pas de l'écrivain, et 1,25 fois ses temps pour l'image et l'empreinte. Quand quatre bancs de fautes tournaient à côté : environ le double (1,2 à 1,8 ms le pas, 22 à 31 ms `(384, 2)`, 350 à 440 ms `(1024, 3)`), ce qu'il annonçait d'un poste partagé.

### Références

- J. Gravner et D. Griffeath, « Modeling snow crystal growth II: A mesoscopic lattice map with plausible dynamics », *Physica D* 237 (2008) 385-404 : les réglages des figures 9, 10, 12 et 13, relus à la source par G1 et G2 (voir leurs sections et `references/etape-g2-valeurs.md`) ; **G3 ne relit rien de plus** ; la version publiée n'est pas lue.
- G1 (`src/neige.rs`, `src/rendu_hex.rs`), G2 (`src/balayage.rs`), V7 (l'image nette) : ci-dessus.

### Ce que cette étape n'établit pas

- **Que la neige de la page ressemble à celle de l'article, ni qu'une étiquette soit « la bonne »** : des stades précoces (25 à 65 de rayon, 1 300 à 3 000 pas) d'un domaine fermé par un mur qui est à nous ; l'étiquette est notre classement.
- **Que la page marche dans un navigateur** : seule sa forme, `lecture.js` sous Node avec un faux module, et le module sous Node une fois reconstruit. **Rien n'a été vu dans un navigateur par l'écrivain** (ni Node ni `wasm32` ni navigateur sur son poste : un faux `node` = `bun`). L'animation (sa fluidité), le `hidden`, les curseurs, le menu rempli par le script, l'image sur un téléphone :
  un coup d'œil humain avec le vrai module reste nécessaire. **Le temps du module sous Node et sur un appareil lent** : la VM le mesure ; un téléphone n'a jamais été mesuré.
- **Que la limite du mur garantisse un cristal fidèle** : mesuré sur trois jeux et trente tirages seulement.
- **Ni le bruit `σ`, ni la 3D, ni la forme selon la température** (le diagramme de Nakaya) ; **ni les trois autres réglages (`α`, `θ`, `γ`) en curseurs** (ils restent ceux du jeu) ; **ni les planches de balayage sur la page**.
- **Un réglage lu pour un autre qui donnerait la même image** (les tests le voient par l'empreinte, pas par l'œil) ; **un `>>> 0` oublié sur un petit nombre** ; **le code 6 de `givre_neige_demarrer`** (inatteignable).
- **Les jeux 6 à 17 sont déduits de l'annexe** (G2) ; **les 3000 pas du jeu 18 sont un choix**, pas une valeur publiée.
- **La division entière de la limite du mur** (`R · 65 / 100`) : les dix-neuf jeux ont tous `R = 100`, où elle tombe juste ; un arrondi par excès passerait tous les tests (ajout du juge).
- **Que l'image fasse voir l'intérieur du cristal** : le `plein` unique (1,5) sature une part des plaques de la figure 10 et laisse peu de contraste aux autres ; la vue fixe laisse petits les cristaux lents (ajout du juge : mesuré, pas corrigé).
- **Que la page fasse ce que son texte dit** : le test « mot pour mot » dit que le texte de quinze fonctions est celui du prototype, pas que le navigateur en fait ce qu'on attend ; choisir de nouveau le jeu déjà choisi ne remet pas les curseurs (le menu n'envoie pas d'événement) : il faut passer par un autre jeu (ajout du juge).
- **Une boucle du mur qui ne finit pas** : un code qui joue des lots de `limite − rayon` pas avec un `>` pour le `>=` de la règle ne fait pas échouer un test, il l'empêche de finir (la CI a son délai) ; dit dans la doc de `src/vitrine.rs`.

## Étape V8 : la masse de chaque case et la page habillable (la neige en nombres, et des tests de page qui ne figent plus l'écriture)

La page de Givre va être réécrite par une session de site (un tiroir de réglages, des polices en `data:`, des liens, un SVG, des workers qui calculent hors du fil de la page). Deux choses la bloquaient, et V8 les ôte **sans toucher à la page ni au calcul** : (c) le module ne donnait de la neige qu'une image déjà projetée (`givre_pixel`) ou l'image nette de V7 (rendue par WebAssembly : de 20 à 180 ms selon la taille) ; (b) des tests de page qui figeaient son texte à la virgule près (le corps de quinze fonctions de `app.js` « mot pour mot », la sous-chaîne `https://` interdite partout, 200 Kio pour tout `docs/`, « `app.js` seul emploie toutes les exportations »). Fiche : `references/etape-v8-valeurs.md` (`V-V8-xx`).

### La masse de chaque case (c)

Deux exportations de plus (34 en tout) : `givre_neige_masses_preparer()` prend un **instantané** des masses cristallines de la neige en cours (`Neige::valeurs_du_cristal`, dans l'ordre canonique) dans un tampon de l'état et rend le nombre de cases (`3 R (R + 1) + 1` : 30 301) ; `givre_neige_masse(i)` rend la masse de la case `i` de l'instantané, ou `u32::MAX` hors du tampon ou sans instantané. **Aucun calcul neuf** : une lecture de `valeurs_du_cristal`. Le détail au bit près est dans la doc de `src/vitrine.rs` (« La masse de chaque case »).

- **L'unité** : `masse = brut >> 21` (`brut` : le `.0` de `c`, un `Q31.32`) : l'unité est `2^-11 = 1/2048` de la masse d'une case de glace pleine. **Le calcul** (vérifié à part, `verifier_unite.py`) : le dégradé de `rendu_hex` est `t = min(valeur, plein) · 1024 / plein` ; pour la neige `plein = 3 · 2^31` et `valeur = brut`, donc `t = floor(min(brut, 3 · 2^31) / (3 · 2^21))` ; avec `a = brut >> 21` et `3 · 2^31 = 3072 · 2^21`, **`t = floor(min(a, 3072) / 3)` exactement** (le plus grand des quotients emboîtés `floor(floor(x / 2^21) / 3) = floor(x / (3 · 2^21))`). **La couleur de l'image nette est donc une fonction de la masse exportée** : un test de correspondance exact est possible (V-V8-11). **Ce que le calcul corrige du brief** : `>> 21` n'est pas la seule unité qui le permet, c'est **la plus grossière** : `>> 20` (et plus fin) le permet aussi, avec des nombres deux fois plus grands (la frontière de couleur est à `3 · 2^21`, multiple de `2^21`) ; `>> 22`, `>> 23` ne le permettent pas (la frontière tombe au milieu d'une unité : 512 et 768 masses entre 0 et 4 000 dont l'intervalle change de couleur) ; **des millionièmes non plus** (la frontière `3/2048` vaut 1 464,84375 millionièmes). Une masse ne tient pas dans `u32 − 1` : inatteignable (il faudrait `c >= 2^21 = 2 097 152`, la masse totale d'une neige de la vitrine est au plus `ρ · 30 301 + 1 < 31 000`) ; elle serait ramenée à `u32::MAX − 1`.
- **L'ordre canonique** (celui de `Hexagone`), écrit dans la doc **par deux boucles et par une formule fermée** (`r` de `−R` à `R`, `q` de `max(−R, −R − r)` à `min(R, R − r)` ; `i = avant(r) + (q − max(−R, −R − r))`) et vérifié de trois façons (deux boucles, formule, `cases_avant` de `reseau.rs` réécrit en Python) pour les rayons 0 à 40 et 100 : le germe `(0, 0)` est la case 15 150 ; la première est `(0, −R)`, la dernière `(0, R)` (la rangée `r = R` va de `q = −R` à `0` : une première version de la doc disait `(−R, R)`, un test l'a corrigée).
- **La géométrie et le pixel** : celles de `rendu_hex` (le centre de `(q, r)` en `X = −(√3/2) r`, `Y = −(q + r/2)`, un bras vers le haut, `√3` jamais calculé : l'inverse rationnel `A/B`), **recopiées dans la doc** avec le calcul entier du pixel (`Qn, Rn, Sn`, l'arrondi cubique, la moyenne des échantillons) : la doc suffit à redessiner l'image nette à n'importe quelle résolution, pour n'importe quelle vue. Les entiers du calcul restent sous `2^52` pour la vue de la vitrine (69) et `cote × sur <= 4096` (calculé : 3,87 × 10^15 ; `2^53 = 9,0 × 10^15`) mais **pas pour une vue de 2047** (`|2 Rn|` de l'ordre de 8,3 × 10^16 : `BigInt` en JavaScript).
- **Ce que la lecture ne change pas** : ni l'état, ni le temps, ni l'empreinte, ni l'image d'un pixel par case, ni l'image nette (octet pour octet : `etape_v8_vitrine::lire_et_preparer_ne_changent_rien`).

### La conception (à relire : ce que l'écrivain a choisi)

- **L'instantané** : un champ de plus de l'état (`masses: Option<Vec<u32>>`), `None` à la construction de tout état (donc effacé par tout démarrage réussi), rempli par la préparation, **nulle part ailleurs**. **Jouer ne le change pas** (le brief le demande ; ce n'est pas le schéma de l'image nette, qui s'efface dès que l'état avance) : c'est ce qui permet de lire 30 301 masses sans que l'état avance entre deux lectures, et la page rappelle la préparation pour les masses du temps où elle est. La vitrine ne garde pas le temps de l'instantané (rien n'est exporté de plus : 34 exportations).
- **Deux constantes publiques** : `NEIGE_MASSE_DECALAGE = 21` et `NEIGE_MASSE_PLEIN = 3072` (`NEIGE_PLEIN >> 21`).
- **Aucun verrou de plus** ; `givre_neige_masse` est un `Option::get` sur le tampon ; aucune panique, pour aucun `i`.
- **L'ordre inversé est invisible** : tous les états de la vitrine ont les douze symétries de l'hexagone (le calcul est exactement symétrique) ; la rotation de 180° renverse l'ordre (`indice(−q, −r) = N − 1 − indice(q, r)`, vérifié) : un tampon lu à l'envers, transposé ou réfléchi donne les mêmes nombres. Aucun test ne peut le voir, et **aucune page non plus** ; ce qui se voit, c'est un décalage (d'une case), un mélange des rangées, une unité fausse.

### Le coût (mesuré)

Natif, `release`, ce poste, médiane de 21 mesures sur le jeu 6 à 412 pas (`mesures_v8.rs`, `mesures_v8_sortie.txt`) : une préparation **0,14 ms** ; **30 301 lectures de `givre_neige_masse` 0,35 ms** (chacune un accès au tampon sous le verrou) ; pour comparer, l'image nette `(384, 2)` préparée et lue pixel par pixel **13,7 ms**. **Le module sous Node 20 (mesuré par le pilote sur la VM de preuve, Linux, le module reconstruit avec le prototype) : une préparation 0,07 ms, 30 301 lectures 0,27 ms, l'image nette `(384, 2)` préparée et lue 28,6 ms.** Refait par le juge en natif (médiane de 31) : voir son rapport. La plus grande masse mesurée : **6 288** (c = 3,07, jeu 11) sur les dix-neuf jeux ; **12 696** (c = 6,2) sur 40 réglages libres (`ρ` 0 à 1, `β` 1 à 4, `κ` 0 à 0,1, `μ` 0 à 0,2) jusqu'à 1 200 pas : très loin de `2^27`.

### Ce que les tests de la page figent, et ce qu'ils ne figent plus (b)

Principe : **ne plus figer ce que la page écrit, figer ce qu'elle promet.** Les tests de la page des étapes 5, Z1, D3, V7 et G3 lisent maintenant **tous les fichiers du dossier de la page** (`docs/`, ou `GIVRE_DOCS` pour les pages d'essai) : `index.html` et ses scripts en ligne, les feuilles de style, tous les fichiers JavaScript, les polices en `data:` (rendues vides avant toute recherche), les images (pour le poids).

**Gardé (les promesses)** : les quarante-huit identifiants, **chacun une seule fois, dans `index.html`, à n'importe quelle place** (un tiroir, un `<aside>`, un `<dialog>`, un élément `hidden`) ; les phrases d'honnêteté (le mur est à nous, plus la neige de l'article, stades précoces, notre classement pas celui de l'article, les phrases du zinc et d'η) et les mots interdits (réaliste, fidèle, conforme à l'article…), cherchés dans **tout ce que la page écrit** (le texte visible de chaque HTML, les chaînes de tous les scripts, les SVG) ; aucune valeur publiée ni de `D` ; **aucun réglage d'un jeu nommé écrit** (les décimaux rares, y compris `θ = 0,005` de la figure 12 que la relecture de G3 avait trouvé oublié, et tout nom de réglage suivi d'un réglage d'un des dix-neuf jeux, valeurs balayées comprises) ; `lecture.js` pur (aucun `document`, aucun `window`), ses exportations déclarées, ses fonctions éprouvées sous Node ; aucun canvas qui montre un flocon ou une neige pixélisé (toutes les feuilles, tous les scripts) ; **les exportations** : tous les fichiers JavaScript n'emploient que des exportations du module et toutes celles d'avant V8 ; **rien ne se charge du dehors** (un `src`, le `href` d'un `<link>`, un `url(` ou un `@import`, `fetch(`, `new Worker(`, `importScripts(`, `import(` d'une adresse externe ; un lien `<a href="https://…">` et le `xmlns` d'un SVG passent) ; **un poids borné** (le code ≤ 384 Kio, une image ≤ 300 000 octets, toutes ≤ 600 000).

**Assoupli ou remplacé** (un tableau par test dans le rapport de l'écrivain) : `app_js_emploie_exactement_les_exportations_du_module` (tous les fichiers JS, les deux de V8 permises, jamais exigées) ; `la_page_n_a_aucune_ressource_externe` (ce qui charge) ; `la_page_ne_depasse_pas_200_ko` (le code, les images à part) ; `app_js_charge_le_module`, `app_js_anime_et_dessine_sur_le_canvas`, `app_js_emploie_lecture_js`, `app_js_est_du_javascript_valide`, `app_js_lit_l_empreinte_non_signee_et_rarement` (tous les fichiers) ; les identifiants et les phrases (dans l'élément ou écrites par un script ; le conteneur du zinc est n'importe quel élément) ; le canvas non pixélisé (toutes les feuilles, l'imbrication CSS, `classList` et `setAttribute` de nouveau permis, seul changer l'`id` d'un élément reste refusé ; `#vitrine` n'a plus à rester pixélisé) ; les réglages de l'image nette (ceux qu'un appel écrit en entier, ou les constantes **si elles existent**) ; `la_page_a_le_panneau_de_la_neige` (ni la sorte des éléments, ni l'état d'ouverture) ; `aucun_reglage_n_est_ecrit_dans_la_page` (tous les jeux, tous les fichiers, plusieurs appels de `givre_neige_demarrer` permis).

**Retiré, et que cette étape n'établit plus** (des comportements que le seul texte d'`app.js` ne peut pas prouver sans figer l'écriture ; **la vague qui suivra, quand l'architecture de la nouvelle page sera connue, les testera sous un faux navigateur avec un faux `Worker`**) : l'état suit le modèle démarré, pas les curseurs ; pas de résidu d'un modèle à l'autre (jamais deux images, jamais l'image d'avant) ; un refus du module est affiché (seul `texteRefusNeige` est exigé **appelé** quelque part) ; la neige se joue par lots sous un budget de temps, l'empreinte n'est calculée qu'à l'arrêt, le claquage est joué unité par unité, la courbe un amas par appel avec `setTimeout`, la mesure de D est à la demande (gestionnaire du clic) ; les curseurs relancent à `change` et non à `input` ; le curseur η relance et la valeur de η est lue dans le curseur ; `dessiner` choisit l'image selon le code et cache l'autre canvas (« sans négation ») ; l'image de la fin est plus fine que celle de l'animation et celle de l'animation a au moins 256 pixels ; le zinc est caché pour un autre modèle que la DLA ; le panneau de la neige, le curseur η et le bloc des mesures sont cachés à l'ouverture ; l'écriture exacte `if (neigeEnCours) {`… (le défaut que le juge de G3 n'avait pas pu fermer). Une page qui casserait l'un de ces comportements passe donc ces tests : **entre V8 et le test de la page rhabillée, elle n'est gardée que par sa revue.**

### Les pages d'essai (V-V8-40)

`tests/etape_v8/pages/` : une **page rhabillée** complète à la façon du guide (un tiroir, deux polices en `data:`, des liens `https://`, un SVG avec `xmlns`, une feuille de style à part avec une règle CSS imbriquée, un worker `new Worker(new URL("./calcul.js", import.meta.url))` qui emploie les trente-quatre exportations, des légendes écrites par un script, une image d'aperçu) qui passe les quarante-deux tests de la page, et `fautes.json` : **cinquante-trois pages fautives** (la page rhabillée avec une faute chacune : un identifiant manquant, en double, repris dans un second HTML ; une exportation inconnue, jamais employée, d'arité fausse ; un `<script src="https://…">`, un `@import`, un `fetch`, un `Worker`, un `<link>`, un `url()`, un `<img src="//…">` externes ; un mot interdit écrit par un script, dans le HTML, dans un SVG ; un réglage de la figure 12 écrit dans le worker, une valeur balayée, un réglage en millionièmes, les quatre réglages dans l'appel ; `image-rendering` sur la neige, sur tout canvas, imbriqué, par un script, par un attribut `style`, un canvas rebaptisé ; une phrase d'honnêteté retirée ou changée ; une valeur publiée ou `D = 1,7` écrits ; une image de 400 000 octets, trois de 250 000, du code de 400 Kio ; un `lecture.js` impur ; un côté impair, trop d'échantillons, une courbe hors bornes ; une page vide, un `lecture.js` absent…) dont **chacune échoue au test attendu** (une est sortie de la liste : « la mesure dans l'image », voir J9 ci-dessous ; il en reste 52, jouées avec celles du juge par `jouer_pages_juge.py`). Les tests lisent le dossier désigné par la variable d'environnement `GIVRE_DOCS` (un chemin absolu ou relatif à la racine du dépôt) **quand elle est définie et non vide** ; sinon `docs/` : le défaut n'est pas affaibli, et seul le dossier lu change (le module reste `docs/givre.wasm`).

### Ce que le juge a amendé (b)

Le juge a écrit ses propres pages (`tests/etape_v8/pages/juge-tiroir`, `juge-en-ligne`, `juge-modules` et `fautes-juge.json` : 4 pages qui doivent passer, dont une au poids du guide, et 54 pages fautives), d'autres architectures que `rhabillee/` : un `<dialog>` et un worker dans un sous-dossier avec **un seul gestionnaire de messages** ; **un seul gros script en ligne** ; des **modules ES éclatés**.
Elles ont trouvé des pages fautives qui passaient et des pages honnêtes qui échouaient ; les tests sont amendés (les lettres sont celles du rapport du juge) :

- **J1** `sans_donnees` ne vide que de vraies adresses `data:` (un type suivi de `;` ou `,`) : `{data:fetch("https://…")}` et `{data:m.givre_inconnue()}`, écrits en compact, n'étaient plus lus.
- **J2** un HTML se lit **sans ses commentaires** : un identifiant ou un canvas écrits seulement dans `<!-- … -->` comptaient ; une ancienne balise citée en commentaire était comptée deux fois.
- **J3** un attribut se lit **sans guillemets, en majuscules, avec des espaces autour du `=`** : `<img src=https://…>` et `<SCRIPT SRC="https://…">` chargeaient sans être vus.
- **J4** `<base href="https://…">` est une ressource externe (toutes les adresses relatives partiraient au-dehors).
- **J5** les textes se lisent **comme à l'écran** : les chaînes des scripts sans leurs échappements (`'conforme à l\'article'`, `r\u00e9aliste`), les entités HTML rendues (`r&eacute;aliste`), l'apostrophe typographique `’` et les espaces insécables normalisées ; **le texte d'un élément est tout son texte**, balises intérieures ôtées (une légende a un mot en romain, un lien : le guide), et non plus son premier nœud.
- **J6** les mots interdits et les valeurs de `D` se cherchent aussi dans **les attributs montrés ou partagés** (`content` d'un `<meta>`, `alt`, `title`, `aria-label`, `placeholder`, `label`) et dans **les chaînes des feuilles de style** (`content: "…"`).
- **J7** un décimal suivi d'une unité (`-0.025em`, l'approche du titre que le guide demande ; `0.4s`) n'est pas un réglage ; écrit seul (`opacity: 0.025`), il le reste.
- **J8** une comparaison d'`id` (`message.id === attendu`) ou le numéro d'une requête d'un worker ne sont plus refusés ; reste refusé : `setAttribute("id", …)` et toute affectation `.id = …` qui nomme `vitrine`.
- **J9** le test « la mesure ne se fait pas à chaque image » lisait le corps d'une fonction : il refusait le gestionnaire de messages d'un worker (qui avance **et** mesure, selon le message) et laissait passer la même chose en fonction fléchée ; il devient `la_page_appelle_la_mesure_sans_argument`, et « la mesure est à la demande » rejoint ce que cette étape n'établit plus.
- **J10** un fichier de 0 octet dans le dossier de la page est un échec ; **J11** l'import de `lecture.js` peut être nommé, d'espace de noms (`import * as lecture`) ou dynamique (`await import(…)`) ; **J13** un littéral d'expression régulière (`/"/g`) ne trompe plus la lecture des scripts ;
  **J14** (demandé par le pilote après la VM) le test de Node lit la masse **avant toute préparation** après `givre_demarrer` d'un autre modèle (la faute « `givre_demarrer` garde l'instantané » lui échappait) ; **J16** un réglage écrit dans une phrase et suivi d'une virgule ou d'un point (« vapeur ρ = 0,8, seuil β ») n'était pas lu comme un nombre ; **J15** un test de plus : la préparation des masses ne touche pas à la mesure gardée d'un amas (un mutant du juge survivait).

**Un piège pour la page, que les tests gardent** : la ligne 1 de la légende du guide (« vapeur ρ = 0,8, seuil β = 1,9 ») ne s'écrit pas en dur dans un script : `ρ` se lit dans le module comme `β` (`formaterReglage`) ; la légende de la planche « (ρ = 0,8) », écrite dans le HTML, passe.

### Le double régime

Un assouplissement qui accepte **plus** que l'ancien test (et passe sur la page d'aujourd'hui) **remplace l'ancien tout de suite** : la session de site peut déposer sa page dès que ces tests sont fusionnés. **Seul le compte des exportations passe par `etape-v8`** : avec elle, `docs/givre.wasm` doit exporter exactement les trente-quatre fonctions ; sans elle, les trente-deux (l'état d'avant) ou les trente-quatre ; la page peut employer les deux de V8 ou non, dans les deux régimes.

### Ce qui est prouvé et comment

Les masses sont comparées, **pour tout `i`** (30 301 cases), à `valeurs_du_cristal >> 21` de la bibliothèque (dix-neuf jeux × trois instants, douze réglages tirés × trois instants, un jeu jusqu'au bout, une neige arrêtée au mur) ; les règles de l'instantané (jouer, démarrer, refuser, lire, préparer sans neige) et les bornes de `i` ; un petit modèle de la doc suit 800 appels tirés ; les modèles 0 à 7 et leurs empreintes n'ont pas bougé (avec des préparations entre les étapes) ; **un rastériseur écrit d'après la doc seule** (Rust `i64` et JavaScript `BigInt`) redonne, octet pour octet, `givre_nette_pixel` pour huit états et quatre résolutions, et `rendre` pour d'autres vues ; la couleur est une fonction de la masse pour chaque masse de 0 à 3 200. Le module reconstruit est lu par Node (`masses-wasm.mjs`, sept cas) : le script a été éprouvé sous un **faux module qui change d'état** (onze fautes, toutes vues) avant d'être joué sur le vrai module par le pilote.

### Références

Aucune valeur publiée n'est testée (la masse de chaque case n'est pas dans l'article : G1 et G2). Sources : la doc de `src/vitrine.rs`, `Neige::valeurs_du_cristal` (G1), `rendu_hex` (G1 et V7).

### Ce que cette étape n'établit pas

- **Que la page marche dans un navigateur** : ni les workers, ni le tiroir, ni le dessin ; seul le texte de la page, `lecture.js` sous Node et le module sous Node (une fois reconstruit) sont éprouvés.
- **Un ordre de lecture qui serait une symétrie de l'hexagone** (inversé, transposé, réfléchi : mêmes nombres, voir plus haut).
- **Les comportements retirés ci-dessus** (l'état suit le modèle démarré, pas de résidu, un refus affiché, la boucle qui ne fige pas, `dessiner`…).
- **Qu'un réglage écrit sous une autre forme (une fraction, `4e-1`, un produit) soit vu**, ni qu'un réglage commun avec une constante de dessin (`0.5`, `0.05`, `0.1`) le soit hors d'un nom de réglage devant un `:` ou un `=` ; **qu'une adresse composée** (`"https:" + "//…"`) **soit vue** ; un `${…}` d'un gabarit n'est pas analysé (le gabarit va jusqu'à l'accent grave suivant) ; **qu'un canvas reçoive l'`id` `vitrine` par une valeur calculée** (`el.id = nom`) ; **que `#vitrine`, qui peut rester pixélisé, ne montre pas une neige** (aucun test ne sait quel canvas montre quoi) ; qu'un mot interdit affiché par une image, ou composé par morceaux, soit vu ; qu'une ressource chargée par `setAttribute("src", …)` ou par une adresse tenue dans une variable le soit.
- **Que le budget soit juste** : 384 Kio pour le code est un choix (le brief disait 320 Kio ; le guide liste huit fontes (Inter 400/500/600/700, JetBrains Mono 400/500, EB Garamond italique 400/500) d'environ 25 Ko, en `data:` : en base64, quatre pèsent 133 000 octets et huit 267 000 ; avec les 55 606 octets de la page d'aujourd'hui et des workers, huit fontes font de l'ordre de 350 000 octets, plus que 320 Kio = 327 680 octets : 384 Kio = 393 216 octets laisse de la marge ; **mesuré à part : rien**, les fontes ne sont pas dans le dépôt, ces chiffres sont ceux du guide) ; 300 000 octets par image et 600 000 en tout sont ceux du brief.
- **Les trois identifiants que la page garde sans que les tests les exigent** (`valeur-vitesse`, `mesures`, `etat`) : ils ne sont pas dans la liste (aucun test ne les demandait).

## Étape P1 : le front droit du champ de phase, en 1D (le flottant contre la virgule fixe, et la règle des nombres)

P1 ouvre le métal par champ de phase (P1 à P4). Avant la dendrite (P2), elle répond à une question : dans le cas le plus simple, un front
de solidification droit en 1D, le calcul en `f64` retrouve-t-il les solutions exactes aussi bien que la virgule fixe, sans perdre le
déterminisme ni la symétrie ? Le module `src/phase.rs` calcule le même schéma deux fois (`Front1d` en `f64`, `Front1dFixe` en `Fixe`
Q31.32) et une diffusion 2D (`Diffusion2d`) qui sert de preuve à la règle des nombres.

### Le modèle

Karma et Rappel, Phys. Rev. E 57, 4323 (1998), dans la forme sans anisotropie : `τ ∂φ/∂t = W² ∂²φ/∂x² + φ - φ³ - λ u (1 - φ²)²`,
`∂u/∂t = D ∂²u/∂x² + ½ ∂φ/∂t`, `φ = +1` solide, `-1` liquide, `u` la température sans dimension (`u < 0` : surfondu). Profil au repos :
`φ0 = -tanh(x / (W√2))`. Interface mince : `d0 = a1 W / λ`, `β = a1 (τ / (λ W) - a2 W / D)`, `a1 = 5√2/8`, `a2 = 47/75`. L'article de 1998
n'a pas pu être ouvert ; les équations ont été lues dans Karma et Rappel 1999 (arXiv cond-mat/9902017, éq. 41 et 42), les formules de
l'interface mince dans Karma 2001 (arXiv cond-mat/0103289, éq. 5 et 6, « identiques à celles de Karma et Rappel ») et dans Kim, Provatas,
Goldenfeld et Dantzig (arXiv cond-mat/9810189, table 1 : `a1 = 5/(4√2)`, `a2 = 47/75`) ; `a1` et `a2` ont été recalculés par leurs
intégrales. Le schéma est explicite : laplacien à trois points, Euler, bords sans flux, **tout l'ordre des opérations est dans la doc de
`src/phase.rs`** (un simulateur naïf dans les tests et un second prototype écrit d'après la seule doc donnent les mêmes bits).

### Les trois cas exacts, et ce qu'on mesure (valeurs : `references/etape-p1-valeurs.md`)

| Cas | Ce qu'on compare | Écart observé (`f64` ; `Fixe` le suit à 6e-6 près au pire) |
|---|---|---|
| 1. front au repos (`u = 0`, `W = 1,25`) | `max |φ - φ0|` | `dx` 1 ; 0,5 ; 0,25 ; 0,125 : 1,668e-2 ; 4,375e-3 ; 1,119e-3 ; 2,815e-4 (ordre 2 : rapports 3,8 ; 3,9 ; 4,0) |
| 2. front poussé (`u = -Δ` gelé) | `v / v_exacte - 1`, `v_exacte` la vitesse de l'onde progressive du modèle, calculée à part à tout ordre en `λΔ` | `dx` 0,5 ; 0,25 ; 0,125 : -8,2e-3 ; -2,0e-3 ; -5,1e-4 (`λΔ = 0,1`) et -1,86e-2 ; -4,7e-3 ; -1,16e-3 (`λΔ = 1`) : ordre 2 (rapports 3,8 à 4,1) |
| 3. front de Neumann (`β = 0`, `λ = D τ / (a2 W²) = 4,787`, `τ = 2 W²`) | `X / (2k√(D t)) - 1` | `Δ` = 0,25 ; 0,5 ; 0,75 (`k` = 0,168 999 042 462 ; 0,432 751 599 366 ; 0,971 850 282 583) : -1,9e-4 ; +2,9e-4 ; +1,19e-2 à `W` = 1, `dx` = 0,25 ; +1,4e-3 à `Δ` = 0,75, `W` = 0,5 |

Le cas 2 : la formule de l'article, `v = λ Δ W / (a1 τ)`, est le premier ordre en `λΔ` ; la vitesse exacte s'en écarte de `-0,144 (λΔ)²`
aux petits `λΔ` (-0,14 % à 0,1 ; -1,2 % à 0,3 ; -9,8 % à 1). Le cas 3 n'est exact que dans la limite de l'interface mince : son écart ne
vient ni de `dx` ni de `dt`, il grandit avec `λ` et avec la vitesse du front (`τ V / W`), et diminue avec `W` à `λ` fixé (à `Δ` = 0,75 :
+2,8 % à `W` = 2, +0,9 % à `W` = 1, +0,14 % à `W` = 0,5). À `τ` fixé, diviser `W` par 2 multiplie `λ` par 4 et l'écart par 6 (+5,9 % à
`W` = 0,5, `τ` = 2) : c'est le piège à éviter en P2 (`τ` suit `W²`). Ce n'est pas un défaut du flottant ni de la virgule fixe : ils donnent
la même chose.

### Flottant contre virgule fixe (la mesure qui décide, sans que le banc ait décidé)

- **Précision** : sur ces trois cas, à `dt/τ` de 1e-2 à 1e-3, `Fixe` et `f64` s'accordent à 1e-9 – 3e-8 (repos, front poussé) et à 6e-6
  (Neumann), loin sous l'erreur de discrétisation (3e-4 à 2e-2). L'écart `Fixe` - `f64` croît **comme `1/dt`** : au repos, `dx = 0,25`, il
  vaut 8,3e-9 (`dt/τ` = 9,8e-3), 9,6e-8 (9,8e-4), 9,7e-7 (9,8e-5) et 9,8e-6 (9,8e-6), soit 1 % de l'erreur de discrétisation (1,12e-3) au
  pas le plus fin : l'arrondi de chaque incrément (au pas de `2^-32` ≈ 2,3e-10) s'accumule.
- **Symétrie** : `f64` écrit par paires garde le miroir (pair et impair) au bit près sur 2000 pas ; `Fixe` garde le miroir pair mais
  **pas le miroir impair** (`φ → -φ`) dès que `u` est joué : son produit arrondit les demi-cas vers +∞. La symétrie d'une dendrite (un
  miroir sans changement de signe) n'est pas touchée.
- **Division** : `Fixe` n'a pas de division de deux `Fixe` (seulement `rapport(i64, i64)` et `div_entier`) : il faudrait l'écrire en
  `i128` pour la `1/|∇φ|⁴` de l'anisotropie de P2. Ce schéma n'en a pas besoin : `W²/dx²`, `D dt/dx²`, `dt/τ` sont calculées une fois en
  `f64` puis converties.
- **Débordement** : `Fixe` déborde hors de `[-2^31, 2^31[` ; la bibliothèque rend `Err(Debordement)` au lieu de paniquer. `W²/dx²` et `λ`
  sont limités à `2^20`.
- **Coût** : le même schéma, profil de test (`opt-level = 3`, débordements vérifiés), un PC Windows, une exécution : `Fixe` coûte 2,8 à
  4,3 fois `f64` (repos `dx` = 0,125 : 35 ms contre 116 ms ; Neumann `dx` = 0,25 : 0,16 s contre 0,68 s).

### La règle des nombres, et l'essai 2D (la preuve du changement d'`AGENTS.md`)

La diffusion `∂c/∂t = ∇²c`, cinq points, `f64`, bord sans flux, depuis des graines aux huit symétries du carré (des flottants aux
mantisses pleines) : écrite par paires, `(e + o) + (n + s)`, l'état garde les huit symétries **au bit près** à chaque pas (tests : cinq
tailles, six graines, 300 pas ; mesure du juge : 2200 couples de graine, taille et pas de diffusion, aucun défaut). Écrite sans paires :
`((e + o) + n) + s` perd dès le pas 1 six symétries sur sept (elle garde le miroir est-ouest, qui n'échange que les deux opérandes du
premier `+`) ; `(e + n) + (o + s)` (des paires qui ne sont pas des opposées) en perd quatre ; `((e + n) + o) + s` les perd toutes. Pour
information (pas un test gelé) : le pas isotrope complet `(φ, u)` en 2D, écrit par paires, garde les huit symétries au bit près (40
germes, 600 pas) ; écrit sans paires, il les perd au pas 1. Trois limites de la règle, mesurées :

- une **constante** commune à deux directions doit être calculée une seule fois : `k (e + o - 2c) + k' (n + s - 2c)` avec `k'` égal à `k`
  à un arrondi près perd les rotations dès le pas 1, bien que chaque somme soit « par paires » ; c'est le test au bit près, seconde
  condition de la règle, qui l'attrape ;
- un terme placé **entre** deux paires les défait : `((e + o) - 4c) + (n + s)` perd les rotations (la règle l'interdit déjà : `e + o` et
  `n + s` ne sont plus les deux opérandes d'un même `+`) ;
- une symétrie qui **change le signe** a ses points fixes à zéro : `+0.0` et son image `-0.0` sont égaux mais n'ont pas les mêmes bits
  (le miroir impair en 1D avec un nombre impair de cases). Une dendrite n'a pas de symétrie de ce genre.

### La stabilité

`verifier` refuse `dt > dt_max = min(dx²/(2D), τ dx²/(2W² + dx²))` : la borne linéaire de chaque équation prise seule. **Elle est
nécessaire, pas suffisante.** Mesuré sur 3000 réglages tirés : à `dt = dt_max`, 28 % explosent (5 % même pour `λ max|u| < 0,5`) ; à
`dt_max / 2`, aucun pour `λ max|u| < 2`, 19 % au-delà ; à la moitié de la borne couplée
`min(dt_max, 2τ / (4W²/dx² + 2 + 1,54 λ max|u|), 1 / (2D/dx² + λ/(4τ)))`, aucun. Le modèle lui-même borne `λ|u|` : pour `u < 0`, le
solide `φ = 1` n'est stable que jusqu'à `φ ≈ 1 + 1/(2 λ|u|)`. Une explosion rend `Err(Debordement)`, jamais une panique.

### Ce que cela n'établit pas

- Rien sur la 2D de `(φ, u)` au-delà de l'essai d'information (non gelé) : la dendrite et l'anisotropie (P2, P3), la vitesse de pointe
  de Kim et coll. (P2) ; la page (P4) ; un maillage qui s'affine.
- L'accord avec l'article de 1998 lui-même (non ouvert : ses formules sont lues dans trois articles qui le reprennent) ; le résultat de
  Carslaw et Jaeger (non ouvert : la solution de Neumann est dérivée à la main et vérifiée par ses résidus).
- Le cas 3 hors de sa zone : un `λ` plus grand, un `Δ` plus proche de 1, la limite `W → 0` (deux valeurs de `W` seulement) ; sa
  tolérance à `Δ` = 0,75 est le reste de l'interface mince, mesuré, pas une borne démontrée.
- Une borne de stabilité suffisante : la zone sûre est mesurée (3000 réglages), pas démontrée ; `verifier` accepte des pas qui explosent.
- La convergence en `dt` (aucun test ne fait varier `dt` pour un même `dx` ; mesuré une fois : l'erreur en `dt` est un tiers de l'écart
  du cas 2 à `λΔ = 1`).
- La symétrie de `Fixe` pour un changement de signe : perdue (mesuré, et montré à la main sur un demi-cas).
- Le déterminisme hors de Linux et Windows sur x86-64 : les empreintes viennent d'un calcul en rationnels exacts (la définition de
  l'IEEE 754) et le code n'emploie que `+ - * /` ; wasm suit la même norme mais n'a pas été rejoué pour ce module (il n'est pas dans la
  page), et une cible sans SSE2 (x87) arrondirait autrement.
- Que le flottant « suffit » pour P2 : rien ne dit ce qui arrive avec l'anisotropie (une division par `|∇φ|⁴`, des dérivées croisées,
  leur écriture par paires) ; P1 dit seulement qu'en 1D il retrouve les solutions exactes aussi bien que `Fixe`, plus vite, et que
  l'écriture par paires garde les symétries d'un pas isotrope.

## Étape P2 : la dendrite 2D du champ de phase (l'anisotropie, les huit symétries au bit près, et une vitesse de pointe non atteinte)

P2 pose la dendrite à quatre bras d'un métal pur en 2D : le champ de phase de Karma et Rappel avec l'anisotropie d'ordre 4, en `f64`
seul, sur une grille carrée uniforme. La question était : ce calcul, écrit par paires, retrouve-t-il la vitesse de pointe que donne la
théorie, sans perdre le déterminisme ni les huit symétries du carré ? **La réponse est en deux parties** : les symétries et le
déterminisme tiennent au bit près, par des tests ; à `d0 = 0,5`, la vitesse de pointe publiée n'est **pas** atteinte (−13 % et −6 % aux deux
pas de grille mesurés, des repères hors des tests), et aucun test ne la fige. Chaque phrase ci-dessous nomme le test qui la tient (`tests/etape_p2_*.rs`) ; ce qui est
mesuré hors des tests est dit « repère ». Valeurs et sources : `references/etape-p2-valeurs.md`.

### Le modèle

`src/dendrite.rs` calcule, en différences finies explicites (Euler, un pas ne lit que l'ancien état, bords sans flux), le modèle dans la
forme de Kim, Provatas, Goldenfeld et Dantzig (Phys. Rev. E 59, R2546, 1999, arXiv cond-mat/9810189 : équations 4 à 6, table I modèle 2,
lues) : `τ(n) ∂φ/∂t = ∇·(W(n)² ∇φ) + ∂x(|∇φ|² W ∂W/∂φx) + ∂y(|∇φ|² W ∂W/∂φy) + φ − φ³ − λ u (1 − φ²)²`, `∂u/∂t = D ∇²u + ½ ∂φ/∂t`,
`W = W0 a(n)`, `τ = τ0 a(n)²`, `a(n) = 1 + ε cos 4θ`. L'article de Karma et Rappel (Phys. Rev. E 57, 4323, 1998) n'a pas pu être ouvert.
Le schéma est écrit à la lettre dans la doc du module (des flux aux faces des cases, un facteur `H` commun aux deux directions, une
garde là où le gradient s'annule). La bibliothèque donne exactement les bits d'un simulateur naïf écrit dans les tests d'après cette
doc, sur 24 tirages de réglages, de tailles et d'états, 1 à 300 pas, `u` gelé ou joué (`dendrite_egale_au_naif_bit_pour_bit`), et au
seuil exact de la garde (`la_garde_au_seuil_exact`) ; un pas isotrope sur 3 × 3 cases est retrouvé en rationnels exacts
(`un_pas_isotrope_a_la_main`), le facteur `H` aussi (`facteur_h_a_la_main`) ; la graine ronde est celle de la doc
(`graine_ronde_egale_a_la_graine_a_la_main`) ; `λ = a1 W0/d0` et `τ0 = λ a2 W0²/D` (cinétique nulle) sont calculés à la main
(`capillarite_a_la_main`). Douze empreintes d'état viennent de deux codes Python écrits d'après la doc, sans donnée de Rust
(`empreinte_des_scenarios`, `empreinte_des_scenarios_du_juge`) ; l'écriture canonique est recalculée octet par octet
(`ecriture_canonique_a_la_main`).

### Les huit symétries du carré, au bit près

Chaque somme ou produit que l'une des huit symétries échange est écrit par paires, et chaque constante est calculée une seule fois
(`AGENTS.md`, règle 2). Depuis un état à huit symétries, de côté pair ou impair (6, 7, 12, 17), `ε` = 0 ; 0,05 ; 0,0665,
`u` joué (et gelé à `ε` = 0,05), l'état est symétrique au bit près à chacun des neuf relevés, de 1 à 2000 pas
(`huit_symetries_exactes_depuis_un_etat_tire`), et depuis la graine ronde (côtés 10, 13, 24, `ε` = 0,05, `u` joué) au bout de 800 pas
(`huit_symetries_exactes_sur_la_graine_ronde`). Sans ces écritures, la symétrie se perd : une somme de `u` en chaîne, un gradient
transverse en chaîne, une constante écrite sous deux formes ou une mise à jour en place la perdent sur chacun des huit départs tirés
(côtés 8 et 9), en 100 pas au plus (`sans_paires_perd_les_symetries`).
Depuis un état symétrique, le quart de domaine calculé seul est, au bit près, le quart du domaine entier de côté double (graine
ronde jusqu'à 800 pas, états tirés jusqu'à 500 : `le_quart_est_le_quart_du_domaine_entier`).
Repère hors des tests : 6000 couples tirés (côté de 3 à 33, pair ou impair) et 2000 quarts, sans un écart.

### Le front droit d'axe retrouve la vitesse exacte de P1

Un état qui ne dépend que de `x`, à `u` gelé, le reste (toutes les lignes égales au bit près à la fin de la mesure), et sa vitesse est
celle de l'onde progressive du modèle 1D de P1 avec `W = W0 (1 + ε)` et `τ = τ0 (1 + ε)²` (les termes croisés s'annulent quand
`φy = 0`), à l'ordre 2 en `dx` (avec `dt` = la borne, qui suit `dx²`) : l'écart
relatif passe de −7,6e-3 à −1,9e-3 de `dx` = 0,5 à 0,25 pour `λΔ` = 0,1, et de −1,2e-2 à −3,0e-3 pour `λΔ` = 1, soit un rapport de 4,0
(`front_droit_d_axe_a_la_vitesse_exacte_de_p1`). En diagonale, l'écart à la vitesse continue (`1 − ε`) est de −2,5e-4 et −3,6e-3 à
`dx` = 0,5 : un repère de l'anisotropie de la grille, pas une valeur exacte (`repere_du_front_en_diagonale`, une régression de notre code).

### La stabilité : refuser plus tôt

Un pas de temps au-delà d'une borne écrite dans la doc (la diffusion 2D de `u`, celle de `φ` avec l'anisotropie, la relaxation, le
couplage `λ U`, le tout divisé par deux) est refusé avant tout calcul (`borne_de_pas_a_la_main`, `graine_ronde_refus_et_ordre`). Ce que
cette borne garantit est **mesuré, pas démontré** : à `dt` = la borne, sur 80 réglages tirés × six familles d'états, 1500 pas, aucune
erreur, et, relevé tous les 100 pas, `|φ|` ne dépasse pas `max(1, |φ| de départ)` de plus de `1e-12`
(`la_zone_sure_sans_erreur_ni_derive`, une régression de notre code ; repère hors du test : 0 exactement, relevé à chaque pas). Repères
hors des tests, sur une plage plus large (`λ` jusqu'à 20, `U` jusqu'à 3, `dx` de 0,15 à 2,5, huit familles) : aucune divergence sur 51 200
états à `dt` = la borne, aucune sur 25 600 à 1,1 fois la borne, 8 à 1,25 fois, 273 à 1,5 fois, 1602 à 2 fois ; **le facteur ½ n'est donc
pas un facteur 2 de réserve**, la réserve mesurée est entre 10 % et 25 %. En marche, `avancer` rend une erreur, sans panique et avec
l'état d'avant le pas fautif, dès qu'une valeur n'est plus finie ou que `|φ|` dépasse `1 + 0,001`
(`un_pas_qui_franchit_la_marge_est_refuse_avec_l_etat_d_avant`, `reglages_demesures_sans_panique`). Un état accepté n'est pas pour autant à l'abri : des réglages ou des
valeurs démesurés mais finis peuvent être acceptés puis refusés au premier pas (le même test). Les refus et leur ordre sont
affirmés, deux règles fausses à la fois (`reglages_refuses_et_leur_ordre`, `etats_de_depart_refuses_et_leur_ordre`,
`graine_ronde_refus_et_ordre`).

### La pointe : ce que le calcul fait, et l'écart à la théorie, tel quel

**Ce que les tests tiennent.** La position de la pointe d'une graine ronde de rayon 15 (réglages de la table II de Kim et coll. :
`Δ = 0,65`, `d0 = 0,5`, `D = 1`, `ε = 0,05`), à `t = 50`, vaut 25,5017 ; 25,7734 ; 25,8301 pour `dx` = 0,8 ; 0,4 ; 0,2 : le rapport des
écarts est 4,8 (le test exige de 4,0 à 5,6 ; l'ordre 2 donne 4, l'ordre 1 donne 2), ce qui est compatible avec une convergence d'ordre 2
quand `dx` et `dt` s'affinent ensemble ; doubler le domaine déplace la pointe de moins de `1e-4`, et diviser `dt` par deux de moins de
4 % des écarts de grille (l'erreur entière du pas de temps, d'ordre 1, en vaut environ le double : un repère hors des tests) (`la_pointe_converge_a_l_ordre_2_sans_reproduire_la_theorie`, une régression de notre code). **Ce test décrit
le calcul ; il ne reproduit pas la théorie.** Repère hors des tests : à `t = 30`, avec un quatrième pas de grille (0,1), les rapports
sont 5,3 puis 3,9.

**Ce que les tests ne tiennent pas : la vitesse de pointe.** La valeur publiée est `Ṽ = V d0/D = 0,0469` à `Δ = 0,65` (Kim et coll.,
table II, page 3 : la vitesse prédite par la théorie de la solvabilité, pas une vitesse simulée). Ce schéma, en régime établi (`t` de 1200
à 1500 à `dx` = 0,8, de 1000 à 1400 à 0,4, où elle baisse encore de 0,2 %), avec `dt` = la borne, donne **0,0408 à `dx` = 0,8** (le même chiffre dans un quart de 200 et de 400) et **0,0440 à `dx` = 0,4**,
soit **−13 % et −6 %** ; une extrapolation d'ordre 2 de ces deux points donne ≈ 0,0450 (≈ −4 %), ce qui est un calcul et non une mesure.
La vitesse bouge donc encore de 8 % quand la grille s'affine de 0,8 à 0,4 : **ce n'est pas une reproduction**. Ce sont des repères
mesurés hors des tests (31 s à `dx` = 0,8, environ 8 minutes à 0,4, non mesuré à 0,2) : aucun test, aucune empreinte, aucune tolérance
ne porte sur une vitesse de pointe.

**La cause : probable, non établie.** À `d0 = 0,5`, l'article lui-même met en garde. La légende de sa figure 2 (page 3 : `Δ = 0,65`,
`d0 = 0,5`) dit : « When IPe is too large the different models do not exhibit universal behavior. » Cette phrase porte sur l'accord
entre cinq modèles de champ de phase, pas sur la valeur de la théorie ; le corps du texte y voit le signe que, à ce `d0`, les équations
ne travaillent pas dans la limite de l'interface nette (« sharp interface limit »), et retrouve l'accord entre modèles à `d0 = 1,5`. Notre écart peut donc venir de
là, de l'erreur de grille qui reste à `dx` = 0,4, ou des deux : rien ici ne les sépare.

**Repère à `d0 = 1,5`** (mesuré hors des tests, le 15/11, sur `main` `627950c` ; `src/dendrite.rs` n'a pas changé depuis). Les réglages
de la dernière ligne de la table II de Kim et coll. (`Δ = 0,65`, `d0 = 1,5`, `D = 2`, `W0 = 1`, `ε = 0,05`, d'où `λ = 0,58926` et
`τ0 = 0,18464` ; la valeur publiée est la même, 0,0469), la graine ronde de rayon 15 dans un quart de 600 de côté (750 cases au pas
0,8), `u` joué, `dt = 100 / ceil(100 / borne)` (la borne vaut 7,13e-3) : `Ṽ` vaut **0,0450** en moyenne de `t = 5500` à 6000 (0,0454
de 5000 à 5500), soit **−4 %**, contre −13 % à `d0 = 0,5` au même pas de grille (0,0408). **Le régime n'est pas établi** : `Ṽ` baisse
encore (sur les 100 de temps qui précèdent : 0,0573 à `t = 1000`, 0,0485 à 3000, 0,0448 à 6000), et sa valeur finale à ce pas n'est
pas connue ; un seul pas de grille est mesuré (0,4 ne l'est pas). Un quart de 400 donne la même pointe à `1e-5` près jusqu'à
`t ≈ 2700`, puis ralentit (−0,7 % sur `Ṽ` à `t = 4000`) ; à `t = 6000`, la pointe du quart de 600 est à 154 de son bord, plus
près que celle du quart de 400 quand elle a commencé à s'en écarter (165 à 159 du bord, de `t = 2600` à 2700) : un effet du mur
sur la fenêtre de 5500 à 6000 n'est donc pas exclu (il ralentirait la pointe, sans la rapprocher de 0,0469) ;
`max |φ| − 1` est resté nul aux relevés. Ce repère va dans le sens de la réserve de Kim et coll., **sans l'établir** : à `d0 = 1,5`, la grille résout aussi
mieux la longueur capillaire (`dx / d0` = 0,53 contre 1,6), ce qui suffirait seul à rapprocher la valeur. (Le ≈ 0,0450 extrapolé plus
haut à `d0 = 0,5` est un autre chiffre : un calcul sur un autre réglage, pas une mesure.)

**Les deux autres valeurs publiées.** `Δ = 0,55` (publié 0,0170) : 0,0165 à `t = 3000`, `dx` = 0,8, encore en baisse : un repère non
établi. `Δ = 0,45` (publié 0,00545) : non mesuré (au moins 1250 cases de côté à `dx` = 0,8).

### Ce que cela n'établit pas

- **La vitesse de pointe de la théorie** : non atteinte à `d0 = 0,5` (−13 % et −6 %) ; à `d0 = 1,5`, un seul repère, au pas 0,8 et en
  régime non établi (−4 %, plus haut) ; `Δ = 0,55` n'est pas établi, `Δ = 0,45` n'est pas mesuré.
- La forme de la pointe (son rayon, la constante de sélection), la ramification, le bruit et les branches latérales.
- Le maillage qui s'affine : la grille est uniforme ; la convergence n'est mesurée que jusqu'à `dx` = 0,2 (0,1 une fois, hors des tests),
  et seulement en temps court.
- La convergence en `dt` seul (ordre 1, mesurée une fois) ; un autre rayon de graine, un autre `ε` que 0,05 pour la pointe.
- Une borne de stabilité démontrée : la zone sûre est mesurée, à l'égalité `dt` = la borne ; au-delà, rien n'est promis, et la réserve
  est mince.
- L'accord avec l'article de Karma et Rappel de 1998 lui-même (non ouvert).
- La 3D ; l'anisotropie variable (P3) ; la page (P4) ; wasm (le module n'est pas dans la page ; non rejoué en wasm).
- La justesse physique des empreintes : elles montrent que des codes écrits séparément d'après la doc en tirent les mêmes bits (une
  lecture commune, pas la preuve qu'il n'y en a qu'une), pas que le modèle est juste.

## Étape P3 : la pointe selon l'anisotropie (la même dendrite, plus ou moins effilée ; un sens de variation sur notre modèle, pas une reproduction)

P3 regarde la dendrite de P2 selon l'anisotropie `ε` : quand `ε` monte, la pointe va-t-elle plus vite et s'effile-t-elle ? Le module
`src/pointe.rs` mesure la pointe d'un quart : le contour `φ = 0` ligne par ligne, le rayon par une parabole ajustée, la vitesse entre
deux mesures, la constante de sélection `σ* = 2 d0 D / (ρ² V)`. Il lit la dendrite par son API publique et ne change rien à
`src/dendrite.rs`. **La réponse** : oui, sur notre modèle, en temps court et à deux pas de grille, l'ordre est strict et l'écart entre
deux `ε` voisins dépasse nettement l'écart entre les grilles (un test) ; en régime établi, pour `ε` de 0,04 à 0,0665, le même sens se lit sur
des repères mesurés hors des tests. Aucune valeur publiée en 2D n'a été lue : aucun chiffre n'est comparé à une source. Chaque phrase ci-dessous nomme le
test qui la tient (`tests/etape_p3_*.rs`) ; ce qui est mesuré hors des tests est dit « repère ». Valeurs et sources :
`references/etape-p3-valeurs.md`.

### La mesure, à la lettre

Le contour est l'interpolation de `position_pointe` appliquée à chaque ligne (le plus petit `j` avec `φ[i][j] > 0` et `φ[i][j+1] <= 0`) ;
sa ligne 0 est la position de la pointe, au bit près (`contour_a_la_main`). Le rayon : les lignes consécutives depuis l'axe dont le
croisement est à au plus `profondeur` derrière la pointe (la première qui manque arrête la liste), placées au CENTRE de leurs cases
(`y = (i + 0,5) dx`), puis la parabole `x = sommet - y² / (2 ρ)` des moindres carrés, dans un ordre d'opérations écrit dans la doc
(`parabole_a_la_main`, `la_regle_des_lignes`, `rayon_sur_une_parabole_exacte` : 8 lignes et `(10, 4)` exactement sur une parabole dyadique). La profondeur est
une longueur : elle retient à peu près la même portion de la pointe à tous les pas de grille, et la liste consécutive est faite pour s'arrêter
avant l'autre bras. Le rayon mesuré en
dépend, parce qu'une pointe n'est pas une parabole loin du sommet : sur un cercle de rayon 8, la parabole des moindres carrés a pour
rayon 7,56 ; 7,10 ; 6,37 aux profondeurs 1, 2, 4 (`rayon_sur_un_cercle`, valeurs calculées hors de Rust en décimal). Le test du sens, celui de la stabilité et les
repères emploient la profondeur 2. La vitesse est l'avance de la position entre deux mesures divisée par le temps écoulé, `σ*` la
formule ci-dessus (`vitesse_a_la_main`, `selection_a_la_main`). Les refus ont un ordre écrit et ne paniquent pas
(`parabole_refus_et_ordre`, `mesure_refus_et_ordre`, `vitesse_et_selection_refus_et_ordre`). Sur 16 dendrites tirées (six relevés, six
profondeurs), le module donne exactement les bits d'une mesure naïve écrite dans les tests d'après sa doc (`mesure_egale_au_naif_bit_pour_bit`) ;
dix fautes plausibles de la mesure (`y` au bord de la case, la pointe lue sur la ligne 1, la profondeur stricte, la règle sans arrêt, le
dernier croisement, les sommes brutes, le signe de la parabole, `ρ` pour `ρ²`, la vitesse du sommet, l'interpolation par la droite) sont
vues, chacune par les cas à la main ou par les bits (`la_table_des_fautes_en_entier`). Repère hors des tests : un second code, écrit
d'après la seule doc sous une autre forme, passe tous les tests du premier coup.

### Le sens de variation, en temps court (le test)

La graine ronde de la table II de Kim et coll. (`Δ = 0,65`, `d0 = 0,5`, `D = 1`, `W0 = 1`, rayon 15, `u` joué), quart de 60, à `t = 150`
(la vitesse sur `[125 ; 150]`), pour `ε` = 0 ; 0,02 ; 0,04 ; 0,06, aux pas de grille 0,8 et 0,4 (`la_pointe_s_effile_et_accelere_quand_epsilon_monte`,
une régression de notre code) :

| `dx` | `ε` = 0 | 0,02 | 0,04 | 0,06 |
|---|---|---|---|---|
| vitesse, 0,8 / 0,4 | 0,0825 / 0,0834 | 0,0867 / 0,0885 | 0,0940 / 0,0973 | 0,1067 / 0,1115 |
| rayon, 0,8 / 0,4 | 37,3 / 34,7 | 27,7 / 25,1 | 16,7 / 14,6 | 7,47 / 6,42 |
| `σ*`, 0,8 / 0,4 | 0,0087 / 0,0100 | 0,0150 / 0,0179 | 0,0380 / 0,0484 | 0,168 / 0,218 |

À chaque pas de grille l'ordre est strict (la pointe plus loin, plus rapide, plus fine, `σ*` plus grand quand `ε` monte), et l'écart
entre deux `ε` voisins vaut au moins 2,24 fois (vitesse), 3,58 fois (rayon), 2,19 fois (`σ*`), 1,58 fois (position) l'écart entre les
deux grilles ; le test exige 2, 2, 2 et 1,5. Repère hors des tests : au pas 0,2, `|Q(0,4) - Q(0,2)|` est 2,8 à 6,3 fois plus petit que
`|Q(0,8) - Q(0,4)|` (l'ordre 2 donne 4) : si la convergence est régulière, l'écart entre les grilles majore l'erreur de grille au pas 0,4. **Le régime n'est pas établi**
à `t = 150` : la vitesse baisse encore, le rayon change encore ; à `ε = 0`, repère pour l'œil (l'aperçu), il n'y a pas de dendrite (la
graine grossit, et la grille seule la déforme : à `t = 800`, ses flancs sont plats sur les axes). Les valeurs figées sont celles de notre code
(deux prototypes, mêmes bits), pas des valeurs de la théorie.

### Les repères en régime établi (hors des tests)

Même graine, quart de 200 au pas 0,8 et de 160 au pas 0,4, `dt` sous la borne ; la vitesse sur 200 de temps, le rayon à la fin de la
fenêtre, profondeurs 2 et 4, `Ṽ = V d0 / D`, `P = ρ V / (2 D)` avec le rayon de profondeur 2 :

| `dx` | `ε` | temps | `V` | `Ṽ` | `ρ` (2) | `ρ` (4) | `σ*` (2) | `σ*` (4) | `P` |
|---|---|---|---|---|---|---|---|---|---|
| 0,8 | 0,04 | 1600 à 1800 | 0,0678 | 0,0339 | 7,88 | 9,12 | 0,238 | 0,177 | 0,267 |
| 0,8 | 0,05 | 1200 à 1400 | 0,0816 | 0,0408 | 5,77 | 6,86 | 0,368 | 0,261 | 0,235 |
| 0,8 | 0,06 | 1200 à 1400 | 0,0937 | 0,0468 | 4,40 | 5,89 | 0,552 | 0,308 | 0,206 |
| 0,8 | 0,0665 | 1000 à 1200 | 0,1008 | 0,0504 | 4,02 | 5,15 | 0,615 | 0,374 | 0,203 |
| 0,4 | 0,04 | 1200 à 1400 | 0,0739 | 0,0369 | 6,95 | 8,02 | 0,280 | 0,211 | 0,257 |
| 0,4 | 0,05 | 1000 à 1200 | 0,0878 | 0,0439 | 5,37 | 6,38 | 0,394 | 0,280 | 0,236 |
| 0,4 | 0,06 | 800 à 1000 | 0,1000 | 0,0500 | 4,15 | 5,25 | 0,579 | 0,363 | 0,208 |
| 0,4 | 0,0665 | 800 à 1000 | 0,1069 | 0,0534 | 3,81 | 4,73 | 0,645 | 0,418 | 0,204 |

Le régime est établi à environ 1 % près sur la fenêtre (vitesse et rayon) pour `ε` = 0,05 ; 0,06 ; 0,0665 aux deux pas de grille ;
pour `ε = 0,04`, presque (la vitesse tient à 0,5 % près, le rayon dérive encore : de 7,49 à 7,91 de `t = 1200` à 2000 au pas 0,8) ; `ε = 0,03` et `0,02` ne le sont pas à `t = 2000` (la vitesse monte encore pour
0,03, baisse encore pour 0,02). Aux deux pas de grille, quand `ε` monte, `V` monte, `ρ` baisse, `σ*` monte et `P` baisse : le sens que
Karma et Rappel lisent en 3D (PRL 77, 4050, 1996, table I, `Δ = 0,45`). De 0,8 à 0,4, `V` bouge encore de 6 à 9 %, `ρ` de 5 à 12 %,
`σ*` de 5 à 18 % : ce ne sont pas des valeurs convergées. À `ε = 0,05`, `Ṽ` = 0,0408 et 0,0439 retrouvent les repères de P2 (0,0408 et
0,0440, à 0,0001 près) ; la valeur publiée de la théorie, 0,0469 (Kim et coll., table II), n'est pas atteinte (P2). `σ*` dépend de la profondeur de la
mesure d'un facteur 1,3 à 1,8 : c'est une grandeur de notre mesure, pas une valeur à comparer.

### La stabilité selon `ε`

La borne de pas de P2 a tenu partout où on l'a mesurée, jusqu'au bord de la plage de `ε` : la dendrite pleine à `ε` = 0 ; 0,06 ; 0,0665,
au pas le plus grand accepté, fait 3000 pas sans erreur et sans que `|φ|` dépasse `1 + 1e-12` aux relevés, tous les 500 pas (observé : 1 exactement)
(`la_dendrite_pleine_tient_a_la_borne_jusqu_a_epsilon_maximal`, une régression).
Repères hors des tests (la référence de P2 sans le refus du pas) : sur 39 200 états tirés (sept tranches de `ε` de 0 à `1/15`, la plage
de P2 pour le reste, 3000 pas), aucune divergence à 1 et 1,1 fois la borne, 5 à 1,25 fois (toutes dans les tranches de `ε` sous 0,03),
794 à 1,5 fois (de 196 dans la tranche la plus basse à 53 dans la plus haute) ; sur la dendrite pleine (deux réglages, deux pas de
grille, six `ε`, 10 000 pas), aucune divergence jusqu'à 1,5 fois la borne. **La réserve ne fond pas quand `ε` monte** : au-delà de la borne, les
divergences des états tirés se font plus rares quand `ε` monte (une explication possible, non vérifiée : la raideur `(1 - ε)(1 + 15 ε)` que la borne emploie majore d'autant plus que `ε` est grand). La borne reste mesurée, pas démontrée.

### Ce que cela n'établit pas

- **Une valeur publiée** : aucune vitesse, aucun rayon, aucun `σ*` 2D selon `ε` n'a été lu à une source ; la théorie de la solvabilité
  2D n'a pas été ouverte (Karma et Rappel 1998 non plus) ; le sens est lu en 3D seulement. Nos `σ*` ne sont comparés à rien.
- Le régime établi dans les tests : le test est en temps court (`t = 150`) ; les repères en régime établi ne sont pas figés, ne sont
  pas convergés en grille (5 à 18 % de 0,8 à 0,4) et n'existent pas pour `ε <= 0,03`.
- Que le rayon mesuré soit « le » rayon de la pointe : il dépend de la profondeur (facteur 1,15 à 1,34 de 2 à 4 en régime établi) et de la
  règle des lignes ; un autre choix (une autre profondeur, la courbure au sommet) donne d'autres chiffres ; le sens, lui, est le même aux profondeurs 2
  et 4 dans les repères en régime établi, et n'a pas été mesuré pour la courbure au sommet.
- Le sens entre les `ε` testés, pour d'autres `Δ`, `d0`, `D`, rayons de graine ou temps ; un `ε` au-delà de 0,06 dans le test (0,0665
  n'est que dans les repères et le test de stabilité).
- La convergence en grille de la mesure elle-même au-delà de 0,2 ; la convergence en `dt`.
- Une borne de stabilité démontrée : la zone sûre est mesurée, sur la dendrite pleine et sur des états tirés, à 1,5 fois la borne au plus.
- Les branches latérales, le bruit, la 3D, la page (P4).

## Étape P4 : le métal sur la page (la dendrite de P2 dans le navigateur, le même état au bit près, un mur à nous)

P4 met la dendrite à quatre bras de P2, mesurée par P3, dans la page : un septième modèle, « Métal (dendrite) », que l'on regarde pousser avec
un curseur d'anisotropie `ε` et un choix de la taille du domaine, et dont la page lit les mesures de pointe. **La réponse** : le module de la
page conduit la bibliothèque au bit près (un test), et sous Node il rend les mêmes bits que le code natif (un test que la CI joue sous Linux
et Windows ; des empreintes écrites, retrouvées sous les deux). Ce n'est pas une reproduction : c'est notre modèle, sur un petit domaine,
arrêté avant que son mur ne freine la pointe. Chaque phrase ci-dessous nomme le test qui la tient (`tests/etape_p4_*.rs`) ; ce qui est
mesuré hors des tests est dit « repère ». Valeurs et sources : `references/etape-p4-valeurs.md`.

### Le modèle de la page

Quatre exportations de plus (`givre_metal_demarrer`, `givre_metal_reglage`, `givre_metal_mesure`, `givre_metal_case` : trente-huit en tout,
`le_module_exporte_les_quatre_fonctions_du_metal`). Le démarrage prend l'anisotropie en millionièmes (de 0 à 0,06, la plage du test du sens de
P3) et le côté du quart (de 128 à 256 cases) ; le reste est fixé : `Δ = 0,65`, `d0 = 0,5`, `D = 1`, `W0 = 1` (Kim et coll., table II, comme
P2), la graine ronde de rayon 15, le pas de grille 0,8 et le pas de temps à la borne exacte de P2, `u` joué (`les_constantes_de_la_doc`).
Les refus ont un code et un ordre (l'anisotropie avant le côté), et un refus ne change rien, ni le modèle en cours, ni l'image nette, ni les
masses d'une neige (`demarrer_les_codes_et_leur_ordre`) ; un côté hors de la plage est refusé avant toute allocation (repère : la mémoire du
module sous Node ne bouge pas, voir « La borne de la page »). Le module ne calcule rien
de neuf : son état est, au bit près, celui de `Dendrite::graine_ronde` puis `Dendrite::avancer` (l'empreinte, les champs `φ` et `u` de chaque
case, les réglages), et ses mesures sont les bits de `position_pointe`, `mesurer_pointe`, `vitesse_de_pointe` et `constante_de_selection`, pour
neuf métaux joués par morceaux (`le_module_conduit_la_bibliotheque_au_bit_pres`). Il relève la pointe au pas 0 puis tous les 500 pas (la
profondeur 2 de P3) ; la vitesse est celle entre les deux derniers relevés et `σ*` en découle (`les_releves_et_les_mesures_a_la_main`).
Repère (au côté 192) : relevée tous les 100 pas, la vitesse oscille de 9 % quand la pointe passe d'une case à la suivante ; tous les 500, de moins de 2 %
pour `ε ≥ 0,05`. Les fonctions d'avant le jouent et le lisent (le temps en pas, la durée, les sites, l'empreinte ; ni image d'un pixel par case,
ni image nette, ni corrélation : `les_fonctions_d_avant_pour_le_metal`), un autre modèle le remplace et il remplace les autres
(`les_autres_modeles_remplacent_le_metal`), et aucune entrée ne fait paniquer le module, ni en natif ni sous Node (`les_bornes_des_lecteurs`,
`jamais_de_panique_dans_le_desordre`, `node_ne_panique_jamais_sur_des_appels_absurdes`, `avant_tout_demarrage_il_n_y_a_pas_de_metal`).

### Même empreinte partout

Le module commité, chargé par Node et lu par `docs/lecture.js` comme la page le lit, donne après chaque morceau l'empreinte, les réglages, les
mesures et les champs entiers du code natif, au bit près, et `imageDuMetal` dessine l'image de la doc (`node_joue_le_metal_comme_le_natif`, cinq
cas ; la CI le joue sous Linux et sous Windows). Trois empreintes sont écrites dans un test, et le natif les retrouve sous les deux
(`les_empreintes_de_reference`, une régression de notre code) ; le juge les a obtenues en natif Windows, en natif Linux et dans le module sous Node.
Dans la dendrite (P2), seuls `+ − * /` et `sqrt` arrondissent ; `min`, `max`, `abs` et `clamp` sont exacts ; une faute propre au module se
verrait au premier mot d'empreinte.

### Le mur

Le bord du quart est un mur sans flux : près de lui, la chaleur latente ne s'échappe plus et freine la pointe. Le métal s'arrête donc **avant** :
quand sa pointe atteint 55 % du côté depuis le centre (`⌊côté · 55/100⌋` cases), vérifié avant chaque pas ; le module et une boucle écrite
d'après la doc s'arrêtent au même pas (`la_fin_au_mur`). Repère (le choix de 55 %) : la même graine dans un quart de côté double donne la même
pointe à `1e-2` près (un 80e de case) tant qu'elle est à plus de 45 % du côté du bord, pour `ε` = 0 ; 0,02 ; 0,04 ; 0,05 ; 0,06 aux côtés 96,
128, 192 et 256 ; le pire est `ε = 0`, où l'écart passe `1e-2` à 44 % du côté du bord au côté 256 ; pour `ε ≥ 0,02`, l'écart reste sous `1e-3`.
Un cas en est figé (côtés 96 et 192, `ε` = 0 et 0,06 : écarts de 1,5e-4 et 3e-6 à la limite, `le_mur_n_a_pas_d_effet_avant_la_limite`, une
régression). **C'est un arrêt, pas un certificat** : seul un domaine deux fois plus grand est comparé, et seulement à ces côtés.

### La borne de la page et le coût

Repères (le module sous Node 20, la VM de preuve, Linux, le meilleur de trois mesures) : un pas coûte 0,48 ms au côté 128, 0,99 ms à 192,
1,78 ms à 256, 2,70 ms à 320 et 7,42 ms à 512 (27 ns par case, le double du natif) ; la mémoire du module passe de 1,1 Mio à 7,1 Mio au côté
256 (23,6 Mio à 512). La page joue les pas un par un dans un budget de 30 ms par image, puis lit les deux champs (2,7 ms à 256) et dessine
l'image de l'animation (7,5 ms à 384 pixels ; 31 ms pour l'image de la fin, à 768) : une image coûte environ 40 ms au côté 256 et y joue une
quinzaine de pas. Jusqu'au mur, il faut de 25 500 à 37 600 pas au côté 256, de 45 à 67 s de calcul pur. **Le côté 256 est la borne** : au-delà,
la croissance deviendrait trop lente à regarder (le temps borne la page, pas la mémoire) ; un côté refusé n'alloue rien (repère : la mémoire du
module ne bouge pas).

### Ce que la page offre, et ce qui a été joué

La page offre `ε` de 0 à 0,06 par 0,005 et les côtés 128, 192 et 256, rien d'autre (`les_reglages_offerts_ont_ete_joues`). Repère : chacun de
ces 39 scénarios, joué jusqu'au bout en natif par les fonctions de la vitrine, s'arrête au mur entre 7 815 et 37 598 pas (jamais à la durée de
60 000 pas), sans divergence, `|φ|` sans dépasser 1 aux relevés, et sans relevé refusé. Le régime, repère : sur les 200 dernières unités de temps,
l'écart le plus grand entre la dernière vitesse relevée et les précédentes (des relevés espacés de 500 pas, leur bruit compris) va de 1,2 %
à 27 % ; aux petits côtés et aux faibles `ε`, il dépasse nettement le bruit des relevés (moins de 2 %, mesuré au côté 192) : le régime n'y est
pas établi ; au côté 256 et pour `ε` de 0,045 à 0,06, il reste au niveau de ce bruit (de 1,2 % à 2,0 %), et pour `ε` = 0,05 et 0,06 la vitesse
finale est à 0,4 % au plus de la vitesse établie que P3 mesure (P3 n'a pas mesuré les autres). Au côté 128, le cristal s'arrête quand il n'est
encore qu'un losange ; au côté 256, `ε` de 0,04 à 0,06 montrent quatre bras qui ne font que commencer (repère : l'image du juge).

### Ce que la page montre

Le quart est montré en entier par miroir, `φ` et `u` interpolés entre les centres des cases (un champ continu), le solide en blanc et la
chaleur latente en halo, du liquide le plus froid (sombre) à la température de fusion (orangé) ; l'image est écrite au pixel près dans
`lecture.js` (`imageDuMetal`), que Node éprouve sur un faux module (cinq pixels calculés à la main, `lecture_js_lit_le_metal_sur_un_faux_module`)
et sur le vrai (`node_joue_le_metal_comme_le_natif`). La légende dit ce que le modèle est et n'est pas : notre modèle, pas une reproduction, la
vitesse publiée de Kim et coll. (`Ṽ` = 0,0469, soit `V` = 0,0938 ici) non atteinte (P2 : 0,0408 en régime établi), le mur à nous et l'arrêt
avant le bord, le régime non établi aux petits côtés et aux faibles `ε`, le rayon et `σ*` de
notre mesure, qui dépendent de la profondeur (`la_page_dit_ce_que_le_metal_est_et_n_est_pas`). Ce que la page lit du métal passe par
`lecture.js` ; un refus du module est affiché ; aucun réglage n'est écrit dans l'appel du démarrage (`lecture_js_declare_ce_que_la_page_lit_du_metal`).
Le canvas du métal n'est jamais pixélisé (la règle de V7). Les tests d'avant qui comptent les exportations ou figent le menu des modèles
passent en double régime : sans `etape-p4`, l'ancien ou l'étendu ; avec, l'étendu seul. Repère : la page rhabillée de V8 passe sans `etape-p4`
et une page rhabillée avec le métal (`tests/etape_p4/pages/rhabillee-metal`) passe avec ; des pages fautives, une faute chacune, échouent.

### Ce que cela n'établit pas

- **Une reproduction** : aucune valeur publiée n'est comparée ; la vitesse de Kim et coll. n'est pas atteinte (P2), et la page est en régime
  transitoire, sur un petit domaine.
- Que l'arrêt soit fidèle à un domaine infini : seul un quart de côté double est comparé, aux côtés 96 à 256 et à cinq `ε` ; les côtés
  intermédiaires et les autres `ε` sont interpolés, pas mesurés.
- La durée de 60 000 pas et la divergence : jamais atteintes aux réglages de la page ; aucun test ne joue un arrêt à la durée ni une
  divergence, et un relevé refusé (une mesure de la pointe impossible) n'arrive jamais ; ces branches du module ne sont lues que par la doc.
- **Le comportement de la page dans un navigateur** : que l'état suive le modèle démarré et non les commandes, qu'il n'y ait pas de résidu
  d'un modèle à l'autre, que l'animation ne fige pas, que le refus s'affiche au bon endroit. Les tests ne lisent `app.js` que par sa forme
  (V8 : la page peut être réécrite) ; ces règles ne sont tenues que par la relecture du juge et un coup d'œil (deux fautes de ce genre ne sont
  vues par aucun test). Le coût par image est mesuré sous Node, pas dans un navigateur ni sur un appareil lent.
- La beauté et la lisibilité de l'image : jugées à l'œil, sur des planches PNG, pas mesurées.
- Le métal en 3D, d'autres `Δ`, `d0` ou `D`, le bruit et les branches latérales, les six bras de Kobayashi.

## Étape P5 : les six bras du métal (la dendrite de P2 avec une anisotropie d'ordre 6, deux miroirs exacts, des bras que la grille rend inégaux)

P5 donne six bras au métal : le champ de phase de P2, inchangé, avec `a(n) = 1 + ε cos 6θ` au lieu de `1 + ε cos 4θ`, dans un module à lui
(`src/dendrite_six.rs`), et sur la page un choix « quatre bras / six bras » dans le panneau du métal. **La réponse** : le schéma est tenu au
bit près par un naïf et par un second code ; il donne au bit près les bits de P2 quand `ε = 0`, et, sur un front droit, la vitesse du
front de P1 à l'ordre 2 en pas de grille ; ses deux miroirs sont exacts ; **mais les six bras ne sont pas égaux** : la grille carrée n'a pas la symétrie d'ordre 6, et le bras à 60° dépasse le
bras d'axe de 1,9 % à 4,1 % à l'arrêt, aux réglages que la page offre. Nous n'avons lu aucun article pour l'ordre 6 et aucune valeur publiée ne
lui est comparée. Chaque phrase ci-dessous nomme le test qui la tient (`tests/etape_p5_*.rs`), ou est dite « repère » quand elle est
mesurée hors des tests.
Valeurs et sources : `references/etape-p5-valeurs.md`.

### Le modèle

Les équations de P2, avec `W(n) = W0 a(n)`, `τ(n) = τ0 a(n)²` et `a(n) = 1 + ε cos 6θ`. Écrit avec les carrés `s = φx²` et `t = φy²` :
`cos 6θ = (s³ − 15 s² t + 15 s t² − t³) / r³`, et le flux le long d'une direction est `W0² · H6(propre², autre², ±ε) · gradient`, avec `+ε`
le long de `x` et `−ε` le long de `y`. Les valeurs de `H6` à la main, sur l'axe, à 30°, 45°, 60° et 90° : `facteur_h6_a_la_main` ; son égalité
avec la formule trigonométrique du modèle (`a² φx − a a' φy`), sur 2 000 gradients tirés : `h6_est_la_formule_du_modele`. Pour `ε > 0` les
bras sont à 0°, 60°, 120°… : aucun ne pousse le long de `y` (repère : les images du juge ; aucun test ne regarde l'orientation). La raideur de l'interface, `1 − 35 ε cos 6θ`, borne `ε` : `|ε| < 1/35`
(`reglages_refuses_a_six_bras_et_leur_ordre`), et la borne du pas est celle de P2 avec 35 à la place de 15
(`borne_de_pas_a_six_bras_a_la_main`).

### Ce qui est exact

- **Le schéma, au bit près** : la bibliothèque donne les bits d'un naïf écrit dans les tests d'après la doc
  (`six_egale_au_naif_bit_pour_bit`, 24 graines, `ε` des deux signes) et ceux d'un second code, en Python, d'une autre forme
  (`empreintes_de_reference_des_six_bras` : trois scénarios, l'empreinte et les deux pointes). Un second prototype des corps, écrit d'après
  la seule doc par un autre agent, a passé les 34 tests natifs du premier coup (repère).
- **À `ε = 0`, les bits de P2** : `a_epsilon_nul_les_bits_de_p2` (la bibliothèque de P2, son naïf, sa borne du pas ; l'écriture canonique
  ne diffère que par son étiquette).
- **Les deux fronts droits, à la vitesse exacte de P1 à l'erreur de grille près** : de normale `x` avec `W0 (1 + ε)`, de normale `y` avec
  `W0 (1 − ε)` ; l'écart décroît à l'ordre 2 en `dx` : `fronts_droits_a_la_vitesse_exacte_de_p1`.
- **Les deux miroirs, au bit près** : `deux_miroirs_exacts_et_la_transposition_perdue`, `deux_miroirs_exacts_sur_la_graine_ronde` ; sans
  les écritures par paires ils se perdent : `sans_paires_perd_les_miroirs`. **La transposition n'est plus une symétrie** (le même test) :
  elle change `ε` en `−ε`, et cela, le schéma le tient au bit près : `la_transposition_change_le_signe_d_epsilon`.
- **Le quart est le quart du domaine entier** : `le_quart_est_le_quart_du_domaine_entier_a_six_bras` ; c'est ce qui permet à la page de
  calculer un quart et de montrer six bras par miroir.
- **Treize fautes du naïf se voient** (la table affirmée en entier : `la_table_des_fautes_a_six_bras_en_entier`) ; une faute hors de
  cette table n'y est pas regardée.

### Les bras ne sont pas égaux

Dans le modèle continu, les six directions sont équivalentes. Sur la grille carrée, non. Le module mesure la pointe du bras d'axe (la règle
de P2) et celle du bras à 60° (le premier zéro de `φ` le long du rayon à 60°, par une interpolation écrite à la lettre :
`les_deux_pointes_a_la_lettre`), et leur écart `(oblique − axe) / axe`.

- **Aux réglages de la page**, quand le bras d'axe s'arrête au mur, le bras à 60° le dépasse de **1,88 % à 4,07 %** (douze scénarios : `ε` =
  0,02 ; 0,0225 ; 0,025 ; 0,0275 aux côtés 128, 192 et 256 ; le plus grand au côté 256 et `ε = 0,02`) : repère, dont deux cas sont bornés par
  un test, `les_bras_sont_egaux_a_la_tolerance_mesuree` (côté 128 : 2,13 % et 1,88 %, à ±15 %).
- Sous `ε = 0,02`, l'écart **est plus grand** qu'à 0,02 (au côté 256, il grandit quand `ε` baisse : 4,8 % à `ε = 0,015`, 7,1 % à 0,005 ;
  aux côtés 128 et 192, il redescend un peu de 0,005 à 0 : repère) : la page n'offre `ε` qu'à partir de 0,02, et le module refuse en
  dessous (`demarrer_les_codes_et_leur_ordre_a_six_bras`). À `ε = 0` il vaut encore 7,8 % au côté 256 : la grille déforme
  même un cristal sans anisotropie (repère).
- **La pointe du bras à 60° n'est pas tout à fait à 60°** : elle est tournée de 0,75° à 1,5° vers la diagonale, et le long de sa propre
  direction l'écart vaut de 2,2 % à 4,65 % (repère).
- **C'est un effet de la grille** (mesuré à deux pas de grille et à `ε` = 0,02 et 0,0275 seulement) : au pas 0,4 (le même domaine),
  l'écart est divisé par 4,0 à 4,3 (0,5 % au lieu de 2,1 % pour le domaine
  du côté 128 ; 1,0 % au lieu de 4,1 % pour celui du côté 256), et la pointe est à 59,75° (repère).

### La vitrine et la page

Quatre exportations de plus (`givre_six_demarrer`, `givre_six_reglage`, `givre_six_mesure`, `givre_six_case` : quarante-deux en tout,
`le_module_exporte_les_quatre_fonctions_du_six_bras`). Le module conduit la bibliothèque au bit près
(`le_module_conduit_les_six_bras_au_bit_pres`, `les_releves_et_les_vitesses_a_la_main`) ; il s'arrête au mur de P4, sur le bras d'axe seul
(`la_fin_au_mur_a_six_bras`) : à la limite, `⌊côté · 55/100⌋` cases (environ 55 % du côté), les deux pointes sont celles d'un quart de côté double à `1e-4` près
(`le_mur_n_a_pas_d_effet_avant_la_limite_a_six_bras` pour les côtés 96 et 192 ; aux côtés de la page, 3,4e-5 au pire : repère). **Le métal à
quatre bras ne bouge pas d'un bit**, et les deux métaux ne se lisent pas l'un par l'autre : `quatre_bras_et_six_bras_ne_se_melangent_pas`
(dont une empreinte écrite par P4). Aucune panique sur 1 083 appels tirés ni sur des réglages
démesurés : `jamais_de_panique_dans_le_desordre_a_six_bras` (un test de forme), `reglages_demesures_sans_panique_a_six_bras`. Sous Node, le module rend les bits du natif : `node_joue_les_six_bras_comme_le_natif`,
`node_ne_panique_jamais_sur_des_appels_absurdes_a_six_bras` (la CI les joue). Repère : le pilote a joué le jeu sous Linux, Node 20 compris, sur la VM de preuve (le 18/12, `CI=1`) : sur le
prototype, les 44 tests de P5 et la suite entière (773 passés, 0 échec, 1 ignoré, avec `etape-p5` dans `default`).

La page : le panneau du métal gagne un choix du nombre de bras (`la_page_a_le_choix_des_bras`) et un second curseur `ε`, de 0,02 à 0,0275
par 0,0025 (`les_reglages_offerts_a_six_bras_ont_ete_joues` : chaque valeur du curseur est un `ε` joué) ; elle n'offre que les douze scénarios joués et **sa légende dit l'écart mesuré** (« 1,9 % à 4,1 % » :
`les_reglages_offerts_a_six_bras_ont_ete_joues`) ; ce qu'elle dit et ne dit pas : `la_page_dit_ce_que_les_six_bras_sont_et_ne_sont_pas` ; ce
qu'elle lit passe par `lecture.js` (`lecture_js_declare_ce_que_la_page_lit_des_six_bras`, `lecture_js_lit_les_six_bras_sur_un_faux_module`).
Un pas à six bras coûte de 1,00 à 1,12 fois un pas à quatre bras (1,14 ms au côté 256 dans le navigateur du poste du juge : repère) : la
borne de P4 (le côté 256) est gardée.

### Ce que cela n'établit pas

- **Que le modèle soit celui d'un article** : aucun n'a été lu pour l'ordre 6 ; nous n'avons ni lu ni fait le modèle de Kobayashi
  (1993) ; aucune valeur publiée n'est comparée, ni vitesse, ni forme.
- **Un cristal à six bras égaux** : l'écart des bras est une erreur de notre grille (1,9 % à 4,1 % à l'arrêt, mesuré, pas corrigé). Sa
  mesure suit le rayon à 60°, dont la pointe s'écarte d'un degré environ ; hors du côté 128, elle n'est tenue par aucun test (des repères).
  La convergence en `dx` n'est mesurée qu'à deux pas de grille.
- **Un régime établi** : à l'arrêt, la vitesse du bras d'axe baisse encore (de 1,0 % à 1,8 % sur les 80 dernières unités de temps aux côtés
  192 et 256, de 6 % à 8 % au côté 128 : repère). Ni rayon de pointe ni `σ*` à six bras (`src/pointe.rs` ne lit que la dendrite de P2).
- **Que l'arrêt soit celui d'un domaine infini** : un quart double seulement, deux `ε`, trois côtés.
- **La borne du pas** : une mesure (320 états tirés, `la_zone_sure_a_six_bras`, et les 42 scénarios joués jusqu'au mur sans divergence), pas
  une démonstration.
- **Le coût d'un pas sous Node** : mesuré dans le navigateur du poste du juge seulement (le coût sous Node est déduit de celui de P4, pas
  mesuré).
- **Le comportement de la page dans un navigateur**, hors d'un essai à la main (le côté 128 joué jusqu'au mur, les passages entre quatre
  bras, six bras, la neige et la DLA) : les tests ne lisent `app.js` que par sa forme. Ni bruit, ni branches latérales, ni 3D.
