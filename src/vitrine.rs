//! La vitrine (étape 5) : la DLA, les flocons de Reiter et (étape D3) le claquage diélectrique pilotés par des nombres seulement, pour une page web ; depuis l'étape V7 elle donne
//! aussi, pour les modèles sur la grille hexagonale, une image nette (chaque case dessinée comme un hexagone lisse) ; depuis l'étape G3 elle fait aussi croître la neige de
//! Gravner et Griffeath (étapes G1 et G2), réglée par quatre nombres ou par un jeu de réglages nommé d'après une figure de l'article ; depuis l'étape V8 elle donne la masse cristalline de chaque case de la neige, en nombres (voir « La masse de chaque case ») ;
//! depuis l'étape P4 elle fait enfin pousser le métal : la dendrite à quatre bras du champ de phase (étapes P2 et P3), réglée par son anisotropie et la taille de son domaine (voir « Le métal ») ;
//! depuis l'étape P5 elle fait aussi pousser le métal à six bras : la même dendrite avec une anisotropie d'ordre 6 (voir « Les six bras »).
//!
//! Ce module est compilé deux fois : en natif (les tests appellent ses fonctions comme n'importe quelle fonction Rust) et en
//! WebAssembly (`wasm32-unknown-unknown`, module sans importation). Chaque fonction `givre_*` est exportée sous son nom
//! (`#[unsafe(no_mangle)] pub extern "C" fn`) et ne prend et ne rend que des nombres : un `u32` devient un `i32` côté
//! WebAssembly (JavaScript le lit signé : `>>> 0` le relit non signé), un `f64` reste un `f64`. Il n'y a ni pointeur ni
//! mémoire à manipuler côté JavaScript. **Quarante-deux fonctions, ni plus ni moins** (les onze de l'étape 5, les quatre de l'étape Z1, voir
//! « La mesure de la corrélation », les huit de l'étape D3, voir « La courbe D(η) à la demande », les quatre de l'étape V7, voir « L'image nette », les cinq de l'étape G3, voir « La neige », les deux de l'étape V8, voir « La masse de chaque case »,
//! les quatre de l'étape P4, voir « Le métal », et les quatre de l'étape P5, voir « Les six bras »), toutes de ce
//! fichier ; aucune autre n'est exportée (le module exporte aussi `memory`, que la cible ajoute, et rien d'autre).
//!
//! **Aucune de ces fonctions ne panique, jamais** : une panique dans une `extern "C" fn` fait avorter le processus (le
//! binaire de test tout entier, ou, en WebAssembly, une instruction `unreachable` que la page ne peut pas rattraper). Pas de
//! `unwrap`, pas de `expect`, pas d'indice `[i]` hors de portée, pas de `todo!()` : `.get()`, des bornes vérifiées, et les
//! valeurs « hors de portée » dites plus bas. Les fonctions de la bibliothèque qui paniquent (`Amas::ajouter`, `Claquage::ajouter`,
//! `point_de_la_courbe`) ne sont pas appelées ici : on emploie `Amas::essayer_ajouter`, `Claquage::essayer_ajouter` et les entrées
//! `essayer_*` de [`crate::courbe`], qui rendent une erreur au lieu de paniquer (étape D3). Un cas absurde donne une valeur « hors de portée » ou
//! un **code d'erreur** (voir « La courbe D(η) à la demande »), jamais une panique.
//!
//! # Le module WebAssembly
//!
//! `docs/givre.wasm` est commité. Il se construit, depuis la racine du dépôt, par :
//!
//! ```text
//! cargo rustc --release --lib --target wasm32-unknown-unknown --crate-type cdylib
//! ```
//!
//! puis `target/wasm32-unknown-unknown/release/givre_lab.wasm` se copie en `docs/givre.wasm` (et **pas** `cargo build` : il
//! produirait le module du binaire `givre`, qui exporte aussi `main`). `Cargo.toml` ne change pas. Les octets du module
//! portent les lignes des `panic!` de la bibliothèque : tout changement de `src/` change le module ; les tests comparent
//! son **comportement**, pas ses octets. `tests/etape_5_artefact.rs` fait tourner ce fichier avec Node et compare à ceux du
//! code natif son empreinte et ce que lisent ses accesseurs : si le code change sans que le module soit reconstruit, il
//! échoue.
//!
//! # Les huit modèles
//!
//! `givre_demarrer(modele, graine)` choisit un modèle par son numéro. Les réglages des modèles 0 à 3 sont ceux des scénarios d'exemple du
//! dépôt (les tests relisent ces fichiers et vérifient qu'ils disent bien ceci) ; ceux des modèles 4 à 7 sont écrits ici (étape D3) :
//!
//! | `modele` | quoi | réglages (le scénario) | `duree` |
//! |---|---|---|---|
//! | 0 | la DLA, [`crate::dla::Amas`] | `scenarios/dla.txt` : `boite 401 401`, donc `Amas::new(graine, 200)` ; `dla 3000` : 3000 sites, germe compris | 2999 |
//! | 1 | Reiter, la plaque, [`crate::flocon::Flocon`] | `scenarios/reiter-plaque.txt` : `hexagone 30`, `reiter 1 0 0.05 400` | 400 |
//! | 2 | Reiter, l'étoile | `scenarios/reiter-etoile.txt` : `hexagone 40`, `reiter 1 0.45 0.1 120` | 120 |
//! | 3 | Reiter, la dendrite | `scenarios/reiter-dendrite.txt` : `hexagone 60`, `reiter 1 0.4 0.001 800` | 800 |
//! | 4 | le claquage diélectrique `η = 0`, [`crate::claquage::Claquage`] | `Claquage::new(graine, 70, 0)`, jusqu'à 400 sites, germe compris | 399 |
//! | 5 | le claquage `η = 1` | `Claquage::new(graine, 52, 1)`, jusqu'à 250 sites | 249 |
//! | 6 | le claquage `η = 2` | `Claquage::new(graine, 49, 2)`, jusqu'à 150 sites | 149 |
//! | 7 | le claquage `η = 3` | `Claquage::new(graine, 48, 3)`, jusqu'à 100 sites | 99 |
//!
//! Pour les modèles 1 à 3, le flocon est `Flocon::new(rayon, Parametres::lire(alpha, beta, gamma))` avec les trois textes
//! du scénario (`"1"`, `"0.45"`, `"0.1"` par exemple : la lecture exacte de `Parametres::lire`, comme `lancer_reiter`).
//!
//! **Le claquage (étape D3).** Le modèle `4 + η` (`η` de 0 à 3) est le claquage d'exposant `η` : `Claquage::new(u64::from(graine), demi_cote, η)` (la
//! graine est lue comme celle de la DLA : un `u32` entier, de 0 à `u32::MAX`), avec les **sites visés** et le **demi-côté** du tableau (le demi-côté est
//! `demi_cote_de_la_courbe(η, sites)` de [`crate::courbe`], la règle de l'étape D2 : 70, 52, 49 et 48). Le claquage coûte cher (le champ de Laplace est
//! relaxé après chaque site, `MODELE.md` étape D1) : **la taille de l'amas est bornée** par ce tableau, et aucun modèle de la page ne le dépasse (`η = 0`
//! n'a pas de champ et coûte presque rien ; `η = 3` vise 100 sites). Le temps natif d'une croissance entière est mesuré dans « Le coût » de `MODELE.md`
//! (étape D3). La **graine** compte pour ces modèles (comme pour la DLA) ; les flocons l'ignorent.
//!
//! # Le temps
//!
//! Une **unité de temps** est une particule pour la DLA (un appel de `Amas::essayer_ajouter`), un site de plus pour le claquage (un appel de
//! `Claquage::essayer_ajouter`), un pas pour un flocon (un appel de `Flocon::pas`) ou pour la neige (un appel de `Neige::pas`, étape G3). Le **temps** ([`givre_temps`]) est le nombre d'unités jouées depuis
//! le démarrage : pour la DLA et le claquage le nombre de particules ajoutées, c'est-à-dire le nombre de sites **moins un** (le germe n'est pas une
//! particule) ; pour un flocon `Flocon::temps()` ; pour la neige `Neige::temps()`. La **durée** ([`givre_duree`]) est le temps où s'arrête le scénario (dernière colonne du tableau) :
//! `givre_avancer` ne joue jamais au-delà. Une unité de claquage coûte la relaxation du champ (de 0,000 s à `η = 0` à quelques dixièmes de seconde au
//! pire à `η >= 1`, natif, `release` : voir `MODELE.md`) : **un appel de `givre_avancer` qui joue beaucoup d'unités peut durer, pour les modèles 4 à 7,
//! jusqu'au temps de la croissance entière** ; la page joue ces modèles unité par unité, en s'arrêtant quand une courte durée est écoulée.
//!
//! # L'état global
//!
//! Un seul modèle est en cours : un `static` protégé par un [`std::sync::Mutex`] (la cible WebAssembly n'a pas de fil
//! d'exécution ; en natif le verrou sérialise les appels des tests ; un verrou empoisonné par une panique se reprend par
//! `into_inner`). [`givre_demarrer`] et [`givre_neige_demarrer`] (étape G3) le (re)construisent **entièrement** : rien de l'état précédent ne survit (ni le temps, ni
//! l'image, ni l'empreinte, ni le tampon de l'image nette, ni, pour la neige, ses réglages).
//!
//! # Avant tout démarrage
//!
//! Tant que [`givre_demarrer`] n'a pas réussi une fois (ni [`givre_neige_demarrer`]), les fonctions qui rendent un entier rendent 0 (sauf [`givre_pixel`] et [`givre_nette_pixel`] :
//! `u32::MAX`, [`givre_nette_preparer`] : le code 2, [`givre_neige_reglage`] et [`givre_neige_mesure`] : `u32::MAX`, [`givre_neige_masses_preparer`] : 0 et [`givre_neige_masse`] : `u32::MAX`), [`givre_compacite`] rend `NaN` et [`givre_avancer`] ne fait rien (rend 0) ;
//! [`givre_metal_reglage`], [`givre_metal_mesure`] et [`givre_metal_case`] rendent `NaN` (étape P4 : `tests/etape_p4_neuf.rs`, un fichier d'un seul test, le vérifie dans un processus neuf), de même que [`givre_six_reglage`], [`givre_six_mesure`] et [`givre_six_case`] (étape P5 : `tests/etape_p5_neuf.rs`). Ce contrat n'est éprouvé que par
//! Node (`tests/etape_5/etat-wasm.mjs`, sur un module neuf) : en natif l'état global est déjà posé par les autres tests du
//! processus. Pour l'image nette il l'est aussi en natif : `tests/etape_v7_neuf.rs` est un fichier d'**un seul test**, donc un processus neuf (le code 2, le tampon vide) ; pour la neige de même : `tests/etape_g3_neuf.rs` (les lecteurs à `u32::MAX`, un démarrage refusé qui ne démarre rien).
//!
//! # L'image
//!
//! L'image de l'état courant est celle de l'aperçu de la bibliothèque, et la page la dessine telle quelle :
//! - DLA : `amas_colore(amas.sites(), COTE_APERCU)` de [`crate::dla`] (sa largeur et sa hauteur **changent** quand l'amas
//!   grandit : la fenêtre suit l'amas ; au temps 0, un site, l'image est de 512 × 512 pixels tous blancs) ;
//! - claquage (modèles 4 à 7) : `amas_colore(claquage.sites(), COTE_APERCU)`, **la même fonction que la DLA** (c'est aussi l'aperçu de `lancer` pour la
//!   directive `claquage`) : une image carrée dont le côté suit l'amas (au temps 0, un site : 512 × 512 pixels, le pixel du germe de la couleur du rang 0) ;
//! - flocon : `Flocon::apercu()`, l'image carrée de côté `2R + 1` (61, 81 ou 121 pixels ; la case `(q, r)` est le pixel
//!   `(q + R + floor(r / 2), r + R)`) ;
//! - neige (étape G3) : `Neige::apercu()`, l'image carrée de côté `2R + 1` (201 pixels pour le domaine de rayon 100), de la même façon (voir [`crate::neige`], « L'aperçu »).
//!
//! [`givre_largeur`] et [`givre_hauteur`] donnent ses dimensions, [`givre_pixel`] la couleur d'un pixel `(x, y)` (`x` vers la
//! droite, `y` vers le bas, `(0, 0)` en haut à gauche, ligne par ligne de haut en bas comme les octets de l'aperçu) **empaquetée
//! en `0x00RRGGBB`** : `(R << 16) | (V << 8) | B`, les trois octets de l'aperçu à cette position. `u32::MAX`
//! (`0xFFFFFFFF`, jamais une couleur : son octet de poids fort n'est pas nul) dit « hors de l'image » : `x >= largeur`, ou
//! `y >= hauteur`, ou rien de démarré.
//!
//! # L'image nette (étape V7)
//!
//! Quatre fonctions de plus donnent, pour les modèles **sur la grille hexagonale** (les flocons de Reiter, modèles 1, 2 et 3, et la neige, étape G3), une seconde image du modèle en cours : non plus « un pixel
//! par case » (voir « L'image ») mais **chaque case dessinée comme un hexagone** à sa vraie géométrie, avec une couleur continue tirée d'un champ du modèle, par [`crate::rendu_hex::rendre`] (étape G1 :
//! hexagones lisses, dégradé de bleus clair puis foncé, fond blanc, suréchantillonnage en entiers ; aucun pixel n'y est un agrandissement au plus proche voisin). Un modèle sur une grille carrée (la DLA
//! et le claquage, modèles 0 et 4 à 7) garde ses cases-carrés : pour lui l'image nette n'existe pas (code 1). **Rien de ce qui existe ne change** : [`givre_largeur`], [`givre_hauteur`] et [`givre_pixel`]
//! rendent toujours l'image d'un pixel par case de « L'image » (octet pour octet), l'état, le temps et l'empreinte ne bougent pas, et préparer une image nette ne touche à aucun d'eux. La neige
//! de Gravner et Griffeath (étape G3) est aussi sur la grille hexagonale : elle y est par son champ et son `plein` (voir « Le champ dessiné de la neige » dans « La neige »), sans nouvelle exportation.
//!
//! - [`givre_nette_preparer`]`(cote, sur)` **prépare** l'image nette du modèle en cours, à `cote × cote` pixels et `sur × sur` échantillons par pixel, la garde dans un **tampon** et rend un code (la
//!   table plus bas ; 0 : l'image est prête). C'est la seule des quatre qui calcule : elle coûte `(cote × sur)²` échantillons (voir « Les bornes »).
//! - [`givre_nette_largeur`] et [`givre_nette_hauteur`] rendent les dimensions du tampon (`cote` et `cote` : l'image est carrée) ; [`givre_nette_pixel`]`(x, y)` rend la couleur du pixel `(x, y)`
//!   **empaquetée en `0x00RRGGBB`, exactement comme [`givre_pixel`]** (`x` vers la droite, `y` vers le bas, `(0, 0)` en haut à gauche, les octets R, V, B de l'image), ou `u32::MAX` si `x >= largeur`,
//!   si `y >= hauteur` ou sans tampon. **Une lecture ne recalcule rien.** Sans tampon, la largeur et la hauteur valent 0.
//! - **Le tampon appartient à l'état qu'il montre** : [`givre_demarrer`] qui réussit l'efface, [`givre_avancer`] l'efface dès qu'il joue **au moins une unité** (un appel qui ne joue rien le laisse :
//!   scénario fini, `n = 0`), et une préparation qui échoue l'efface (avant de rendre son code). Une préparation qui réussit remplace le tampon précédent. Un `givre_demarrer` refusé (modèle
//!   inexistant) ne change rien, tampon compris. Jamais l'image d'un autre état.
//!
//! **Le champ dessiné** (les flocons de Reiter). C'est une valeur entière `>= 0` par case de l'hexagone, **dans l'ordre canonique de [`crate::reseau::Hexagone`]** (celui de `Flocon::masses`), tirée de la
//! masse d'eau de la case. `brut` désigne le champ `.0` d'un `Fixe` (un `i64`) et `UN = 2^32` :
//!
//! ```text
//! E      = γ.brut × durée        le brut de γ du flocon fois la durée du modèle (givre_duree()), en i64 saturé, au moins 1 et au plus 2^58
//! valeur = 0                     si la masse est inférieure à 1 (brut < UN) : le fond, la vapeur, les cases de bord
//! valeur = 3 × (brut − UN) + E   si la masse est au moins 1 (la case est gelée)
//! plein  = 4 × E
//! ```
//!
//! Ces trois nombres se calculent **sans jamais déborder** : en arithmétique saturée (`saturating_mul`, `saturating_add`) ou dans un type plus large ramené à `i64::MAX`. Avec les trois modèles de la table rien ne sature
//! (un `brut` reste sous `2^37`), mais un `*` nu paniquerait s'il débordait (les vérifications de débordement sont actives), et aucune de ces fonctions ne panique.
//!
//! `E` est ce que le germe gagne en tout pendant le scénario : une case gelée gagne exactement `γ` à chaque pas et rien d'autre, donc sa masse **suit son âge**, à ce qu'elle avait en trop en gelant près (une case
//! qui gèle peut dépasser 1 : dans la dendrite, quelques cases gelées tard atteignent 1,84 quand le germe finit à 1,8, et saturent comme lui au bleu foncé). Le dégradé montre le cristal qui s'épaissit. Avec `t = min(valeur,
//! plein) × 1024 / plein` (le dégradé de `rendu_hex`), une case **tout juste gelée** (`brut = UN`) vaut `E` : `t = 256`, le premier bleu `(198, 219, 239)` (un bord de cristal se voit sur le fond blanc) ;
//! une case qui a gagné `E` depuis qu'elle a gelé (le germe à la fin du scénario) vaut `4 E` : `t = 1024`, le bleu foncé `(8, 48, 107)` ; en général `t = 256 + 768 × (brut − UN) / E` (division
//! entière), plafonné à 1024. La masse d'une case non gelée ne compte pour rien : le fond reste blanc même pour `β = 0,45`. Pour la table des modèles, `E` vaut `214 748 365 × 400 = 85 899 346 000`
//! (modèle 1, plaque), `429 496 730 × 120 = 51 539 607 600` (modèle 2, étoile) et `4 294 967 × 800 = 3 435 973 600` (modèle 3, dendrite).
//!
//! **L'appel de la bibliothèque.** `rendre(R, &valeurs, &ReglagesImage { cote, rayon_vue: R, sur, plein })` avec `R = Flocon::rayon()` (30, 40 ou 60), `valeurs` le champ ci-dessus et `plein = 4 E` :
//! la vue est le carré de `2 R + 1` cases centré sur la case `(0, 0)`, qui contient tout l'hexagone du flocon et une marge ; l'image est les octets R, V, B rendus par `rendre`, ligne par ligne de haut
//! en bas (`3 × cote × cote`), que [`givre_nette_pixel`] relit.
//!
//! **Les bornes** (mesurées : `MODELE.md`, étape V7) : `cote` est **pair**, de 2 à [`NETTE_COTE_MAX`] (2048) ; `sur` va de 1 à [`NETTE_SUR_MAX`] (4) ; et `cote × sur` (le côté de la grille d'échantillons) ne
//! dépasse pas [`NETTE_GRILLE_MAX`] (4096), soit au plus 16 777 216 échantillons par préparation (de 0,24 à 0,30 s en natif sur le poste de l'écrivain au calme, jusqu'à 0,7 s quand il est chargé ; une image
//! d'animation de la page, 384 pixels à 2 × 2, en coûte 589 824 : 10 à 11 ms au calme, 27 ms chargé). Une image d'au plus 2048 × 2048 pixels pèse au plus 12 Mio. **Le module sous Node** (mesuré par le pilote sur
//! la VM de preuve, Linux, Node 20) : 26 ms pour préparer `(384, 2)` (28 ms avec la lecture pixel par pixel), 375 ms pour `(1024, 3)` (388 ms avec la lecture), 770 ms pour `(2048, 2)`, la borne.
//!
//! **Les codes** de [`givre_nette_preparer`] (les vérifications se font **dans cet ordre** : le premier refus rend son code) :
//!
//! | code | sens |
//! |---|---|
//! | 0 | l'image est prête (le tampon la garde) |
//! | 2 | rien n'est démarré (aucun tampon à effacer) |
//! | 1 | le modèle en cours n'est pas sur la grille hexagonale (0, 4, 5, 6 ou 7) |
//! | 3 | `cote` hors borne : impair, inférieur à 2 ou supérieur à [`NETTE_COTE_MAX`] |
//! | 4 | `sur` hors borne : 0 ou supérieur à [`NETTE_SUR_MAX`] |
//! | 5 | trop d'échantillons : `cote × sur` supérieur à [`NETTE_GRILLE_MAX`] |
//! | 6 | `rendre` a refusé (n'arrive jamais avec les bornes ci-dessus : le champ est valide, le rayon aussi) |
//!
//! # Les mesures
//!
//! - [`givre_sites`] : DLA et claquage, le nombre de sites de l'amas, **germe compris** (1 au démarrage) ; flocon, `Flocon::gelees()` ;
//! - [`givre_rayon`] : DLA, `Amas::rayon()` ; claquage, `Claquage::rayon()` ; flocon, `Flocon::rayon_cristal()` ;
//! - [`givre_compacite`] : flocon, `Flocon::compacite().vers_f64()` (1 pour un hexagone plein, et au temps 0 : une case gelée
//!   sur une case) ; DLA et claquage, `NaN` (sans objet : l'amas n'a pas de compacité).
//!
//! # L'empreinte
//!
//! [`givre_empreinte_mot`]`(i)` est le `i`-ième mot (de 0 à 7) de 32 bits, gros-boutiste, du SHA-256 de l'écriture canonique
//! de l'état courant : l'empreinte de `Amas::empreinte()` (DLA), de `Claquage::empreinte()` (claquage) ou de `Flocon::empreinte()` (flocon). Les huit mots, chacun
//! écrit sur 8 chiffres hexadécimaux minuscules et mis bout à bout dans l'ordre de 0 à 7, redonnent ces 64 caractères. Pour la
//! DLA de graine 1 jouée jusqu'au bout, c'est le contenu de `references/dla-graine-1.empreinte` ; pour la plaque jouée jusqu'au
//! bout, celui de `references/reiter-plaque.empreinte` : **l'empreinte d'une graine dans la page est celle du code natif.**
//! Chaque appel recalcule l'empreinte de l'état (huit appels = huit SHA-256 de tout l'état) : la page ne la lit pas à chaque
//! image.
//!
//! # La mesure de la corrélation (étape Z1)
//!
//! Quatre fonctions de plus, qui mesurent la dimension de l'amas de la DLA (et, depuis l'étape D3, du claquage) par la corrélation densité-densité
//! de [`crate::correlation`] et rendent la courbe `C(r)` pour la page. Elles ne paniquent jamais non plus.
//!
//! - [`givre_mesurer`] mesure **l'amas du moment** (jamais à chaque image : le coût est en `O(n²)`) et garde le résultat (la fenêtre, les
//!   `C(r)` et la dimension) : pour la DLA par [`crate::correlation::mesure`], **pour le claquage (modèles 4 à 7, étape D3) par
//!   [`crate::courbe::mesure_petit_amas`]** (la fenêtre des petits amas de l'étape D2 : des rayons de 2 à `max(4, étendue / 6)`, au lieu de 4 à
//!   `étendue / 8` pour la DLA). Elle rend le **nombre de points**
//!   de la courbe, c'est-à-dire le nombre de rayons de la fenêtre (`mesure.rayons.len()`), ou **0 pour « pas de mesure »** : avant tout
//!   démarrage, pour un flocon (modèles 1, 2 ou 3), pour un amas trop petit (la fenêtre est vide : pour la DLA, voir
//!   [`crate::correlation::fenetre`], une étendue de moins de 72, soit de 465 à 774 sites sur 40 graines mesurées ; pour le claquage, voir
//!   [`crate::courbe::fenetre_petit_amas`], une étendue de moins de 8), pour un amas de plus de
//!   [`MESURE_SITES_MAX`] sites, ou si la mesure rend `None`. Un appel qui rend 0 laisse « pas de mesure » (aucune mesure n'est
//!   gardée).
//! - [`givre_correlation_rayon`]`(i)` est le `i`-ième rayon de la fenêtre de la mesure gardée (`i` de 0 à `points - 1`, dans l'ordre
//!   croissant : 4, 5, 6, … pour la DLA ; 2, 3, 4, … pour le claquage) ; [`givre_correlation_valeur`]`(i)` est le `C(r)` du même rang, **bit pour bit**
//!   celui de [`crate::correlation::mesure`] (DLA) ou de [`crate::courbe::mesure_petit_amas`] (claquage) ; [`givre_dimension`] est la dimension de la
//!   mesure gardée, bit pour bit celle de `mesure` ou de `mesure_petit_amas`.
//!   Sans mesure gardée (y compris avant tout démarrage), ou pour `i >= points` : `givre_correlation_rayon` rend 0, `givre_correlation_valeur` et `givre_dimension`
//!   rendent `NaN`.
//! - **La mesure gardée appartient à l'amas qu'elle a mesuré** : [`givre_demarrer`] (qui reconstruit tout l'état) l'efface, et
//!   [`givre_avancer`] l'efface dès qu'il joue **au moins une unité** ; un `givre_avancer` qui ne joue rien (scénario fini, `n = 0`) ne
//!   l'efface pas.
//! - [`MESURE_SITES_MAX`] (10 000) est le plafond de taille d'amas de la mesure dans la page. La DLA de la vitrine s'arrête à 3000
//!   sites : le plafond n'est atteint par aucun modèle de la table ci-dessus, il garde la page vive si un modèle plus grand est ajouté.
//!   Le temps de la mesure en natif (profil `release`, une graine) est de 0,008 s à 2000 sites, 0,040 s à 5000, 0,17 s à 10 000, 0,69 s à
//!   20 000 et 1,67 s à 30 000 : il croît comme `n²`. Le module WebAssembly est plus lent d'un facteur qui n'a pas été mesuré (ni Node ni la
//!   cible `wasm32-unknown-unknown` n'étaient là) : 10 000 sites laisse de la marge sur la seconde et demie visée, 20 000 sites n'en laisse
//!   que si ce facteur est inférieur à 2 ; le plafond se relève sur une mesure du module.
//!
//! # La courbe D(η) à la demande (étape D3)
//!
//! Huit fonctions de plus calculent la courbe `D(η)` de [`crate::courbe`] (la dimension de petits amas de claquage pour `η = 0, 1, 2, 3`, moyennée sur
//! des graines) **un amas par appel**, de façon que la page ne se fige jamais : un amas de la taille permise coûte moins d'une seconde en natif (`release`,
//! mesuré : `MODELE.md`, étape D3), et la page rend la main entre deux appels. Elles ne prennent et ne rendent que des nombres, **ne paniquent jamais**,
//! et appellent les entrées `essayer_*` de [`crate::courbe`] : chaque échec devient un **code d'erreur** (la table plus bas).
//!
//! **Le travail.** [`givre_courbe_demarrer`]`(taille, graines)` démarre un travail : quatre points (`η = 0, 1, 2, 3`), chacun fait de `graines` amas de
//! `taille` sites (germe compris), de graines `1, 2, …, graines` (la graine de rang `k`, en partant de 1, est `k`) et de demi-côté
//! `essayer_demi_cote_de_la_courbe(η, taille)`. Les amas se font **dans cet ordre** : tous ceux de `η = 0` (graines `1` à `graines`), puis ceux de
//! `η = 1`, puis `η = 2`, puis `η = 3`. Le **total** de amas est `4 × graines` ; le `k`-ième amas (`k` de 0 à `total - 1`) est celui de `η = k / graines`
//! (division entière) et de graine `k % graines + 1`. [`givre_courbe_pas`] fait **un** amas, le suivant : [`essayer_dimension_d_une_graine`] avec ces
//! `η`, graine, `taille` et demi-côté, et garde sa dimension ; quand le dernier amas d'un `η` est fait, le point de cet `η` est la
//! [`moyenne_et_erreur_type`] des `graines` dimensions de cet `η`, dans l'ordre des graines : **bit pour bit** le `moyenne` et l'`erreur_type` de
//! `essayer_point_de_la_courbe(η, [1, 2, …, graines], taille, demi_cote)`. [`givre_courbe_fait`] est le nombre d'amas faits (0 au démarrage, `total` à
//! la fin) et [`givre_courbe_total`] le total. Un travail fini rend 0 à tout `givre_courbe_pas` de plus et ne change plus.
//!
//! **Les bornes** (la page borne la taille des amas) : [`COURBE_TAILLE_MAX`] (100) sites, de [`COURBE_GRAINES_MIN`] (2) à [`COURBE_GRAINES_MAX`] (8)
//! graines. `taille` doit être au moins 1 et au plus 100, `graines` au moins 2 et au plus 8 : sinon `givre_courbe_demarrer` rend un code d'erreur
//! (1 ou 2) et **ne démarre aucun travail**. Un amas de la taille maximale coûte, au pire de nos mesures, moins d'une seconde en natif (`MODELE.md`).
//!
//! **Un nouveau `givre_courbe_demarrer` efface l'ancien travail** (même s'il est refusé : il n'y a alors aucun travail, `fait` et `total` valent 0).
//! `givre_demarrer` (le modèle en cours) **ne touche pas** au travail de la courbe : les deux sont indépendants, et un `givre_courbe_pas` ne touche pas
//! au modèle en cours.
//!
//! **Les valeurs.** [`givre_courbe_moyenne`]`(eta)` et [`givre_courbe_erreur_type`]`(eta)` rendent la moyenne et l'erreur-type du point de `eta` (0 à 3) **une
//! fois ses `graines` amas faits**, bit pour bit ceux de la bibliothèque, et `NaN` avant (et sans travail, et pour `eta > 3`, jusqu'à `u32::MAX`).
//! [`givre_courbe_repere`]`(eta)` rend le repère publié de `eta` : `crate::courbe::publie(eta)` (`1,71` pour `η = 1`, `1,433` pour `η = 2`, `1,263` pour
//! `η = 3`, voir [`crate::courbe`] : le rappel de la DLA et Hastings 2001) et `NaN` quand il n'y en a pas (`η = 0`, `η >= 4`). **Il vient de la
//! bibliothèque : ni ce fichier ni la page n'écrivent une valeur publiée.** Il ne dépend d'aucun travail (la page le lit aussi pour le modèle en cours).
//!
//! **Les codes d'erreur.** [`givre_courbe_demarrer`] et [`givre_courbe_pas`] rendent un code ; [`givre_courbe_code`] rend **le dernier** (celui de
//! l'appel le plus récent de l'une ou l'autre ; 0 avant tout appel) :
//!
//! | code | sens | qui le rend |
//! |---|---|---|
//! | 0 | aucune erreur | démarrage accepté ; un amas fait ; travail fini |
//! | 1 | `taille` hors borne (0 ou plus de 100) | `givre_courbe_demarrer` |
//! | 2 | `graines` hors borne (moins de 2 ou plus de 8) | `givre_courbe_demarrer` |
//! | 3 | un amas a touché la frontière avant d'avoir `taille` sites ([`ErreurCourbe::FrontiereTouchee`]) | `givre_courbe_pas` |
//! | 4 | un amas n'a pas de dimension : fenêtre vide ou `C(r)` nul ([`ErreurCourbe::FenetreVide`]), par exemple `taille` de 1 ou 5 sites (mesuré : à 32 sites, la graine 1 de `η = 0` et la graine 5 de `η = 1` n'ont pas de dimension ; dès 34 sites les graines 1 à 8 des quatre `η` en ont toutes) | `givre_courbe_pas` |
//! | 5 | aucun travail : rien n'est démarré, ou le démarrage a été refusé | `givre_courbe_pas` |
//! | 6 | une autre erreur de la bibliothèque (un paramètre que ce module ne passe jamais : `η`, demi-côté, graines) | `givre_courbe_pas` |
//!
//! La **première** erreur d'un `givre_courbe_pas` (3, 4 ou 6) **arrête** le travail : il garde les amas déjà faits (les points des `η` finis restent lisibles ;
//! `fait` ne compte pas l'amas qui a échoué et ne bouge plus), n'avance plus, et tout `givre_courbe_pas` de plus rend le même code sans rien faire (`givre_courbe_code`
//! le redit). Un code 1, 2 ou 5 ne change aucun travail existant (il n'y en a pas). Un travail **fini** (`fait == total`) rend 0 à tout `givre_courbe_pas` de plus, et
//! `givre_courbe_code` vaut alors 0.
//!
//! # La neige (étape G3)
//!
//! Cinq fonctions de plus (`givre_neige_*`) font croître **la neige de Gravner et Griffeath** de [`crate::neige`] (étape G1 : sur la grille hexagonale, en virgule fixe, sans hasard ni bruit) **dans le même état global** que les autres modèles : une neige démarrée est « le modèle en cours », et
//! **toutes les fonctions qui existent déjà la jouent et la lisent** (le tableau plus bas) : la page n'a ni seconde boucle d'animation ni seconde image. **[`givre_demarrer`] ne change pas** : il n'a toujours que les modèles 0 à 7 (le modèle 8 et les suivants restent « inconnus » : ils rendent 0 et ne changent rien) ;
//! la neige se démarre par [`givre_neige_demarrer`], qui remplace l'état entier comme lui, et un [`givre_demarrer`] qui réussit remplace une neige entièrement. Une neige est réglée par **sept réglages** (`ρ β α θ κ μ γ`, voir [`crate::neige`], « Les réglages ») dont **quatre sont passés** (`ρ`, `β`, `κ`, `μ`) ;
//! les trois autres (`α`, `θ`, `γ`), le rayon du domaine et le nombre de pas viennent du **jeu nommé** qu'on démarre.
//!
//! **Ce que les fonctions qui existent rendent pour la neige.** Rien de ce qu'elles rendent pour les modèles 0 à 7 ne change.
//!
//! | fonction | pour la neige |
//! |---|---|
//! | [`givre_avancer`] | joue des pas de `Neige::pas`, en s'arrêtant au mur : voir « La fin et le mur » |
//! | [`givre_temps`] | `Neige::temps()` (en `u32`) : le nombre de pas joués |
//! | [`givre_duree`] | le nombre de pas du jeu démarré (`givre_neige_reglage(9)`) : le scénario s'arrête au plus tard là |
//! | [`givre_largeur`], [`givre_hauteur`], [`givre_pixel`] | l'image de `Neige::apercu()` : carrée, de côté `2R + 1` (201 pour `R = 100`) ; la page ne la lit que si la préparation de l'image nette est refusée |
//! | [`givre_sites`] | `Neige::cases_rattachees()` : le nombre de cases du cristal |
//! | [`givre_rayon`] | `Neige::rayon_cristal()` |
//! | [`givre_compacite`] | `NaN` (sans objet : la compacité de la neige est une mesure de [`givre_neige_mesure`]) |
//! | [`givre_empreinte_mot`] | les mots du SHA-256 de `Neige::ecriture_canonique()`, donc de `Neige::empreinte()` : **l'empreinte d'un jeu nommé joué jusqu'au bout est celle de [`crate::balayage::balayage`]** pour la même valeur |
//! | [`givre_mesurer`], [`givre_correlation_rayon`], [`givre_correlation_valeur`], [`givre_dimension`] | pas de mesure de corrélation : [`givre_mesurer`] rend 0, comme pour un flocon |
//! | [`givre_nette_preparer`] et les trois autres | l'image nette : voir « Le champ dessiné de la neige » ; jamais le code 1 (la neige est sur la grille hexagonale) |
//!
//! **Les réglages, en millionièmes.** Un réglage passe la frontière **en entier, en millionièmes** (« ppm ») : `ρ = 0,40` s'écrit 400 000, `β = 1,09` s'écrit 1 090 000, `γ = 0,00005` s'écrit 50. **Vers `Fixe`** : `Fixe::rapport(ppm, 1_000_000)`, c'est-à-dire
//! `brut = floor((2 · ppm · 2^32 + 10^6) / (2 · 10^6))`, en `i128` : au plus proche (il n'y a jamais de demi-cas : `ppm · 2^32 / 10^6 = ppm · 2^26 / 5^6` a pour dénominateur `5^6`, impair). C'est exactement ce que `Parametres::lire` fait d'un décimal écrit avec six chiffres au plus après la virgule
//! (`lire_decimal("0.00005")` et `Fixe::rapport(50, 1_000_000)` ont le même `brut`, 214 748). **Depuis `Fixe`** (ce que les fonctions rendent) : `ppm = floor((2_000_000 · brut + 2^32) / 2^33)` en `i128`, comme la valeur du CSV de [`crate::balayage::ligne_csv`] ; l'aller-retour redonne tout entier de 0 à 8 000 000. **Aucune panique** : `Fixe::rapport` ne panique que si le résultat sort de `[-2^31 ; 2^31[`, et le plus grand `u32`
//! donne 4 294,967295 (la conversion se fait **avant** toute vérification de plage : c'est `Parametres::verifier` qui refuse ensuite) ; dans l'autre sens un réglage d'une neige ou d'un jeu est toujours dans sa plage (de 0 à 8), donc le résultat tient dans un `u32` (au plus 8 000 000).
//!
//! **Les jeux nommés** (une seule source : [`crate::balayage`], jamais recopiés ici ni dans la page). Il y en a [`NEIGE_JEUX`] = **19**, numérotés de 0 à 18 :
//!
//! | jeu | figure de l'article | quoi |
//! |---|---|---|
//! | 0 à 5 | 9 | [`crate::balayage::jeu_rho`] : `ρ = 0,40 ; 0,41 ; 0,42 ; 0,44 ; 0,46 ; 0,50` (rang 1 à 6) |
//! | 6 à 11 | 10 | [`crate::balayage::jeu_beta`] : `β = 1,9 ; 2,2 ; 2,4 ; 2,6 ; 2,7 ; 2,8` |
//! | 12 à 17 | 12 | [`crate::balayage::jeu_mu`] : `μ = 0,04 ; 0,05 ; 0,06 ; 0,07 ; 0,08 ; 0,09` |
//! | 18 | 13 | le cristal du milieu de la figure 13 (« a stellar crystal with plate ends ») : `Parametres::lire("0.36", "1.09", "0.01", "0.0745", "0.0001", "0.14", "0.00001")` (dans l'ordre `ρ β α θ κ μ γ`) |
//!
//! Le jeu `j` de 0 à 17 a pour réglages `reglage.fixer(base, valeurs[j % 6])` du `JeuDeBalayage` de sa figure (le réglage balayé prend la valeur de son rang), pour rayon de domaine `JeuDeBalayage::rayon` (100) et pour nombre de pas `JeuDeBalayage::pas`
//! (2000 pour la figure 9, 1300 pour la figure 10, 2000 pour la figure 12) ; le jeu 18 a le rayon 100 et [`NEIGE_PAS_FIGURE_13`] = 3000 pas (un choix à nous : la figure 13 demande plus de 100 000 pas, voir `MODELE.md`). **Lu ou déduit** : les réglages des jeux 0 à 5 et 18 sont lus (le jeu 18 : le texte de l'article et la ligne « 13m » de son annexe disent les mêmes sept nombres ; les jeux 0 à 5 : les légendes de la figure 9 donnent `ρ`, la ligne « 9 » de l'annexe
//! les six autres, **sans sa colonne `ρ`**, et la ligne « 15tr » redonne les sept avec `ρ = .5` : rien n'est à deviner) ;
//! ceux des jeux 6 à 17 sont **déduits** (dans les lignes « 10 » et « 12 » de l'annexe la colonne du réglage qui varie est absente et aucune autre ligne ne les recoupe en entier : voir `references/etape-g2-valeurs.md`, V-G2-02 et V-G2-03).
//!
//! [`givre_neige_jeux`]`()` rend [`NEIGE_JEUX`]. [`givre_neige_jeu`]`(jeu, champ)` lit un champ du jeu `jeu` (de 0 à 18) **sans toucher à l'état** et sans rien démarrer :
//!
//! | `champ` | valeur |
//! |---|---|
//! | 0 | le numéro de la figure : 9, 10, 12 ou 13 |
//! | 1 | le rang du cristal dans sa figure, à partir de 1 (1 à 6 ; 1 pour la figure 13) |
//! | 2 | le nombre de cristaux de sa figure (6, 6, 6 ou 1) |
//! | 3 | le réglage qui varie dans la figure, par son numéro de réglage ci-dessous (0 pour `ρ`, 1 pour `β`, 5 pour `μ`) ; 7 pour la figure 13 (aucun) |
//! | 4 à 10 | `ρ`, `β`, `α`, `θ`, `κ`, `μ`, `γ` du jeu, en millionièmes |
//! | 11 | le rayon du domaine (100) |
//! | 12 | le nombre de pas |
//! | 13 | 0 si les réglages sont lus, 1 s'ils sont déduits (jeux 6 à 17) |
//!
//! Hors de portée (`jeu >= 19` ou `champ >= 14`, `u32::MAX` compris) : `u32::MAX` (aucune valeur du tableau n'est `u32::MAX`). **Les numéros de réglage** : 0 `ρ`, 1 `β`, 2 `α`, 3 `θ`, 4 `κ`, 5 `μ`, 6 `γ` (l'ordre de [`crate::neige::Parametres`]).
//!
//! **Démarrer.** [`givre_neige_demarrer`]`(jeu, rho, beta, kappa, mu)` démarre une neige : les réglages du jeu `jeu`, **sauf** `ρ`, `β`, `κ` et `μ`, qui prennent les quatre valeurs passées (en millionièmes, **dans l'ordre `ρ β κ μ`** : celui de [`crate::neige::Parametres`]) ; `Neige::essayer_new(rayon du jeu, réglages)` ; la durée est le nombre de pas du jeu.
//! L'état est remplacé **entièrement** (un métal en cours compris ; le temps 0, l'image, l'empreinte, le tampon de l'image nette, la mesure gardée de corrélation : après une DLA ou un claquage mesurés, [`givre_correlation_rayon`] rend 0 et [`givre_dimension`] `NaN` dès le démarrage de la neige, sans attendre un [`givre_mesurer`]).
//! **L'état n'est touché qu'une fois tout vérifié** (le jeu, les réglages, la neige construite) : c'est ce qui fait qu'un refus ne change rien.
//! Elle rend un code, **dans cet ordre** : 0 (démarrée), 1 (`jeu >= 19`), puis, par `Parametres::verifier` des réglages ainsi formés (le **premier** réglage hors plage dans l'ordre `ρ β α θ κ μ γ`) : 2 (`ρ` hors de `[0 ; 1]`, c'est-à-dire plus de 1 000 000), 3 (`β` hors de `[1 ; 8]`, c'est-à-dire moins de 1 000 000 ou plus de 8 000 000),
//! 4 (`κ` hors de `[0 ; 1]`), 5 (`μ` hors de `[0 ; 1]`), et 6 (tout autre refus : un autre nom rendu par `Parametres::verifier`, ou un `Err` de `Neige::essayer_new` ; inatteignable, `α`, `θ` et `γ` viennent d'un jeu valide et le rayon vaut 100). Un `ρ` fautif et un `κ` fautif donnent donc 2, un `κ` et un `μ` fautifs donnent 4. **Un refus ne change rien** (ni l'état, ni le tampon de l'image nette : comme un `givre_demarrer` refusé) et ne panique jamais, pour aucun `u32` (`u32::MAX` compris). Les quatre valeurs
//! sont **indépendantes du jeu** : `givre_neige_demarrer(j, ρ_j, β_j, κ_j, μ_j)` où ces quatre sont les champs 4, 5, 8 et 9 du jeu `j` redonne le jeu nommé tel quel (même état, même empreinte à chaque pas) ; le jeu ne fixe alors que `α`, `θ`, `γ`, le rayon et les pas.
//!
//! **La fin et le mur.** Le mur du domaine réfléchit (étape G1) : un cristal qui l'atteint n'est plus celui de l'article. Le scénario d'une neige s'arrête donc **au premier de deux événements** : la durée (le nombre de pas du jeu) ou **le mur**. La limite du mur est `limite = R · NEIGE_MUR_POURCENT / 100` (division entière ; `R` est le rayon du domaine : 65 pour 100)
//! avec [`NEIGE_MUR_POURCENT`] = 65 : la neige est **au mur** quand `Neige::rayon_cristal() >= limite`. [`givre_avancer`]`(n)` d'une neige joue `Neige::pas` au plus `min(n, durée − temps)` fois, en **vérifiant avant chaque pas** si la neige est au mur : si oui il s'arrête sans jouer ce pas, et rend le nombre de pas joués (0 si le scénario est fini :
//! durée atteinte ou au mur). Comme pour les autres modèles, un appel de `n` pas puis un de `m` donne exactement l'état d'un appel de `n + m` (la vérification se fait pas à pas : le découpage ne change rien), et un appel qui joue au moins un pas efface la mesure gardée, le tampon de l'image nette et rafraîchit l'image d'un pixel par case.
//! Mesuré (`MODELE.md`, étape G3) : les dix-huit cristaux des jeux 0 à 17 ont à la fin de leurs pas un rayon de 25 à 62 : **aucun n'est au mur** (ils jouent tous leurs pas) ; poursuivis au-delà de leurs pas, les trois plus rapides (les jeux 5, 6 et 12) ont exactement les mêmes cases rattachées que dans un
//! domaine de rayon 140, au même nombre de pas, **jusqu'au rayon 65** (le jeu 5 en diffère dès 70, le jeu 12 dès 75, le jeu 6 dès 85) ; sur trente tirages de réglages libres, six atteignent le rayon 60 et ont tous les mêmes cases jusqu'à 80. **La limite du mur n'est donc pas une garantie
//! de fidélité à l'article** : un arrêt, pas un certificat. Les dix-neuf jeux ont tous `R = 100` : la division entière de la limite (`R · 65 / 100`, par défaut) n'est donc éprouvée que là où elle tombe juste.
//! **Écriture** : la règle est « avant chaque pas » ; une boucle d'un pas à la fois (`Neige::rayon_cristal()`, puis `Neige::pas()`) la suit mot pour mot. Comme le rayon croît d'au plus 1 par pas, on peut jouer d'un coup `limite − rayon` pas sans revérifier (même état, moins de
//! parcours de `rayon_cristal`, qui lit toutes les cases) : **ce lot ne doit jamais être de 0 pas** (un `>` pour le `>=` de la règle : `limite − rayon = 0`, la boucle ne finit pas et le test non plus).
//!
//! **Lire.** [`givre_neige_reglage`]`(champ)` lit la neige **en cours** (démarrée, c'est-à-dire que le modèle en cours est une neige) : `champ` de 0 à 6 : `ρ`, `β`, `α`, `θ`, `κ`, `μ`, `γ` de la neige, en millionièmes (les quatre passés, et les trois du jeu) ; 7 : le numéro du jeu démarré ; 8 : le rayon du domaine ;
//! 9 : le nombre de pas (la durée). [`givre_neige_mesure`]`(champ)` mesure la neige en cours **à l'instant** (elle ne garde rien et ne change rien ; chaque appel recalcule : la page ne l'appelle pas à chaque image) : `champ` de 0 à 5 : les six mesures de [`crate::balayage::mesurer`] dans l'ordre de [`crate::balayage::Mesures`]
//! (`rattachees`, `rayon`, `compacite`, `pointes`, `aiguilles`, `hexagonalite`) ; 6 : **l'étiquette** de [`crate::balayage::classer`] de ces mesures, par son numéro (0 aucune, 1 plaque, 2 secteurs, 3 dendrite, 4 fougère : l'ordre de [`crate::balayage::Forme`] ; **c'est notre classement, pas celui de l'article** : `MODELE.md`, étape G2) ; 7 : 1 si la neige est au mur, 0 sinon.
//! Sans neige en cours (rien de démarré, ou le modèle en cours est un autre), ou pour un `champ` hors de portée : `u32::MAX` (aucune valeur du tableau n'est `u32::MAX`).
//!
//! **Le champ dessiné de la neige** (pour [`givre_nette_preparer`]). C'est `Neige::valeurs_du_cristal()` (étape G1 : le `brut` de la masse cristalline `c` si la case est rattachée, 0 sinon, **dans l'ordre canonique** de [`crate::reseau::Hexagone`]), `plein = `[`NEIGE_PLEIN`]` = 6 442 450 944` (1,5 : la masse cristalline `c`
//! qui donne le bleu le plus foncé, comme les images de G1 et G2) et **la vue de rayon** `rayon_vue = R · NEIGE_MUR_POURCENT / 100 + NEIGE_MARGE_VUE` (69 pour `R = 100` : la vue est **fixe**, elle ne suit pas le cristal : une neige arrêtée au mur y tient entière ; [`NEIGE_MARGE_VUE`] = 4) :
//! `rendre(R, &valeurs, &ReglagesImage { cote, rayon_vue, sur, plein })` avec `R` le rayon du domaine. Les codes et les bornes de [`givre_nette_preparer`] sont ceux de « L'image nette » (le modèle n'est jamais refusé par le code 1).
//!
//! **Le coût** (mesuré, natif : `MODELE.md`, étape G3). un pas à `R = 100` coûte de l'ordre de 0,9 ms (1000 pas : 0,87 à 0,89 s ; 1,7 à 1,8 ms quand les pas sont demandés un par un, parce que chaque appel qui joue rafraîchit l'image d'un pixel par case) ; l'image nette `(384, 2)` coûte 15 ms à préparer et 1,5 ms à lire, `(1024, 3)` 214 ms et 10 ms ; les huit mots de l'empreinte 25 à 28 ms (huit SHA-256 de 750 Ko) ; les huit champs de `givre_neige_mesure` 1 à 3 ms (chaque appel recalcule les mesures) ; un démarrage 3 ms. Le module sous Node coûte de l'ordre du double du natif (V7) : **non mesuré pour la neige** (le pilote le mesure). Un cristal de 2000 pas coûte donc de l'ordre de 1,8 s de calcul natif.
//!
//! **Ce que la neige de la vitrine n'est pas.** Ce n'est pas la neige de l'article à sa taille (400 à 600 cases de diamètre, 10 000 à 100 000 pas) : des stades précoces (25 à 62 de rayon) ; le mur est à nous ; ni le bruit `σ`, ni la 3D, ni la forme selon la température ; l'étiquette est notre classement. Aucun nombre publié n'est testé (l'article ne donne que des images et des réglages).
//!
//! # La masse de chaque case (étape V8)
//!
//! Deux fonctions de plus donnent à la page **la masse cristalline de chaque case de la neige**, en nombres : de quoi dessiner le cristal à la résolution de l'écran, avec une caméra libre, sans que le module rende l'image (l'image nette de V7 coûte, sous Node,
//! de 20 à 180 ms selon sa taille). Elles ne calculent rien de neuf : c'est une lecture de `Neige::valeurs_du_cristal` (étape G1), rangée dans un tampon de l'état.
//!
//! - [`givre_neige_masses_preparer`]`()` prend un **instantané** des masses cristallines de la neige en cours, dans un tampon de l'état, et rend le **nombre de cases** : `3 R (R + 1) + 1`, soit 30 301 pour `R = 100`. Sans neige en cours (rien de démarré, ou le modèle
//!   en cours n'est pas la neige : 0 à 7) elle rend 0 et **efface** le tampon. Elle seule calcule : `Neige::valeurs_du_cristal` recalcule un vecteur de 30 301 entiers, et le rappeler à chaque case rendrait la lecture quadratique.
//! - [`givre_neige_masse`]`(i)` rend la **masse de la case `i`** de l'instantané (de 0 à `nombre − 1`), ou `u32::MAX` si `i` est hors du tampon (`i >= nombre`, `u32::MAX` compris) ou s'il n'y a pas d'instantané (aucune préparation depuis le dernier démarrage, ou la dernière a
//!   rendu 0). **Une lecture ne recalcule rien et n'efface rien.** Aucune masse n'est `u32::MAX` (voir « L'unité »).
//!
//! **Quand l'instantané change.** Il garde l'état de la neige **tel qu'il était à sa préparation** : il n'en suit pas l'évolution.
//!
//! | appel | l'instantané |
//! |---|---|
//! | [`givre_neige_masses_preparer`] | est **remplacé** (la neige en cours, au temps où l'on est) ; **effacé** si elle rend 0 |
//! | [`givre_neige_demarrer`] ou [`givre_demarrer`] qui réussit | est **effacé** (l'état est remplacé entièrement : [`givre_neige_masse`] rend `u32::MAX` jusqu'à la préparation suivante) |
//! | [`givre_neige_demarrer`] ou [`givre_demarrer`] refusé | ne change pas (un refus ne change rien) |
//! | [`givre_avancer`], même s'il joue des pas | **ne change pas** : l'instantané reste celui de la dernière préparation (la page qui veut les masses du temps où elle est rappelle [`givre_neige_masses_preparer`]) |
//! | [`givre_nette_preparer`], [`givre_mesurer`], toutes les lectures | ne changent pas |
//!
//! **Ce que ces deux fonctions ne changent pas** : ni l'état de la neige, ni le temps, ni l'empreinte, ni l'image d'un pixel par case ([`givre_pixel`]), ni le tampon de l'image nette ([`givre_nette_pixel`]), ni les réglages et les mesures : octet pour octet. Les trente-deux fonctions
//! d'avant rendent ce qu'elles rendaient (l'état, l'empreinte et l'image des modèles 0 à 7 et de la neige).
//!
//! **L'ordre canonique des cases** (celui de [`crate::reseau::Hexagone`], que `Neige::valeurs_du_cristal` suit). `R` est le rayon du domaine (100 pour toute neige de la vitrine). Les cases sont numérotées de 0 à `3 R (R + 1)` **rangée par rangée, `r` croissant de `−R` à `R`, et dans chaque
//! rangée `q` croissant** ; la rangée `r` contient les `q` de `max(−R, −R − r)` à `min(R, R − r)` inclus, soit `2 R + 1 − |r|` cases. Autrement dit, l'indice `i` de la case `(q, r)` est le nombre de cases qui la précèdent dans cet ordre :
//!
//! ```text
//! i = 0
//! pour r de -R à R :
//!     pour q de max(-R, -R - r) à min(R, R - r) :        la case d'indice i est (q, r)
//!         i = i + 1
//! ```
//!
//! La rangée `r = −R` a `R + 1` cases (de `q = 0` à `q = R`) ; la case d'indice 0 est `(0, −R)` ; la case `(0, 0)` (le germe, au centre) est celle d'indice `3 R (R + 1) / 2` (15 150 pour `R = 100`) ; la dernière, d'indice `3 R (R + 1)`, est `(0, R)` (la rangée `r = R` a ses `q` de `−R` à `0`). Pour `R = 1`, l'ordre est
//! `(0, −1)`, `(1, −1)`, `(−1, 0)`, `(0, 0)`, `(1, 0)`, `(−1, 1)`, `(0, 1)`. Une case est dans le domaine si `max(|q|, |r|, |q + r|) <= R`. Les formules fermées : avec `debut = max(−R, −R − r)`, `i = avant(r) + (q − debut)` où `avant(r)`, le nombre de cases des rangées `−R` à `r − 1`, vaut
//! `(R + r) (2 R + 1) − (R − r + 1) (R + r) / 2` pour `r < 0` et `R (3 R + 1) / 2 + r (2 R + 1) − r (r − 1) / 2` pour `r >= 0` (divisions exactes).
//!
//! **L'unité.** Soit `brut` le champ `.0` (un `i64 >= 0`) de la masse cristalline `c` d'une case **rattachée** (le `Fixe` Q31.32 : `c = brut / 2^32`) ; la masse d'une case **non rattachée** vaut 0. L'instantané contient, pour la case `i` :
//!
//! ```text
//! masse(i) = brut >> 21      (le décalage arithmétique, c'est-à-dire floor(brut / 2^21) : on jette les 21 bits de poids faible)
//!          = floor(c × 2048)
//! ```
//!
//! L'unité est donc `2^-11 = 1/2048` de la masse d'une case de glace pleine (`c = 1` s'écrit 2048) : constante [`NEIGE_MASSE_DECALAGE`] = 21. Un `brut` négatif (il n'y en a pas : `c >= 0`) compterait pour 0, et une masse qui atteindrait ou dépasserait `u32::MAX` serait ramenée à `u32::MAX − 1` (la fonction est totale, et `u32::MAX` reste réservé à « pas de valeur ») : cela n'arrive jamais
//! pour une neige de la vitrine, dont la masse totale reste sous `ρ × 30 301 + 1 < 31 000`, donc chaque masse sous `31 000 × 2048 < 2^27` ; sur les dix-neuf jeux nommés la plus grande masse mesurée est de l'ordre de 3 (soit 6 300 environ).
//!
//! **Le rapport au dégradé (pourquoi cette unité).** Le dégradé de [`crate::rendu_hex`] fait `t = min(valeur, plein) × 1024 / plein` (division entière) avec `valeur = brut` et `plein = `[`NEIGE_PLEIN`]` = 6 442 450 944 = 3 × 2^31` pour la neige, soit `t = floor(min(brut, 3 × 2^31) / (3 × 2^21))`. Comme `a = brut >> 21` et
//! `3 × 2^31 = 3072 × 2^21`, **`t = floor(min(a, `[`NEIGE_MASSE_PLEIN`]`) / 3)` exactement** (`a = masse(i)`, [`NEIGE_MASSE_PLEIN`] = 3072 ; la division est entière, `t` va de 0 à 1024) : la couleur de l'image nette est une **fonction de la masse exportée**, sans arrondi à part. `2^-11` est la **plus grossière** des unités qui le permettent (une unité plus fine, `2^-12`, le permettrait aussi, avec des nombres deux fois plus grands ; une plus grossière, `2^-10`, ou des millionièmes ne le permettent pas : la frontière entre deux couleurs, `3/2048`, tombe au milieu d'une unité). La couleur est ensuite l'interpolation entière
//! entre les cinq arrêts `t = 0, 256, 512, 768, 1024` : `(255, 255, 255)`, `(198, 219, 239)`, `(107, 174, 214)`, `(33, 113, 181)`, `(8, 48, 107)` ; pour `t < 1024`, `s = t / 256`, `f = t % 256` et `canal = (arret_s × (256 − f) + arret_(s+1) × f + 128) >> 8` ; pour `t = 1024` le dernier arrêt (voir `rendu_hex`, « Le dégradé »).
//!
//! **La géométrie** (celle de `rendu_hex`, « La géométrie »). Une case est un **hexagone à plat en haut** (côtés haut et bas horizontaux, sommets à gauche et à droite), de côtés à la distance 1/2 de son centre : l'écart entre deux cases voisines vaut 1 (l'unité de la vue). Dans l'image, `X` croît vers la droite et `Y` vers le **bas**, l'origine
//! est le centre de la case `(0, 0)`, et le centre de la case `(q, r)` est
//!
//! ```text
//! X = -(√3 / 2) · r          Y = -(q + r / 2)          (un bras vers le haut : la direction (1, 0) est vers le haut)
//! ```
//!
//! `√3` n'est **jamais calculé** : on lit l'inverse rationnel `1 / √3 ≈ A / B` avec `A = 1 239 850 262` et `B = 2 147 483 647` (`B = 2^31 − 1`), ce qui rend tout le calcul exact en entiers.
//!
//! **De la masse à l'image nette** (de quoi retrouver, pixel pour pixel, `givre_nette_pixel` à partir des seules masses ; la page le fait à la résolution et avec la caméra qu'elle veut, en changeant `cote`, `V` et le centre). L'image nette de la neige est celle de `rendre` (V7, G3) avec le rayon du domaine `R`, la vue `V` = `R · 65 / 100 + 4` (69),
//! `cote` pair et `sur` : `N = cote × sur` ; pour le pixel `(px, py)` (colonne, ligne, de haut en bas, à partir de 0) et chaque échantillon `(i, j)` de `0` à `sur − 1`, `a = px × sur + i`, `b = py × sur + j`, `xs = 2 a + 1 − N`, `ys = 2 b + 1 − N`, `nx = xs (2 V + 1)`, `ny = ys (2 V + 1)` ; puis, en entiers
//! (des `i64` suffisent : `|nx|` et `|ny|` sont sous `2^20` pour `V = 69` et `N <= 4096`, et `A`, `B < 2^31`),
//!
//! ```text
//! Qn = -ny × B + nx × A     Rn = -2 × nx × A     Sn = ny × B + nx × A     M = 2 × N × B
//! arrondi(Z) = floor((2 Z + M) / (2 M))                         (la division est euclidienne : le quotient est arrondi vers moins l'infini)
//! rq, rr, rs = arrondi(Qn), arrondi(Rn), arrondi(Sn)           dq, dr, ds = |rq M − Qn|, |rr M − Rn|, |rs M − Sn|
//! si dq > dr et dq > ds : rq = −rr − rs ;  sinon si dr > ds : rr = −rq − rs                  la case de l'échantillon est (rq, rr)
//! ```
//!
//! L'échantillon est **blanc** `(255, 255, 255)` si `max(|rq|, |rr|, |rq + rr|) > R` ; sinon sa couleur est celle du dégradé de `t` calculé sur la masse de la case `(rq, rr)` (d'indice `i` ci-dessus). Le pixel est, **pour chaque canal**, `(somme des échantillons + sur² / 2) / sur²` (division entière) : les octets R, V, B de `givre_nette_pixel`.
//! Les nombres `Qn`, `Rn`, `Sn` et `M` dépassent `2^53` pour une vue ou une image plus grandes (un calcul en `f64` de JavaScript y perd des bits : `BigInt`) ; pour `V = 69` et `N <= 4096` `Qn`, `Rn`, `Sn`, `M` et `2 Z + M` restent sous `2^52`.
//!
//! **Hors de portée et cas.** Avant tout démarrage : [`givre_neige_masses_preparer`] rend 0 et [`givre_neige_masse`] rend `u32::MAX`. Pour un modèle de 0 à 7 : la préparation rend 0 et efface, la lecture rend `u32::MAX`. Pour une neige jamais préparée : `u32::MAX`. Après la fin du scénario (la durée ou le mur) : la préparation rend encore le nombre de cases
//! et l'instantané est l'état final. `i >= nombre`, jusqu'à `u32::MAX` : `u32::MAX`. **Aucune panique, jamais**, pour aucun `i`.
//!
//! **Le coût** (natif, `release`, médiane de 21 mesures sur le jeu 6 à 412 pas : `MODELE.md`, étape V8 ; le module sous Node : voir la fin du paragraphe) : une préparation recalcule 30 301 entiers et coûte 0,14 ms ; 30 301 lectures de [`givre_neige_masse`] (chacune un accès au tampon sous le verrou de l'état) coûtent 0,35 ms ; pour comparer, l'image nette `(384, 2)` préparée et lue pixel par pixel coûte 13,7 ms.
//! Le module WebAssembly, sous Node 20 (mesuré par le pilote sur la VM de preuve, Linux, le module reconstruit avec le prototype) : une préparation 0,07 ms, 30 301 lectures 0,27 ms, l'image nette `(384, 2)` préparée et lue 28,6 ms : lire toutes les masses coûte cent fois moins que faire rendre l'image par le module.
//!
//! # Le métal (étape P4)
//!
//! Quatre fonctions de plus (`givre_metal_*`) font pousser **la dendrite à quatre bras d'un métal pur** : le champ de phase de [`crate::dendrite`] (étape P2 : Karma et Rappel dans la forme de Kim et coll., anisotropie d'ordre 4, `f64` écrit par
//! paires), mesurée par [`crate::pointe`] (étape P3), **dans le même état global** que les autres modèles : un métal démarré est « le modèle en cours », et **toutes les fonctions qui existent déjà le jouent et le lisent** (le tableau plus bas).
//! [`givre_demarrer`] ne change pas (il n'a toujours que les modèles 0 à 7) ; le métal se démarre par [`givre_metal_demarrer`], qui remplace l'état entier comme lui, et un [`givre_demarrer`] ou un [`givre_neige_demarrer`] qui réussit remplace un métal
//! entièrement. Ce module ne calcule rien de neuf : il appelle `Dendrite::graine_ronde`, `Dendrite::avancer`, `Dendrite::position_pointe` et les fonctions de [`crate::pointe`], et rend leurs nombres tels quels (`f64` bit pour bit). **Le cœur
//! ne change pas** : `src/dendrite.rs`, `src/phase.rs` et `src/pointe.rs` sont ceux de P2 et P3 (`N_MAX` reste 16 384 ; la vitrine borne son côté, voir « La borne de la page »).
//!
//! **Démarrer.** [`givre_metal_demarrer`]`(epsilon_ppm, cote)` démarre le métal d'anisotropie `ε = epsilon_ppm / 10⁶` dans un quart de `cote × cote` cases. Elle rend un code, les vérifications **dans cet ordre** (le premier refus rend son code) :
//!
//! | code | sens |
//! |---|---|
//! | 0 | démarré |
//! | 1 | `epsilon_ppm` hors plage : plus de [`METAL_EPSILON_MAX_PPM`] (60 000, soit `ε = 0,06`) ; 0 est permis |
//! | 2 | `cote` hors plage : moins de [`METAL_COTE_MIN`] (128) ou plus de [`METAL_COTE_MAX`] (256), **refusé avant toute allocation** |
//! | 3 | `Dendrite::graine_ronde` refuse (tout `Err`) : inatteignable, les réglages ci-dessous sont valides et leur pas est la borne exacte |
//!
//! Un `epsilon_ppm` fautif et un `cote` fautif donnent donc 1. **Un refus ne change rien** (ni l'état en cours, ni le tampon de l'image nette, ni l'instantané des masses : comme un `givre_demarrer` refusé) et ne panique jamais, pour aucun `u32`.
//! **L'état n'est touché qu'une fois tout vérifié et la dendrite construite.** Le démarrage, dans cet ordre exact (chaque ligne un calcul en `f64`) :
//!
//! ```text
//! epsilon  = f64::from(epsilon_ppm) / 1_000_000.0                     (la division de deux flottants exacts : le flottant le plus proche de epsilon_ppm / 10⁶)
//! reglages = Reglages::depuis_capillarite(METAL_W0, METAL_D0, METAL_D, epsilon, METAL_DX, 1.0)        (W0 = 1, d0 = 0,5, D = 1, dx = 0,8 ; le 1.0 est un dt provisoire)
//! reglages.dt = reglages.dt_borne(METAL_DELTA, ModeU::Joue)           (Δ = 0,65 : le plus grand pas que P2 accepte, la borne exacte)
//! dendrite = Dendrite::graine_ronde(reglages, cote, Domaine::Quart, METAL_DELTA, METAL_RAYON, ModeU::Joue)   (la graine ronde de rayon 15, u joué)
//! limite   = f64::from(cote * METAL_MUR_POURCENT / 100) * METAL_DX  (la division est entière : cote · 55 / 100 cases ; la limite du mur, en longueur : voir « La fin et le mur du métal »)
//! ```
//!
//! puis le **relevé du pas 0** (voir « Les mesures du métal ») et l'état remplacé **entièrement** : le temps 0, l'empreinte, le tampon de l'image nette, la mesure gardée de corrélation, l'instantané des masses. `λ = A1 W0 / d0` et
//! `τ0 = λ A2 W0² / D` viennent de `depuis_capillarite` (P2 : cinétique nulle). Ce sont les réglages de la table II de Kim et coll. (`Δ = 0,65`, `d0 = 0,5`, `D = 1`) et la graine des tests de P2 et P3 ; **seuls `ε` et le côté se choisissent**.
//!
//! **Ce que les fonctions qui existent rendent pour le métal.** Rien de ce qu'elles rendent pour les modèles 0 à 7 et la neige ne change.
//!
//! | fonction | pour le métal |
//! |---|---|
//! | [`givre_avancer`] | joue des pas de `Dendrite::avancer`, en s'arrêtant au mur : voir « La fin et le mur du métal » |
//! | [`givre_temps`] | `Dendrite::pas_faits()` (en `u32`) : le nombre de pas joués |
//! | [`givre_duree`] | [`METAL_PAS`] (60 000) : le scénario s'arrête au plus tard là |
//! | [`givre_largeur`], [`givre_hauteur`], [`givre_pixel`] | 0, 0 et `u32::MAX` : le métal n'a pas d'image d'un pixel par case (la page dessine ses champs, voir « Les champs du métal ») |
//! | [`givre_sites`] | le nombre de cases du quart où `φ > 0` (le solide) |
//! | [`givre_rayon`] | le nombre de cases de la ligne 0 (l'axe `x`, `phi[0..cote]`) où `φ > 0` |
//! | [`givre_compacite`] | `NaN` (sans objet) |
//! | [`givre_empreinte_mot`] | les mots du SHA-256 de `Dendrite::ecriture_canonique()` (P2), donc de `Dendrite::empreinte()` : **l'empreinte du métal dans la page est celle du code natif** pour les mêmes `ε`, côté et nombre de pas |
//! | [`givre_mesurer`], [`givre_correlation_rayon`], [`givre_correlation_valeur`], [`givre_dimension`] | pas de mesure de corrélation : [`givre_mesurer`] rend 0, comme pour un flocon |
//! | [`givre_nette_preparer`] et les trois autres | le code 1 (le métal est sur une grille carrée : pas d'image nette), et la préparation efface le tampon comme pour la DLA |
//! | les fonctions de la neige ([`givre_neige_reglage`], [`givre_neige_mesure`], [`givre_neige_masses_preparer`], [`givre_neige_masse`]) | celles d'un modèle qui n'est pas la neige : `u32::MAX`, ou 0 et l'instantané effacé |
//!
//! **La fin et le mur du métal.** Le bord du quart est un mur sans flux (P2) : près de lui, la chaleur latente que le front dégage ne s'échappe plus et freine la pointe. Le scénario s'arrête donc **au premier de trois événements** : la durée
//! ([`METAL_PAS`] pas), **le mur**, ou une divergence. Le métal est **au mur** quand `Dendrite::position_pointe()` est `None` (aucune pointe : inatteignable aux réglages de la vitrine) ou vaut au moins `limite` (`position >= limite`, la limite
//! écrite au démarrage : la pointe à `cote · 55 / 100` cases du centre, la division étant entière, soit `⌊cote · 0,55⌋ × 0,8` en longueur ; [`METAL_MUR_POURCENT`] = 55). [`givre_avancer`]`(n)` d'un métal joue `Dendrite::avancer(1)` au plus `min(n, durée − temps)` fois, **en vérifiant avant chaque pas** si le métal est au mur
//! ou s'il a divergé : si oui il s'arrête sans jouer ce pas. Si `Dendrite::avancer(1)` rend une erreur (`Divergence` : jamais vue aux réglages de la vitrine, voir `MODELE.md`, étape P4), la dendrite garde l'état d'avant ce pas (P2), le pas ne compte
//! pas, le métal est marqué « divergé » et ne joue plus jamais. [`givre_avancer`] rend le nombre de pas joués (0 si le scénario est fini). Comme pour les autres modèles, un appel de `n` pas puis un de `m` donne exactement l'état d'un appel de `n + m`
//! (relevés compris : ils tombent sur des nombres de pas, pas sur des appels), et un appel qui joue au moins un pas efface la mesure gardée et le tampon de l'image nette.
//! **Pourquoi 55 %** (mesuré par le juge hors des tests, `MODELE.md`, étape P4 ; le test `le_mur_n_a_pas_d_effet_avant_la_limite` en fige un cas) : la même graine dans un quart de côté double donne la même pointe, à `1e-2` près en
//! longueur (un 80e de case), tant que la pointe est à plus de 45 % du côté du bord, pour `ε` = 0 ; 0,02 ; 0,04 ; 0,05 ; 0,06 aux côtés 96, 128, 192 et 256 (le pire : `ε = 0` au côté 256, où l'écart passe `1e-2` à 43,6 % du côté du bord) ;
//! à `1e-3` près pour ces `ε` dès 0,02. Plus près du bord, la pointe du petit quart ralentit nettement. **La limite est un arrêt, pas un certificat** : elle n'est mesurée qu'à ces côtés et ces `ε`. Aux réglages que la page offre (`ε` de 0 à
//! 0,06 par 0,005 ; côtés 128, 192 et 256), chacun des 39 scénarios joués jusqu'au bout s'arrête au mur, entre 7 815 et 37 598 pas (jamais à la durée), sans divergence, et `|φ|` n'y dépasse jamais 1 aux relevés (tous les 500 pas).
//!
//! **Les mesures du métal.** Le module **relève la pointe** au pas 0 (au démarrage) puis après chaque pas qui porte `Dendrite::pas_faits()` à un multiple de [`METAL_RELEVE`] (500) : le relevé est
//! `pointe::mesurer_pointe(&dendrite, METAL_PROFONDEUR)` (profondeur 2), `Ok` gardé tel quel, `Err` gardé comme un relevé vide (« pas de relevé ») **qui prend sa place** : à chaque relevé, le plus récent devient l'avant-dernier et le nouveau (vide ou non) le plus récent. Il garde **les deux derniers
//! relevés** (au démarrage il n'y en a qu'un). Un pas qui diverge ne compte pas : il ne déclenche aucun relevé.
//! [`givre_metal_mesure`]`(champ)` lit le métal **en cours** (rien ne change, rien n'est gardé ; les champs 0 à 2 lisent l'état à l'instant) :
//!
//! | `champ` | valeur (un `f64`) |
//! |---|---|
//! | 0 | la position de la pointe **maintenant** : `Dendrite::position_pointe()`, `NaN` si `None` |
//! | 1 | le temps maintenant : `Dendrite::temps()` (`pas_faits × dt`) |
//! | 2 | 1 si le métal est au mur (la règle ci-dessus : pas de pointe, ou la pointe à la limite ; la divergence n'y entre pas), 0 sinon |
//! | 3 | 1 si un pas a divergé, 0 sinon |
//! | 4 | le temps du dernier relevé (`Pointe::temps`) |
//! | 5 | la position du dernier relevé (`Pointe::position`) |
//! | 6 | le nombre de lignes du dernier relevé (`Pointe::lignes`, en `f64`) |
//! | 7 | le sommet de la parabole du dernier relevé (`Pointe::sommet`) |
//! | 8 | le rayon de la parabole du dernier relevé (`Pointe::rayon`) |
//! | 9 | la vitesse de la pointe : `pointe::vitesse_de_pointe(avant-dernier, dernier)` |
//! | 10 | la constante de sélection : `pointe::constante_de_selection(METAL_D0, Reglages::d, rayon du dernier relevé, vitesse du champ 9)` (`Reglages::d` vaut [`METAL_D`], 1) |
//!
//! Les champs 4 à 8 sont `NaN` sans dernier relevé (sa mesure a été refusée) ; le champ 9 est `NaN` s'il manque l'un des deux relevés (au démarrage, ou une mesure refusée) ou si `vitesse_de_pointe` refuse ; le champ 10 est `NaN` si le champ 9
//! l'est, s'il n'y a pas de dernier relevé ou si `constante_de_selection` refuse (une vitesse négative ou nulle, par exemple). Sans métal en cours (rien de démarré, ou le modèle en cours est un autre), ou pour un `champ` au-delà de 10 : `NaN`.
//! **Ce sont les mesures de notre mesure (P3)** : le rayon dépend de la profondeur (`MODELE.md`, étape P3) ; aucune n'est comparée à une valeur publiée.
//!
//! **Les réglages du métal.** [`givre_metal_reglage`]`(champ)` lit le métal **en cours** (un `f64` ; `NaN` sans métal en cours, ou pour un `champ` au-delà de 14) :
//!
//! | `champ` | valeur |
//! |---|---|
//! | 0 | `ε` (`Reglages::epsilon` de la dendrite : `epsilon_ppm / 10⁶`) |
//! | 1 | `Δ` ([`METAL_DELTA`], 0,65) |
//! | 2 | `d0` ([`METAL_D0`], 0,5) |
//! | 3 | `D` (`Reglages::d`) |
//! | 4 | `W0` (`Reglages::w0`) |
//! | 5 | `λ` (`Reglages::lambda`) |
//! | 6 | `τ0` (`Reglages::tau0`) |
//! | 7 | `dx` (`Reglages::dx`) |
//! | 8 | `dt` (`Reglages::dt` : la borne de P2) |
//! | 9 | le rayon de la graine ([`METAL_RAYON`], 15) |
//! | 10 | le côté du quart (`cote`, en `f64`) |
//! | 11 | la limite du mur (`limite`) |
//! | 12 | la durée ([`METAL_PAS`], en `f64`) |
//! | 13 | l'intervalle des relevés ([`METAL_RELEVE`], en `f64`) |
//! | 14 | la profondeur de la mesure du rayon ([`METAL_PROFONDEUR`], 2) |
//!
//! **Les champs du métal.** [`givre_metal_case`]`(champ, i)` rend `φ` (`champ` 0 : `Dendrite::phi()[i]`) ou `u` (`champ` 1 : `Dendrite::u()[i]`) de la case `i` du quart du métal **en cours**, bit pour bit ; les cases sont rangées **ligne par
//! ligne** (`i = ligne × cote + colonne`, de 0 à `cote² − 1` ; la ligne 0 est l'axe `x`, la colonne 0 l'axe `y` : P2, « Le domaine entier et le quart »). `NaN` sans métal en cours, pour `champ >= 2` ou pour `i >= cote²` (`u32::MAX` compris).
//! **Une lecture ne recalcule rien.** La page en tire son image (le quart montré en entier par miroir) : voir `docs/lecture.js`, `imageDuMetal`.
//!
//! **La borne de la page** ([`METAL_COTE_MAX`] = 256). `N_MAX` (16 384) est la borne du cœur ; la vitrine en garde une à elle, choisie sur le temps et la mémoire **mesurés dans le module sous Node** (Node 20, la VM de preuve,
//! Linux, avec d'autres travaux en cours ; le meilleur de trois mesures, `ε = 0,05`) : un pas coûte 0,48 ms au côté 128, 0,99 ms à 192, 1,78 ms à 256, 2,70 ms à 320, 4,06 ms à 384 et 7,42 ms à 512 (27 à 28 ns par case, le double
//! du natif à peu près), et la mémoire du module passe de 1,1 Mio à 2,6 Mio (côté 128), 4,3 Mio (192), 7,1 Mio (256), 13,4 Mio (384), 23,6 Mio (512). La page joue les pas dans un budget de 30 ms par image : au côté 256 une image
//! en joue une quinzaine, et une croissance jusqu'au mur (25 544 à 37 598 pas aux réglages de la page) coûte de 45 à 67 s de calcul pur, plus le dessin . **256 est le plus grand côté où l'on
//! peut encore regarder la dendrite pousser** : le temps borne la page, pas la mémoire. Lire les deux champs entiers (2 × 65 536 appels de [`givre_metal_case`]) coûte 2,6 ms à 256, l'empreinte 46 ms (huit SHA-256 d'un Mio).
//! Un côté hors de 128 à 256 est refusé par le code 2, **avant toute allocation** : au-delà de 256 pour le temps ; en deçà de 128, la dendrite n'a pas la place de se former avant le mur (au côté 128, la pointe s'arrête quand le
//! cristal n'est encore qu'un losange).
//!
//! **Ce que le métal de la vitrine n'est pas.** Notre modèle, en 2D, pas une reproduction : à ces réglages et `ε = 0,05`, la vitesse de pointe publiée (Kim et coll., table II) n'est pas atteinte (P2 : −13 % au pas 0,8, en régime établi) ;
//! le domaine est petit, le mur est à nous et la pointe s'arrête avant le bord ; le régime n'est pas établi aux petits côtés et aux faibles `ε` (sur les 200 dernières unités de temps, l'écart de la vitesse relevée y dépasse
//! nettement le bruit des relevés, sous 2 % ; au côté 256 et pour `ε` de 0,045 à 0,06, il reste à ce niveau, et pour `ε` = 0,05 et 0,06 la vitesse finale est à 0,4 % au plus du
//! régime établi que P3 mesure) ; le rayon et `σ*` sont ceux de notre mesure (P3). Ni bruit, ni branches latérales, ni 3D.
//!
//! # Les six bras (étape P5)
//!
//! Quatre fonctions de plus (`givre_six_*`) font pousser **le métal à six bras** : la dendrite de [`crate::dendrite_six`] (étape P5 : le champ de phase de P2 avec une anisotropie d'ordre 6, `a = 1 + ε cos 6θ`), **dans le même état global** que
//! les autres modèles et **de la même façon que le métal à quatre bras** (« Le métal ») : un six bras démarré est « le modèle en cours », toutes les fonctions qui existent déjà le jouent et le lisent (le tableau plus bas), et un
//! [`givre_demarrer`], un [`givre_neige_demarrer`] ou un [`givre_metal_demarrer`] qui réussit le remplace entièrement (comme [`givre_six_demarrer`] remplace tout autre modèle). **Le métal à quatre bras ne change pas d'un bit** :
//! [`givre_metal_demarrer`] garde sa signature, ses codes et ses nombres. **Un six bras n'est pas « un métal en cours » pour les lecteurs de P4** : [`givre_metal_reglage`], [`givre_metal_mesure`] et [`givre_metal_case`] rendent `NaN` quand le
//! modèle en cours est un six bras ; et les trois lecteurs de P5 rendent `NaN` quand le modèle en cours est un métal à quatre bras (ou tout autre modèle, ou rien). Ce module ne calcule rien de neuf, hors deux quotients (les vitesses, voir
//! « Les mesures du six bras ») : il appelle `DendriteSix::graine_ronde`, `DendriteSix::avancer`, `DendriteSix::position_pointe`, `DendriteSix::pointe_oblique` et `DendriteSix::ecart_des_bras`, et rend leurs nombres tels quels (`f64` bit pour bit).
//!
//! **Démarrer.** [`givre_six_demarrer`]`(epsilon_ppm, cote)` démarre le métal à six bras d'anisotropie `ε = epsilon_ppm / 10⁶` dans un quart de `cote × cote` cases. Elle rend un code, les vérifications **dans cet ordre** (le premier refus rend son code) :
//!
//! | code | sens |
//! |---|---|
//! | 0 | démarré |
//! | 1 | `epsilon_ppm` hors plage : moins de [`SIX_EPSILON_MIN_PPM`] (20 000, soit `ε = 0,02`) ou plus de [`SIX_EPSILON_MAX_PPM`] (27 500, soit `ε = 0,0275`) ; les deux bornes sont permises |
//! | 2 | `cote` hors plage : moins de [`METAL_COTE_MIN`] (128) ou plus de [`METAL_COTE_MAX`] (256), **refusé avant toute allocation** |
//! | 3 | `DendriteSix::graine_ronde` refuse (tout `Err`) : inatteignable, les réglages ci-dessous sont valides et leur pas est la borne exacte |
//!
//! Un `epsilon_ppm` fautif et un `cote` fautif donnent donc 1. **Un refus ne change rien** (ni l'état en cours, ni le tampon de l'image nette, ni l'instantané des masses) et ne panique jamais, pour aucun `u32`. **L'état n'est touché qu'une
//! fois tout vérifié et la dendrite construite.** Le démarrage, dans cet ordre exact (chaque ligne un calcul en `f64`) :
//!
//! ```text
//! epsilon  = f64::from(epsilon_ppm) / 1_000_000.0                     (la division de deux flottants exacts, comme pour le métal à quatre bras)
//! reglages = Reglages::depuis_capillarite(METAL_W0, METAL_D0, METAL_D, epsilon, METAL_DX, 1.0)        (les réglages du métal de P4 : W0 = 1, d0 = 0,5, D = 1, dx = 0,8 ; le 1.0 est un dt provisoire)
//! reglages.dt = dendrite_six::dt_borne_six(&reglages, METAL_DELTA, ModeU::Joue)                         (Δ = 0,65 : le plus grand pas que P5 accepte, la borne exacte, celle de l'ordre 6)
//! dendrite = DendriteSix::graine_ronde(reglages, cote, Domaine::Quart, METAL_DELTA, METAL_RAYON, ModeU::Joue)   (la graine ronde de rayon 15, u joué)
//! limite   = f64::from(cote * METAL_MUR_POURCENT / 100) * METAL_DX  (la division est entière : cote · 55 / 100 cases ; la limite du mur de P4)
//! ```
//!
//! puis le **relevé du pas 0** (voir « Les mesures du six bras ») et l'état remplacé **entièrement** (le temps 0, l'empreinte, le tampon de l'image nette, la mesure gardée de corrélation, l'instantané des masses). **Seuls `ε` et le côté se
//! choisissent** ; tout le reste est le réglage du métal de P4 (les mêmes constantes `METAL_*`).
//!
//! **Pourquoi cette plage de `ε`** (mesuré par le juge hors des tests : `MODELE.md`, étape P5). La raideur de l'interface exige `ε < 1/35` (0,02857 : `dendrite_six`). Et **la grille carrée n'a pas la symétrie d'ordre 6 : le bras à 60° pousse
//! plus vite que le bras d'axe**. Aux réglages de la vitrine, quand le bras d'axe s'arrête au mur, le bras à 60° le dépasse de 1,9 % à 4,1 % (l'écart de `DendriteSix::ecart_des_bras`, sur les douze scénarios `ε` = 0,02 ; 0,0225 ;
//! 0,025 ; 0,0275 aux côtés 128, 192 et 256 ; le plus grand au côté 256 et `ε = 0,02`), et sa pointe est tournée de 0,75° à 1,5° vers la diagonale. Sous `ε = 0,02` l'écart est plus grand (au côté 256 : 4,8 % à `ε = 0,015`, 7,1 % à
//! `ε = 0,005`) : en dessous de 0,02 la vitrine refuse. C'est un effet de la grille, pas du cristal : au pas de grille 0,4 il est environ quatre fois plus petit (0,5 % au lieu de 2,1 % pour le domaine du côté 128 ; mesuré à deux pas de grille et à `ε` = 0,02 et 0,0275 seulement).
//!
//! **Ce que les fonctions qui existent rendent pour le six bras** : ce qu'elles rendent pour le métal à quatre bras, lu dans la `DendriteSix`. Rien de ce qu'elles rendent pour les modèles 0 à 7, la neige et le métal à quatre bras ne change.
//!
//! | fonction | pour le six bras |
//! |---|---|
//! | [`givre_avancer`] | joue des pas de `DendriteSix::avancer`, en s'arrêtant au mur : voir « La fin et le mur du six bras » |
//! | [`givre_temps`] | `DendriteSix::pas_faits()` (en `u32`) |
//! | [`givre_duree`] | [`METAL_PAS`] (60 000) |
//! | [`givre_largeur`], [`givre_hauteur`], [`givre_pixel`] | 0, 0 et `u32::MAX` (pas d'image d'un pixel par case : la page dessine ses champs) |
//! | [`givre_sites`] | le nombre de cases du quart où `φ > 0` |
//! | [`givre_rayon`] | le nombre de cases de la ligne 0 (l'axe `x`, `phi[0..cote]`) où `φ > 0` |
//! | [`givre_compacite`] | `NaN` |
//! | [`givre_empreinte_mot`] | les mots du SHA-256 de `DendriteSix::ecriture_canonique()`, donc de `DendriteSix::empreinte()` : **l'empreinte du six bras dans la page est celle du code natif** pour les mêmes `ε`, côté et nombre de pas |
//! | [`givre_mesurer`] et les trois lecteurs de la corrélation | pas de mesure : [`givre_mesurer`] rend 0, comme pour un flocon |
//! | [`givre_nette_preparer`] et les trois autres | le code 1, et la préparation efface le tampon comme pour la DLA |
//! | les fonctions de la neige | celles d'un modèle qui n'est pas la neige : `u32::MAX`, ou 0 et l'instantané effacé |
//! | [`givre_metal_reglage`], [`givre_metal_mesure`], [`givre_metal_case`] | `NaN` (le six bras n'est pas le métal de P4) |
//!
//! **La fin et le mur du six bras.** La règle du métal à quatre bras, **sur le bras d'axe** : le scénario s'arrête au premier de trois événements, la durée ([`METAL_PAS`] pas), le mur, ou une divergence. Le six bras est **au mur** quand
//! `DendriteSix::position_pointe()` est `None` ou vaut au moins `limite` (`position >= limite`). [`givre_avancer`]`(n)` joue `DendriteSix::avancer(1)` au plus `min(n, durée − temps)` fois, **en vérifiant avant chaque pas** si le six bras est au
//! mur ou s'il a divergé : si oui il s'arrête sans jouer ce pas. Si `DendriteSix::avancer(1)` rend une erreur, la dendrite garde l'état d'avant ce pas, le pas ne compte pas, le six bras est marqué « divergé » et ne joue plus jamais.
//! [`givre_avancer`] rend le nombre de pas joués ; un appel de `n` pas puis un de `m` donne exactement l'état d'un appel de `n + m` (relevés compris), et un appel qui joue au moins un pas efface la mesure gardée et le tampon de l'image nette.
//! **Pourquoi la même limite, 55 %, et pourquoi le bras d'axe seul** (mesuré par le juge hors des tests, `MODELE.md`, étape P5 ; le test `le_mur_n_a_pas_d_effet_avant_la_limite_a_six_bras` en fige un cas) : le bras d'axe va vers le bord `x`,
//! le bras à 60° vers le bord `y` ; quand le bras d'axe est à la limite (environ 55 % du côté), la pointe du bras à 60° n'est qu'à 48 à 49 % du côté du centre en `y` (plus loin de son bord que le bras d'axe du sien). La même graine dans un quart de côté
//! double donne alors les deux mêmes pointes à 3,4e-5 près pour le bras d'axe et à 6e-6 près pour le bras à 60°, en longueur (les pires de six mesures), pour `ε` = 0,02 et 0,0275 aux côtés 128, 192 et 256. **La limite est un arrêt, pas un certificat.**
//! Aux réglages que la page offre, chacun des douze scénarios s'arrête au mur, entre 9 489 et 32 927 pas (jamais à la durée), sans divergence, et `|φ|` n'y dépasse jamais 1 aux relevés (tous les 500 pas).
//!
//! **Les mesures du six bras.** Le module **relève les deux pointes** au pas 0 (au démarrage) puis après chaque pas qui porte `DendriteSix::pas_faits()` à un multiple de [`METAL_RELEVE`] (500). Un relevé est trois nombres : le temps
//! (`DendriteSix::temps()`), la pointe du bras d'axe (`DendriteSix::position_pointe()`) et celle du bras à 60° (`DendriteSix::pointe_oblique()`), chacune gardée telle quelle (`Some` ou `None`). Le module garde **les deux derniers relevés** :
//! à chaque relevé, le plus récent devient l'avant-dernier et le nouveau le plus récent (au démarrage il n'y en a qu'un). Un pas qui diverge ne compte pas : il ne déclenche aucun relevé. [`givre_six_mesure`]`(champ)` lit le six bras
//! **en cours** (rien ne change, rien n'est gardé ; les champs 0 à 5 lisent l'état à l'instant) :
//!
//! | `champ` | valeur (un `f64`) |
//! |---|---|
//! | 0 | la pointe du bras d'axe **maintenant** : `DendriteSix::position_pointe()`, `NaN` si `None` |
//! | 1 | le temps maintenant : `DendriteSix::temps()` |
//! | 2 | 1 si le six bras est au mur (la règle ci-dessus ; la divergence n'y entre pas), 0 sinon |
//! | 3 | 1 si un pas a divergé, 0 sinon |
//! | 4 | la pointe du bras à 60° **maintenant** : `DendriteSix::pointe_oblique()`, `NaN` si `None` |
//! | 5 | l'écart des bras **maintenant** : `DendriteSix::ecart_des_bras()` (`(oblique − axe) / axe`, positif quand le bras à 60° est le plus long), `NaN` si `None` |
//! | 6 | le temps du dernier relevé |
//! | 7 | la pointe du bras d'axe au dernier relevé, `NaN` si `None` |
//! | 8 | la pointe du bras à 60° au dernier relevé, `NaN` si `None` |
//! | 9 | la vitesse du bras d'axe : `(axe du dernier − axe de l'avant-dernier) / (temps du dernier − temps de l'avant-dernier)` |
//! | 10 | la vitesse du bras à 60° : le même quotient sur les pointes du bras à 60° |
//!
//! Les champs 9 et 10 sont `NaN` s'il n'y a pas d'avant-dernier relevé (avant le pas 500), si l'une des deux pointes du quotient manque, ou si le quotient n'est pas fini. Sans six bras en cours (rien de démarré, ou le modèle en cours est
//! un autre, **le métal à quatre bras compris**), ou pour un `champ` au-delà de 10 : `NaN`. **Le rayon de la pointe et `σ*` ne sont pas mesurés à six bras** : [`crate::pointe`] (P3) ne lit que la dendrite de P2, et rien ne les remplace ici.
//!
//! **Les réglages du six bras.** [`givre_six_reglage`]`(champ)` lit le six bras **en cours** (un `f64` ; `NaN` sans six bras en cours, ou pour un `champ` au-delà de 13) :
//!
//! | `champ` | valeur |
//! |---|---|
//! | 0 | `ε` (`Reglages::epsilon` de la dendrite : `epsilon_ppm / 10⁶`) |
//! | 1 | `Δ` ([`METAL_DELTA`], 0,65) |
//! | 2 | `d0` ([`METAL_D0`], 0,5) |
//! | 3 | `D` (`Reglages::d`) |
//! | 4 | `W0` (`Reglages::w0`) |
//! | 5 | `λ` (`Reglages::lambda`) |
//! | 6 | `τ0` (`Reglages::tau0`) |
//! | 7 | `dx` (`Reglages::dx`) |
//! | 8 | `dt` (`Reglages::dt` : la borne de P5) |
//! | 9 | le rayon de la graine ([`METAL_RAYON`], 15) |
//! | 10 | le côté du quart (`cote`, en `f64`) |
//! | 11 | la limite du mur (`limite`) |
//! | 12 | la durée ([`METAL_PAS`], en `f64`) |
//! | 13 | l'intervalle des relevés ([`METAL_RELEVE`], en `f64`) |
//!
//! **Les champs du six bras.** [`givre_six_case`]`(champ, i)` rend `φ` (`champ` 0 : `DendriteSix::phi()[i]`) ou `u` (`champ` 1 : `DendriteSix::u()[i]`) de la case `i` du quart du six bras **en cours**, bit pour bit, les cases rangées ligne par
//! ligne comme pour le métal (`i = ligne × cote + colonne`). `NaN` sans six bras en cours, pour `champ >= 2` ou pour `i >= cote²` (`u32::MAX` compris). **Une lecture ne recalcule rien.** La page en tire son image par la fonction du métal
//! (`docs/lecture.js`, `imageDuMetal` : le quart montré en entier par miroir, donc **un cristal à six bras**).
//!
//! **Le coût et la borne de la page** (mesuré par le juge dans le module, **dans le navigateur intégré de son poste** (V8, Windows), pas sous Node sur la VM de preuve comme à P4 ; le meilleur de trois mesures de 200 pas, `ε = 0,025`) : un pas à
//! six bras coûte 0,32 ms au côté 128, 0,66 ms à 192 et 1,14 ms à 256 ; le métal à quatre bras, mesuré dans la même page au même moment : 0,29, 0,64 et 1,14 ms : **le six bras coûte de 1,00 à 1,12 fois le
//! quatre bras**. La borne de P4 ([`METAL_COTE_MAX`] = 256) est donc gardée : au côté 256, une croissance jusqu'au mur (30 807 à 32 927 pas) coûte de 35 à 38 s de calcul pur sur ce poste (le métal à quatre bras
//! de P4 : 25 544 à 37 598 pas). Lire les deux pointes et l'écart (`givre_six_mesure` 4 et 5) coûte moins de 0,002 ms.
//!
//! **Ce que le six bras de la vitrine n'est pas.** Notre modèle, en 2D : le champ de phase de P2 avec une anisotropie d'ordre 6 ; nous n'avons lu aucun article pour l'ordre 6 et aucune valeur publiée ne lui est comparée. Les six bras ne sont pas
//! égaux (la grille : voir plus haut). Le domaine est petit, le mur est à nous et la pointe s'arrête avant le bord ; le régime n'est pas établi (sur les 80 dernières unités de temps environ, la vitesse relevée du bras d'axe baisse encore de
//! 1,0 % à 8,4 % selon le scénario : la moyenne des quatre derniers relevés contre celle des quatre d'avant). Ni rayon de pointe, ni `σ*`, ni bruit, ni branches latérales, ni 3D.
//!
//! # Hors de portée
//!
//! [`givre_pixel`] rend `u32::MAX` hors de l'image ; [`givre_empreinte_mot`] rend 0 pour `i >= 8` ; [`givre_demarrer`] rend 0
//! pour un modèle qui n'existe pas (et ne change rien : tout modèle au-delà de 7) ; [`givre_avancer`] ne joue rien au-delà de la durée ; les
//! fonctions de la courbe sont dites plus haut (`NaN` hors de `η` de 0 à 3, code 5 sans travail) ; [`givre_nette_pixel`] rend `u32::MAX` hors du tampon, et
//! [`givre_nette_preparer`] rend un code (jamais une panique) pour un `cote` ou un `sur` absurde, `u32::MAX` compris ; les cinq fonctions de la neige rendent un code ou `u32::MAX` (jamais une panique) pour un
//! jeu, un réglage ou un champ absurde, `u32::MAX` compris (voir « La neige ») ; [`givre_neige_masse`] rend `u32::MAX` pour un `i` hors du tampon, `u32::MAX` compris (voir « La masse de chaque case ») ; les quatre fonctions du métal rendent un
//! code ou `NaN` (jamais une panique) pour une anisotropie, un côté, un champ ou une case absurdes, `u32::MAX` compris (voir « Le métal »), et les quatre du six bras de même (voir « Les six bras »).
//!
//! # La page
//!
//! `docs/index.html`, `docs/app.js` et `docs/lecture.js` font tourner ce module dans un navigateur ; leurs règles sont écrites
//! en tête de `tests/etape_5_page.rs` et, pour l'image nette (le canvas des modèles sur la grille hexagonale, qui n'a **pas** `image-rendering: pixelated`, et celui des modèles carrés, qui
//! l'a), de `tests/etape_v7_page.rs`, pour la neige (le panneau, les quatre curseurs, le menu des jeux nommés, les textes), de `tests/etape_g3_page.rs` et, pour le métal (son panneau, son canvas, ses textes, l'image tirée des champs), de `tests/etape_p4_page.rs`. `lecture.js` (l'empreinte, l'image, l'image nette et la graine que la page lit, sans DOM) est éprouvé
//! sous Node contre le code natif ; le reste de la page ne l'est que par sa forme : voir « Ce que cela n'établit pas » dans
//! `MODELE.md`. **Depuis l'étape V8, ces tests lisent tous les fichiers de `docs/`** (HTML et scripts en ligne, feuilles de style, scripts, workers, polices et images) et ne figent plus l'écriture de la page : elle peut être réécrite (un tiroir de réglages, des polices en `data:`,
//! des liens, un SVG, des workers qui calculent hors du fil de la page) tant qu'elle tient ses promesses (voir `MODELE.md`, étape V8, « Ce que les tests de la page figent, et ce qu'ils ne figent plus »).
//!
//! # Un conseil d'écriture (pas une règle : seule la description ci-dessus est imposée)
//!
//! L'état est un `enum` (un `Amas` ou un `Flocon`) avec la durée du scénario ; l'image se garde en mémoire et se refait quand
//! l'état a changé (après [`givre_avancer`] et [`givre_demarrer`]) : la page lit `largeur × hauteur` pixels une fois par
//! image, et `amas_colore` coûte à chaque appel une image entière. **Garder l'image est en pratique obligatoire** : sans cela
//! chaque `givre_pixel` refait l'image entière, et les tests, qui lisent des centaines de milliers de pixels, ne finissent plus
//! en dix minutes (mesuré sur le prototype sans cache : plus de 600 s, contre 4 s avec). Une image gardée d'avant un `avancer`
//! est la faute typique : les tests lisent l'image après chaque morceau.
//!
//! Pour l'image nette : le tampon est une image de plus (un champ `Option` de l'état, ou un second `static`), remise à « rien » aux trois endroits que « L'image nette » dit (un `givre_demarrer` qui réussit, un
//! `givre_avancer` qui joue, le début d'une préparation une fois l'état trouvé) et **nulle part ailleurs** (ni `givre_mesurer` ni une lecture ne l'effacent) ; une préparation recalcule toujours (jamais « le tampon a
//! déjà ce côté, je le rends ») ; `cote × sur` se compare à la borne après les vérifications de `cote` et de `sur` (ou en `u64`) : `u32::MAX × u32::MAX` déborde un `u32`.
//!
//! Pour la neige : une variante de plus de l'`enum` (la neige et le numéro de son jeu), donc un bras de plus dans chaque `match` sur le modèle (l'image, le temps, `givre_avancer`, les sites, le rayon, la compacité, l'empreinte, `givre_mesurer`, la préparation de l'image nette) ; rien d'autre ne change dans ces fonctions
//! (`givre_mesurer` rend 0 pour une neige et n'efface pas le tampon ; le tampon et l'image d'un pixel par case se refont aux mêmes endroits que pour un flocon). Deux `Parametres` existent (celui du flocon, celui de la neige) : en renommer un à l'importation. Clippy refuse un type écrit trop long
//! (`type_complexity` : un `match` plutôt qu'un tableau de fonctions) et une comparaison de bornes à la main (`manual_range_contains`).
//!
//! Pour les masses (étape V8) : un champ de plus de l'état, `masses: Option<Vec<u32>>`, rempli par [`givre_neige_masses_preparer`] (`neige.valeurs_du_cristal()` puis, pour chaque `brut`, `u32::try_from(brut.max(0) >> NEIGE_MASSE_DECALAGE)` ramené à `u32::MAX - 1` s'il ne tient pas), **à `None` à la construction de tout état** (donc à tout démarrage réussi : `Etat { …, masses: None }` dans [`givre_demarrer`] et [`givre_neige_demarrer`]) et **nulle part ailleurs**
//! (ni [`givre_avancer`], ni la préparation de l'image nette, ni `givre_mesurer` ne le touchent : le tampon des masses n'est pas celui de l'image nette, qui s'efface quand l'état avance). Ces deux fonctions ne prennent pas d'autre verrou que celui de l'état ; [`givre_neige_masse`] est un `Option::get` sur le tampon.
//!
//! Pour le métal (étape P4) : une variante de plus de l'`enum`, `Metal(Box<Metal>)` (clippy refuse une variante trop grosse : `large_enum_variant`), où `Metal` garde la dendrite, le côté, la limite, les deux derniers relevés
//! (`Option<Pointe>`) et la divergence ; un bras de plus dans chaque `match` sur le modèle (l'image : vide ; le temps : `pas_faits` ; `givre_avancer` : la boucle d'un pas à la fois de « La fin et le mur du métal », le relevé après le pas ;
//! les sites et le rayon ; la compacité ; l'empreinte ; `givre_mesurer`). `givre_nette_preparer` et les fonctions de la neige n'ont rien à changer (leurs motifs `Modele::Neige` et `Modele::Flocon | Modele::Neige` laissent déjà le métal
//! dehors). Les trois lecteurs prennent le verrou, regardent si le modèle en cours est un métal (`let Some(Modele::Metal(metal)) = … else { return f64::NAN }`) et lisent : aucun ne calcule rien qui reste.
//!
//! Pour le six bras (étape P5) : une variante de plus, `Six(Box<Six>)`, où `Six` garde la `DendriteSix`, le côté, la limite, les deux derniers relevés (l'avant-dernier dans une `Option`, le dernier toujours là : trois champs `temps`, `axe`,
//! `oblique`, les deux pointes en `Option<f64>`) et la divergence ; **un bras de plus dans chaque `match` sur le modèle, le jumeau de celui du métal** (l'image vide, le temps, la boucle de `givre_avancer` avec le mur avant le pas et le relevé
//! après, les sites, le rayon, la compacité, l'empreinte, `givre_mesurer`). Les trois lecteurs de P4 ne changent pas (leur motif `Modele::Metal` laisse déjà le six bras dehors) ; les trois lecteurs de P5 sont leurs jumeaux sur `Modele::Six`.

use std::sync::{Mutex, MutexGuard};

use crate::balayage::{Forme, Reglage, classer, jeu_beta, jeu_mu, jeu_rho, mesurer};
use crate::claquage::Claquage;
use crate::courbe::ErreurCourbe;
use crate::dendrite::{Dendrite, Domaine, ModeU, Reglages};
use crate::dendrite_six::{DendriteSix, dt_borne_six};
use crate::dla::{Amas, COTE_APERCU, amas_colore};
use crate::empreinte::sha256;
use crate::flocon::{Flocon, Parametres};
use crate::math::Fixe;
use crate::neige::{ErreurNeige, Neige, Parametres as ParametresNeige};
use crate::pointe::{Pointe, constante_de_selection, mesurer_pointe, vitesse_de_pointe};
use crate::rendu_hex::{ReglagesImage, rendre};

/// Une image d'aperçu gardée en mémoire : ses dimensions et ses octets R, V, B, ligne par ligne de haut en bas.
struct Image {
    largeur: u32,
    hauteur: u32,
    rvb: Vec<u8>,
}

/// Le modèle en cours : l'amas de DLA, le flocon de Reiter ou l'amas de claquage.
enum Modele {
    Dla(Amas),
    Flocon(Flocon),
    Claquage(Claquage),
    Neige(Neige, u32),
    Metal(Box<Metal>),
    Six(Box<Six>),
}

/// Le métal en cours : la dendrite, le côté du quart, la limite du mur, les deux derniers relevés de la pointe et la divergence (voir « Le métal »).
struct Metal {
    dendrite: Dendrite,
    cote: u32,
    limite: f64,
    avant: Option<Pointe>,
    dernier: Option<Pointe>,
    diverge: bool,
}

/// Le métal est au mur quand sa pointe n'existe pas ou atteint la limite (voir « La fin et le mur du métal »).
fn metal_au_mur(metal: &Metal) -> bool {
    match metal.dendrite.position_pointe() {
        Some(position) => position >= metal.limite,
        None => true,
    }
}

/// Un relevé du six bras : le temps et les deux pointes (voir « Les mesures du six bras »).
struct ReleveSix {
    temps: f64,
    axe: Option<f64>,
    oblique: Option<f64>,
}

/// Le six bras en cours : la dendrite, le côté du quart, la limite du mur, les deux derniers relevés et la divergence (voir « Les six bras »).
struct Six {
    dendrite: DendriteSix,
    cote: u32,
    limite: f64,
    avant: Option<ReleveSix>,
    dernier: ReleveSix,
    diverge: bool,
}

/// Le relevé du six bras : le temps et les deux pointes à l'instant (voir « Les mesures du six bras »).
fn releve_du_six(dendrite: &DendriteSix) -> ReleveSix {
    ReleveSix { temps: dendrite.temps(), axe: dendrite.position_pointe(), oblique: dendrite.pointe_oblique() }
}

/// Le six bras est au mur quand la pointe du bras d'axe n'existe pas ou atteint la limite (voir « La fin et le mur du six bras »).
fn six_au_mur(six: &Six) -> bool {
    match six.dendrite.position_pointe() {
        Some(position) => position >= six.limite,
        None => true,
    }
}

/// La vitesse d'une pointe entre l'avant-dernier relevé et le dernier (voir « Les mesures du six bras ») ; `NaN` si une pointe manque ou si le quotient n'est pas fini.
fn vitesse_du_six(avant: Option<&ReleveSix>, apres: &ReleveSix, pointe: impl Fn(&ReleveSix) -> Option<f64>) -> f64 {
    let Some(avant) = avant else { return f64::NAN };
    let (Some(a), Some(b)) = (pointe(avant), pointe(apres)) else { return f64::NAN };
    let vitesse = (b - a) / (apres.temps - avant.temps);
    if vitesse.is_finite() { vitesse } else { f64::NAN }
}

/// L'état global : le modèle, la durée de son scénario, l'image de l'état courant (refaite quand l'état change), la mesure
/// gardée de l'amas du moment (effacée dès que l'amas change) et le tampon de l'image nette (effacé dès que l'état change : voir « L'image nette »).
struct Etat {
    modele: Modele,
    duree: u32,
    image: Image,
    mesure: Option<crate::correlation::Mesure>,
    nette: Option<Image>,
    /// L'instantané des masses de la neige (voir « La masse de chaque case ») : `None` à la construction de tout état, rempli par `givre_neige_masses_preparer`, jamais touché ailleurs.
    masses: Option<Vec<u32>>,
}

/// Le plus grand amas que [`givre_mesurer`] mesure : 10 000 sites (voir « La mesure de la corrélation »).
pub const MESURE_SITES_MAX: usize = 10_000;

/// Les sites (germe compris) que les modèles 4 à 7 (le claquage `η = 0` à `3`) font croître : 400, 250, 150 et 100 (voir « Les huit modèles »). La
/// `duree` d'un modèle est ce nombre moins un.
pub const CLAQUAGE_SITES: [u32; 4] = [400, 250, 150, 100];

/// Les demi-côtés des modèles 4 à 7 : `demi_cote_de_la_courbe(η, CLAQUAGE_SITES[η])`, soit 70, 52, 49 et 48 (voir « Les huit modèles »).
pub const CLAQUAGE_DEMI_COTE: [u32; 4] = [70, 52, 49, 48];

/// La plus grande `taille` (sites par amas, germe compris) d'un travail de la courbe : 100 (voir « La courbe D(η) à la demande »).
pub const COURBE_TAILLE_MAX: u32 = 100;

/// Le plus petit nombre de graines d'un travail de la courbe : 2 (une erreur-type n'existe pas pour une seule).
pub const COURBE_GRAINES_MIN: u32 = 2;

/// Le plus grand nombre de graines d'un travail de la courbe : 8.
pub const COURBE_GRAINES_MAX: u32 = 8;

/// Le plus grand `cote` d'une image nette : 2048 pixels (voir « L'image nette »).
pub const NETTE_COTE_MAX: u32 = 2048;

/// Le plus grand `sur` d'une image nette : 4 (soit 16 échantillons par pixel).
pub const NETTE_SUR_MAX: u32 = 4;

/// Le plus grand côté de la grille d'échantillons d'une image nette, `cote × sur` : 4096 (soit 16 777 216 échantillons).
pub const NETTE_GRILLE_MAX: u32 = 4096;

/// Le nombre de jeux de réglages nommés de la neige : 19, de 0 à 18 (les trois figures 9, 10 et 12 à six cristaux, puis le cristal du milieu de la figure 13 ; voir « La neige »).
pub const NEIGE_JEUX: u32 = 19;

/// Le nombre de pas du jeu 18 (le cristal du milieu de la figure 13) : 3000 (voir « La neige »).
pub const NEIGE_PAS_FIGURE_13: u32 = 3000;

/// La limite du mur, en pourcentage du rayon du domaine : une neige est au mur quand le rayon de son cristal atteint `R · 65 / 100` (voir « La fin et le mur »).
pub const NEIGE_MUR_POURCENT: u32 = 65;

/// La marge de la vue de l'image nette de la neige, en cases, au-delà de la limite du mur : 4 (voir « Le champ dessiné de la neige »).
pub const NEIGE_MARGE_VUE: u32 = 4;

/// La masse cristalline qui donne le bleu le plus foncé de l'image nette de la neige : 1,5, soit `6 442 450 944` en `brut` (voir « Le champ dessiné de la neige »).
pub const NEIGE_PLEIN: i64 = 6_442_450_944;

/// Le nombre de bits que [`givre_neige_masse`] jette du `brut` de la masse cristalline : 21, soit l'unité `2^-11 = 1/2048` (voir « La masse de chaque case »).
pub const NEIGE_MASSE_DECALAGE: u32 = 21;

/// La masse (en unités de `2^-11`) qui donne le bleu le plus foncé de l'image nette de la neige : `NEIGE_PLEIN >> 21 = 3072` (soit 1,5 ; voir « La masse de chaque case »).
pub const NEIGE_MASSE_PLEIN: u32 = 3072;

/// La plus grande anisotropie que [`givre_metal_demarrer`] accepte, en millionièmes : 60 000, soit `ε = 0,06` (voir « Le métal »).
pub const METAL_EPSILON_MAX_PPM: u32 = 60_000;

/// La surfusion `Δ` du métal : 0,65 (Kim et coll., table II ; voir « Le métal »).
pub const METAL_DELTA: f64 = 0.65;

/// La longueur capillaire `d0` du métal : 0,5 (Kim et coll., table II).
pub const METAL_D0: f64 = 0.5;

/// La diffusivité `D` du métal : 1 (Kim et coll., table II).
pub const METAL_D: f64 = 1.0;

/// La largeur d'interface `W0` du métal : 1 (l'unité de longueur).
pub const METAL_W0: f64 = 1.0;

/// Le pas de grille `dx` du métal : 0,8.
pub const METAL_DX: f64 = 0.8;

/// Le rayon de la graine ronde du métal : 15 (en longueur ; 18,75 cases).
pub const METAL_RAYON: f64 = 15.0;

/// Le plus petit côté du quart que [`givre_metal_demarrer`] accepte : 128 cases (voir « Le métal »).
pub const METAL_COTE_MIN: u32 = 128;

/// Le plus grand côté du quart que [`givre_metal_demarrer`] accepte : 256 cases (voir « Le métal », « La borne de la page »).
pub const METAL_COTE_MAX: u32 = 256;

/// La limite du mur, en pourcentage du côté du quart : le métal est au mur quand sa pointe atteint `cote · 55 / 100` cases (division entière) depuis le centre (voir « La fin et le mur du métal »).
pub const METAL_MUR_POURCENT: u32 = 55;

/// La durée du métal, en pas de temps (voir « La fin et le mur du métal »).
pub const METAL_PAS: u32 = 60_000;

/// L'intervalle des relevés de la pointe, en pas de temps (voir « Les mesures du métal »).
pub const METAL_RELEVE: u32 = 500;

/// La profondeur de la mesure du rayon de la pointe (`pointe::mesurer_pointe`) : 2 (voir « Les mesures du métal »).
pub const METAL_PROFONDEUR: f64 = 2.0;

/// La plus petite anisotropie que [`givre_six_demarrer`] accepte, en millionièmes : 20 000, soit `ε = 0,02` (voir « Les six bras » : en dessous, l'écart des bras dépasse ce que la page annonce).
pub const SIX_EPSILON_MIN_PPM: u32 = 20_000;

/// La plus grande anisotropie que [`givre_six_demarrer`] accepte, en millionièmes : 27 500, soit `ε = 0,0275` (sous la borne de la raideur, `1/35` ; voir « Les six bras »).
pub const SIX_EPSILON_MAX_PPM: u32 = 27_500;

/// Le seul état de la vitrine ; `None` avant tout démarrage réussi.
static ETAT: Mutex<Option<Etat>> = Mutex::new(None);

/// Le travail de la courbe `D(η)` : ses paramètres, son avancement et les dimensions déjà obtenues, dans l'ordre des amas.
struct TravailCourbe {
    /// Le nombre de sites (germe compris) de chaque amas.
    taille: usize,
    /// Le nombre de graines par `η` (de 2 à 8).
    graines: u32,
    /// Le nombre d'amas faits (0 au démarrage, `total` à la fin).
    fait: u32,
    /// Le nombre total d'amas : `4 × graines`.
    total: u32,
    /// Le code d'arrêt (3, 4 ou 6) si un amas a échoué ; le travail n'avance alors plus.
    arret: Option<u32>,
    /// Les dimensions obtenues, dans l'ordre des amas (donc des `η`, puis des graines).
    dimensions: Vec<f64>,
}

/// L'état de la courbe : le travail en cours (aucun après un démarrage refusé ou avant tout appel) et le dernier code rendu par
/// `givre_courbe_demarrer` ou `givre_courbe_pas`. Indépendant de [`ETAT`] : `givre_demarrer` n'y touche pas.
struct EtatCourbe {
    travail: Option<TravailCourbe>,
    code: u32,
}

/// L'état de la courbe ; `None` avant tout démarrage de la courbe (un travail refusé laisse `travail` à `None`).
static COURBE: Mutex<EtatCourbe> = Mutex::new(EtatCourbe { travail: None, code: 0 });

/// Prend le verrou de l'état ; un verrou empoisonné par une panique se reprend par `into_inner` (jamais de panique ici).
fn verrouiller() -> MutexGuard<'static, Option<Etat>> {
    ETAT.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner())
}

/// Prend le verrou de l'état de la courbe ; un verrou empoisonné par une panique se reprend par `into_inner`.
fn verrouiller_courbe() -> MutexGuard<'static, EtatCourbe> {
    COURBE.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner())
}

/// L'image de l'aperçu d'un modèle : `amas_colore` pour la DLA et le claquage, `Flocon::apercu` pour un flocon.
fn image_de(modele: &Modele) -> Image {
    match modele {
        Modele::Dla(amas) => {
            let (largeur, hauteur, rvb) = amas_colore(amas.sites(), COTE_APERCU);
            Image { largeur, hauteur, rvb }
        }
        Modele::Claquage(claquage) => {
            let (largeur, hauteur, rvb) = amas_colore(claquage.sites(), COTE_APERCU);
            Image { largeur, hauteur, rvb }
        }
        Modele::Flocon(flocon) => {
            let cote = 2 * flocon.rayon() + 1;
            Image { largeur: cote, hauteur: cote, rvb: flocon.apercu() }
        }
        Modele::Neige(neige, _) => {
            let cote = 2 * neige.rayon() + 1;
            Image { largeur: cote, hauteur: cote, rvb: neige.apercu() }
        }
        Modele::Metal(_) => Image { largeur: 0, hauteur: 0, rvb: Vec::new() },
        Modele::Six(_) => Image { largeur: 0, hauteur: 0, rvb: Vec::new() },
    }
}

/// Le temps du modèle en cours (voir « Le temps ») : les sites moins le germe pour la DLA et le claquage, `Flocon::temps` sinon.
fn temps_de(modele: &Modele) -> u32 {
    match modele {
        Modele::Dla(amas) => amas.sites().len().saturating_sub(1) as u32,
        Modele::Claquage(claquage) => claquage.sites().len().saturating_sub(1) as u32,
        Modele::Flocon(flocon) => u32::try_from(flocon.temps()).unwrap_or(u32::MAX),
        Modele::Neige(neige, _) => u32::try_from(neige.temps()).unwrap_or(u32::MAX),
        Modele::Metal(metal) => u32::try_from(metal.dendrite.pas_faits()).unwrap_or(u32::MAX),
        Modele::Six(six) => u32::try_from(six.dendrite.pas_faits()).unwrap_or(u32::MAX),
    }
}

/// Le modèle de claquage `4 + η` d'exposant `η` (0 à 3) pour `graine`, avec son demi-côté et sa durée (voir « Les huit modèles ») ;
/// `None` si `modele` n'est pas de 4 à 7 (le calcul est alors refusé sans panique).
fn claquage_de(modele: u32, graine: u32) -> Option<(Modele, u32)> {
    let eta = modele.checked_sub(4)?;
    let &demi_cote = CLAQUAGE_DEMI_COTE.get(eta as usize)?;
    let &sites = CLAQUAGE_SITES.get(eta as usize)?;
    Some((Modele::Claquage(Claquage::new(u64::from(graine), demi_cote, eta)), sites.saturating_sub(1)))
}

/// Construit un flocon d'après les trois textes de paramètres du scénario ; `None` s'ils ne se lisent pas (ils se lisent).
fn flocon_de(rayon: u32, alpha: &str, beta: &str, gamma: &str) -> Option<Flocon> {
    let parametres = Parametres::lire(alpha, beta, gamma)?;
    Some(Flocon::new(rayon, parametres))
}

/// (Re)construit le modèle `modele` (0 à 7, voir « Les huit modèles ») au temps 0 et rend 1 ; `graine` n'est lue que par la
/// DLA (`Amas::new(u64::from(graine), 200)`) et le claquage (`Claquage::new(u64::from(graine), demi_cote, η)`) : un `u32` entier, de 0 à
/// `u32::MAX`, sans troncature ni signe ; elle est ignorée par les flocons, qui n'ont pas de hasard (la même graine n'importe laquelle
/// donne le même flocon).
///
/// Remplace entièrement l'état précédent : rappelée après des pas, elle repart de zéro. Elle ne touche pas au travail de la courbe. Pour
/// un `modele` qui n'est pas de 0 à 7, ne change rien (l'état précédent reste en place, ou l'absence d'état) et rend 0. Un démarrage qui réussit remplace aussi une neige ou un métal en cours.
#[allow(unused_variables)]
#[unsafe(no_mangle)]
pub extern "C" fn givre_demarrer(modele: u32, graine: u32) -> u32 {
    // Les réglages sont ceux des scénarios d'exemple (voir « Les quatre modèles ») : ils sont écrits ici, sans fichier.
    let construit = match modele {
        0 => Some((Modele::Dla(Amas::new(u64::from(graine), 200)), 2999)),
        1 => flocon_de(30, "1", "0", "0.05").map(|flocon| (Modele::Flocon(flocon), 400)),
        2 => flocon_de(40, "1", "0.45", "0.1").map(|flocon| (Modele::Flocon(flocon), 120)),
        3 => flocon_de(60, "1", "0.4", "0.001").map(|flocon| (Modele::Flocon(flocon), 800)),
        4..=7 => claquage_de(modele, graine),
        _ => None,
    };
    let Some((modele, duree)) = construit else { return 0 };
    let image = image_de(&modele);
    let mut garde = verrouiller();
    *garde = Some(Etat { modele, duree, image, mesure: None, nette: None, masses: None });
    1
}

/// Joue `min(n, duree - temps)` unités de temps (voir « Le temps ») et rend ce nombre : `n` si le scénario n'est pas fini, moins
/// (jusqu'à 0) s'il s'arrête avant, 0 pour `n = 0`. Un appel de `n` unités puis un de `m` donne exactement l'état d'un appel de
/// `n + m` (la dynamique ne dépend pas du découpage). Rend 0 et ne fait rien avant tout démarrage.
///
/// Pour la DLA, si une particule collait hors du réseau (un amas de 3000 sites tient largement dans le carré de côté 401 : cela
/// n'arrive pas en pratique), `givre_avancer` s'arrête là, sans panique, et rend ce qu'elle a joué ; de même pour le claquage si l'amas touchait la
/// frontière avant sa durée (aucun amas mesuré ne l'a fait, voir `MODELE.md`). Pour le claquage, chaque unité coûte la relaxation du champ : un appel de
/// beaucoup d'unités peut durer, au pire, le temps de la croissance entière (voir « Le temps »). Pour la neige et le métal, le mur arrête aussi le scénario (voir « La fin et le mur » et
/// « La fin et le mur du métal »).
#[allow(unused_variables)]
#[unsafe(no_mangle)]
pub extern "C" fn givre_avancer(n: u32) -> u32 {
    let mut garde = verrouiller();
    let Some(etat) = garde.as_mut() else { return 0 };
    let reste = etat.duree.saturating_sub(temps_de(&etat.modele));
    let a_jouer = n.min(reste);
    if a_jouer == 0 {
        return 0;
    }
    let jouees = match &mut etat.modele {
        Modele::Dla(amas) => {
            let mut jouees = 0;
            while jouees < a_jouer {
                if amas.essayer_ajouter().is_none() {
                    break;
                }
                jouees += 1;
            }
            jouees
        }
        Modele::Claquage(claquage) => {
            let mut jouees = 0;
            while jouees < a_jouer {
                if claquage.essayer_ajouter().is_none() {
                    break;
                }
                jouees += 1;
            }
            jouees
        }
        Modele::Flocon(flocon) => {
            flocon.avancer(u64::from(a_jouer));
            a_jouer
        }
        Modele::Neige(neige, _) => {
            let limite = limite_du_mur(neige.rayon());
            let mut jouees = 0;
            while jouees < a_jouer {
                let rayon = neige.rayon_cristal();
                if rayon >= limite {
                    break;
                }
                let lot = (limite - rayon).min(a_jouer - jouees);
                neige.avancer(u64::from(lot));
                jouees += lot;
            }
            jouees
        }
        Modele::Metal(metal) => {
            let mut jouees = 0;
            while jouees < a_jouer {
                if metal.diverge || metal_au_mur(metal) {
                    break;
                }
                if metal.dendrite.avancer(1).is_err() {
                    metal.diverge = true;
                    break;
                }
                jouees += 1;
                if metal.dendrite.pas_faits().is_multiple_of(u64::from(METAL_RELEVE)) {
                    metal.avant = metal.dernier.take();
                    metal.dernier = mesurer_pointe(&metal.dendrite, METAL_PROFONDEUR).ok();
                }
            }
            jouees
        }
        Modele::Six(six) => {
            let mut jouees = 0;
            while jouees < a_jouer {
                if six.diverge || six_au_mur(six) {
                    break;
                }
                if six.dendrite.avancer(1).is_err() {
                    six.diverge = true;
                    break;
                }
                jouees += 1;
                if six.dendrite.pas_faits().is_multiple_of(u64::from(METAL_RELEVE)) {
                    let nouveau = releve_du_six(&six.dendrite);
                    six.avant = Some(std::mem::replace(&mut six.dernier, nouveau));
                }
            }
            jouees
        }
    };
    if jouees > 0 {
        etat.mesure = None;
        etat.nette = None;
        etat.image = image_de(&etat.modele);
    }
    jouees
}

/// Le temps : les unités jouées depuis le démarrage (voir « Le temps »), de 0 à [`givre_duree`] ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_temps() -> u32 {
    let garde = verrouiller();
    garde.as_ref().map_or(0, |etat| temps_de(&etat.modele))
}

/// La durée du scénario du modèle en cours : 2999, 400, 120, 800, 399, 249, 149 ou 99 (voir « Les huit modèles »), le nombre de pas du jeu de la neige, [`METAL_PAS`] pour le métal ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_duree() -> u32 {
    let garde = verrouiller();
    garde.as_ref().map_or(0, |etat| etat.duree)
}

/// La largeur, en pixels, de l'image de l'état courant (voir « L'image ») ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_largeur() -> u32 {
    let garde = verrouiller();
    garde.as_ref().map_or(0, |etat| etat.image.largeur)
}

/// La hauteur, en pixels, de l'image de l'état courant (voir « L'image ») ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_hauteur() -> u32 {
    let garde = verrouiller();
    garde.as_ref().map_or(0, |etat| etat.image.hauteur)
}

/// La couleur du pixel `(x, y)` de l'image de l'état courant, empaquetée en `0x00RRGGBB` (voir « L'image »).
///
/// Rend `u32::MAX` si `x >= givre_largeur()`, si `y >= givre_hauteur()` et avant tout démarrage.
#[allow(unused_variables)]
#[unsafe(no_mangle)]
pub extern "C" fn givre_pixel(x: u32, y: u32) -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return u32::MAX };
    let image = &etat.image;
    if x >= image.largeur || y >= image.hauteur {
        return u32::MAX;
    }
    let indice = (y as usize)
        .checked_mul(image.largeur as usize)
        .and_then(|ligne| ligne.checked_add(x as usize))
        .and_then(|pixel| pixel.checked_mul(3));
    let Some(indice) = indice else { return u32::MAX };
    let Some(fin) = indice.checked_add(3) else { return u32::MAX };
    match image.rvb.get(indice..fin) {
        Some([r, v, b]) => (u32::from(*r) << 16) | (u32::from(*v) << 8) | u32::from(*b),
        _ => u32::MAX,
    }
}

/// Le nombre de sites de l'amas (germe compris) pour la DLA et le claquage, de cases gelées pour un flocon (voir « Les mesures »), de cases rattachées pour la neige, de cases du quart où `φ > 0`
/// pour le métal ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_sites() -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return 0 };
    match &etat.modele {
        Modele::Dla(amas) => amas.sites().len() as u32,
        Modele::Claquage(claquage) => claquage.sites().len() as u32,
        Modele::Flocon(flocon) => flocon.gelees() as u32,
        Modele::Neige(neige, _) => neige.cases_rattachees() as u32,
        Modele::Metal(metal) => metal.dendrite.phi().iter().filter(|phi| **phi > 0.0).count() as u32,
        Modele::Six(six) => six.dendrite.phi().iter().filter(|phi| **phi > 0.0).count() as u32,
    }
}

/// Le rayon de l'amas (DLA et claquage) ou du cristal (flocon, neige), voir « Les mesures » ; pour le métal, le nombre de cases de la ligne 0 où `φ > 0` ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_rayon() -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return 0 };
    match &etat.modele {
        Modele::Dla(amas) => amas.rayon(),
        Modele::Claquage(claquage) => claquage.rayon(),
        Modele::Flocon(flocon) => flocon.rayon_cristal(),
        Modele::Neige(neige, _) => neige.rayon_cristal(),
        Modele::Metal(metal) => {
            let n = metal.dendrite.n();
            metal.dendrite.phi().get(..n).map_or(0, |ligne| ligne.iter().filter(|phi| **phi > 0.0).count() as u32)
        }
        Modele::Six(six) => {
            let n = six.dendrite.n();
            six.dendrite.phi().get(..n).map_or(0, |ligne| ligne.iter().filter(|phi| **phi > 0.0).count() as u32)
        }
    }
}

/// La compacité du flocon (`Flocon::compacite().vers_f64()`, de 0 à 1) ; `NaN` pour la DLA, le claquage, la neige, le métal et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn givre_compacite() -> f64 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return f64::NAN };
    match &etat.modele {
        Modele::Dla(_) | Modele::Claquage(_) | Modele::Neige(..) | Modele::Metal(_) | Modele::Six(_) => f64::NAN,
        Modele::Flocon(flocon) => flocon.compacite().vers_f64(),
    }
}

/// Le `i`-ième mot (0 à 7) de 32 bits, gros-boutiste, du SHA-256 de l'écriture canonique de l'état (voir « L'empreinte »).
///
/// Les huit mots, chacun écrit sur 8 chiffres hexadécimaux minuscules et mis bout à bout dans l'ordre de 0 à 7, redonnent
/// `Amas::empreinte()` ou `Flocon::empreinte()` (64 caractères), `Claquage::empreinte()`, `Neige::empreinte()` ou, pour le métal, `Dendrite::empreinte()`. Rend 0 si `i >= 8` et avant tout démarrage.
#[allow(unused_variables)]
#[unsafe(no_mangle)]
pub extern "C" fn givre_empreinte_mot(i: u32) -> u32 {
    if i >= 8 {
        return 0;
    }
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return 0 };
    let ecriture = match &etat.modele {
        Modele::Dla(amas) => amas.ecriture_canonique(),
        Modele::Claquage(claquage) => claquage.ecriture_canonique(),
        Modele::Flocon(flocon) => flocon.ecriture_canonique(),
        Modele::Neige(neige, _) => neige.ecriture_canonique(),
        Modele::Metal(metal) => metal.dendrite.ecriture_canonique(),
        Modele::Six(six) => six.dendrite.ecriture_canonique(),
    };
    let empreinte = sha256(&ecriture);
    let debut = 4 * i as usize;
    let Some(fin) = debut.checked_add(4) else { return 0 };
    match empreinte.get(debut..fin) {
        Some([a, b, c, d]) => u32::from_be_bytes([*a, *b, *c, *d]),
        _ => 0,
    }
}

/// Mesure la dimension de l'amas du moment par la corrélation densité-densité (la fenêtre de [`crate::correlation`] pour la DLA, celle des petits amas de
/// [`crate::courbe`] pour le claquage), garde la courbe et rend son nombre de points ; 0 pour « pas de mesure » (voir « La mesure de la corrélation » :
/// flocon, amas trop petit ou de plus de [`MESURE_SITES_MAX`] sites, avant tout démarrage).
#[unsafe(no_mangle)]
pub extern "C" fn givre_mesurer() -> u32 {
    let mut garde = verrouiller();
    let Some(etat) = garde.as_mut() else { return 0 };
    let mesure = match &etat.modele {
        Modele::Dla(amas) => {
            if amas.sites().len() > MESURE_SITES_MAX {
                None
            } else {
                crate::correlation::mesure(amas.sites())
            }
        }
        Modele::Claquage(claquage) => {
            if claquage.sites().len() > MESURE_SITES_MAX {
                None
            } else {
                crate::courbe::mesure_petit_amas(claquage.sites())
            }
        }
        Modele::Flocon(_) | Modele::Neige(..) | Modele::Metal(_) | Modele::Six(_) => None,
    };
    match mesure {
        Some(mesure) => {
            let points = mesure.rayons.len() as u32;
            etat.mesure = Some(mesure);
            points
        }
        None => {
            etat.mesure = None;
            0
        }
    }
}

/// Le `i`-ième rayon de la fenêtre de la mesure gardée ; 0 sans mesure ou pour `i` hors de la courbe (voir « La mesure de la
/// corrélation »).
#[allow(unused_variables)]
#[unsafe(no_mangle)]
pub extern "C" fn givre_correlation_rayon(i: u32) -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return 0 };
    etat.mesure.as_ref().and_then(|mesure| mesure.rayons.get(i as usize)).copied().unwrap_or(0)
}

/// Le `C(r)` du `i`-ième rayon de la mesure gardée, bit pour bit celui de `correlation::mesure` ; `NaN` sans mesure ou pour `i` hors
/// de la courbe.
#[allow(unused_variables)]
#[unsafe(no_mangle)]
pub extern "C" fn givre_correlation_valeur(i: u32) -> f64 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return f64::NAN };
    etat.mesure.as_ref().and_then(|mesure| mesure.valeurs.get(i as usize)).copied().unwrap_or(f64::NAN)
}

/// La dimension de la mesure gardée, bit pour bit celle de `correlation::mesure` ; `NaN` sans mesure.
#[unsafe(no_mangle)]
pub extern "C" fn givre_dimension() -> f64 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return f64::NAN };
    etat.mesure.as_ref().map_or(f64::NAN, |mesure| mesure.dimension)
}

/// Démarre un travail de la courbe `D(η)` : `graines` amas de `taille` sites pour chacun des `η = 0, 1, 2, 3` (voir « La courbe D(η) à la demande »).
/// Efface d'abord le travail précédent, quoi qu'il arrive. Rend 0 (accepté ; `givre_courbe_fait` vaut 0 et `givre_courbe_total` vaut `4 × graines`),
/// 1 si `taille` n'est pas de 1 à [`COURBE_TAILLE_MAX`] ou 2 si `graines` n'est pas de [`COURBE_GRAINES_MIN`] à [`COURBE_GRAINES_MAX`] (la taille est
/// vérifiée d'abord ; aucun travail n'est alors démarré). Ne fait croître aucun amas : c'est `givre_courbe_pas` qui calcule. Ne panique jamais.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_demarrer(taille: u32, graines: u32) -> u32 {
    let mut garde = verrouiller_courbe();
    garde.travail = None;
    if taille == 0 || taille > COURBE_TAILLE_MAX {
        garde.code = 1;
        return 1;
    }
    if !(COURBE_GRAINES_MIN..=COURBE_GRAINES_MAX).contains(&graines) {
        garde.code = 2;
        return 2;
    }
    garde.travail = Some(TravailCourbe {
        taille: taille as usize,
        graines,
        fait: 0,
        total: 4 * graines,
        arret: None,
        dimensions: Vec::new(),
    });
    garde.code = 0;
    0
}

/// Le code d'erreur rendu pour une [`ErreurCourbe`] (voir la table de « La courbe D(η) à la demande »).
fn code_de_la_courbe(erreur: &ErreurCourbe) -> u32 {
    match erreur {
        ErreurCourbe::FrontiereTouchee { .. } => 3,
        ErreurCourbe::FenetreVide { .. } => 4,
        _ => 6,
    }
}

/// Fait **un** amas du travail de la courbe, le suivant (voir « La courbe D(η) à la demande »), et rend un code : 0 si l'amas est fait (ou si le travail est
/// déjà fini : rien ne change), 3, 4 ou 6 si cet amas échoue (le travail est alors arrêté, et tout appel de plus rend le même code sans rien faire), 5
/// s'il n'y a aucun travail. Quand l'amas fait est le dernier d'un `η`, le point de cet `η` est calculé. Ne panique jamais.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_pas() -> u32 {
    let mut garde = verrouiller_courbe();
    let Some(travail) = garde.travail.as_mut() else {
        garde.code = 5;
        return 5;
    };
    if let Some(code) = travail.arret {
        garde.code = code;
        return code;
    }
    if travail.fait >= travail.total {
        garde.code = 0;
        return 0;
    }
    let eta = travail.fait / travail.graines;
    let graine = u64::from(travail.fait % travail.graines + 1);
    let taille = travail.taille;
    let demi_cote = match crate::courbe::essayer_demi_cote_de_la_courbe(eta, taille) {
        Ok(demi_cote) => demi_cote,
        Err(erreur) => {
            let code = code_de_la_courbe(&erreur);
            travail.arret = Some(code);
            garde.code = code;
            return code;
        }
    };
    match crate::courbe::essayer_dimension_d_une_graine(eta, graine, taille, demi_cote) {
        Ok(dimension) => {
            travail.fait += 1;
            travail.dimensions.push(dimension);
            garde.code = 0;
            0
        }
        Err(erreur) => {
            let code = code_de_la_courbe(&erreur);
            travail.arret = Some(code);
            garde.code = code;
            code
        }
    }
}

/// Le nombre d'amas faits du travail de la courbe : 0 au démarrage, `4 × graines` à la fin ; 0 sans travail.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_fait() -> u32 {
    let garde = verrouiller_courbe();
    garde.travail.as_ref().map_or(0, |travail| travail.fait)
}

/// Le nombre total d'amas du travail de la courbe : `4 × graines` ; 0 sans travail.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_total() -> u32 {
    let garde = verrouiller_courbe();
    garde.travail.as_ref().map_or(0, |travail| travail.total)
}

/// Le code du dernier appel de `givre_courbe_demarrer` ou de `givre_courbe_pas` (voir la table de « La courbe D(η) à la demande ») ; 0 avant tout appel.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_code() -> u32 {
    verrouiller_courbe().code
}

/// La moyenne (`erreur_type` faux) ou l'erreur-type (vrai) du point de `eta` (0 à 3) une fois ses `graines` amas faits ; `NaN` avant, sans travail
/// et pour `eta > 3`.
fn statistique_de_la_courbe(eta: u32, erreur_type: bool) -> f64 {
    let garde = verrouiller_courbe();
    let Some(travail) = garde.travail.as_ref() else { return f64::NAN };
    if eta > 3 {
        return f64::NAN;
    }
    let graines = travail.graines as usize;
    let debut = eta as usize * graines;
    let Some(fin) = debut.checked_add(graines) else { return f64::NAN };
    if (travail.fait as usize) < fin {
        return f64::NAN;
    }
    let Some(valeurs) = travail.dimensions.get(debut..fin) else { return f64::NAN };
    if valeurs.len() < 2 {
        return f64::NAN;
    }
    let (moyenne, ecart_type) = crate::courbe::moyenne_et_erreur_type(valeurs);
    if erreur_type { ecart_type } else { moyenne }
}

/// La moyenne des dimensions du point de `eta` (0 à 3), bit pour bit celle de `essayer_point_de_la_courbe`, une fois les `graines` amas de cet `eta`
/// faits ; `NaN` avant, sans travail et pour `eta > 3`.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_moyenne(eta: u32) -> f64 {
    statistique_de_la_courbe(eta, false)
}

/// L'erreur-type de la moyenne du point de `eta` (0 à 3), bit pour bit celle de `essayer_point_de_la_courbe`, une fois les `graines` amas de cet `eta`
/// faits ; `NaN` avant, sans travail et pour `eta > 3`.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_erreur_type(eta: u32) -> f64 {
    statistique_de_la_courbe(eta, true)
}

/// Le repère publié de `eta` : `crate::courbe::publie(eta)` (`1,71`, `1,433`, `1,263` pour `η = 1, 2, 3`), `NaN` quand il n'y en a pas (`η = 0` et
/// `η >= 4`). Indépendant de tout travail et de tout modèle.
#[unsafe(no_mangle)]
pub extern "C" fn givre_courbe_repere(eta: u32) -> f64 {
    crate::courbe::publie(eta).unwrap_or(f64::NAN)
}

/// Le champ dessiné d'un flocon et son `plein` (voir « Le champ dessiné ») : une valeur entière par case, dans l'ordre
/// canonique de `Flocon::masses`, et `4 E`. Aucun `f64`, aucun débordement (arithmétique saturée).
fn champ_du_flocon(flocon: &Flocon, duree: u32) -> (Vec<i64>, i64) {
    let e = flocon.parametres().gamma.0.saturating_mul(i64::from(duree)).clamp(1, 1 << 58);
    let valeurs = flocon
        .masses()
        .iter()
        .map(|masse| if masse.0 < Fixe::UN.0 { 0 } else { (masse.0 - Fixe::UN.0).saturating_mul(3).saturating_add(e) })
        .collect();
    (valeurs, e.saturating_mul(4))
}

/// Prépare l'image nette du modèle en cours à `cote × cote` pixels et `sur × sur` échantillons par pixel, la garde dans le tampon et rend un code : 0 (l'image est
/// prête), 2 (rien n'est démarré), 1 (le modèle n'est pas sur la grille hexagonale), 3 (`cote` impair, inférieur à 2 ou supérieur à [`NETTE_COTE_MAX`]), 4 (`sur`
/// nul ou supérieur à [`NETTE_SUR_MAX`]), 5 (`cote × sur` supérieur à [`NETTE_GRILLE_MAX`]) ou 6 (`rendre` a refusé : jamais avec ces bornes), vérifiés dans cet ordre
/// (voir « L'image nette »). Une préparation qui échoue efface le tampon ; l'état, le temps, l'empreinte et l'image d'un pixel par case ne changent jamais. Ne panique jamais.
#[unsafe(no_mangle)]
pub extern "C" fn givre_nette_preparer(cote: u32, sur: u32) -> u32 {
    let mut garde = verrouiller();
    let Some(etat) = garde.as_mut() else { return 2 };
    etat.nette = None;
    if !matches!(etat.modele, Modele::Flocon(_) | Modele::Neige(..)) {
        return 1;
    }
    if !(2..=NETTE_COTE_MAX).contains(&cote) || !cote.is_multiple_of(2) {
        return 3;
    }
    if !(1..=NETTE_SUR_MAX).contains(&sur) {
        return 4;
    }
    if cote * sur > NETTE_GRILLE_MAX {
        return 5;
    }
    let (rayon, valeurs, plein, rayon_vue) = match &etat.modele {
        Modele::Flocon(flocon) => {
            let (valeurs, plein) = champ_du_flocon(flocon, etat.duree);
            (flocon.rayon(), valeurs, plein, flocon.rayon())
        }
        Modele::Neige(neige, _) => {
            (neige.rayon(), neige.valeurs_du_cristal(), NEIGE_PLEIN, limite_du_mur(neige.rayon()) + NEIGE_MARGE_VUE)
        }
        _ => return 1,
    };
    match rendre(rayon, &valeurs, &ReglagesImage { cote, rayon_vue, sur, plein }) {
        Ok(rvb) => {
            etat.nette = Some(Image { largeur: cote, hauteur: cote, rvb });
            0
        }
        Err(_) => 6,
    }
}

/// La largeur, en pixels, de l'image nette gardée (`cote` de la dernière préparation réussie) ; 0 sans tampon (voir « L'image nette »).
#[unsafe(no_mangle)]
pub extern "C" fn givre_nette_largeur() -> u32 {
    let garde = verrouiller();
    garde.as_ref().and_then(|etat| etat.nette.as_ref()).map_or(0, |image| image.largeur)
}

/// La hauteur, en pixels, de l'image nette gardée (`cote` de la dernière préparation réussie) ; 0 sans tampon (voir « L'image nette »).
#[unsafe(no_mangle)]
pub extern "C" fn givre_nette_hauteur() -> u32 {
    let garde = verrouiller();
    garde.as_ref().and_then(|etat| etat.nette.as_ref()).map_or(0, |image| image.hauteur)
}

/// La couleur du pixel `(x, y)` de l'image nette gardée, empaquetée en `0x00RRGGBB` comme [`givre_pixel`] (voir « L'image nette »). Rend `u32::MAX` si
/// `x >= givre_nette_largeur()`, si `y >= givre_nette_hauteur()` et sans tampon. Ne recalcule rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_nette_pixel(x: u32, y: u32) -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return u32::MAX };
    let Some(image) = etat.nette.as_ref() else { return u32::MAX };
    if x >= image.largeur || y >= image.hauteur {
        return u32::MAX;
    }
    let indice = (y as usize)
        .checked_mul(image.largeur as usize)
        .and_then(|ligne| ligne.checked_add(x as usize))
        .and_then(|pixel| pixel.checked_mul(3));
    let Some(indice) = indice else { return u32::MAX };
    let Some(fin) = indice.checked_add(3) else { return u32::MAX };
    match image.rvb.get(indice..fin) {
        Some([r, v, b]) => (u32::from(*r) << 16) | (u32::from(*v) << 8) | u32::from(*b),
        _ => u32::MAX,
    }
}

/// Un jeu nommé de la neige, lu dans `balayage` (une seule source) : la figure, le rang, le nombre de cristaux, le réglage balayé, les réglages, le rayon, les pas et « déduit ».
struct JeuNomme {
    figure: u32,
    rang: u32,
    cristaux: u32,
    balaye: u32,
    parametres: ParametresNeige,
    rayon: u32,
    pas: u32,
    deduit: u32,
}

/// Le jeu nommé `jeu` (de 0 à 18) ; `None` hors de portée (voir « Les jeux nommés »).
fn jeu_nomme(jeu: u32) -> Option<JeuNomme> {
    if jeu >= NEIGE_JEUX {
        return None;
    }
    if jeu == 18 {
        let parametres = ParametresNeige::lire("0.36", "1.09", "0.01", "0.0745", "0.0001", "0.14", "0.00001")?;
        return Some(JeuNomme {
            figure: 13,
            rang: 1,
            cristaux: 1,
            balaye: 7,
            parametres,
            rayon: 100,
            pas: NEIGE_PAS_FIGURE_13,
            deduit: 0,
        });
    }
    let (figure, balayage) = match jeu / 6 {
        0 => (9, jeu_rho()),
        1 => (10, jeu_beta()),
        _ => (12, jeu_mu()),
    };
    let rang = (jeu % 6) as usize;
    let valeur = *balayage.valeurs.get(rang)?;
    let parametres = balayage.reglage.fixer(balayage.base, valeur);
    let balaye = match balayage.reglage {
        Reglage::Rho => 0,
        Reglage::Beta => 1,
        _ => 5,
    };
    Some(JeuNomme {
        figure,
        rang: rang as u32 + 1,
        cristaux: u32::try_from(balayage.valeurs.len()).unwrap_or(u32::MAX),
        balaye,
        parametres,
        rayon: balayage.rayon,
        pas: u32::try_from(balayage.pas).unwrap_or(u32::MAX),
        deduit: u32::from(figure != 9),
    })
}

/// Le réglage `numero` (0 à 6 dans l'ordre `ρ β α θ κ μ γ`) de `parametres`, en millionièmes ; `u32::MAX` hors de portée.
fn reglage_en_ppm(parametres: &ParametresNeige, numero: u32) -> u32 {
    let brut = match numero {
        0 => parametres.rho.0,
        1 => parametres.beta.0,
        2 => parametres.alpha.0,
        3 => parametres.theta.0,
        4 => parametres.kappa.0,
        5 => parametres.mu.0,
        6 => parametres.gamma.0,
        _ => return u32::MAX,
    };
    u32::try_from((2_000_000 * i128::from(brut) + (1_i128 << 32)) / (1_i128 << 33)).unwrap_or(u32::MAX)
}

/// La limite du mur d'une neige de rayon `rayon` : `R · 65 / 100` (voir « La fin et le mur »).
fn limite_du_mur(rayon: u32) -> u32 {
    rayon.saturating_mul(NEIGE_MUR_POURCENT) / 100
}

/// Démarre une neige : les réglages du jeu nommé `jeu` (de 0 à 18, voir « La neige »), sauf `ρ`, `β`, `κ` et `μ` qui prennent `rho`, `beta`, `kappa` et `mu` (en millionièmes, dans cet ordre), le rayon et le nombre de pas du jeu ; remplace l'état entier
/// (le temps 0, l'image, l'empreinte, le tampon de l'image nette, la mesure gardée). Rend 0 (démarrée), 1 (`jeu >= 19`), 2 (`ρ` hors de `[0 ; 1]`), 3 (`β` hors de `[1 ; 8]`), 4 (`κ` hors de `[0 ; 1]`), 5 (`μ` hors de `[0 ; 1]`) ou 6 (tout autre refus : inatteignable), **dans cet ordre** ;
/// un refus ne change rien et rien ne panique, pour aucun `u32`.
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_demarrer(jeu: u32, rho: u32, beta: u32, kappa: u32, mu: u32) -> u32 {
    let Some(nomme) = jeu_nomme(jeu) else { return 1 };
    let parametres = ParametresNeige {
        rho: Fixe::rapport(i64::from(rho), 1_000_000),
        beta: Fixe::rapport(i64::from(beta), 1_000_000),
        kappa: Fixe::rapport(i64::from(kappa), 1_000_000),
        mu: Fixe::rapport(i64::from(mu), 1_000_000),
        ..nomme.parametres
    };
    if let Err(ErreurNeige::ParametreHorsPlage(nom)) = parametres.verifier() {
        return match nom {
            "rho" => 2,
            "beta" => 3,
            "kappa" => 4,
            "mu" => 5,
            _ => 6,
        };
    }
    let Ok(neige) = Neige::essayer_new(nomme.rayon, parametres) else { return 6 };
    let modele = Modele::Neige(neige, jeu);
    let image = image_de(&modele);
    let mut garde = verrouiller();
    *garde = Some(Etat { modele, duree: nomme.pas, image, mesure: None, nette: None, masses: None });
    0
}

/// Le nombre de jeux de réglages nommés de la neige : [`NEIGE_JEUX`], soit 19 (voir « La neige »).
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_jeux() -> u32 {
    NEIGE_JEUX
}

/// Un champ du jeu nommé `jeu` (de 0 à 18) : la figure, le rang, le nombre de cristaux, le réglage qui varie, les sept réglages en millionièmes, le rayon du domaine, le nombre de pas, « déduit » (voir « La neige » : le tableau des champs, de 0 à 13) ;
/// `u32::MAX` hors de portée. Ne dépend d'aucun état et n'en change aucun.
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_jeu(jeu: u32, champ: u32) -> u32 {
    let Some(nomme) = jeu_nomme(jeu) else { return u32::MAX };
    match champ {
        0 => nomme.figure,
        1 => nomme.rang,
        2 => nomme.cristaux,
        3 => nomme.balaye,
        4..=10 => reglage_en_ppm(&nomme.parametres, champ - 4),
        11 => nomme.rayon,
        12 => nomme.pas,
        13 => nomme.deduit,
        _ => u32::MAX,
    }
}

/// Un champ des réglages de la neige **en cours** : `ρ`, `β`, `α`, `θ`, `κ`, `μ`, `γ` en millionièmes (de 0 à 6), le numéro du jeu démarré (7), le rayon du domaine (8), le nombre de pas (9) ; `u32::MAX` sans neige en cours ou hors de portée (voir « La neige »).
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_reglage(champ: u32) -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return u32::MAX };
    let Modele::Neige(neige, jeu) = &etat.modele else { return u32::MAX };
    match champ {
        0..=6 => reglage_en_ppm(&neige.parametres(), champ),
        7 => *jeu,
        8 => neige.rayon(),
        9 => etat.duree,
        _ => u32::MAX,
    }
}

/// Une mesure de la neige **en cours**, à l'instant : les six mesures de `balayage::mesurer` (de 0 à 5), son étiquette de `balayage::classer` (6 : 0 aucune, 1 plaque, 2 secteurs, 3 dendrite, 4 fougère), « au mur » (7 : 1 ou 0) ; `u32::MAX` sans neige en cours ou hors de portée
/// (voir « La neige »). Ne garde rien et ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_mesure(champ: u32) -> u32 {
    let garde = verrouiller();
    let Some(etat) = garde.as_ref() else { return u32::MAX };
    let Modele::Neige(neige, _) = &etat.modele else { return u32::MAX };
    if champ > 7 {
        return u32::MAX;
    }
    if champ == 7 {
        return u32::from(neige.rayon_cristal() >= limite_du_mur(neige.rayon()));
    }
    let mesures = mesurer(neige);
    match champ {
        0 => mesures.rattachees,
        1 => mesures.rayon,
        2 => mesures.compacite,
        3 => mesures.pointes,
        4 => mesures.aiguilles,
        5 => mesures.hexagonalite,
        _ => match classer(&mesures) {
            Forme::Aucune => 0,
            Forme::Plaque => 1,
            Forme::Secteurs => 2,
            Forme::Dendrite => 3,
            Forme::Fougere => 4,
        },
    }
}

/// Prend un instantané des masses cristallines de la neige en cours (`Neige::valeurs_du_cristal`, dans l'ordre canonique, chacune ramenée à `brut >> 21`) dans le tampon de l'état et rend le nombre de cases (`3 R (R + 1) + 1` : 30 301 pour `R = 100`) ; sans neige en cours (rien de démarré, ou un autre
/// modèle) rend 0 et efface le tampon. Ne change ni l'état, ni le temps, ni l'empreinte, ni l'image d'un pixel par case, ni l'image nette. Ne panique jamais (voir « La masse de chaque case »).
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_masses_preparer() -> u32 {
    let mut garde = verrouiller();
    let Some(etat) = garde.as_mut() else { return 0 };
    let Modele::Neige(neige, _) = &etat.modele else {
        etat.masses = None;
        return 0;
    };
    let masses: Vec<u32> = neige
        .valeurs_du_cristal()
        .iter()
        .map(|brut| u32::try_from(brut.max(&0) >> NEIGE_MASSE_DECALAGE).unwrap_or(u32::MAX - 1))
        .collect();
    let nombre = u32::try_from(masses.len()).unwrap_or(u32::MAX - 1);
    etat.masses = Some(masses);
    nombre
}

/// La masse de la case `i` de l'instantané des masses (`valeurs_du_cristal()[i] >> 21`, en unités de `2^-11`), ou `u32::MAX` si `i` est hors du tampon ou s'il n'y a pas d'instantané. Ne recalcule rien et n'efface rien. Ne panique jamais (voir « La masse de chaque case »).
#[unsafe(no_mangle)]
pub extern "C" fn givre_neige_masse(i: u32) -> u32 {
    let garde = verrouiller();
    let Some(masses) = garde.as_ref().and_then(|etat| etat.masses.as_ref()) else { return u32::MAX };
    masses.get(i as usize).copied().unwrap_or(u32::MAX)
}

/// Démarre le métal : la graine ronde de P2 et P3 dans un quart de `cote` cases, d'anisotropie `epsilon_ppm` millionièmes (voir « Le métal ») ; remplace l'état entier. Rend 0 (démarré), 1 (`epsilon_ppm` au-delà de
/// [`METAL_EPSILON_MAX_PPM`]), 2 (`cote` hors de [`METAL_COTE_MIN`] à [`METAL_COTE_MAX`]) ou 3 (la graine est refusée par la bibliothèque : inatteignable), **dans cet ordre** ; un refus ne change rien et rien ne panique, pour aucun `u32`.
#[unsafe(no_mangle)]
pub extern "C" fn givre_metal_demarrer(epsilon_ppm: u32, cote: u32) -> u32 {
    if epsilon_ppm > METAL_EPSILON_MAX_PPM {
        return 1;
    }
    if !(METAL_COTE_MIN..=METAL_COTE_MAX).contains(&cote) {
        return 2;
    }
    let epsilon = f64::from(epsilon_ppm) / 1_000_000.0;
    let mut reglages = Reglages::depuis_capillarite(METAL_W0, METAL_D0, METAL_D, epsilon, METAL_DX, 1.0);
    reglages.dt = reglages.dt_borne(METAL_DELTA, ModeU::Joue);
    let Ok(dendrite) =
        Dendrite::graine_ronde(reglages, cote as usize, Domaine::Quart, METAL_DELTA, METAL_RAYON, ModeU::Joue)
    else {
        return 3;
    };
    let limite = f64::from(cote * METAL_MUR_POURCENT / 100) * METAL_DX;
    let dernier = mesurer_pointe(&dendrite, METAL_PROFONDEUR).ok();
    let modele = Modele::Metal(Box::new(Metal { dendrite, cote, limite, avant: None, dernier, diverge: false }));
    let image = image_de(&modele);
    *verrouiller() = Some(Etat { modele, duree: METAL_PAS, image, mesure: None, nette: None, masses: None });
    0
}

/// Un réglage du métal **en cours** (de 0 à 14 : voir « Le métal », le tableau des réglages) ; `NaN` sans métal en cours ou hors de portée. Ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_metal_reglage(champ: u32) -> f64 {
    let garde = verrouiller();
    let Some(Modele::Metal(metal)) = garde.as_ref().map(|etat| &etat.modele) else { return f64::NAN };
    let r = metal.dendrite.reglages();
    match champ {
        0 => r.epsilon,
        1 => METAL_DELTA,
        2 => METAL_D0,
        3 => r.d,
        4 => r.w0,
        5 => r.lambda,
        6 => r.tau0,
        7 => r.dx,
        8 => r.dt,
        9 => METAL_RAYON,
        10 => f64::from(metal.cote),
        11 => metal.limite,
        12 => f64::from(METAL_PAS),
        13 => f64::from(METAL_RELEVE),
        14 => METAL_PROFONDEUR,
        _ => f64::NAN,
    }
}

/// Une mesure du métal **en cours** (de 0 à 10 : voir « Les mesures du métal ») ; `NaN` sans métal en cours, hors de portée ou quand la mesure n'existe pas. Ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_metal_mesure(champ: u32) -> f64 {
    let garde = verrouiller();
    let Some(Modele::Metal(metal)) = garde.as_ref().map(|etat| &etat.modele) else { return f64::NAN };
    let dernier = metal.dernier.as_ref();
    match champ {
        0 => metal.dendrite.position_pointe().unwrap_or(f64::NAN),
        1 => metal.dendrite.temps(),
        2 => {
            if metal_au_mur(metal) {
                1.0
            } else {
                0.0
            }
        }
        3 => {
            if metal.diverge {
                1.0
            } else {
                0.0
            }
        }
        4 => dernier.map_or(f64::NAN, |pointe| pointe.temps),
        5 => dernier.map_or(f64::NAN, |pointe| pointe.position),
        6 => dernier.map_or(f64::NAN, |pointe| pointe.lignes as f64),
        7 => dernier.map_or(f64::NAN, |pointe| pointe.sommet),
        8 => dernier.map_or(f64::NAN, |pointe| pointe.rayon),
        9 => match (metal.avant.as_ref(), dernier) {
            (Some(avant), Some(dernier)) => vitesse_de_pointe(avant, dernier).unwrap_or(f64::NAN),
            _ => f64::NAN,
        },
        10 => match (metal.avant.as_ref(), dernier) {
            (Some(avant), Some(dernier)) => match vitesse_de_pointe(avant, dernier) {
                Ok(vitesse) => constante_de_selection(METAL_D0, metal.dendrite.reglages().d, dernier.rayon, vitesse)
                    .unwrap_or(f64::NAN),
                Err(_) => f64::NAN,
            },
            _ => f64::NAN,
        },
        _ => f64::NAN,
    }
}

/// `φ` (`champ` 0) ou `u` (`champ` 1) de la case `i` du quart du métal **en cours** (ligne par ligne, de 0 à `cote² − 1` : `Dendrite::phi()[i]`, `Dendrite::u()[i]`) ; `NaN` sans métal en cours ou hors de portée. Ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_metal_case(champ: u32, i: u32) -> f64 {
    let garde = verrouiller();
    let Some(Modele::Metal(metal)) = garde.as_ref().map(|etat| &etat.modele) else { return f64::NAN };
    let valeurs = match champ {
        0 => metal.dendrite.phi(),
        1 => metal.dendrite.u(),
        _ => return f64::NAN,
    };
    valeurs.get(i as usize).copied().unwrap_or(f64::NAN)
}

/// Démarre le métal à six bras : la graine ronde du métal dans un quart de `cote` cases, d'anisotropie d'ordre 6 `epsilon_ppm` millionièmes (voir « Les six bras ») ; remplace l'état entier. Rend 0 (démarré), 1 (`epsilon_ppm` hors de
/// [`SIX_EPSILON_MIN_PPM`] à [`SIX_EPSILON_MAX_PPM`]), 2 (`cote` hors de [`METAL_COTE_MIN`] à [`METAL_COTE_MAX`]) ou 3 (la graine est refusée par la bibliothèque : inatteignable), **dans cet ordre** ; un refus ne change rien et rien ne panique, pour aucun `u32`.
#[unsafe(no_mangle)]
pub extern "C" fn givre_six_demarrer(epsilon_ppm: u32, cote: u32) -> u32 {
    if !(SIX_EPSILON_MIN_PPM..=SIX_EPSILON_MAX_PPM).contains(&epsilon_ppm) {
        return 1;
    }
    if !(METAL_COTE_MIN..=METAL_COTE_MAX).contains(&cote) {
        return 2;
    }
    let epsilon = f64::from(epsilon_ppm) / 1_000_000.0;
    let mut reglages = Reglages::depuis_capillarite(METAL_W0, METAL_D0, METAL_D, epsilon, METAL_DX, 1.0);
    reglages.dt = dt_borne_six(&reglages, METAL_DELTA, ModeU::Joue);
    let Ok(dendrite) =
        DendriteSix::graine_ronde(reglages, cote as usize, Domaine::Quart, METAL_DELTA, METAL_RAYON, ModeU::Joue)
    else {
        return 3;
    };
    let limite = f64::from(cote * METAL_MUR_POURCENT / 100) * METAL_DX;
    let dernier = releve_du_six(&dendrite);
    let modele = Modele::Six(Box::new(Six { dendrite, cote, limite, avant: None, dernier, diverge: false }));
    let image = image_de(&modele);
    *verrouiller() = Some(Etat { modele, duree: METAL_PAS, image, mesure: None, nette: None, masses: None });
    0
}

/// Un réglage du six bras **en cours** (de 0 à 13 : voir « Les six bras », le tableau des réglages) ; `NaN` sans six bras en cours (le métal à quatre bras n'en est pas un) ou hors de portée. Ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_six_reglage(champ: u32) -> f64 {
    let garde = verrouiller();
    let Some(Modele::Six(six)) = garde.as_ref().map(|etat| &etat.modele) else { return f64::NAN };
    let r = six.dendrite.reglages();
    match champ {
        0 => r.epsilon,
        1 => METAL_DELTA,
        2 => METAL_D0,
        3 => r.d,
        4 => r.w0,
        5 => r.lambda,
        6 => r.tau0,
        7 => r.dx,
        8 => r.dt,
        9 => METAL_RAYON,
        10 => f64::from(six.cote),
        11 => six.limite,
        12 => f64::from(METAL_PAS),
        13 => f64::from(METAL_RELEVE),
        _ => f64::NAN,
    }
}

/// Une mesure du six bras **en cours** (de 0 à 10 : voir « Les mesures du six bras ») ; `NaN` sans six bras en cours, hors de portée ou quand la mesure n'existe pas. Ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_six_mesure(champ: u32) -> f64 {
    let garde = verrouiller();
    let Some(Modele::Six(six)) = garde.as_ref().map(|etat| &etat.modele) else { return f64::NAN };
    match champ {
        0 => six.dendrite.position_pointe().unwrap_or(f64::NAN),
        1 => six.dendrite.temps(),
        2 => {
            if six_au_mur(six) {
                1.0
            } else {
                0.0
            }
        }
        3 => {
            if six.diverge {
                1.0
            } else {
                0.0
            }
        }
        4 => six.dendrite.pointe_oblique().unwrap_or(f64::NAN),
        5 => six.dendrite.ecart_des_bras().unwrap_or(f64::NAN),
        6 => six.dernier.temps,
        7 => six.dernier.axe.unwrap_or(f64::NAN),
        8 => six.dernier.oblique.unwrap_or(f64::NAN),
        9 => vitesse_du_six(six.avant.as_ref(), &six.dernier, |releve| releve.axe),
        10 => vitesse_du_six(six.avant.as_ref(), &six.dernier, |releve| releve.oblique),
        _ => f64::NAN,
    }
}

/// `φ` (`champ` 0) ou `u` (`champ` 1) de la case `i` du quart du six bras **en cours** (ligne par ligne, de 0 à `cote² − 1` : `DendriteSix::phi()[i]`, `DendriteSix::u()[i]`) ; `NaN` sans six bras en cours ou hors de portée. Ne change rien.
#[unsafe(no_mangle)]
pub extern "C" fn givre_six_case(champ: u32, i: u32) -> f64 {
    let garde = verrouiller();
    let Some(Modele::Six(six)) = garde.as_ref().map(|etat| &etat.modele) else { return f64::NAN };
    let valeurs = match champ {
        0 => six.dendrite.phi(),
        1 => six.dendrite.u(),
        _ => return f64::NAN,
    };
    valeurs.get(i as usize).copied().unwrap_or(f64::NAN)
}
