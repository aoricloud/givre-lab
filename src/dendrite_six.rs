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
use crate::dendrite::{GARDE, MARGE, N_MAX};
use crate::empreinte::sha256_hex;

/// La borne de l'anisotropie d'ordre 6 : `|ε| < 1/35` (exclue), la raideur `1 − 35 ε cos 6θ` devant rester positive.
pub const EPSILON_BORNE: f64 = 1.0 / 35.0;
/// `sin 60° = √3/2`, le flottant le plus proche (`3.0_f64.sqrt() * 0.5`).
pub const SIN_60: f64 = 0.866_025_403_784_438_6;
/// Le pas du rayon de [`DendriteSix::pointe_oblique`], en cases : `h = PAS_DU_RAYON * dx`.
pub const PAS_DU_RAYON: f64 = 0.5;

/// Le cube `C6(s, t) = s³ − 15 s² t + 15 s t² − t³` de la doc du module (`r³ cos 6θ` pour `s = φx²`, `t = φy²`).
#[inline(always)]
pub fn c6(s: f64, t: f64) -> f64 {
    (((s * s) * s) - ((t * t) * t)) + ((15.0 * (s * t)) * (t - s))
}

/// Le facteur `H6(s, t, e, k)` de la doc du module (`k` vaut `12 e` ; `(e, k)` pour un flux le long de `x`, `(-e, -k)` le long de `y`).
#[inline(always)]
pub fn facteur_h6(s: f64, t: f64, e: f64, k: f64) -> f64 {
    let r = s + t;
    if r < GARDE {
        return 1.0;
    }
    let r3 = (r * r) * r;
    let a = 1.0 + (e * c6(s, t)) / r3;
    let b = (k * (t * ((3.0 * ((s * s) + (t * t))) - (10.0 * (s * t))))) / r3;
    a * (a + b)
}

/// Le pas maximal accepté à six bras (voir « La stabilité ») pour `u_max = max |u|` de l'état de départ.
pub fn dt_borne_six(r: &Reglages, u_max: f64, mode: ModeU) -> f64 {
    let ea = r.epsilon.abs();
    let dx2 = r.dx * r.dx;
    let s_max = (r.w0 * r.w0) * ((1.0 - ea) * (1.0 + 35.0 * ea));
    let tau_min = r.tau0 * ((1.0 - ea) * (1.0 - ea));
    let dt_phi = (2.0 * tau_min) / ((((8.0 * s_max) / dx2) + 2.0) + ((1.54 * r.lambda) * u_max));
    let dt_u = 1.0 / (((4.0 * r.d) / dx2) + (r.lambda / (4.0 * tau_min)));
    match mode {
        ModeU::Gele => 0.5 * dt_phi,
        ModeU::Joue => 0.5 * dt_phi.min(dt_u),
    }
}

/// Vérifie des réglages pour six bras (les erreurs et leur ordre : la doc du module ; `dt_borne_six` avec `u_max`).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn verifier_six(r: &Reglages, u_max: f64, mode: ModeU) -> Result<(), ErreurDendrite> {
    verifier_les_sept_six(r)?;
    let b = dt_borne_six(r, u_max, mode);
    if !(r.dt <= b) {
        return Err(ErreurDendrite::PasInstable { dt: r.dt, dt_borne: b });
    }
    Ok(())
}

/// La dendrite à six bras : l'état `φ`, `u`, le nombre de pas faits, et le schéma de la doc du module.
#[derive(Clone, Debug)]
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
    pub fn new(
        r: Reglages,
        n: usize,
        domaine: Domaine,
        phi: &[f64],
        u: &[f64],
        mode: ModeU,
    ) -> Result<DendriteSix, ErreurDendrite> {
        verifier_les_sept_six(&r)?;
        if n < 3 {
            return Err(ErreurDendrite::GrilleTropPetite(n));
        }
        if n > N_MAX {
            return Err(ErreurDendrite::GrilleTropGrande(n));
        }
        if phi.len() != n * n || u.len() != n * n {
            return Err(ErreurDendrite::LongueursDifferentes);
        }
        if phi.iter().any(|v| !v.is_finite() || v.abs() > 1.0 + MARGE) || u.iter().any(|v| !v.is_finite()) {
            return Err(ErreurDendrite::ValeurDeDepart);
        }
        let u_max = u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        verifier_six(&r, u_max, mode)?;
        Ok(DendriteSix { r, n, domaine, mode, pas: 0, phi: phi.to_vec(), u: u.to_vec() })
    }

    /// La graine ronde de la doc du module (celle de P2), après les erreurs de réglage et de grille, `ParametreInvalide("delta")`,
    /// `ParametreInvalide("rayon")`, puis `PasInstable`.
    pub fn graine_ronde(
        r: Reglages,
        n: usize,
        domaine: Domaine,
        delta: f64,
        rayon: f64,
        mode: ModeU,
    ) -> Result<DendriteSix, ErreurDendrite> {
        verifier_les_sept_six(&r)?;
        if n < 3 {
            return Err(ErreurDendrite::GrilleTropPetite(n));
        }
        if n > N_MAX {
            return Err(ErreurDendrite::GrilleTropGrande(n));
        }
        if !(delta.is_finite() && delta > 0.0) {
            return Err(ErreurDendrite::ParametreInvalide("delta"));
        }
        if !(rayon.is_finite() && rayon > 0.0) {
            return Err(ErreurDendrite::ParametreInvalide("rayon"));
        }
        verifier_six(&r, delta, mode)?;
        let centre = (n - 1) as f64 / 2.0;
        let mut phi = Vec::with_capacity(n * n);
        let mut u = Vec::with_capacity(n * n);
        for i in 0..n {
            for j in 0..n {
                let (x, y) = match domaine {
                    Domaine::Quart => ((j as f64 + 0.5) * r.dx, (i as f64 + 0.5) * r.dx),
                    Domaine::Entier => ((j as f64 - centre) * r.dx, (i as f64 - centre) * r.dx),
                };
                let ray = (x * x + y * y).sqrt();
                let s = (ray - rayon) / (r.w0 * std::f64::consts::SQRT_2);
                let p = 0.0 - s.clamp(-1.0, 1.0);
                phi.push(p);
                u.push(0.0 - (delta * ((1.0 - p) * 0.5)));
            }
        }
        Ok(DendriteSix { r, n, domaine, mode, pas: 0, phi, u })
    }

    /// Le côté `n`.
    pub fn n(&self) -> usize {
        self.n
    }
    /// Les réglages.
    pub fn reglages(&self) -> Reglages {
        self.r
    }
    /// Le domaine.
    pub fn domaine(&self) -> Domaine {
        self.domaine
    }
    /// Le mode de `u`.
    pub fn mode(&self) -> ModeU {
        self.mode
    }
    /// `φ`, ligne par ligne.
    pub fn phi(&self) -> &[f64] {
        &self.phi
    }
    /// `u`, ligne par ligne.
    pub fn u(&self) -> &[f64] {
        &self.u
    }
    /// Le nombre de pas faits.
    pub fn pas_faits(&self) -> u64 {
        self.pas
    }
    /// Le temps écoulé : `pas_faits() as f64 * dt`.
    pub fn temps(&self) -> f64 {
        self.pas as f64 * self.r.dt
    }

    /// Fait `pas` pas de temps (le schéma de la doc du module).
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn avancer(&mut self, pas: u64) -> Result<(), ErreurDendrite> {
        let n = self.n;
        let ig = 1.0 / self.r.dx;
        let ig2 = 0.5 * ig;
        let ig4 = 0.25 * ig;
        let w2 = self.r.w0 * self.r.w0;
        let e = self.r.epsilon;
        let k12 = 12.0 * e;
        let r0 = self.r.dt / self.r.tau0;
        let c_u = (self.r.d * self.r.dt) / (self.r.dx * self.r.dx);
        let joue = self.mode == ModeU::Joue;
        let nf = n + 1;
        for _ in 0..pas {
            let mut fx = vec![0.0_f64; n * nf];
            for i in 0..n {
                let im = miroir(i as isize - 1, n);
                let ip = miroir(i as isize + 1, n);
                let base = i * n;
                let base_m = im * n;
                let base_p = ip * n;
                let base_f = i * nf;
                for jj in 0..=n {
                    let j0 = miroir(jj as isize - 1, n);
                    let j1 = miroir(jj as isize, n);
                    let gn = (self.phi[base + j1] - self.phi[base + j0]) * ig;
                    let gt = ((self.phi[base_p + j0] + self.phi[base_p + j1])
                        - (self.phi[base_m + j0] + self.phi[base_m + j1]))
                        * ig4;
                    fx[base_f + jj] = (w2 * facteur_h6(gn * gn, gt * gt, e, k12)) * gn;
                }
            }
            let mut fy = vec![0.0_f64; nf * n];
            for ii in 0..=n {
                let i0 = miroir(ii as isize - 1, n);
                let i1 = miroir(ii as isize, n);
                let base0 = i0 * n;
                let base1 = i1 * n;
                let base_f = ii * n;
                for j in 0..n {
                    let jm = miroir(j as isize - 1, n);
                    let jp = miroir(j as isize + 1, n);
                    let gn = (self.phi[base1 + j] - self.phi[base0 + j]) * ig;
                    let gt = ((self.phi[base0 + jp] + self.phi[base1 + jp])
                        - (self.phi[base0 + jm] + self.phi[base1 + jm]))
                        * ig4;
                    fy[base_f + j] = (w2 * facteur_h6(gn * gn, gt * gt, -e, -k12)) * gn;
                }
            }
            let mut nphi = vec![0.0_f64; n * n];
            let mut nu = if joue { vec![0.0_f64; n * n] } else { Vec::new() };
            for i in 0..n {
                let im = miroir(i as isize - 1, n);
                let ip = miroir(i as isize + 1, n);
                let ligne = i * n;
                let ligne_m = im * n;
                let ligne_p = ip * n;
                for j in 0..n {
                    let jm = miroir(j as isize - 1, n);
                    let jp = miroir(j as isize + 1, n);
                    let k = ligne + j;
                    let ph = self.phi[k];
                    let dxx = fx[i * nf + (j + 1)] - fx[i * nf + j];
                    let dyy = fy[(i + 1) * n + j] - fy[i * n + j];
                    let div = (dxx + dyy) * ig;
                    let gxc = (self.phi[ligne + jp] - self.phi[ligne + jm]) * ig2;
                    let gyc = (self.phi[ligne_p + j] - self.phi[ligne_m + j]) * ig2;
                    let p = gxc * gxc;
                    let q = gyc * gyc;
                    let rs = p + q;
                    let ac = if rs < GARDE { 1.0 } else { 1.0 + (e * c6(p, q)) / ((rs * rs) * rs) };
                    let f = ph - (ph * ph) * ph;
                    let qq = 1.0 - ph * ph;
                    let g = (self.r.lambda * self.u[k]) * (qq * qq);
                    let rate = div + (f - g);
                    let dphi = (r0 * rate) / (ac * ac);
                    nphi[k] = ph + dphi;
                    if joue {
                        let est = self.u[ligne + jp];
                        let ouest = self.u[ligne + jm];
                        let nord = self.u[ligne_m + j];
                        let sud = self.u[ligne_p + j];
                        let lap_u = ((est + ouest) + (nord + sud)) - 4.0 * self.u[k];
                        nu[k] = self.u[k] + (c_u * lap_u + 0.5 * dphi);
                    }
                }
            }
            if nphi.iter().any(|p| !(p.abs() <= 1.0 + MARGE)) {
                return Err(ErreurDendrite::Divergence);
            }
            if joue && nu.iter().any(|v| !v.is_finite()) {
                return Err(ErreurDendrite::Divergence);
            }
            self.phi = nphi;
            if joue {
                self.u = nu;
            }
            self.pas = self.pas.saturating_add(1);
        }
        Ok(())
    }

    /// La position de la pointe du bras d'axe (voir « Les deux pointes »).
    pub fn position_pointe(&self) -> Option<f64> {
        if self.domaine != Domaine::Quart {
            return None;
        }
        let dx = self.r.dx;
        let derniere = self.n.saturating_sub(1);
        for j in 0..derniere {
            if self.phi[j] > 0.0 && self.phi[j + 1] <= 0.0 {
                return Some(((j as f64 + 0.5) * dx) + dx * (self.phi[j] / (self.phi[j] - self.phi[j + 1])));
            }
        }
        None
    }

    /// La position de la pointe du bras à 60° : sa distance au centre le long du rayon (voir « Les deux pointes »).
    pub fn pointe_oblique(&self) -> Option<f64> {
        if self.domaine != Domaine::Quart {
            return None;
        }
        let n = self.n;
        let dx = self.r.dx;
        let valeur = |k: u64| -> Option<f64> {
            let c = (k as f64) * PAS_DU_RAYON;
            let fj = (c * 0.5) - 0.5;
            let fi = (c * SIN_60) - 0.5;
            let j0 = fj.floor();
            let i0 = fi.floor();
            let tj = fj - j0;
            let ti = fi - i0;
            let jb = (j0 + 1.0) as usize;
            let ib = (i0 + 1.0) as usize;
            if jb > n - 1 || ib > n - 1 {
                return None;
            }
            let ja = jb.saturating_sub(1);
            let ia = ib.saturating_sub(1);
            let bas = self.phi[ia * n + ja] + (tj * (self.phi[ia * n + jb] - self.phi[ia * n + ja]));
            let haut = self.phi[ib * n + ja] + (tj * (self.phi[ib * n + jb] - self.phi[ib * n + ja]));
            Some(bas + (ti * (haut - bas)))
        };
        let mut k = 0_u64;
        loop {
            let v = valeur(k)?;
            let suivant = valeur(k + 1)?;
            if v > 0.0 && suivant <= 0.0 {
                let c = (k as f64) * PAS_DU_RAYON;
                return Some((c + (PAS_DU_RAYON * (v / (v - suivant)))) * dx);
            }
            k += 1;
        }
    }

    /// L'écart des bras : `(oblique - axe) / axe` (voir « Les deux pointes ») ; `None` si une pointe manque ou si le quotient n'est pas fini.
    pub fn ecart_des_bras(&self) -> Option<f64> {
        let axe = self.position_pointe()?;
        let oblique = self.pointe_oblique()?;
        let quotient = (oblique - axe) / axe;
        if quotient.is_finite() { Some(quotient) } else { None }
    }

    /// L'écriture canonique (voir la doc du module).
    pub fn ecriture_canonique(&self) -> Vec<u8> {
        let mut o = Vec::new();
        o.extend_from_slice(b"P5SIX\n");
        o.extend_from_slice(&(self.n as u64).to_le_bytes());
        o.extend_from_slice(&self.pas.to_le_bytes());
        o.push(match self.domaine {
            Domaine::Entier => 0,
            Domaine::Quart => 1,
        });
        o.push(match self.mode {
            ModeU::Gele => 0,
            ModeU::Joue => 1,
        });
        for v in &self.phi {
            o.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        for v in &self.u {
            o.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        o
    }

    /// `sha256_hex(ecriture_canonique())`.
    pub fn empreinte(&self) -> String {
        sha256_hex(&self.ecriture_canonique())
    }
}

/// `v` est un réglage positif : fini et `> 0`.
fn reglage_positif(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

/// `epsilon` est valide à six bras : fini et `|ε| < 1/35` (la raideur anisotrope reste positive).
fn epsilon_valide_six(e: f64) -> bool {
    e.is_finite() && e.abs() < EPSILON_BORNE
}

/// Les sept réglages, dans l'ordre de la doc du module : `w0`, `tau0`, `lambda`, `d`, `epsilon`, `dx`, `dt`.
fn verifier_les_sept_six(r: &Reglages) -> Result<(), ErreurDendrite> {
    for (nom, valeur) in [("w0", r.w0), ("tau0", r.tau0), ("lambda", r.lambda), ("d", r.d)] {
        if !reglage_positif(valeur) {
            return Err(ErreurDendrite::ParametreInvalide(nom));
        }
    }
    if !epsilon_valide_six(r.epsilon) {
        return Err(ErreurDendrite::ParametreInvalide("epsilon"));
    }
    for (nom, valeur) in [("dx", r.dx), ("dt", r.dt)] {
        if !reglage_positif(valeur) {
            return Err(ErreurDendrite::ParametreInvalide(nom));
        }
    }
    Ok(())
}

/// L'indice miroir : un indice hors de `[0, n - 1]` ramené sur la case du bord (`n >= 3`).
fn miroir(k: isize, n: usize) -> usize {
    k.clamp(0, n as isize - 1) as usize
}
