//! La dendrite à six bras (étape P5) : le champ de phase de [`crate::dendrite`] (étape P2) avec une anisotropie d'ordre 6 au lieu de 4,
//! `a(n) = 1 + ε cos 6θ`, sur la même grille carrée, en `f64`, déterministe au bit près. Les deux miroirs (`x → −x`, `y → −y`) sont
//! exacts au bit près ; la transposition (`x ↔ y`) ne l'est plus : elle change `ε` en `−ε`, au bit près aussi.
//!
//! **Ce que ce module n'est pas** : nous n'avons lu aucun article pour l'ordre 6, et aucune valeur publiée ne lui est comparée.
//! C'est le modèle de P2, que rien ne change ici, avec un autre `a(n)` ; ses preuves sont une réduction exacte (à `ε = 0`, les bits de
//! P2), une réduction à l'ordre 2 en pas de grille (sur un front droit, la vitesse du modèle 1D de P1), des symétries et une mesure de
//! l'égalité des bras (`MODELE.md`, « Étape P5 »).
//! `src/dendrite.rs` ne change pas : ce module lui emprunte ses types ([`Reglages`], [`Domaine`], [`ModeU`], [`ErreurDendrite`]) et ses
//! constantes ([`GARDE`], [`MARGE`], [`N_MAX`]), et **relit `Reglages::epsilon` avec sa propre règle** (voir « Les erreurs »).
//!
//! # Le modèle
//!
//! Les équations de P2 (`φ = +1` dans le solide, `-1` dans le liquide, `u < 0` dans le liquide surfondu) :
//!
//! ```text
//! τ(n) ∂φ/∂t = ∇·(W(n)² ∇φ) + ∂x(|∇φ|² W(n) ∂W(n)/∂(∂xφ)) + ∂y(|∇φ|² W(n) ∂W(n)/∂(∂yφ)) + φ - φ³ - λ u (1 - φ²)²
//! ∂u/∂t    = D ∇²u + ½ ∂φ/∂t
//! W(n) = W0 a(n),   τ(n) = τ0 a(n)²,   a(n) = 1 + ε cos 6θ
//! ```
//!
//! (`n = ∇φ/|∇φ|`, `θ` l'angle de `n` avec l'axe `x`). Avec `s = φx²`, `t = φy²` et `r = s + t` :
//! `cos 6θ = (s³ − 15 s² t + 15 s t² − t³) / r³` : **seulement des carrés**. Les termes croisés, calculés à la main (et recoupés par
//! différences finies hors des tests) : `|∇φ|² ∂a/∂φx = φx · 12 ε t (3 s² − 10 s t + 3 t²) / r³` et
//! `|∇φ|² ∂a/∂φy = −φy · 12 ε s (3 s² − 10 s t + 3 t²) / r³`. Le flux de `φ` dans une direction est donc
//! `W0² · H6 · (gradient dans cette direction)`, avec le même facteur [`facteur_h6`]`(propre², autre², e, k)` pour les deux directions,
//! appelé avec `(ε, 12 ε)` pour un flux le long de `x` et avec `(−ε, −12 ε)` pour un flux le long de `y` (échanger `s` et `t` change le
//! signe de `cos 6θ` : `cos 6(90° − θ) = −cos 6θ`).
//!
//! **Pour `ε > 0`, `a` est maximal à `θ = 0°, 60°, 120°…`** : un bras pousse le long de l'axe `x` (et de son miroir), les autres à 60°
//! de lui ; aucun ne pousse le long de `y`. Pour `ε < 0` le cristal est tourné de 30° (un bras le long de `y`) : c'est le transposé du
//! premier. La raideur de l'interface est `a + a'' = 1 − 35 ε cos 6θ` : elle reste positive pour `|ε| < 1/35` ([`EPSILON_BORNE`]),
//! la plage permise.
//!
//! **Les réductions exactes.** À `ε = 0` : `H6 = 1` et `ac = 1` partout, la borne du pas est celle de P2 : **un pas de ce module et un
//! pas de [`crate::dendrite::Dendrite`] donnent les mêmes bits** (test `a_epsilon_nul_les_bits_de_p2`). Sur un front droit de normale
//! `x` (`φy = 0`) : `a = 1 + ε`, le terme croisé est nul ; de normale `y` : `a = 1 − ε` ; le modèle s'y réduit au modèle 1D de P1 avec
//! `W = W0 (1 ± ε)` et `τ = τ0 (1 ± ε)²` (test `fronts_droits_a_la_vitesse_exacte_de_p1`).
//!
//! # Le schéma, à la lettre
//!
//! **Cette section est la spécification** : une implémentation qui la suit donne EXACTEMENT les mêmes bits. C'est le schéma de P2
//! (`src/dendrite.rs`, « Le schéma, à la lettre »), récrit ici en entier ; seuls changent le facteur des flux, `ac` et les constantes
//! de l'anisotropie.
//!
//! Une grille `n × n` (`n >= 3`), au pas `dx` ; la case `(i, j)` (`i` la ligne, `j` la colonne ; stockage ligne par ligne,
//! `phi[i * n + j]`) est lue comme le point `(x, y)` avec `x` croissant avec `j` et `y` croissant avec `i`. Ses voisines : `x+` =
//! `(i, j+1)`, `x-` = `(i, j-1)`, `y+` = `(i+1, j)`, `y-` = `(i-1, j)`, et les diagonales. **Hors de la grille, la voisine est la case
//! du bord par miroir** : `φ[-1][j] = φ[0][j]`, `φ[n][j] = φ[n-1][j]`, `φ[i][-1] = φ[i][0]`, `φ[i][n] = φ[i][n-1]`, et
//! `φ[-1][-1] = φ[0][0]` (de même aux autres coins), de même pour `u`. Un pas lit **seulement l'ancien état** et écrit le nouveau. Le
//! pas est le même pour les deux domaines.
//!
//! Constantes, calculées **une fois** en `f64`, dans cet ordre exact d'opérations (`e` est `Reglages::epsilon`, avec son signe) :
//!
//! ```text
//! ig  = 1 / dx            ig2 = 0.5 * ig        ig4 = 0.25 * ig
//! w2  = w0 * w0           e   = epsilon         k12 = 12 * e
//! r0  = dt / tau0         c_u = (d * dt) / (dx * dx)
//! ```
//!
//! **Le cube `C6`** ([`c6`]). Pour deux réels `s` et `t` :
//!
//! ```text
//! C6(s, t) = (((s * s) * s) - ((t * t) * t)) + ((15 * (s * t)) * (t - s))            (= s³ − 15 s² t + 15 s t² − t³ = r³ cos 6θ)
//! ```
//!
//! Cette écriture rend `C6(t, s)` égal à `-C6(s, t)` **au bit près** (chaque différence change de signe exactement, `s * t` et
//! `t * s` sont le même flottant).
//!
//! **Le facteur `H6`** ([`facteur_h6`]). Pour `s >= 0` (le carré de la composante du gradient dans la direction du flux), `t >= 0` (le
//! carré de l'autre composante), et deux constantes `e` et `k` : `r = s + t` ; si `r < GARDE` (`1e-24`, strict), `H6 = 1` ; sinon :
//!
//! ```text
//! r3 = (r * r) * r
//! a  = 1 + (e * C6(s, t)) / r3
//! b  = (k * (t * ((3 * ((s * s) + (t * t))) - (10 * (s * t))))) / r3
//! H6(s, t, e, k) = a * (a + b)
//! ```
//!
//! **Les flux** (de `φ`, aux faces des cases). La face `x` entre `(i, j)` et `(i, j+1)` (`j` de `-1` à `n-1` : les faces des bords
//! sont celles de la case et de sa voisine miroir) :
//!
//! ```text
//! gn = (phi[i][j+1] - phi[i][j]) * ig
//! gt = (( phi[i+1][j] + phi[i+1][j+1] ) - ( phi[i-1][j] + phi[i-1][j+1] )) * ig4       (le gradient en y à la face)
//! Fx[i][j] = (w2 * H6(gn * gn, gt * gt, e, k12)) * gn
//! ```
//!
//! La face `y` entre `(i, j)` et `(i+1, j)` (`i` de `-1` à `n-1`), **avec `-e` et `-k12`** (les opposés, exacts) :
//!
//! ```text
//! gn = (phi[i+1][j] - phi[i][j]) * ig
//! gt = (( phi[i][j+1] + phi[i+1][j+1] ) - ( phi[i][j-1] + phi[i+1][j-1] )) * ig4       (le gradient en x à la face)
//! Fy[i][j] = (w2 * H6(gn * gn, gt * gt, -e, -k12)) * gn
//! ```
//!
//! **Pour chaque case `(i, j)`**, `ph = phi[i][j]` (l'ancien) :
//!
//! ```text
//! dxx   = Fx[i][j] - Fx[i][j-1]
//! dyy   = Fy[i][j] - Fy[i-1][j]
//! div   = (dxx + dyy) * ig
//! gxc   = (phi[i][j+1] - phi[i][j-1]) * ig2            gyc = (phi[i+1][j] - phi[i-1][j]) * ig2     (gradient au centre)
//! p = gxc * gxc;   q = gyc * gyc;   rs = p + q
//! ac    = 1                                                   si rs < GARDE
//!       = 1 + (e * C6(p, q)) / ((rs * rs) * rs)                sinon                                  (a(n) au centre)
//! f     = ph - (ph * ph) * ph
//! qq    = 1 - ph * ph
//! g     = (lambda * u[i][j]) * (qq * qq)
//! rate  = div + (f - g)
//! dphi  = (r0 * rate) / (ac * ac)                              (le `dt / τ(n)`)
//! phi'  = ph + dphi
//! ```
//!
//! et, **si `u` est joué** ([`ModeU::Joue`]) :
//!
//! ```text
//! lap_u = ((u[i][j+1] + u[i][j-1]) + (u[i+1][j] + u[i-1][j])) - 4 * u[i][j]
//! u'    = u[i][j] + (c_u * lap_u + 0.5 * dphi)                 (la chaleur latente, avec le dphi de CE pas)
//! ```
//!
//! si `u` est gelé ([`ModeU::Gele`]) : `u' = u`. Chaque `*`, `+`, `-`, `/` est une opération `f64` **dans l'ordre des parenthèses
//! ci-dessus**, sans `mul_add`, sans factorisation. `-e` est l'opposé (`0.0 - e` donnerait `+0.0` pour `e = +0.0` : écrire `-e` ; à
//! `ε = 0` le signe du zéro n'a aucun effet sur les bits du résultat : `1 + ±0 = 1`). La bibliothèque donne les bits d'un naïf écrit
//! dans les tests d'après cette section (`six_egale_au_naif_bit_pour_bit`) et ceux d'un code Python écrit d'après elle
//! (`empreintes_de_reference_des_six_bras`).
//!
//! **Pourquoi les deux miroirs tiennent au bit près, et ce que devient la transposition.** `H6` et `ac` ne dépendent que des carrés
//! des gradients (un miroir change le signe d'un gradient, jamais son carré) ; chaque différence antisymétrique a pour image son
//! opposé exact ; chaque somme qu'un miroir échange est une somme de **deux** paires (`(a + b) + (c + d)`, `(a + b) - (c + d)`).
//! Sans ces paires les miroirs se perdent (`sans_paires_perd_les_miroirs`). La transposition échange les faces `x` et `y`, donc `e` et
//! `-e` : **l'état transposé joué avec `−ε` est, au bit près, le transposé de l'état joué avec `ε`**
//! (`la_transposition_change_le_signe_d_epsilon`) ; avec le même `ε` il ne l'est pas, sauf à `ε = 0`.
//!
//! **La garde.** Là où `|∇φ|² < 1e-24`, `H6 = 1` et `ac = 1`. La garde est faite sur la somme, et le seuil est strict (à `1e-24`
//! exactement, c'est le calcul normal : `facteur_h6_a_la_main`).
//!
//! # Le domaine entier et le quart
//!
//! Comme en P2 : [`Domaine::Entier`], la graine ronde au centre de la grille ; [`Domaine::Quart`], le quart supérieur droit d'un
//! domaine entier de côté `2 n`, la case `(0, 0)` touchant le centre. **Le quart calculé seul est, au bit près, le quart du domaine
//! entier de côté `2 n`** (les deux miroirs sont exacts : `le_quart_est_le_quart_du_domaine_entier_a_six_bras`). Le cristal entier a
//! six bras : dans le quart, le bras d'axe (le long de `x`, la ligne `0`) et le bras à 60° ; les quatre autres sont leurs images par
//! les miroirs.
//!
//! # La graine ronde
//!
//! [`DendriteSix::graine_ronde`] : **exactement celle de P2** (`src/dendrite.rs`, « La graine ronde »). Le centre de la case `(i, j)`
//! est, pour `Entier`, `x = (j - (n-1)/2) * dx` et `y = (i - (n-1)/2) * dx` (`(n - 1) as f64 / 2.0`) ; pour `Quart`,
//! `x = (j + 0.5) * dx`, `y = (i + 0.5) * dx`. Puis `ray = sqrt(x * x + y * y)`, `s = (ray - rayon) / (w0 * SQRT_2)`
//! (`std::f64::consts::SQRT_2`), `φ = 0 - clamp(s, -1, 1)`, et `u = 0 - (delta * ((1 - φ) * 0.5))`. Les écritures `0 - x` (et non
//! `-x`) donnent `+0.0` pour `x = +0.0`.
//!
//! # La stabilité : refuser avant tout calcul
//!
//! [`dt_borne_six`]. Avec `U = max |u|` de l'état de départ (`u.iter().fold(0.0, |m, v| m.max(v.abs()))` ; pour la graine ronde,
//! `U = delta`), dans cet ordre exact d'opérations :
//!
//! ```text
//! ea      = |epsilon|                                      (`f64::abs`)
//! dx2     = dx * dx
//! s_max   = (w0 * w0) * ((1 - ea) * (1 + 35 * ea))         la raideur maximale du terme anisotrope : le maximum de
//!                                                          W² + (W²)''/2 pour a = 1 + ε cos 6θ, atteint à cos 6θ = −1 (pour ea < 0,24)
//! tau_min = tau0 * ((1 - ea) * (1 - ea))
//! dt_phi  = (2 * tau_min) / ((((8 * s_max) / dx2) + 2) + ((1.54 * lambda) * U))
//! dt_u    = 1 / (((4 * d) / dx2) + (lambda / (4 * tau_min)))                       (seulement si u est joué)
//! dt_borne = 0.5 * min(dt_phi, dt_u)           (`dt_phi` seul si u est gelé ; `min` est `f64::min`)
//! ```
//!
//! C'est la borne de P2 avec `35` à la place de `15` (à `ε = 0`, les mêmes bits). **Ce qu'elle promet, à l'égalité mesurée
//! seulement** : à `dt = dt_borne` exactement, aucune `Divergence` et `|φ| <= max(1, |φ| de départ) + 1e-12` aux relevés, sur les
//! réglages tirés du test `la_zone_sure_a_six_bras` (la plage y est écrite) et sur la dendrite pleine de la page
//! (`MODELE.md`, « Étape P5 »). C'est une mesure, pas une démonstration.
//!
//! # Les deux pointes et l'écart des bras
//!
//! **Le bras d'axe.** [`DendriteSix::position_pointe`] : la règle de P2 (domaine `Quart` seulement, `None` sinon) : sur la ligne
//! `i = 0`, `j` est le plus petit indice (de `0` à `n - 2`) avec `φ[0][j] > 0` (strict) et `φ[0][j+1] <= 0` (large) ; la position est
//! `((j as f64 + 0.5) * dx) + dx * (φ[0][j] / (φ[0][j] - φ[0][j+1]))` ; `None` s'il n'y a pas de `j`.
//!
//! **Le bras à 60°.** [`DendriteSix::pointe_oblique`] (domaine `Quart` seulement, `None` sinon) : la distance au centre du premier
//! zéro de `φ` le long du rayon à 60° de l'axe `x`, `φ` étant interpolé entre les centres des cases. À la lettre, **en cases** (le
//! pas de grille n'entre qu'à la fin), avec [`PAS_DU_RAYON`] `= 0.5` et [`SIN_60`] `= 0.8660254037844386` (`√3/2`) : le point `k`
//! (`k = 0, 1, 2…`) est à `c_k = (k as f64) * PAS_DU_RAYON` cases du centre. La valeur `v_k` de `φ` en ce point :
//!
//! ```text
//! fj = (c_k * 0.5) - 0.5           fi = (c_k * SIN_60) - 0.5      (le point, en cases, compté depuis le centre de la case (0, 0))
//! j0 = floor(fj)                   i0 = floor(fi)                 (`f64::floor` ; -1 ou plus)
//! tj = fj - j0                     ti = fi - i0
//! jb = j0 + 1   ja = max(j0, 0)    ib = i0 + 1   ia = max(i0, 0)  (en entiers : l'indice -1 est la case 0, son miroir)
//! bas  = phi[ia][ja] + (tj * (phi[ia][jb] - phi[ia][ja]))
//! haut = phi[ib][ja] + (tj * (phi[ib][jb] - phi[ib][ja]))
//! v_k  = bas + (ti * (haut - bas))
//! ```
//!
//! **Le point `k` est hors du quart si `jb > n - 1` ou `ib > n - 1`** (il lui manque une case). On parcourt `k = 0, 1, 2…` : dès que
//! le point `k + 1` est hors du quart, le résultat est `None` ; sinon, si `v_k > 0` (strict) et `v_{k+1} <= 0` (large), le résultat est
//! `(c_k + (PAS_DU_RAYON * (v_k / (v_k - v_{k+1})))) * dx` et la recherche s'arrête (le premier `k`). Le point `0` est le centre
//! (`fj = fi = -0.5`, `tj = ti = 0.5`, les quatre cases lues sont la case `(0, 0)` : `v_0 = φ[0][0]`).
//!
//! **L'écart des bras.** [`DendriteSix::ecart_des_bras`] : `(oblique - axe) / axe` avec `axe = position_pointe()` et
//! `oblique = pointe_oblique()` ; `None` si l'une manque ou si le quotient n'est pas fini. **Positif quand le bras à 60° est le plus
//! long.** Dans le modèle continu il vaut 0 (les six directions sont équivalentes) ; sur la grille carrée il ne vaut pas 0 : la grille
//! n'a pas la symétrie d'ordre 6, et **le bras à 60° pousse plus vite que le bras d'axe** (mesuré : `MODELE.md`, « Étape P5 » ; le
//! test `les_bras_sont_egaux_a_la_tolerance_mesuree` en borne des cas). C'est une erreur du schéma, que le pas de grille réduit (mesuré
//! à deux pas de grille seulement) ; ce n'est pas une propriété d'un cristal.
//!
//! # L'écriture canonique et l'empreinte
//!
//! Les octets, dans l'ordre : l'étiquette ASCII `P5SIX\n` (6 octets) ; `n` en `u64` petit-boutiste ; le nombre de pas faits en `u64`
//! petit-boutiste ; un octet de domaine (`0` : entier, `1` : quart) ; un octet de mode (`0` : `u` gelé, `1` : joué) ; puis les `n²`
//! valeurs de `φ` (ligne par ligne), puis les `n²` valeurs de `u`, chacune `to_bits()` sur 8 octets petit-boutistes. L'empreinte est
//! `empreinte::sha256_hex` de ces octets. (L'écriture de P2 à l'étiquette près : à `ε = 0`, les octets de ce module et ceux de P2 ne
//! diffèrent que par les six premiers.)
//!
//! # Les erreurs, et jamais de panique
//!
//! **Un réglage est valide** si `w0`, `tau0`, `lambda`, `d`, `dx`, `dt` sont finis et `> 0`, et si `epsilon` est fini et
//! `|epsilon| < 1.0 / 35.0` (strict ; **un `ε` négatif est permis**) ; le premier réglage invalide, dans l'ordre `w0`, `tau0`,
//! `lambda`, `d`, `epsilon`, `dx`, `dt`, est rendu par [`ErreurDendrite::ParametreInvalide`] **avec le nom du réglage tel qu'il est écrit ici** (`"w0"`, `"tau0"`, `"lambda"`, `"d"`, `"epsilon"`, `"dx"`, `"dt"`). (La doc de cette variante, écrite pour
//! P2, dit `[0, 1/15[` : pour ce module c'est `]-1/35, 1/35[`.) [`verifier_six`]`(r, u_max, mode)` : un réglage invalide, puis
//! `PasInstable { dt, dt_borne }` si `dt > dt_borne_six(r, u_max, mode)` (le refus se lit `!(dt <= dt_borne)`).
//!
//! **[`DendriteSix::new`]**, dans cet ordre (la première règle fausse est celle qu'on rend) : un réglage invalide (les sept) ;
//! `GrilleTropPetite(n)` si `n < 3` ; `GrilleTropGrande(n)` si `n > N_MAX` ; `LongueursDifferentes` si `phi` ou `u` n'a pas `n * n`
//! valeurs ; `ValeurDeDepart` si une valeur de `phi` ou de `u` n'est pas finie, ou si un `|φ|` dépasse `1 + MARGE` (`MARGE = 0.001`,
//! incluse) ; `PasInstable` (avec le `U` de l'état de départ). **[`DendriteSix::graine_ronde`]**, dans cet ordre : un réglage invalide,
//! `GrilleTropPetite(n)`, `GrilleTropGrande(n)`, `ParametreInvalide("delta")` (`delta` fini et `> 0`), `ParametreInvalide("rayon")`
//! (`rayon` fini et `> 0`), puis `PasInstable` (avec `U = delta`). Aucun refus ne panique, même pour des réglages démesurés.
//!
//! **[`DendriteSix::avancer`]** rend `Divergence` si un `φ` neuf n'est pas fini ou dépasse `1 + MARGE` en valeur absolue (le refus se
//! lit `!(|φ| <= 1 + MARGE)`), ou si, `u` étant joué, un `u` neuf n'est pas fini : l'état est celui d'avant le pas fautif (le pas
//! n'est pas compté ; les pas faits avant dans le même appel restent faits). `avancer(0)` ne fait rien.

use crate::dendrite::{Domaine, ErreurDendrite, ModeU, Reglages};

/// La borne de l'anisotropie d'ordre 6 : `|ε| < 1/35` (exclue), la raideur `1 − 35 ε cos 6θ` devant rester positive.
pub const EPSILON_BORNE: f64 = 1.0 / 35.0;
/// `sin 60° = √3/2`, le flottant le plus proche (`3.0_f64.sqrt() * 0.5`).
pub const SIN_60: f64 = 0.866_025_403_784_438_6;
/// Le pas du rayon de [`DendriteSix::pointe_oblique`], en cases : `h = PAS_DU_RAYON * dx`.
pub const PAS_DU_RAYON: f64 = 0.5;

/// Le cube `C6(s, t) = s³ − 15 s² t + 15 s t² − t³` de la doc du module (`r³ cos 6θ` pour `s = φx²`, `t = φy²`).
#[inline(always)]
#[allow(unused_variables)]
pub fn c6(s: f64, t: f64) -> f64 {
    todo!()
}

/// Le facteur `H6(s, t, e, k)` de la doc du module (`k` vaut `12 e` ; `(e, k)` pour un flux le long de `x`, `(-e, -k)` le long de `y`).
#[inline(always)]
#[allow(unused_variables)]
pub fn facteur_h6(s: f64, t: f64, e: f64, k: f64) -> f64 {
    todo!()
}

/// Le pas maximal accepté à six bras (voir « La stabilité ») pour `u_max = max |u|` de l'état de départ.
#[allow(unused_variables)]
pub fn dt_borne_six(r: &Reglages, u_max: f64, mode: ModeU) -> f64 {
    todo!()
}

/// Vérifie des réglages pour six bras (les erreurs et leur ordre : la doc du module ; `dt_borne_six` avec `u_max`).
#[allow(unused_variables)]
pub fn verifier_six(r: &Reglages, u_max: f64, mode: ModeU) -> Result<(), ErreurDendrite> {
    todo!()
}

/// La dendrite à six bras : l'état `φ`, `u`, le nombre de pas faits, et le schéma de la doc du module.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct DendriteSix {
    r: Reglages,
    n: usize,
    domaine: Domaine,
    mode: ModeU,
    pas: u64,
    phi: Vec<f64>,
    u: Vec<f64>,
}

impl DendriteSix {
    /// Construit l'état de départ depuis des champs donnés (voir « Les erreurs »). Zéro pas fait.
    #[allow(unused_variables)]
    pub fn new(
        r: Reglages,
        n: usize,
        domaine: Domaine,
        phi: &[f64],
        u: &[f64],
        mode: ModeU,
    ) -> Result<DendriteSix, ErreurDendrite> {
        todo!()
    }

    /// La graine ronde de la doc du module (celle de P2), après les erreurs de réglage et de grille, `ParametreInvalide("delta")`,
    /// `ParametreInvalide("rayon")`, puis `PasInstable`.
    #[allow(unused_variables)]
    pub fn graine_ronde(
        r: Reglages,
        n: usize,
        domaine: Domaine,
        delta: f64,
        rayon: f64,
        mode: ModeU,
    ) -> Result<DendriteSix, ErreurDendrite> {
        todo!()
    }

    /// Le côté `n`.
    #[allow(unused_variables)]
    pub fn n(&self) -> usize {
        todo!()
    }
    /// Les réglages.
    #[allow(unused_variables)]
    pub fn reglages(&self) -> Reglages {
        todo!()
    }
    /// Le domaine.
    #[allow(unused_variables)]
    pub fn domaine(&self) -> Domaine {
        todo!()
    }
    /// Le mode de `u`.
    #[allow(unused_variables)]
    pub fn mode(&self) -> ModeU {
        todo!()
    }
    /// `φ`, ligne par ligne.
    #[allow(unused_variables)]
    pub fn phi(&self) -> &[f64] {
        todo!()
    }
    /// `u`, ligne par ligne.
    #[allow(unused_variables)]
    pub fn u(&self) -> &[f64] {
        todo!()
    }
    /// Le nombre de pas faits.
    #[allow(unused_variables)]
    pub fn pas_faits(&self) -> u64 {
        todo!()
    }
    /// Le temps écoulé : `pas_faits() as f64 * dt`.
    #[allow(unused_variables)]
    pub fn temps(&self) -> f64 {
        todo!()
    }

    /// Fait `pas` pas de temps (le schéma de la doc du module).
    #[allow(unused_variables)]
    pub fn avancer(&mut self, pas: u64) -> Result<(), ErreurDendrite> {
        todo!()
    }

    /// La position de la pointe du bras d'axe (voir « Les deux pointes »).
    #[allow(unused_variables)]
    pub fn position_pointe(&self) -> Option<f64> {
        todo!()
    }

    /// La position de la pointe du bras à 60° : sa distance au centre le long du rayon (voir « Les deux pointes »).
    #[allow(unused_variables)]
    pub fn pointe_oblique(&self) -> Option<f64> {
        todo!()
    }

    /// L'écart des bras : `(oblique - axe) / axe` (voir « Les deux pointes ») ; `None` si une pointe manque ou si le quotient n'est pas fini.
    #[allow(unused_variables)]
    pub fn ecart_des_bras(&self) -> Option<f64> {
        todo!()
    }

    /// L'écriture canonique (voir la doc du module).
    #[allow(unused_variables)]
    pub fn ecriture_canonique(&self) -> Vec<u8> {
        todo!()
    }

    /// `sha256_hex(ecriture_canonique())`.
    #[allow(unused_variables)]
    pub fn empreinte(&self) -> String {
        todo!()
    }
}
