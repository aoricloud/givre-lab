//! Étape P5 : le métal à six bras dans la vitrine (`src/vitrine.rs`, « Les six bras »), **en natif** : le module conduit la bibliothèque au bit près (`DendriteSix`), la règle du mur, les relevés et les vitesses, les codes, ce que les
//! fonctions d'avant rendent pour le six bras, et **le métal à quatre bras qui ne bouge pas d'un bit**. Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-V-xx`. En face, toujours le six bras **natif**
//! (`etape_p5_page_commun::SixNatif` : la bibliothèque, une boucle d'un pas à la fois écrite d'après la doc), jamais la vitrine elle-même. L'état de la vitrine est global : chaque test prend le verrou de ce fichier.

mod etape_p5_page_commun;

use std::sync::{Mutex, MutexGuard};

use etape_p5_page_commun::p4::MetalNatif;
use etape_p5_page_commun::{
    ABSENT, COTE_MAX, COTE_MIN, D0, DELTA, DIFFUSIVITE, DX, EPSILON_BORNE, MUR_POURCENT, PAS, RAYON, RELEVE,
    SIX_EPSILON_MAX, SIX_EPSILON_MIN, SixNatif, W0, hache_des_champs, limite_de, memes_bits, reglages_six_de,
};
use givre_lab::dendrite::{Domaine, ModeU};
use givre_lab::dendrite_six::DendriteSix;
use givre_lab::vitrine::*;

static VERROU: Mutex<()> = Mutex::new(());

fn verrou() -> MutexGuard<'static, ()> {
    VERROU.lock().unwrap_or_else(|e| e.into_inner())
}

/// L'empreinte de la vitrine : ses huit mots en hexadécimal, bout à bout.
fn empreinte_de_la_vitrine() -> String {
    (0..8).map(|i| format!("{:08x}", givre_empreinte_mot(i))).collect()
}

/// Les quatorze réglages et les onze mesures du six bras de la vitrine.
fn reglages_de_la_vitrine() -> [f64; 14] {
    std::array::from_fn(|k| givre_six_reglage(k as u32))
}
fn mesures_de_la_vitrine() -> [f64; 11] {
    std::array::from_fn(|k| givre_six_mesure(k as u32))
}

/// Les champs du six bras de la vitrine lus case par case : leur empreinte (`hache_des_champs`).
fn champs_de_la_vitrine(cote: u32) -> String {
    let n = cote * cote;
    let phi: Vec<f64> = (0..n).map(|i| givre_six_case(0, i)).collect();
    let u: Vec<f64> = (0..n).map(|i| givre_six_case(1, i)).collect();
    hache_des_champs(&phi, &u)
}

/// Exige que la vitrine soit, au bit près, le six bras natif : temps, durée, empreinte, réglages, mesures, champs, sites et rayon ; et que les lecteurs du métal à quatre bras ne le voient pas.
fn exiger_le_natif(six: &SixNatif, contexte: &str) {
    assert_eq!(u64::from(givre_temps()), six.dendrite.pas_faits(), "{contexte} : le temps");
    assert_eq!(givre_duree(), PAS, "{contexte} : la durée");
    assert_eq!(empreinte_de_la_vitrine(), six.dendrite.empreinte(), "{contexte} : l'empreinte");
    let (r, rn) = (reglages_de_la_vitrine(), six.reglages());
    for k in 0..14 {
        assert!(memes_bits(r[k], rn[k]), "{contexte} : le réglage {k} ({} au lieu de {})", r[k], rn[k]);
    }
    let (m, mn) = (mesures_de_la_vitrine(), six.mesures());
    for k in 0..11 {
        assert!(memes_bits(m[k], mn[k]), "{contexte} : la mesure {k} ({} au lieu de {})", m[k], mn[k]);
    }
    assert_eq!(
        champs_de_la_vitrine(six.cote),
        hache_des_champs(six.dendrite.phi(), six.dendrite.u()),
        "{contexte} : les champs φ et u"
    );
    let (sites, rayon) = six.sites_et_rayon();
    assert_eq!((givre_sites(), givre_rayon()), (sites, rayon), "{contexte} : les sites et le rayon");
    assert!(
        givre_metal_reglage(0).is_nan() && givre_metal_mesure(1).is_nan() && givre_metal_case(0, 0).is_nan(),
        "{contexte} : un six bras n'est pas un métal à quatre bras pour les lecteurs de P4"
    );
}

/// forme : les constantes de la doc (V-P5-V-01), **écrites à la main** dans `etape_p5_page_commun` d'après la fiche : `ε` à six bras de 20 000 à 27 500 millionièmes (sous `1/35` : 28 571) ; et le six bras reprend les constantes du
/// métal de P4 (`Δ = 0,65`, `d0 = 0,5`, `D = 1`, `W0 = 1`, `dx = 0,8`, la graine de rayon 15, les côtés de 128 à 256, la limite du mur à 55 % du côté, 60 000 pas, un relevé tous les 500 pas), qui n'ont pas changé.
///
/// Ne couvre pas : que ces nombres soient les bons pour la page (ils sont mesurés : la fiche et `MODELE.md`) ; ce que le module en fait : les constantes sont dans le contrat, ce test passe pour tout code.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_constantes_des_six_bras() {
    assert_eq!((SIX_EPSILON_MIN_PPM, SIX_EPSILON_MAX_PPM), (SIX_EPSILON_MIN, SIX_EPSILON_MAX));
    assert_eq!((SIX_EPSILON_MIN, SIX_EPSILON_MAX), (20_000, 27_500));
    assert!(f64::from(SIX_EPSILON_MAX) / 1e6 < EPSILON_BORNE && EPSILON_BORNE < 0.028_572);
    for (constante, attendue) in [
        (METAL_DELTA, DELTA),
        (METAL_D0, D0),
        (METAL_D, DIFFUSIVITE),
        (METAL_W0, W0),
        (METAL_DX, DX),
        (METAL_RAYON, RAYON),
    ] {
        assert_eq!(constante.to_bits(), attendue.to_bits(), "{constante} au lieu de {attendue}");
    }
    assert_eq!((METAL_COTE_MIN, METAL_COTE_MAX), (COTE_MIN, COTE_MAX));
    assert_eq!((METAL_MUR_POURCENT, METAL_PAS, u64::from(METAL_RELEVE)), (MUR_POURCENT, PAS, RELEVE));
    assert_eq!((DELTA, D0, DIFFUSIVITE, W0, DX, RAYON), (0.65, 0.5, 1.0, 1.0, 0.8, 15.0));
    assert_eq!((COTE_MIN, COTE_MAX, MUR_POURCENT, PAS, RELEVE), (128, 256, 55, 60_000, 500));
    assert_eq!(METAL_EPSILON_MAX_PPM, 60_000, "la plage du métal à quatre bras n'a pas changé");
}

/// juste : les codes de `givre_six_demarrer` et leur ordre (V-P5-V-02) : 1 pour `ε` hors de 20 000 à 27 500 (19 999, 27 501, 0, 60 000 que le métal à quatre bras accepte, `u32::MAX`), même avec un côté faux (`ε` est vérifié
/// d'abord) ; 2 pour un côté hors de 128 à 256 (0, 127, 257, `u32::MAX`) ; 0 aux bornes (`ε` 20 000 et 27 500, côtés 128 et 256, et 129 : impair). **Un refus ne change rien** : ni une DLA en cours (temps, empreinte, image), ni un six
/// bras en cours, ni un métal à quatre bras en cours, ni le tampon de l'image nette ni l'instantané des masses d'une neige.
///
/// Ne couvre pas : le code 3 (inatteignable : la graine est toujours acceptée aux réglages de la doc).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn demarrer_les_codes_et_leur_ordre_a_six_bras() {
    let _v = verrou();
    let refus: [(u32, u32, u32); 12] = [
        (19_999, 128, 1),
        (27_501, 128, 1),
        (0, 128, 1),
        (60_000, 256, 1),
        (19_999, 0, 1),
        (u32::MAX, u32::MAX, 1),
        (27_501, 129, 1),
        (20_000, 127, 2),
        (27_500, 257, 2),
        (25_000, 0, 2),
        (25_000, u32::MAX, 2),
        (20_000, 1, 2),
    ];
    assert_eq!(givre_demarrer(0, 3), 1);
    givre_avancer(40);
    let photo = || {
        let pixels: Vec<u32> =
            (0..givre_hauteur()).flat_map(|y| (0..givre_largeur()).map(move |x| givre_pixel(x, y))).collect();
        (givre_temps(), givre_duree(), empreinte_de_la_vitrine(), givre_sites(), pixels)
    };
    let avant = photo();
    for (e, c, code) in refus {
        assert_eq!(givre_six_demarrer(e, c), code, "givre_six_demarrer({e}, {c})");
        assert!(givre_six_reglage(0).is_nan(), "après un refus, aucun six bras n'est en cours");
    }
    assert!(avant == photo(), "un refus a changé la DLA en cours");
    // Un six bras en cours : un refus ne le change pas.
    assert_eq!(givre_six_demarrer(25_000, 128), 0);
    givre_avancer(3);
    let mut natif = SixNatif::new(25_000, 128);
    natif.avancer(3);
    for (e, c, code) in refus {
        assert_eq!(givre_six_demarrer(e, c), code, "givre_six_demarrer({e}, {c}) sur un six bras");
    }
    exiger_le_natif(&natif, "après des refus, le six bras");
    // Un métal à quatre bras en cours : un refus ne le change pas.
    assert_eq!(givre_metal_demarrer(50_000, 128), 0);
    givre_avancer(3);
    let empreinte = empreinte_de_la_vitrine();
    for (e, c, code) in refus {
        assert_eq!(givre_six_demarrer(e, c), code);
    }
    assert_eq!((givre_temps(), empreinte_de_la_vitrine(), givre_metal_reglage(0)), (3, empreinte, 0.05));
    // Une neige, son image nette et ses masses : un refus ne les touche pas.
    assert_eq!(givre_neige_demarrer(0, 400_000, 1_300_000, 3000, 70_000), 0);
    givre_avancer(5);
    assert_eq!(givre_nette_preparer(64, 2), 0);
    assert_eq!(givre_neige_masses_preparer(), 30_301);
    let (nette, masse) = (givre_nette_pixel(32, 32), givre_neige_masse(15_150));
    for (e, c, code) in refus {
        assert_eq!(givre_six_demarrer(e, c), code);
    }
    assert_eq!((givre_nette_largeur(), givre_nette_pixel(32, 32), givre_neige_masse(15_150)), (64, nette, masse));
    // Les bornes acceptées.
    for (e, c) in [(20_000, 128), (27_500, 256), (27_500, 129), (20_001, 128), (27_499, 255)] {
        assert_eq!(givre_six_demarrer(e, c), 0, "givre_six_demarrer({e}, {c})");
        exiger_le_natif(&SixNatif::new(e, c), &format!("démarré ({e}, {c})"));
    }
}

/// juste : **le module conduit la bibliothèque, au bit près** (V-P5-V-03). Pour huit six bras (`ε` = 20 000 ; 20 001 ; 22 500 ; 23 456 ; 25 000 ; 27 500 millionièmes, côtés 128, 129, 200, 255 et 256) joués par morceaux (de 0 à 1 500 pas
/// aux côtés 128 et 129, quelques pas aux grands côtés ; dont 499, 500 et 501 : les relevés tombent sur des nombres de pas, pas sur des appels), après chaque morceau : ce que rend `givre_avancer`, le temps, la durée, **l'empreinte** (celle de `DendriteSix::empreinte()` de la graine ronde
/// jouée par `DendriteSix::avancer`, avec `dt` = `dt_borne_six` **recalculé à la main dans les aides**), les quatorze réglages, les onze mesures (les deux pointes, l'écart, les relevés, les deux vitesses), **les champs `φ` et `u` de
/// chaque case**, les sites et le rayon, tous égaux à ceux du six bras natif. Une découpe différente du même nombre de pas donne le même état. Et l'empreinte de `(ε 0,025 ; côté 128 ; 1 000 pas)` est celle, écrite, de
/// `etape_p5_bras.rs` (`les_empreintes_de_la_page_a_six_bras`).
///
/// Ne couvre pas : la fin au mur (voir `la_fin_au_mur_a_six_bras`) ; une faute de `src/dendrite_six.rs` (le natif est la même bibliothèque : les tests du cœur l'éprouvent).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn le_module_conduit_les_six_bras_au_bit_pres() {
    let _v = verrou();
    let cas: [(u32, u32, &[u32]); 8] = [
        (20_000, 128, &[0, 1, 498, 1, 500]),
        (20_001, 128, &[10]),
        (22_500, 129, &[501]),
        (23_456, 200, &[1, 2]),
        (25_000, 256, &[2, 1]),
        (25_000, 128, &[1_000]),
        (25_000, 128, &[1, 499, 1, 499, 500]),
        (27_500, 255, &[3]),
    ];
    for (epsilon, cote, morceaux) in cas {
        assert_eq!(givre_six_demarrer(epsilon, cote), 0);
        let mut natif = SixNatif::new(epsilon, cote);
        exiger_le_natif(&natif, &format!("ε {epsilon}, côté {cote}, au départ"));
        for &morceau in morceaux {
            let joue = givre_avancer(morceau);
            assert_eq!(joue, natif.avancer(morceau), "ε {epsilon}, côté {cote} : les pas joués");
            exiger_le_natif(&natif, &format!("ε {epsilon}, côté {cote}, après {} pas", natif.dendrite.pas_faits()));
        }
        if (epsilon, cote, morceaux.len()) == (25_000, 128, 1) {
            assert_eq!(empreinte_de_la_vitrine(), "9f203c42bf2898bd0fa9748c6fab0eb0f010f5942c95b8bb16937bc288a7cec3");
        }
    }
}

/// juste : les relevés et les vitesses, **à la main** (V-P5-V-04). Au démarrage (`ε` = 0,025, côté 128), le dernier relevé est celui du pas 0 (son temps est 0 ; ses deux pointes sont `position_pointe()` et `pointe_oblique()` de la
/// graine : toutes deux à 15, le rayon de la graine, à 0,05 près) et les deux vitesses sont `NaN` (un seul relevé) ; l'écart des bras est celui de la graine (moins de 0,3 %) ; après 499 pas, rien de neuf au relevé, mais les pointes et
/// l'écart « maintenant » sont ceux de l'état ; au 500e pas, le relevé est celui du pas 500 et les vitesses sont `(pointe(500) − pointe(0)) / (temps(500) − 0)` pour chacun des deux bras ; au 1 000e, les relevés des pas 500 et 1 000.
/// Chaque pointe est calculée ici sur une copie de la dendrite **jouée à part**, et chaque vitesse par le quotient écrit à la main. Les deux bras avancent (vitesses entre 0,02 et 0,2).
///
/// Ne couvre pas : un relevé sans pointe (inatteignable aux réglages de la vitrine : aucun dans les scénarios de la page).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_releves_et_les_vitesses_a_la_main() {
    let _v = verrou();
    let r = reglages_six_de(25_000);
    let mut d = DendriteSix::graine_ronde(r, 128, Domaine::Quart, 0.65, 15.0, ModeU::Joue).expect("la graine");
    let pointes = |d: &DendriteSix| (d.position_pointe().expect("l'axe"), d.pointe_oblique().expect("l'oblique"));
    let (a0, o0) = pointes(&d);
    assert!((a0 - 15.0).abs() < 0.05 && (o0 - 15.0).abs() < 0.05, "la graine : {a0}, {o0}");
    assert_eq!(givre_six_demarrer(25_000, 128), 0);
    let m = mesures_de_la_vitrine();
    assert_eq!((m[1], m[2], m[3], m[6]), (0.0, 0.0, 0.0, 0.0));
    for (k, attendu) in [(0, a0), (4, o0), (5, (o0 - a0) / a0), (7, a0), (8, o0)] {
        assert_eq!(m[k].to_bits(), attendu.to_bits(), "la mesure {k} au départ");
    }
    assert!(m[5].abs() < 3e-3, "l'écart des bras de la graine ronde : {}", m[5]);
    assert!(m[9].is_nan() && m[10].is_nan(), "un seul relevé : pas de vitesse");

    assert_eq!(givre_avancer(499), 499);
    d.avancer(499).expect("499 pas");
    let (a499, o499) = pointes(&d);
    let m = mesures_de_la_vitrine();
    assert_eq!((m[6], m[7].to_bits(), m[8].to_bits()), (0.0, a0.to_bits(), o0.to_bits()), "le relevé du pas 0");
    assert!(m[9].is_nan() && m[10].is_nan(), "après 499 pas, encore un seul relevé");
    assert_eq!((m[0].to_bits(), m[4].to_bits()), (a499.to_bits(), o499.to_bits()), "les pointes de maintenant");
    assert_eq!(m[5].to_bits(), ((o499 - a499) / a499).to_bits(), "l'écart est celui de maintenant");
    assert_eq!(m[1].to_bits(), (499.0 * r.dt).to_bits(), "le temps est celui de maintenant");

    assert_eq!(givre_avancer(1), 1);
    d.avancer(1).expect("le 500e pas");
    let (a500, o500) = pointes(&d);
    let t500 = 500.0 * r.dt;
    let (va, vo) = ((a500 - a0) / (t500 - 0.0), (o500 - o0) / (t500 - 0.0));
    let m = mesures_de_la_vitrine();
    for (k, attendu) in [(6, t500), (7, a500), (8, o500), (9, va), (10, vo)] {
        assert_eq!(m[k].to_bits(), attendu.to_bits(), "la mesure {k} au pas 500");
    }

    assert_eq!(givre_avancer(500), 500);
    d.avancer(500).expect("500 pas de plus");
    let (a1000, o1000) = pointes(&d);
    let t1000 = 1000.0 * r.dt;
    let (va, vo) = ((a1000 - a500) / (t1000 - t500), (o1000 - o500) / (t1000 - t500));
    let m = mesures_de_la_vitrine();
    assert_eq!((m[6].to_bits(), m[9].to_bits(), m[10].to_bits()), (t1000.to_bits(), va.to_bits(), vo.to_bits()));
    assert!(va > 0.02 && va < 0.2 && vo > 0.02 && vo < 0.2, "les deux bras avancent : {va}, {vo}");
}

/// juste : **la fin au mur** (V-P5-V-05). Pour le côté 128 et `ε` = 0,0275 puis 0,02 (les deux bouts de la plage), le six bras s'arrête au premier pas où la pointe **du bras d'axe** a atteint la limite (`⌊128 · 0,55⌋ × 0,8 = 56`) :
/// 10 208 et 9 489 pas (les nombres de `etape_p5_bras.rs`), exactement les pas que joue la boucle de la doc (le six bras natif : vérifier le mur **avant** chaque pas). À `ε` = 0,02, `givre_avancer(u32::MAX)` les joue en un appel. À
/// `ε` = 0,0275, joué en deux appels : après `pas − 1` pas la pointe d'axe est sous la limite et la mesure 2 vaut 0 ; **la pointe du bras à 60° a déjà dépassé 56 en longueur sans arrêter le scénario** (seul le bras d'axe compte ; la borne `limite + 1` est une régression de notre code : observé 57,049) ;
/// puis `givre_avancer(1)` joue un pas et **la mesure 2 vaut 1 avant tout autre appel** (elle lit l'état à l'instant : un drapeau posé seulement par la vérification d'avant un pas ne le serait pas encore). Dans les deux cas : la
/// pointe d'axe est au moins à la limite (et à moins de 0,01 au-delà), le six bras est au mur (mesure 2), pas divergé (mesure 3), le scénario est fini avant la durée, un `givre_avancer` de plus ne joue rien et ne change rien, et
/// l'état final est celui du natif, au bit près.
///
/// Ne couvre pas : la fin à la durée (60 000 pas : jamais atteinte aux réglages de la page) ; une divergence (jamais vue à ces réglages).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn la_fin_au_mur_a_six_bras() {
    for (epsilon, pas) in [(27_500_u32, 10_208_u32), (20_000, 9489)] {
        // Le natif, joué hors du verrou, à côté : jusqu'au pas d'avant le mur, puis jusqu'au mur.
        let natif = std::thread::spawn(move || {
            let mut natif = SixNatif::new(epsilon, 128);
            assert_eq!(natif.avancer(pas - 1), pas - 1, "ε {epsilon} : le natif joue les pas d'avant le mur");
            let juste_avant = natif.clone();
            let derniers = natif.avancer(u32::MAX);
            (juste_avant, natif, derniers)
        });
        let _v = verrou();
        let limite = limite_de(128);
        assert_eq!(limite, 56.0);
        assert_eq!(givre_six_demarrer(epsilon, 128), 0);
        let en_deux_appels = epsilon == 27_500;
        if en_deux_appels {
            assert_eq!(givre_avancer(pas - 1), pas - 1);
        } else {
            assert_eq!(givre_avancer(u32::MAX), pas, "ε {epsilon} : les pas joués jusqu'au mur, en un appel");
        }
        let (juste_avant, natif, derniers) = natif.join().expect("le natif");
        if en_deux_appels {
            exiger_le_natif(&juste_avant, &format!("ε {epsilon}, un pas avant le mur"));
            let (axe, oblique) = (givre_six_mesure(0), givre_six_mesure(4));
            assert!(axe < limite, "ε {epsilon} : un pas plus tôt, la pointe d'axe {axe} était déjà au mur");
            assert!(oblique > limite + 1.0, "ε {epsilon} : la pointe à 60° ({oblique}) a dépassé 56 sans rien arrêter");
            assert_eq!(givre_six_mesure(2), 0.0, "ε {epsilon} : un pas avant, pas au mur");
            assert_eq!(givre_avancer(1), 1);
            assert_eq!(
                givre_six_mesure(2),
                1.0,
                "ε {epsilon} : au mur dès le pas qui l'atteint, avant tout autre appel"
            );
        }
        assert!(juste_avant.dendrite.position_pointe().expect("la pointe") < limite);
        assert_eq!(derniers, 1, "ε {epsilon} : le natif s'arrête au même pas");
        assert_eq!(natif.dendrite.pas_faits(), u64::from(pas));
        exiger_le_natif(&natif, &format!("ε {epsilon}, au mur"));
        let axe = givre_six_mesure(0);
        assert!(axe >= limite && axe < limite + 0.01, "ε {epsilon} : la pointe d'axe {axe}");
        assert_eq!((givre_six_mesure(2), givre_six_mesure(3)), (1.0, 0.0), "ε {epsilon} : au mur, sans divergence");
        assert!(givre_temps() < PAS);
        let empreinte = empreinte_de_la_vitrine();
        assert_eq!((givre_avancer(1), givre_avancer(u32::MAX)), (0, 0), "ε {epsilon} : le scénario est fini");
        assert_eq!(empreinte_de_la_vitrine(), empreinte);
        exiger_le_natif(&natif, &format!("ε {epsilon}, après des pas refusés"));
    }
}

/// juste : ce que les fonctions d'avant rendent pour le six bras (V-P5-V-06), d'après le tableau de la doc. Un six bras (`ε` = 0,0225, côté 160) à 37 pas : la largeur et la hauteur 0, `givre_pixel` `u32::MAX`, la compacité `NaN`, les
/// sites et le rayon du natif, `givre_mesurer` 0 (le rayon et la dimension de la corrélation : 0 et `NaN`), `givre_nette_preparer` le code 1 (et le tampon vide), les lecteurs de la neige `u32::MAX` et la préparation des masses 0. Et le
/// démarrage du six bras **efface** ce qui appartenait à l'état d'avant : la mesure gardée d'une DLA, le tampon de l'image nette et l'instantané des masses d'une neige. Les sites et le rayon suivent le natif tous les 50 pas sur 2 000
/// pas (`ε` = 0,0275, côté 128), et la ligne 1 y a au moins une fois un autre compte que la ligne 0.
///
/// Ne couvre pas : un autre modèle après un six bras (voir `quatre_bras_et_six_bras_ne_se_melangent_pas`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_fonctions_d_avant_pour_les_six_bras() {
    let _v = verrou();
    assert_eq!(givre_demarrer(0, 1), 1);
    givre_avancer(900);
    assert!(givre_mesurer() > 0, "la DLA de 901 sites se mesure");
    assert_eq!(givre_six_demarrer(22_500, 160), 0);
    assert!(givre_dimension().is_nan() && givre_correlation_rayon(0) == 0, "le six bras efface la mesure gardée");
    assert_eq!(givre_neige_demarrer(0, 400_000, 1_300_000, 3000, 70_000), 0);
    assert_eq!(givre_nette_preparer(64, 2), 0);
    assert_eq!(givre_neige_masses_preparer(), 30_301);
    assert_eq!(givre_six_demarrer(22_500, 160), 0);
    assert_eq!((givre_nette_largeur(), givre_nette_hauteur(), givre_nette_pixel(0, 0)), (0, 0, ABSENT));
    assert_eq!(givre_neige_masse(0), ABSENT, "le six bras efface l'instantané des masses");
    assert_eq!(givre_avancer(37), 37);
    let mut natif = SixNatif::new(22_500, 160);
    natif.avancer(37);
    exiger_le_natif(&natif, "le six bras à 37 pas");
    assert_eq!((givre_largeur(), givre_hauteur()), (0, 0));
    for (x, y) in [(0, 0), (1, 1), (u32::MAX, 0), (0, u32::MAX)] {
        assert_eq!(givre_pixel(x, y), ABSENT, "givre_pixel({x}, {y})");
    }
    assert!(givre_compacite().is_nan());
    let (sites, rayon) = natif.sites_et_rayon();
    assert!(sites > 250 && rayon > 15 && rayon < 160, "sites {sites}, rayon {rayon}");
    assert_eq!(givre_mesurer(), 0);
    assert!(givre_correlation_rayon(0) == 0 && givre_correlation_valeur(0).is_nan() && givre_dimension().is_nan());
    assert_eq!(givre_nette_preparer(64, 2), 1, "le six bras est sur une grille carrée : pas d'image nette");
    assert_eq!((givre_nette_largeur(), givre_nette_pixel(0, 0)), (0, ABSENT));
    assert_eq!((givre_neige_reglage(0), givre_neige_mesure(7)), (ABSENT, ABSENT));
    assert_eq!((givre_neige_masses_preparer(), givre_neige_masse(0)), (0, ABSENT));
    exiger_le_natif(&natif, "après les lectures, le six bras");
    // Les sites et le rayon, pas à pas.
    assert_eq!(givre_six_demarrer(27_500, 128), 0);
    let mut natif = SixNatif::new(27_500, 128);
    let mut ligne_1_differe = false;
    for _ in 0..40 {
        assert_eq!(givre_avancer(50), natif.avancer(50));
        let (sites, rayon) = natif.sites_et_rayon();
        assert_eq!((givre_sites(), givre_rayon()), (sites, rayon), "au pas {}", natif.dendrite.pas_faits());
        let ligne_1 = natif.dendrite.phi()[128..256].iter().filter(|p| **p > 0.0).count() as u32;
        ligne_1_differe |= ligne_1 != rayon;
    }
    assert!(ligne_1_differe, "sur 2 000 pas, la ligne 1 devait avoir au moins une fois un autre compte que la ligne 0");
}

/// juste : **quatre bras et six bras ne se mélangent pas, et le métal à quatre bras ne bouge pas d'un bit** (V-P5-V-07). (a) Un six bras en cours : les trois lecteurs de P4 rendent `NaN` (tous leurs champs) ; un métal à quatre bras
/// en cours : les trois lecteurs de P5 rendent `NaN`. (b) Un métal à quatre bras démarré **après** un six bras joué est, au bit près, le métal natif de P4 (`etape_p4_commun::MetalNatif`) : au départ, après 1 000 pas, et son empreinte
/// à `ε = 0,05`, côté 128, 1 000 pas est celle que P4 a écrite (`041aa5a3…`). (c) Un six bras démarré après un métal à quatre bras joué est le six bras natif. (d) Au même `ε` (0,025) et au même côté, les deux n'ont pas la même
/// empreinte au départ (l'étiquette) ni le même `φ` après 100 pas. (e) Un démarrage refusé (`givre_demarrer(8, 0)`, une neige refusée, un métal refusé) laisse le six bras tel quel ; une DLA, un flocon, une neige démarrés après un six
/// bras le remplacent entièrement : les lecteurs de P5 rendent `NaN`, le temps repart de 0, la durée est celle du modèle.
///
/// Ne couvre pas : la page (son état d'affichage : voir `etape_p5_page.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn quatre_bras_et_six_bras_ne_se_melangent_pas() {
    let _v = verrou();
    assert_eq!(givre_six_demarrer(25_000, 128), 0);
    assert_eq!(givre_avancer(700), 700);
    for k in 0..16 {
        assert!(givre_metal_reglage(k).is_nan() && givre_metal_mesure(k).is_nan(), "le lecteur de P4, champ {k}");
    }
    assert!(givre_metal_case(0, 0).is_nan() && givre_metal_case(1, 5).is_nan());
    let six_a_700 = empreinte_de_la_vitrine();
    // (b) le métal à quatre bras après un six bras
    assert_eq!(givre_metal_demarrer(50_000, 128), 0);
    let mut metal = MetalNatif::new(50_000, 128);
    let exiger_le_metal = |metal: &MetalNatif, contexte: &str| {
        assert_eq!(u64::from(givre_temps()), metal.dendrite.pas_faits(), "{contexte}");
        assert_eq!(empreinte_de_la_vitrine(), metal.dendrite.empreinte(), "{contexte}");
        let (r, m) = (metal.reglages(), metal.mesures());
        for (k, attendu) in r.iter().enumerate() {
            assert!(memes_bits(givre_metal_reglage(k as u32), *attendu), "{contexte} : le réglage {k}");
        }
        for (k, attendu) in m.iter().enumerate() {
            assert!(memes_bits(givre_metal_mesure(k as u32), *attendu), "{contexte} : la mesure {k}");
        }
        for k in 0..16 {
            assert!(givre_six_reglage(k).is_nan() && givre_six_mesure(k).is_nan(), "{contexte} : P5, champ {k}");
        }
        assert!(givre_six_case(0, 0).is_nan() && givre_six_case(1, 5).is_nan(), "{contexte}");
    };
    exiger_le_metal(&metal, "le métal à quatre bras au départ");
    assert_eq!(givre_avancer(1000), metal.avancer(1000));
    exiger_le_metal(&metal, "le métal à quatre bras à 1 000 pas");
    assert_eq!(empreinte_de_la_vitrine(), "041aa5a3c6fe28ecaa44071e46612419cef3de46e84588813d65c754a58393a4");
    // (c) le six bras après un métal à quatre bras
    assert_eq!(givre_six_demarrer(25_000, 128), 0);
    let mut six = SixNatif::new(25_000, 128);
    exiger_le_natif(&six, "le six bras après un métal");
    let six_au_depart = empreinte_de_la_vitrine();
    assert_eq!(givre_avancer(700), six.avancer(700));
    exiger_le_natif(&six, "le six bras à 700 pas");
    assert_eq!(empreinte_de_la_vitrine(), six_a_700, "le même six bras, rejoué après un autre modèle");
    // (d) au même ε et au même côté, deux modèles différents
    assert_eq!(givre_metal_demarrer(25_000, 128), 0);
    assert_ne!(empreinte_de_la_vitrine(), six_au_depart, "au départ : l'étiquette de l'écriture diffère");
    givre_avancer(100);
    let quatre: Vec<u64> = (0..128 * 128).map(|i| givre_metal_case(0, i).to_bits()).collect();
    assert_eq!(givre_six_demarrer(25_000, 128), 0);
    givre_avancer(100);
    let six_bits: Vec<u64> = (0..128 * 128).map(|i| givre_six_case(0, i).to_bits()).collect();
    assert_ne!(quatre, six_bits, "après 100 pas, l'ordre 4 et l'ordre 6 ont le même φ");
    // (e) un refus laisse le six bras ; les autres modèles le remplacent
    let six = {
        let mut s = SixNatif::new(25_000, 128);
        s.avancer(100);
        s
    };
    assert_eq!(givre_demarrer(8, 0), 0);
    assert_eq!(givre_neige_demarrer(99, 0, 0, 0, 0), 1);
    assert_eq!(givre_metal_demarrer(60_001, 128), 1);
    exiger_le_natif(&six, "après trois démarrages refusés, le six bras");
    for (demarrer, duree) in [(0_u32, 2999_u32), (2, 120), (100, 0)] {
        assert_eq!(givre_six_demarrer(25_000, 128), 0);
        givre_avancer(10);
        if demarrer == 100 {
            assert_eq!(givre_neige_demarrer(0, 400_000, 1_300_000, 3000, 70_000), 0);
        } else {
            assert_eq!(givre_demarrer(demarrer, 7), 1);
            assert_eq!(givre_duree(), duree);
        }
        assert_eq!(givre_temps(), 0, "le modèle {demarrer} repart de 0");
        for k in 0..12 {
            assert!(givre_six_reglage(k).is_nan() && givre_six_mesure(k).is_nan(), "après {demarrer}, champ {k}");
        }
        assert!(givre_six_case(0, 0).is_nan());
        assert!(givre_largeur() > 0, "le modèle {demarrer} a son image");
    }
}

/// juste : les bornes des lecteurs (V-P5-V-08). Avec un six bras en cours (`ε` = 0,02, côté 128, 1 000 pas) : `givre_six_reglage(13)` vaut 500 et `(14)`, `(15)`, `(u32::MAX)` rendent `NaN` (quatorze réglages, pas quinze : pas de
/// profondeur) ; `givre_six_mesure(10)` est un nombre (la vitesse du bras à 60°, après deux relevés) et `(11)`, `(u32::MAX)` rendent `NaN` ; `givre_six_case` rend la dernière case (`128² − 1`) des deux champs et `NaN` pour `i = 128²`,
/// `u32::MAX`, un champ 2 ou `u32::MAX`. La ligne 0 est l'axe `x` : `givre_six_case(0, j)` pour `j` de 0 à 127 est la ligne dont `givre_rayon` compte les cases solides.
///
/// Ne couvre pas : les valeurs elles-mêmes (voir `le_module_conduit_les_six_bras_au_bit_pres`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_bornes_des_lecteurs_a_six_bras() {
    let _v = verrou();
    assert_eq!(givre_six_demarrer(20_000, 128), 0);
    assert_eq!(givre_avancer(1000), 1000);
    let mut natif = SixNatif::new(20_000, 128);
    natif.avancer(1000);
    assert_eq!((givre_six_reglage(12), givre_six_reglage(13)), (60_000.0, 500.0));
    for champ in [14, 15, 100, u32::MAX] {
        assert!(givre_six_reglage(champ).is_nan(), "givre_six_reglage({champ})");
    }
    assert!(givre_six_mesure(10) > 0.02, "la vitesse du bras à 60° après deux relevés : {}", givre_six_mesure(10));
    for champ in [11, 12, 100, u32::MAX] {
        assert!(givre_six_mesure(champ).is_nan(), "givre_six_mesure({champ})");
    }
    let n = 128 * 128;
    assert_eq!(givre_six_case(0, n - 1).to_bits(), natif.dendrite.phi()[n as usize - 1].to_bits());
    assert_eq!(givre_six_case(1, n - 1).to_bits(), natif.dendrite.u()[n as usize - 1].to_bits());
    for (champ, i) in [(0, n), (1, n), (0, u32::MAX), (1, u32::MAX), (2, 0), (u32::MAX, 0), (2, u32::MAX)] {
        assert!(givre_six_case(champ, i).is_nan(), "givre_six_case({champ}, {i})");
    }
    let ligne_0 = (0..128).filter(|j| givre_six_case(0, *j) > 0.0).count() as u32;
    assert_eq!(givre_rayon(), ligne_0);
    assert!(ligne_0 > 20, "le bras d'axe a poussé : {ligne_0} cases");
}

/// forme : **jamais de panique** (V-P5-V-09) : la suite des 500 tours d'appels tirés aux arguments absurdes de `tests/etape_p5/six-absurde.mjs` (les quatre fonctions du six bras, celles du métal à quatre bras et celles d'avant, aux
/// valeurs 0, 1, 13, 14, 127, 128, 256, 257, 19 999, 20 000, 27 500, 27 501, `u32::MAX` et tirées), rejouée ici sur le code natif, se termine : une panique dans une `extern "C" fn` ferait avorter ce processus de test. La suite compte
/// au moins 900 appels.
///
/// Ne couvre pas : les valeurs rendues (les autres tests) ; le module WebAssembly (voir `etape_p5_module.rs`, qui compare sa suite à celle-ci) : un code qui ne fait rien passe ce test.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn jamais_de_panique_dans_le_desordre_a_six_bras() {
    let _v = verrou();
    let attendu = etape_p5_page_commun::attendu_de_l_absurde();
    let appels: u32 =
        attendu.lines().next().and_then(|l| l.strip_prefix("appels=")).and_then(|n| n.parse().ok()).expect("appels");
    assert!(appels >= 900, "la suite ne compte que {appels} appels");
    assert!(attendu.contains("exceptions=0\nhache="));
}
