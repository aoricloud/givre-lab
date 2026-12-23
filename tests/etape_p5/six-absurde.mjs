// Fait des centaines d'appels tirés, aux arguments absurdes, des fonctions du métal à six bras (étape P5), de celles du métal à quatre bras et de celles d'avant, sur le module WebAssembly de la vitrine : une panique du module
// serait une instruction `unreachable` (une exception `RuntimeError` que ce script rattrape et compte).
//
// Usage : node six-absurde.mjs <fichier.wasm>
//
// Le tirage : un xorshift de 32 bits (`x ^= x << 13 ; x ^= x >>> 17 ; x ^= x << 5`, non signé, graine 2463534242), `tirer(n) = suivant() % n`. Un argument est une des seize valeurs de `VALEURS` (`tirer(19) < 16`) ou un `u32` tiré
// (`suivant()`). Il y a `TOURS` = 500 tours ; à chaque tour, `tirer(12)` choisit l'opération (voir `principal`, chaque cas dans l'ordre où il tire ses nombres et appelle le module). Chaque nombre rendu est écrit (un `u32` en
// décimal non signé, un `f64` par ses bits en hexadécimal, `NaN` pour un NaN) et mis bout à bout avec des virgules. Le script écrit trois lignes : `appels=<le nombre d'appels au module>`, `exceptions=<le nombre d'exceptions
// rattrapées>`, `hache=<le SHA-256 de la suite des nombres rendus>`. `etape_p5_page_commun::attendu_de_l_absurde` rejoue la même suite sur le code natif.
//
// Si le fichier est faux ou s'il manque une fonction : un message sur la sortie d'erreur, le code 1, rien sur la sortie standard. Aucune dépendance : les modules intégrés de Node seulement.

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const TOURS = 500;
const VALEURS = [0, 1, 2, 5, 13, 14, 127, 128, 129, 256, 257, 19999, 20000, 27500, 27501, 4294967295];

let etat = 2463534242;
function suivant() {
  etat ^= etat << 13;
  etat >>>= 0;
  etat ^= etat >>> 17;
  etat ^= etat << 5;
  etat >>>= 0;
  return etat;
}
const tirer = (n) => suivant() % n;
function argument() {
  const r = tirer(19);
  return r < VALEURS.length ? VALEURS[r] : suivant();
}

function hexa(x) {
  if (Number.isNaN(x)) {
    return "NaN";
  }
  const vue = new DataView(new ArrayBuffer(8));
  vue.setFloat64(0, x);
  return vue.getBigUint64(0).toString(16).padStart(16, "0");
}

async function principal() {
  const args = process.argv.slice(2);
  if (args.length !== 1) {
    throw new Error("usage : node six-absurde.mjs <fichier.wasm>");
  }
  const { instance } = await WebAssembly.instantiate(readFileSync(args[0]), {});
  const m = instance.exports;
  for (const nom of ["givre_six_demarrer", "givre_six_reglage", "givre_six_mesure", "givre_six_case", "givre_metal_demarrer", "givre_metal_case", "givre_neige_masses_preparer"]) {
    if (typeof m[nom] !== "function") {
      throw new Error(`le module n'exporte pas la fonction ${nom}`);
    }
  }
  const rendus = [];
  let appels = 0;
  let exceptions = 0;
  /** Un appel qui rend un u32. */
  const u = (f, ...a) => {
    appels += 1;
    try {
      rendus.push(String(f(...a) >>> 0));
    } catch {
      exceptions += 1;
      rendus.push("X");
    }
  };
  /** Un appel qui rend un f64. */
  const d = (f, ...a) => {
    appels += 1;
    try {
      rendus.push(hexa(f(...a)));
    } catch {
      exceptions += 1;
      rendus.push("X");
    }
  };
  for (let tour = 0; tour < TOURS; tour++) {
    switch (tirer(12)) {
      case 0:
      case 1: {
        const a = argument();
        const e = [20000, 25000, 27500, a][tirer(4)];
        const b = argument();
        const c = [128, 129, b][tirer(3)];
        u(m.givre_six_demarrer, e, c);
        break;
      }
      case 2:
        u(m.givre_avancer, tirer(6));
        break;
      case 3:
        d(m.givre_six_reglage, argument());
        d(m.givre_metal_reglage, argument());
        break;
      case 4:
        d(m.givre_six_mesure, argument());
        d(m.givre_metal_mesure, argument());
        break;
      case 5: {
        const champ = argument();
        const i = argument();
        d(m.givre_six_case, champ, i);
        d(m.givre_metal_case, champ, i);
        break;
      }
      case 6: {
        const a = argument();
        const e = [50000, 20000, a][tirer(3)];
        u(m.givre_metal_demarrer, e, 128);
        break;
      }
      case 7: {
        const modele = [0, 1, 2, 8, 4294967295][tirer(5)];
        u(m.givre_demarrer, modele, argument());
        break;
      }
      case 8:
        u(m.givre_temps);
        u(m.givre_duree);
        u(m.givre_sites);
        u(m.givre_rayon);
        break;
      case 9: {
        d(m.givre_compacite);
        const x = argument();
        const y = argument();
        u(m.givre_pixel, x, y);
        u(m.givre_largeur);
        u(m.givre_empreinte_mot, tirer(10));
        break;
      }
      case 10: {
        const a = argument();
        const cote = [2, 64, a][tirer(3)];
        u(m.givre_nette_preparer, cote, 1);
        u(m.givre_mesurer);
        d(m.givre_dimension);
        break;
      }
      default:
        if (tirer(3) === 0) {
          u(m.givre_neige_demarrer, 0, 400000, 1300000, 3000, 70000);
        }
        u(m.givre_neige_masses_preparer);
        u(m.givre_neige_masse, argument());
        u(m.givre_neige_mesure, argument());
        break;
    }
  }
  const hache = createHash("sha256").update(rendus.join(",")).digest("hex");
  process.stdout.write(`appels=${appels}\nexceptions=${exceptions}\nhache=${hache}\n`);
}

principal().catch((erreur) => {
  process.stderr.write(`six-absurde.mjs : ${erreur.message}\n`);
  process.exit(1);
});
