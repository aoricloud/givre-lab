//! Étape P5 : la dendrite à six bras pleine, aux réglages de la page : l'égalité des bras (mesurée, et bornée ici), l'effet du mur avant la limite, la dendrite à la borne du pas, et les empreintes de référence (celles d'un second code,
//! en Python, écrit d'après la doc ; celles de la page, figées). Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-BRAS-xx`, `V-P5-MUR-01`, `V-P5-EMP-02`, `V-P5-EMP-03`.

mod etape_p5_commun;

use etape_p5_commun::*;
use givre_lab::dendrite::{Domaine, ModeU, Reglages};
use givre_lab::dendrite_six::DendriteSix;

/// Joue un six bras de la page jusqu'à ce que son bras d'axe atteigne `limite` (vérifié avant chaque pas, comme la vitrine) ; à chaque multiple de 500 pas, `|φ|` ne dépasse pas 1 de plus de `1e-12`.
fn jusqu_au_mur(d: &mut DendriteSix, limite: f64) {
    while d.position_pointe().is_some_and(|x| x < limite) {
        d.avancer(1).expect("aucune divergence à la borne du pas");
        if d.pas_faits().is_multiple_of(500) {
            let m = d.phi().iter().fold(0.0_f64, |m, v| m.max(v.abs()));
            assert!(m <= 1.0 + 1e-12, "au pas {} : |φ| = {m}", d.pas_faits());
        }
        assert!(d.pas_faits() < 60_000, "le mur n'est pas atteint");
    }
}

/// régression : (V-P5-BRAS-01) **l'égalité des bras, mesurée** : aux réglages de la page (`Δ = 0,65`, `d0 = 0,5`, `D = 1`, `W0 = 1`, graine de rayon 15, `dx = 0,8`, `dt` = la borne, `u` joué), dans un quart de 128 cases, joué jusqu'à
/// ce que le bras d'axe atteigne la limite du mur (`128 · 55 / 100 = 70` cases, soit 56,0 de longueur), pour les deux bouts de la plage de la page : `ε = 0,02` : 9 489 pas, l'écart `(oblique − axe) / axe` vaut 0,021309 ;
/// `ε = 0,0275` : 10 208 pas, 0,018757. Le test exige le nombre de pas exact (une régression de notre code, au bit près), **le bras à 60° plus long que le bras d'axe**, et l'écart à ±15 % de l'observé (de 0,0181 à 0,0245, et de 0,0159
/// à 0,0216 : la tolérance d'une régression, bornée des deux côtés) ; à chaque relevé (tous les 500 pas) `|φ| <= 1 + 1e-12` (la zone sûre sur la dendrite pleine, à `dt = dt_borne` exactement) ; aucune divergence. **Dans le modèle
/// continu cet écart vaut 0** : celui-ci est l'erreur de la grille carrée, que la page annonce (jusqu'à 4,1 % au côté 256 : fiche, V-P5-MES-01, hors des tests, trop long pour eux).
///
/// Ne couvre pas : les côtés 192 et 256 (plus de 20 s chacun : mesurés hors des tests) ; que l'écart tende vers 0 quand `dx` baisse (mesuré hors des tests : quatre fois plus petit à `dx = 0,4`) ; une autre règle de mesure (le long de
/// la direction de la pointe, tournée de 0,75° à 1,5°, l'écart est plus grand de 0,2 à 0,7 point).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_bras_sont_egaux_a_la_tolerance_mesuree() {
    let cas = |epsilon: f64, pas: u64, bas: f64, haut: f64| {
        let mut d = six_de_la_page(epsilon, 128);
        jusqu_au_mur(&mut d, 56.0);
        assert_eq!(d.pas_faits(), pas, "ε = {epsilon} : le pas de l'arrêt au mur");
        let (axe, oblique) = (d.position_pointe().unwrap(), d.pointe_oblique().unwrap());
        let ecart = d.ecart_des_bras().unwrap();
        assert!(oblique > axe, "ε = {epsilon} : le bras à 60° ({oblique}) devait dépasser le bras d'axe ({axe})");
        assert!((bas..=haut).contains(&ecart), "ε = {epsilon} : l'écart des bras {ecart} hors de [{bas} ; {haut}]");
    };
    std::thread::scope(|fils| {
        fils.spawn(|| cas(0.02, 9489, 0.0181, 0.0245));
        fils.spawn(|| cas(0.0275, 10_208, 0.0159, 0.0216));
    });
}

/// régression : (V-P5-MUR-01) **le mur n'a pas d'effet avant la limite, sur les deux bras** : la même graine dans un quart de 96 cases et dans un quart de 192 (le bord deux fois plus loin), `ε` = 0,02 et 0,0275, jouée jusqu'à ce
/// que le bras d'axe du petit quart atteigne sa limite (`96 · 55 / 100 = 52` cases, soit 41,6) : au même nombre de pas, les deux pointes du grand quart sont celles du petit à `1e-4` près en longueur (observé : 1,6e-5 et 7,8e-6 pour le bras d'axe, 3,0e-6 et 1,4e-6 pour le bras à 60°, aux pas 4 900 et 5 288 : la tolérance vaut 6 fois le pire).
/// C'est ce qui justifie la limite de 55 % et le fait de ne regarder que le bras d'axe : le bras à 60° est alors plus loin de son bord (`y = 0,866 × oblique` : moins de 50 % du côté).
///
/// Ne couvre pas : les côtés de la page (128 à 256 : mesurés hors des tests, écart de 3,4e-5 au plus pour le bras d'axe et de 6e-6 pour le bras à 60° : fiche, V-P5-MES-03) ; un domaine infini (seulement un quart double).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn le_mur_n_a_pas_d_effet_avant_la_limite_a_six_bras() {
    // les deux ε en parallèle (deux fils : le test dure le temps d'un seul)
    let cas = |epsilon: f64| {
        let mut petit = six_de_la_page(epsilon, 96);
        jusqu_au_mur(&mut petit, 41.6);
        let mut grand = six_de_la_page(epsilon, 192);
        grand.avancer(petit.pas_faits()).unwrap();
        let (a1, o1) = (petit.position_pointe().unwrap(), petit.pointe_oblique().unwrap());
        let (a2, o2) = (grand.position_pointe().unwrap(), grand.pointe_oblique().unwrap());
        assert!((a1 - a2).abs() < 1e-4, "ε = {epsilon} : le bras d'axe, {a1} contre {a2}");
        assert!((o1 - o2).abs() < 1e-4, "ε = {epsilon} : le bras à 60°, {o1} contre {o2}");
        assert!(o1 * sin_60() < 0.5 * 96.0 * 0.8, "ε = {epsilon} : la pointe à 60° est à y = {}", o1 * sin_60());
        assert!((41.6..41.61).contains(&a1) && petit.pas_faits() > 3000, "{a1} au pas {}", petit.pas_faits());
    };
    std::thread::scope(|fils| {
        fils.spawn(|| cas(0.02));
        fils.spawn(|| cas(0.0275));
    });
}

/// Un `f64` en hexadécimal (ses bits, gros-boutistes), ou `None`.
fn hexa(x: Option<f64>) -> String {
    x.map_or("None".to_string(), |v| format!("{:016x}", v.to_bits()))
}

/// juste : (V-P5-EMP-02) les empreintes et les pointes de trois scénarios, **calculées par un second code** (en Python, `six_ref.py`, écrit d'après la doc du module par l'auteur de la doc, donc d'une autre forme mais pas d'une autre tête : des champs bordés d'un anneau miroir,
/// tous les flux d'abord ; il est gardé avec le rapport du juge) et écrites ici : S1, les réglages de la page, `ε = 0,025`, quart de 14 cases, graine de rayon 5, `Δ = 0,65`, `u` joué, 120 pas à la borne ; S2, un départ tiré par le
/// congruentiel des aides (graine 2026 : `φ` dans `[-1, 1]` puis `u` dans `[-1, 0,2]`), domaine entier de 11 cases, **`ε = −0,02`**, `W0 = 1,2`, `d0 = 0,7`, `D = 0,9`, `dx = 0,5`, `u` joué, `dt` = 0,7 fois la borne, 25 pas ; S3, quart
/// de 12 cases, `ε = 0,0275`, graine de rayon 4, `Δ = 0,5`, `u` GELÉ à sa borne, 80 pas. Pour chacun : l'empreinte (le SHA-256 de l'écriture canonique), la pointe du bras d'axe et celle du bras à 60° **au bit près** (leurs bits en
/// hexadécimal ; `None` dans le domaine entier). Seuls `+ − × ÷` et `sqrt` arrondissent, de la même façon en Rust et en Python (IEEE 754) ; `min`, `max`, `abs`, `floor` sont exacts.
///
/// Ne couvre pas : une grande grille (Python est lent) ; la justesse du modèle (voir `etape_p5_exact.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn empreintes_de_reference_des_six_bras() {
    let rendu =
        |d: &DendriteSix| format!("{} {} {}", d.empreinte(), hexa(d.position_pointe()), hexa(d.pointe_oblique()));
    // S1
    let mut d =
        DendriteSix::graine_ronde(reglages_de_la_page(0.025), 14, Domaine::Quart, 0.65, 5.0, ModeU::Joue).unwrap();
    d.avancer(120).unwrap();
    assert_eq!(
        rendu(&d),
        "2479e5366f065930815adfd5468851f2f3040a34994901202f20f9949b218c73 401b736031427983 401b978f8980023f"
    );
    // S2
    let mut g = Lcg(2026);
    let phi: Vec<f64> = (0..121).map(|_| g.entre(-1.0, 1.0)).collect();
    let u: Vec<f64> = (0..121).map(|_| g.entre(-1.0, 0.2)).collect();
    let u_max = u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    let base = Reglages::depuis_capillarite(1.2, 0.7, 0.9, -0.02, 0.5, 1.0);
    let r = Reglages { dt: 0.7 * pas_de_temps_six(&base, u_max, ModeU::Joue), ..base };
    let mut d = DendriteSix::new(r, 11, Domaine::Entier, &phi, &u, ModeU::Joue).unwrap();
    d.avancer(25).unwrap();
    assert_eq!(rendu(&d), "58415af5b603d5c64b7901cb99cf97e9b7ed78571073c8c2eeaa598243dde10b None None");
    // S3
    let base = Reglages::depuis_capillarite(1.0, 0.5, 1.0, 0.0275, 0.8, 1.0);
    let r = Reglages { dt: pas_de_temps_six(&base, 0.5, ModeU::Gele), ..base };
    let mut d = DendriteSix::graine_ronde(r, 12, Domaine::Quart, 0.5, 4.0, ModeU::Gele).unwrap();
    d.avancer(80).unwrap();
    assert_eq!(
        rendu(&d),
        "9a2dc992ed4204d82bf49adb433b2369ab93daf848664e2c7b5e3987adf3912f 4015c6b0305ee3c9 4015ffbb3adfbb24"
    );
}

/// régression : (V-P5-EMP-03) les empreintes du six bras de la page, figées : la graine ronde de la page (rayon 15, `Δ = 0,65`, `u` joué, `dt` = la borne) dans un quart, `(ε, côté, pas)` = (0,025 ; 128 ; 1 000), (0,02 ; 131 ; 750) et
/// (0,0275 ; 256 ; 300). Ce sont les empreintes que la page affiche pour ces réglages et ces nombres de pas (`etape_p5_vitrine.rs` et `etape_p5_module.rs` les retrouvent par la vitrine et par le module). Le juge les a obtenues, les
/// mêmes, en natif sous Windows et dans le module WebAssembly (joué dans un navigateur) ; il n'a joué ni le natif de Linux ni Node : la CI les joue.
///
/// Ne couvre pas : la justesse (une empreinte prouve que rien n'a bougé, pas que c'est juste : voir les tests « juste »).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_empreintes_de_la_page_a_six_bras() {
    for (epsilon, cote, pas, empreinte) in [
        (0.025, 128_usize, 1000_u64, "9f203c42bf2898bd0fa9748c6fab0eb0f010f5942c95b8bb16937bc288a7cec3"),
        (0.02, 131, 750, "77743336ddd54bec66ffdcabf4ce4de913150ad3ca195f0009f07ad835a3f9c2"),
        (0.0275, 256, 300, "d26f071fedd87e84dae1241da3954637502c4ba5a0b4f4957c783248c0f0ebc9"),
    ] {
        let mut d = six_de_la_page(epsilon, cote);
        d.avancer(pas).unwrap();
        assert_eq!(d.empreinte(), empreinte, "ε = {epsilon}, côté {cote}, {pas} pas");
    }
}
