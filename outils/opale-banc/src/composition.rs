//! Les scènes au hasard d'`opale-essai` — celles qui jugent la carte
//! logicielle — composées par la carte de la machine et relues : après
//! chaque pas, l'écran relu est comparé à la composition de référence.

use crate::venus::Session;
use crate::vtest::Result;
use opale_vulkan::CarteVulkan;

/// Pas par scène : comme pour la carte logicielle.
pub const STEPS: u32 = 60;
/// Tampon de transfert de la carte (téléversements et relecture).
const STAGING: usize = 128 * 1024;
/// Budget de mémoire de carte de chaque scène.
const BUDGET: u64 = 64 << 20;

/// Ce que la campagne a donné.
#[derive(Debug, Default)]
pub struct Total {
    /// Scènes jouées.
    pub scenes: u64,
    /// Pas joués, et pas sans rien à rendre.
    pub steps: u64,
    /// Pas sans rien à rendre.
    pub idle: u64,
    /// Pixels comparés.
    pub compared: u64,
    /// Plus grand écart d'un canal à la référence.
    pub worst: u32,
    /// Flous joués par la carte, et pixels floutés.
    pub blurs: u64,
    /// Tirages d'ombre joués.
    pub shadows: u64,
    /// Pixels floutés.
    pub blurred: u64,
    /// Tirages translucides joués.
    pub translucent: u64,
    /// Nom de la carte.
    pub carte: String,
    /// Carte matérielle.
    pub hardware: bool,
}

/// Joue les `scenes` premières scènes, avec cette tolérance par canal.
pub fn run(session: &mut Session, scenes: u64, tolerance: u32) -> Result<Total> {
    let mut total = Total::default();
    for rank in 0..scenes {
        let (bilan, carte) = opale_essai::play(
            opale_essai::seed(rank),
            STEPS,
            tolerance,
            |w, h| {
                CarteVulkan::new(&mut *session, w, h, STAGING, BUDGET)
                    .map_err(|e| format!("ouverture de la carte : {e:?}"))
            },
            |carte| carte.pixels().map_err(|e| format!("relecture : {e:?}")),
        )
        .map_err(|e| format!("scène {rank} : {e}"))?;
        total.scenes += 1;
        total.steps += u64::from(bilan.steps);
        total.idle += u64::from(bilan.idle);
        total.compared += bilan.full;
        total.worst = total.worst.max(bilan.worst);
        total.blurs += bilan.blurs;
        total.shadows += bilan.shadows;
        total.blurred += bilan.blurred;
        total.translucent += bilan.translucent;
        total.carte = carte.name().to_owned();
        total.hardware = carte.hardware();
        carte
            .close()
            .map_err(|e| format!("scène {rank} : fermeture de la carte : {e:?}"))?;
    }
    Ok(total)
}
