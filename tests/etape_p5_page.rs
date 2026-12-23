//! Étape P5 : la page montre le métal à six bras : dans le panneau du métal, un choix du nombre de bras (quatre ou six), un second curseur `ε` (celui des six bras, sur sa propre plage), une légende qui dit ce que le modèle est et
//! n'est pas, **avec le chiffre de l'écart des bras**. Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-P-xx`. Comme aux étapes 5 à P4, presque tous les tests sont des **tests de forme** : ils lisent **tous les
//! fichiers** du dossier de la page (`docs/`, ou `GIVRE_DOCS` pour une page d'essai) ; un seul fait tourner du code de la page sans le module : `lecture_js_lit_les_six_bras_sur_un_faux_module` (sous Node) ; la lecture du **vrai**
//! module est dans `etape_p5_module.rs`.
//!
//! # Ce que fait la page (la consigne des mains, que ces tests ne lisent que par la forme et par `lecture.js`)
//!
//! - `index.html` : en gardant tout ce que les étapes d'avant demandent (le panneau du métal de P4 compris, son curseur `metal-epsilon` de 0 à 60 000 par 5 000 et sa légende `legende-metal`), un `<select id="metal-bras">` de deux
//!   options, `4` et `6` ; un second curseur `<input id="six-epsilon" type="range">` (en **millionièmes**, dans la plage du module pour les six bras et sur la grille que le juge a jouée) et son
//!   `<output id="valeur-six-epsilon" for="six-epsilon">` ; une légende `legende-six`. Le côté se choisit par le `metal-cote` de P4 (les mêmes côtés). **La plage du curseur `ε` change donc avec le nombre de bras** : la page montre l'un
//!   ou l'autre curseur.
//! - `lecture.js` exporte de plus (sans DOM) `lireReglagesSix(m)`, `lireMesuresSix(m)`, `lireChampsSix(m)` (des champs de la forme que `imageDuMetal` attend), `texteReglagesSix(r)`, `texteMesuresSix(m)`, `texteFinSix(m)`,
//!   `texteRefusSix(code)` et `blocsSix(brasChoisis, sixEnCours)`.
//! - `app.js` (ou tout autre fichier de la page) : **l'état suit le modèle démarré, pas les commandes** (le six bras ne tourne que si `givre_six_demarrer` a rendu 0 ; ce que la page écrit et dessine d'un métal vient des lecteurs du
//!   métal **en cours** : ceux de P5 pour un six bras, ceux de P4 pour un quatre bras) ; un refus est affiché (`texteRefusSix`) ; **pas de résidu** entre quatre et six bras ni d'un modèle à l'autre. Ces règles d'`app.js` ne sont lues ici
//!   que par leur forme (V8 : la page peut être réécrite) : voir « Ce que cela n'établit pas » dans `MODELE.md`.
//!
//! Étiquettes : `lecture_js_lit_les_six_bras_sur_un_faux_module` est **juste** (comparé à un calcul fait à la main et à l'image de la doc réécrite en Rust) ; `les_reglages_offerts_a_six_bras_ont_ete_joues` compare la forme de la page à
//! la table des scénarios joués par le juge (**juste** pour la table, **forme** pour la page) ; tous les autres sont de la **forme**, jamais une preuve du comportement de la page.

mod etape_p5_page_commun;

use std::collections::BTreeSet;

use etape_p5_page_commun::p4::{chemin_de_lecture, image_du_metal};
use etape_p5_page_commun::v7::{
    arites_des_appels, attribut, balise_d_id, balises, code_de_app_js, code_de_lecture_js, nom_de_balise, texte_de,
};
use etape_p5_page_commun::{COTE_MAX, COTE_MIN, SIX_EPSILON_MAX, SIX_EPSILON_MIN, e5, lancer_le_script};

/// Les identifiants des six bras dans `index.html`.
const IDENTIFIANTS_DES_SIX_BRAS: [&str; 6] = [
    "metal-bras",
    "commande-metal-epsilon",
    "commande-six-epsilon",
    "six-epsilon",
    "valeur-six-epsilon",
    "legende-six",
];

/// Les scénarios que le juge a joués jusqu'au bout aux conditions de la page (V-P5-MES-01 : `MODELE.md`, étape P5) : `(ε en millionièmes, côté, pas joués jusqu'au mur, écart des bras à l'arrêt en dix-millièmes)`. Chacun s'arrête au
/// mur, sans divergence. L'écart est `(oblique − axe) / axe`, arrondi au dix-millième.
const SCENARIOS_JOUES: [(u32, u32, u32, u32); 12] = [
    (20_000, 128, 9489, 213),
    (22_500, 128, 9713, 204),
    (25_000, 128, 9952, 195),
    (27_500, 128, 10_208, 188),
    (20_000, 192, 19_741, 353),
    (22_500, 192, 20_120, 330),
    (25_000, 192, 20_563, 310),
    (27_500, 192, 21_062, 292),
    (20_000, 256, 30_807, 407),
    (22_500, 256, 31_409, 380),
    (25_000, 256, 32_121, 358),
    (27_500, 256, 32_927, 338),
];

/// Les `<option>` d'un `<select>` d'`id` donné : `(value, texte)`.
fn options_de(html: &str, id: &str) -> Vec<(String, String)> {
    let mut options = Vec::new();
    let mut dedans = false;
    for morceau in html.split('<').skip(1) {
        let (balise, texte) = morceau.split_once('>').unwrap_or((morceau, ""));
        if nom_de_balise(balise) == "select" && attribut(balise, "id").as_deref() == Some(id) {
            dedans = true;
        } else if balise.starts_with("/select") {
            dedans = false;
        } else if dedans && nom_de_balise(balise) == "option" {
            options.push((attribut(balise, "value").unwrap_or_default(), texte.trim().to_lowercase()));
        }
    }
    options
}

/// Un pourcentage à une décimale et une virgule, comme la page l'écrit : `19` dix-millièmes de plus que `170` → « 1,9 % ».
fn pour_cent(dix_milliemes: u32) -> String {
    let dixiemes = (dix_milliemes + 5) / 10;
    format!("{},{} %", dixiemes / 10, dixiemes % 10)
}

/// La légende des six bras : son texte dans `index.html`, ou, si elle y est vide (V8 : écrite par un script), les chaînes du code qui disent « six bras ».
fn legende_des_six_bras() -> String {
    let html = e5::lire_page("index.html");
    assert!(balise_d_id(&html, "legende-six").is_some(), "pas d'élément d'id « legende-six »");
    let statique = texte_de(&html, "legende-six").unwrap_or_default().to_lowercase();
    if !statique.is_empty() {
        return statique;
    }
    let chaines: Vec<String> = e5::chaines_du_code(&e5::tout_le_code_js()).iter().map(|c| c.to_lowercase()).collect();
    chaines.into_iter().filter(|c| c.contains("six bras")).collect::<Vec<_>>().join("\n")
}

/// forme : `index.html` a le choix des bras (V-P5-P-01). Les six identifiants des six bras sont chacun **une seule fois** dans `index.html` et dans aucun autre fichier HTML ; `metal-bras` est un `<select>` de **deux** options dont les
/// valeurs sont `4` et `6`, dans cet ordre, et dont les textes disent « quatre » et « six » ; `six-epsilon` est un `<input type="range">` dont `min`, `max`, `step` et `value` sont des entiers ; `valeur-six-epsilon` est un `<output>` lié
/// à `six-epsilon`. **Le panneau de P4 est toujours là** : la dernière option du choix du modèle est encore `metal`, et `metal-epsilon`, `metal-cote`, `vitrine-metal`, `legende-metal` existent (leur détail : `etape_p4_page.rs`, qui
/// passe encore).
///
/// Ne couvre pas : que le bon curseur soit montré au bon moment (le DOM n'est pas éprouvé : voir `blocsSix` dans `lecture_js_lit_les_six_bras_sur_un_faux_module`) ; la place des éléments.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn la_page_a_le_choix_des_bras() {
    let html = e5::lire_page("index.html");
    let tous: Vec<String> = balises(&html).iter().filter_map(|b| attribut(b, "id")).collect();
    for id in IDENTIFIANTS_DES_SIX_BRAS {
        let fois = tous.iter().filter(|autre| autre.as_str() == id).count();
        assert_eq!(fois, 1, "l'identifiant « {id} » est écrit {fois} fois dans index.html (une seule, exactement)");
    }
    for (nom, autre) in e5::textes_des_fichiers(&["html", "htm"]) {
        if nom == "index.html" {
            continue;
        }
        for balise in balises(&autre) {
            let id = attribut(balise, "id").unwrap_or_default();
            assert!(!IDENTIFIANTS_DES_SIX_BRAS.contains(&id.as_str()), "{nom} reprend l'identifiant « {id} »");
        }
    }
    for (id, sorte) in [("metal-bras", "select"), ("six-epsilon", "input"), ("valeur-six-epsilon", "output")] {
        let balise = balise_d_id(&html, id).unwrap_or_else(|| panic!("pas d'élément d'id « {id} »"));
        assert_eq!(nom_de_balise(balise), sorte, "l'élément d'id « {id} » n'est pas un <{sorte}>");
    }
    let bras = options_de(&html, "metal-bras");
    let valeurs: Vec<&str> = bras.iter().map(|(v, _)| v.as_str()).collect();
    assert_eq!(valeurs, ["4", "6"], "les options du choix des bras : {bras:?}");
    assert!(bras[0].1.contains("quatre") && bras[1].1.contains("six"), "les textes du choix des bras : {bras:?}");
    let curseur = balise_d_id(&html, "six-epsilon").expect("le curseur");
    assert_eq!(
        attribut(curseur, "type").as_deref(),
        Some("range"),
        "le curseur ε des six bras n'est pas de type range"
    );
    for nom in ["min", "max", "step", "value"] {
        let valeur = attribut(curseur, nom).unwrap_or_else(|| panic!("le curseur ε des six bras n'a pas de {nom}"));
        assert!(valeur.parse::<u32>().is_ok(), "{nom} du curseur ε des six bras n'est pas un entier : {valeur}");
    }
    let sortie = balise_d_id(&html, "valeur-six-epsilon").expect("la sortie");
    assert_eq!(
        attribut(sortie, "for").as_deref(),
        Some("six-epsilon"),
        "la sortie du curseur ε des six bras lui est liée"
    );
    let modeles = options_de(&html, "modele");
    assert_eq!(
        modeles.last().map(|(v, _)| v.as_str()),
        Some("metal"),
        "la dernière option du choix du modèle : {modeles:?}"
    );
    for id in ["metal-epsilon", "metal-cote", "vitrine-metal", "legende-metal"] {
        assert!(balise_d_id(&html, id).is_some(), "le panneau de P4 a perdu « {id} »");
    }
}

/// forme : **la page n'offre à six bras que ce que le juge a joué, et dit le chiffre qu'il a mesuré** (V-P5-P-02 ; la table est un repère du juge, transcrite). (a) La table des douze scénarios joués (écrite ici d'après la fiche : `ε` = 20 000 ; 22 500 ; 25 000 ; 27 500
/// millionièmes aux côtés 128, 192 et 256, le nombre de pas jusqu'au mur et l'écart des bras à l'arrêt) est complète (chaque `ε` à chaque côté), chaque `ε` est dans la plage du module pour les six bras, chaque côté dans la sienne, et
/// **chaque écart est sous 5 %** (le critère écrit avant la mesure) : de 1,88 % à 4,07 %. (b) Le curseur `six-epsilon` reste dans la plage du module (de 20 000 à 27 500) et **chaque valeur qu'il peut prendre** (`min`, `min + step`, …,
/// jusqu'à `max`) est un `ε` de la table ; sa `value` initiale est sur sa grille ; **chaque option** de `metal-cote` est un côté de la table. (c) **La légende dit le plus petit et le plus grand écart de la table**, arrondis au dixième
/// de pour cent (« 1,9 % » et « 4,1 % ») : un chiffre de la page qui ne serait pas celui de la mesure se voit. (d) Deux de ces scénarios sont rejoués par les tests natifs (`etape_p5_bras.rs` : 9 489 et 10 208 pas au côté 128).
///
/// Ne couvre pas : que le navigateur respecte la grille du curseur ; les dix autres scénarios eux-mêmes (mesurés par le juge, hors des tests) ; le curseur du métal à quatre bras (`etape_p4_page.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_reglages_offerts_a_six_bras_ont_ete_joues() {
    let epsilons: BTreeSet<u32> = SCENARIOS_JOUES.iter().map(|s| s.0).collect();
    let cotes: BTreeSet<u32> = SCENARIOS_JOUES.iter().map(|s| s.1).collect();
    assert_eq!(epsilons.len() * cotes.len(), SCENARIOS_JOUES.len(), "la table n'est pas complète");
    for e in &epsilons {
        for c in &cotes {
            assert_eq!(SCENARIOS_JOUES.iter().filter(|s| (s.0, s.1) == (*e, *c)).count(), 1, "le scénario ({e}, {c})");
        }
    }
    for (e, c, pas, ecart) in SCENARIOS_JOUES {
        assert!((SIX_EPSILON_MIN..=SIX_EPSILON_MAX).contains(&e) && (COTE_MIN..=COTE_MAX).contains(&c), "({e}, {c})");
        assert!(pas > 5000 && pas < 60_000, "({e}, {c}) : {pas} pas (au mur, avant la durée)");
        assert!(ecart > 0 && ecart < 500, "({e}, {c}) : l'écart des bras, {ecart} dix-millièmes, doit rester sous 5 %");
    }
    assert!(
        SCENARIOS_JOUES.contains(&(20_000, 128, 9489, 213)) && SCENARIOS_JOUES.contains(&(27_500, 128, 10_208, 188))
    );
    let html = e5::lire_page("index.html");
    let curseur = balise_d_id(&html, "six-epsilon").expect("le curseur ε des six bras");
    let lire = |nom: &str| -> u32 {
        attribut(curseur, nom).and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("le curseur ε : {nom}"))
    };
    let (min, max, pas, valeur) = (lire("min"), lire("max"), lire("step"), lire("value"));
    assert!(
        pas >= 1 && min < max && min >= SIX_EPSILON_MIN && max <= SIX_EPSILON_MAX,
        "le curseur ε des six bras : [{min}, {max}] par {pas}"
    );
    let mut e = min;
    while e <= max {
        assert!(
            epsilons.contains(&e),
            "le curseur ε des six bras peut prendre {e} millionièmes : un ε que le juge n'a pas joué"
        );
        e += pas;
    }
    assert!(
        valeur >= min && valeur <= max && (valeur - min) % pas == 0,
        "la valeur initiale {valeur} hors de la grille"
    );
    for (valeur, texte) in options_de(&html, "metal-cote") {
        let cote: u32 =
            valeur.parse().unwrap_or_else(|_| panic!("l'option « {texte} » n'a pas un côté entier : {valeur}"));
        assert!(cotes.contains(&cote), "le côté {cote} n'a pas été joué à six bras par le juge");
    }
    let (petit, grand) = (
        SCENARIOS_JOUES.iter().map(|s| s.3).min().expect("la table"),
        SCENARIOS_JOUES.iter().map(|s| s.3).max().expect("la table"),
    );
    assert_eq!((pour_cent(petit), pour_cent(grand)), ("1,9 %".to_string(), "4,1 %".to_string()));
    let legende = legende_des_six_bras();
    for chiffre in [pour_cent(petit), pour_cent(grand)] {
        assert!(
            legende.contains(&chiffre),
            "la légende des six bras ne dit pas l'écart mesuré « {chiffre} » : « {legende} »"
        );
    }
}

/// forme : **ce que la page dit des six bras ne prétend pas plus que le modèle** (V-P5-P-03). `legende-six` dit (sans tenir compte de la casse) : « notre modèle », « aucune valeur publiée », « ne sont pas égaux », « grille carrée »,
/// « erreur de notre grille », « le mur est à nous », « avant le bord », « le régime n'est pas établi », « ne sont pas mesurés » ; elle ne dit ni « Kobayashi », ni « reproduction » (pas même pour la nier), ni « Lydite », ni un prix
/// (« prix », « € », « $ »). **V8 : la légende peut être écrite par un script** (si `legende-six` est vide dans `index.html`, les chaînes du code qui disent « six bras » sont lues à sa place). **Tout ce que la page écrit** ne dit pas
/// « Kobayashi », et ne dit ni « ressemble », ni « conforme à », ni « identique à », ni « fidèle », ni « réaliste », ni « reproduit », ni « prouve que le métal », ni « reproduction exacte » (les mots que `etape_p4_page.rs` refuse déjà).
///
/// Ne couvre pas : que la légende soit montrée avec le six bras (le DOM n'est pas éprouvé) ; la justesse de chaque phrase (le juge l'a rapprochée de ses tests et mesures : `MODELE.md`, étape P5) ; le chiffre de l'écart (voir
/// `les_reglages_offerts_a_six_bras_ont_ete_joues`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn la_page_dit_ce_que_les_six_bras_sont_et_ne_sont_pas() {
    let legende = legende_des_six_bras();
    for phrase in [
        "notre modèle",
        "aucune valeur publiée",
        "ne sont pas égaux",
        "grille carrée",
        "erreur de notre grille",
        "le mur est à nous",
        "avant le bord",
        "le régime n'est pas établi",
        "ne sont pas mesurés",
    ] {
        assert!(legende.contains(phrase), "la légende des six bras ne dit pas « {phrase} » : « {legende} »");
    }
    for interdit in ["kobayashi", "reproduction", "lydite", "prix", "€", "$"] {
        assert!(!legende.contains(interdit), "la légende des six bras dit « {interdit} »");
    }
    let ecrit = e5::textes_ecrits_par_la_page().to_lowercase();
    for interdit in [
        "kobayashi",
        "ressemble",
        "conforme à",
        "identique à",
        "fidèle",
        "réaliste",
        "reproduit",
        "prouve que le métal",
        "reproduction exacte",
    ] {
        assert!(!ecrit.contains(interdit), "la page dit « {interdit} »");
    }
}

/// forme : **ce que la page lit des six bras passe par `lecture.js`, que Node éprouve** (V-P5-P-04). `lecture.js` déclare `export function …(` pour ses huit fonctions des six bras et n'emploie ni `document` ni `window` ; chaque appel
/// de l'une d'elles, dans tous les fichiers de la page, a le bon nombre d'arguments (deux pour `blocsSix`, un sinon) ; **un fichier hors de `lecture.js`** appelle `lireChampsSix(` (le dessin : c'est à `imageDuMetal` qu'il va),
/// `lireReglagesSix(` et `lireMesuresSix(` (ce que la page écrit vient du module), `texteRefusSix(` (**un refus du module est affiché**), `texteFinSix(` et `blocsSix(` ; **aucun fichier hors de `lecture.js`** n'appelle
/// `givre_six_reglage`, `givre_six_mesure` ni `givre_six_case`, que `lecture.js` appelle ; `lecture.js` n'appelle pas `givre_six_demarrer` (seule la page démarre un modèle) ; et **chaque appel de `givre_six_demarrer(`** a deux
/// arguments dont aucun ne commence par un chiffre (l'anisotropie et le côté viennent des commandes, jamais d'un nombre écrit dans l'appel).
///
/// Ne couvre pas : ce que ces fonctions rendent (voir `lecture_js_lit_les_six_bras_sur_un_faux_module` et `etape_p5_module.rs`) ; que l'état de la page suive vraiment le modèle démarré (le DOM n'est pas éprouvé).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn lecture_js_declare_ce_que_la_page_lit_des_six_bras() {
    let lecture = code_de_lecture_js();
    let tout = code_de_app_js();
    let hors_lecture = e5::code_js_hors_lecture();
    let attendues: [(&str, usize); 8] = [
        ("lireReglagesSix", 1),
        ("lireMesuresSix", 1),
        ("lireChampsSix", 1),
        ("texteReglagesSix", 1),
        ("texteMesuresSix", 1),
        ("texteFinSix", 1),
        ("texteRefusSix", 1),
        ("blocsSix", 2),
    ];
    for (nom, arite) in attendues {
        assert!(
            lecture.contains(&format!("export function {nom}(")),
            "lecture.js ne déclare pas `export function {nom}(`"
        );
        let arites = arites_des_appels(&tout, nom);
        assert!(
            arites.iter().all(|a| *a == arite),
            "la page appelle {nom} avec {arites:?} argument(s) au lieu de {arite}"
        );
    }
    for nom in ["lireChampsSix", "lireReglagesSix", "lireMesuresSix", "texteRefusSix", "texteFinSix", "blocsSix"] {
        assert!(
            !arites_des_appels(&hors_lecture, nom).is_empty(),
            "aucun fichier de la page, hors lecture.js, n'appelle {nom}(…)"
        );
    }
    let mots: BTreeSet<&str> = lecture.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).collect();
    for interdit in ["document", "window"] {
        assert!(!mots.contains(interdit), "lecture.js emploie `{interdit}`");
    }
    for lecteur in ["givre_six_reglage", "givre_six_mesure", "givre_six_case"] {
        assert!(
            arites_des_appels(&hors_lecture, lecteur).is_empty(),
            "un fichier de la page, hors lecture.js, appelle {lecteur}(…) : la lecture du module passe par lecture.js"
        );
        assert!(!arites_des_appels(&lecture, lecteur).is_empty(), "lecture.js n'appelle jamais {lecteur}(…)");
    }
    assert!(arites_des_appels(&lecture, "givre_six_demarrer").is_empty(), "lecture.js démarre le six bras");
    let mut appels = 0;
    for (position, _) in tout.match_indices("givre_six_demarrer(") {
        if tout[..position].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        appels += 1;
        let reste = &tout[position + "givre_six_demarrer(".len()..];
        let (mut profondeur, mut arguments, mut courant) = (0_i32, Vec::<String>::new(), String::new());
        for c in reste.chars() {
            match c {
                '(' | '[' | '{' => profondeur += 1,
                ')' | ']' | '}' if profondeur == 0 => break,
                ')' | ']' | '}' => profondeur -= 1,
                ',' if profondeur == 0 => {
                    arguments.push(std::mem::take(&mut courant).trim().to_string());
                    continue;
                }
                _ => {}
            }
            courant.push(c);
        }
        arguments.push(courant.trim().to_string());
        arguments.retain(|a| !a.is_empty());
        assert_eq!(arguments.len(), 2, "givre_six_demarrer est appelée avec {arguments:?}");
        for argument in &arguments {
            assert!(
                !argument.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.'),
                "un réglage écrit dans l'appel de givre_six_demarrer : « {argument} »"
            );
        }
    }
    assert!(appels >= 1, "la page n'appelle jamais givre_six_demarrer");
}

/// juste : les fonctions de `lecture.js` des six bras, sur un **faux module qui a les deux métaux et change d'état**, disent ce que la doc dit (V-P5-P-05). Le faux module (`tests/etape_p5/six-pur.mjs`) a des réglages, des mesures et
/// des champs donnés par des formules (voir son en-tête). `lireReglagesSix`, `lireMesuresSix` et `lireChampsSix` rendent `null` sans six bras (avant tout démarrage, après des refus, **quand un métal à quatre bras tourne**, après que
/// tout est effacé) ; et **quand un six bras tourne, les lecteurs du métal à quatre bras rendent `null`** (aucun résidu d'un métal dans l'autre) ; avec un six bras, les quatorze réglages et les onze mesures **dans l'ordre du module**
/// (un champ lu à la place d'un autre se voit), `auMur` et `diverge` en booléens, les vitesses `NaN` avant trois pas ; les champs de `cote²` valeurs dans deux `Float64Array`, qui changent avec le temps ; **l'image** que `imageDuMetal`
/// tire des champs de `lireChampsSix` est, octet pour octet, celle de la doc réécrite en Rust (`etape_p4_commun::image_du_metal`) pour 5 × 5 et 4 × 4 pixels ; les textes des réglages, des mesures (avec l'écart en pour cent, et des
/// tirets quand une mesure manque), des fins (au mur, à la durée, divergé), des refus et `blocsSix` sont ceux écrits ici : **les curseurs suivent le nombre de bras choisi, les légendes le modèle en cours**.
///
/// Ne couvre pas : le vrai module (voir `etape_p5_module.rs`) ; ce que la page fait de ces textes et de cette image (les écrire dans le DOM, la poser sur le canvas).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn lecture_js_lit_les_six_bras_sur_un_faux_module() {
    if !e5::node_est_la() {
        return;
    }
    let lecture = chemin_de_lecture();
    let sortie = lancer_le_script("six-pur.mjs", &[lecture.as_str()]);
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(sortie.status.success(), "six-pur.mjs : {:?}, sortie d'erreur : {erreur}", sortie.status);

    // Le faux module : réglage k = 10 k + 0,5 (sauf 0 : 0,025 ; 1 : 0,65 ; 10 : le côté 3 ; 11 : 2,5) ; mesure k = 100 k + t + 0,25 (sauf 2, 3, 5, 9, 10).
    let reglages = "0.025,0.65,20.5,30.5,40.5,50.5,60.5,70.5,80.5,90.5,3,2.5,120.5,130.5";
    let mesures = |t: u32| {
        let m = |k: u32| format!("{}", f64::from(100 * k + t) + 0.25);
        let (va, vo) = if t < 3 { ("NaN", "NaN") } else { ("0.125", "0.25") };
        format!("{},{},false,false,{},0.03125,{},{},{},{va},{vo}", m(0), m(1), m(4), m(6), m(7), m(8))
    };
    let champs_de = |t: u32| -> (Vec<f64>, Vec<f64>) {
        let phi = (0..9).map(|i: u32| f64::from((37 * i + t) % 17) / 8.0 - 1.0).collect();
        let u = (0..9).map(|i: u32| f64::from((11 * i + t) % 13) / 20.0 - 0.65).collect();
        (phi, u)
    };
    let champs = |t: u32| {
        let (phi, u) = champs_de(t);
        let ecrire = |v: &[f64]| v.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(",");
        format!("3;0.65;{};{};Float64Array.Float64Array", ecrire(&phi), ecrire(&u))
    };
    let hexa = |octets: &[u8]| octets.iter().map(|o| format!("{o:02x}")).collect::<String>();
    let image = |t: u32, taille: usize| {
        let (phi, u) = champs_de(t);
        hexa(&image_du_metal(3, &phi, &u, 0.65, taille))
    };
    let attendu = [
        "avant=null,null,null".to_string(),
        "refus=1,1,2,null,null,null".to_string(),
        "quatre=null,null,null,false".to_string(),
        format!("reglages={reglages}"),
        "croise=null,null,null".to_string(),
        format!("mesures={}", mesures(0)),
        format!("champs={}", champs(0)),
        format!("image={},5x5,Uint8ClampedArray", image(0, 5)),
        format!("apres={}|{}|{}", mesures(3), champs(3), image(3, 4)),
        "textes=Démarré à six bras avec ε 0,0250 · surfusion Δ 0,65 · longueur capillaire d0 20,5 · diffusivité 31 · graine de rayon 91 · pas de grille 70,5 · pas de temps 80,5000 · quart de 3 cases ; arrêt quand le bras d'axe atteint 2,5 (le bord est à 211,5).\
|Bras d'axe à 3,25 · bras à 60° à 403,25 · écart 3,1 % (le bras à 60° moins le bras d'axe : l'effet de la grille carrée) au temps 103,3 · au dernier relevé (temps 603,3) : vitesse du bras d'axe 0,1250 · vitesse du bras à 60° 0,2500\
|Bras d'axe à 3,25 · bras à 60° à – · écart – (le bras à 60° moins le bras d'axe : l'effet de la grille carrée) au temps 103,3 · au dernier relevé (temps 603,3) : vitesse du bras d'axe – · vitesse du bras à 60° –"
            .to_string(),
        "fins=Arrêté avant le bord : le bras d'axe a atteint la limite du mur (le mur est à nous ; plus près, le bord le freinerait). Les bras à 60° sont un peu plus longs : c'est l'effet de la grille carrée. Recommencez ou choisissez un autre modèle.\
|Scénario terminé (tous les pas sont joués) : recommencez ou choisissez un autre modèle.\
|Arrêté : un pas a divergé (le module garde l'état d'avant). Recommencez ou choisissez un autre modèle."
            .to_string(),
        "au_mur=true".to_string(),
        "refus_texte=Le métal à six bras ne démarre pas : ε hors plage (code 1).|Le métal à six bras ne démarre pas : côté hors plage (code 2).\
|Le métal à six bras ne démarre pas : graine refusée (code 3).|Le métal à six bras ne démarre pas : refus du module (code 9)."
            .to_string(),
        "blocs=false,true,false,true|true,false,false,true|true,false,true,false|false,true,true,false".to_string(),
        "oublie=null,null,null".to_string(),
    ]
    .join("\n")
        + "\n";
    assert_eq!(String::from_utf8_lossy(&sortie.stdout), attendu);

    for arguments in [&[][..], &["a", "b"], &["n-existe-pas.js"]] {
        let sortie = lancer_le_script("six-pur.mjs", arguments);
        assert_eq!(sortie.status.code(), Some(1), "six-pur.mjs {arguments:?}");
        assert!(sortie.stdout.is_empty(), "six-pur.mjs {arguments:?} : la sortie standard n'est pas vide");
    }
}
