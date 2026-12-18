use crate::kalkulation::verkaufskalkulation;

pub struct Angebot {
    pub menge: f64,
    pub listenpreis: f64,
    pub rabatt: f64,
    pub skonto: f64,
    pub bezugskosten: f64,
    einstandspreis: f64,
    stückpreis: f64,
}

impl Angebot {
    pub fn new(m: f64, l: f64, r: f64, s: f64, b: f64) -> Angebot {
        Angebot {
            menge: m,
            listenpreis: l,
            rabatt: r,
            skonto: s,
            bezugskosten: b,
            einstandspreis: 0.0,
            stückpreis: 0.0,
        }
    }
    fn empty() -> Self {
        Angebot {
            menge: 0.0,
            listenpreis: 0.0,
            rabatt: 0.0,
            skonto: 0.0,
            bezugskosten: 0.0,
            einstandspreis: 0.0,
            stückpreis: 0.0,
        }
    }
}

// Takes a Vec<Angebot> and iterates over the entries.
// Calls anbebotskalkulation to complete the Angebot.
// Compares resulting Angebote keeping track of the Angebot with the lowest stückpreis and its index
pub fn angebotsvergleich(angebote: Vec<Angebot>) -> Angebot {
    let offers = angebote.into_iter().enumerate();
    let mut best = Angebot::empty();
    let mut best_index = 0;
    for (index, angebot) in offers {
        println!("Angebot {}", index + 1);
        let current = anbebotskalkulation(angebot);
        if index == 0 {
            best = current;
        } else {
            if best.stückpreis > current.stückpreis {
                best = current;
                best_index = index;
            }
        }
        println!();
    }
    println!("Angebot {} ist das Beste", best_index + 1);
    best
}

// Takes an Angebot as input and runs a complete Bruttoverkaufspreiskalkulation on it filling in the
// missing parts of the Angebot and returning the resulting Angebot
fn anbebotskalkulation(mut angebot: Angebot) -> Angebot {
    println!("Listenpreis: {}", angebot.listenpreis);
    let listenpreis_gesamt = angebot.listenpreis * angebot.menge;
    println!("Listenpreis (Gesamt): {listenpreis_gesamt}");
    let zieleinkaufspreis =
        verkaufskalkulation::zieleinkaufspreis(listenpreis_gesamt, angebot.rabatt);
    let bareinkaufspreis = verkaufskalkulation::bareinkaufspreis(zieleinkaufspreis, angebot.skonto);
    let einstandspreis = bareinkaufspreis + angebot.bezugskosten;
    println!("Einstandspreis: {einstandspreis}");
    angebot.einstandspreis = einstandspreis;
    angebot.stückpreis = ((einstandspreis / angebot.menge) * 100.0).round() / 100.0;
    println!("Stückpreis: {}", angebot.stückpreis);
    angebot
}

pub struct Critera {
    pub name: String,
    pub weight: i32,
}

fn qualitative_angebots_kalkulation(critera: &[Critera], values: Vec<i32>) -> i32 {
    critera
        .iter()
        .zip(values.iter())
        .map(|(cr, val)| {
            let res = cr.weight * val;
            println!("{}: {res} Punkte", cr.name);
            res
        })
        .sum()
}

pub fn qualitativer_angebotsvergleich(critera: Vec<Critera>, values: Vec<Vec<i32>>) -> i32 {
    let values_con_index = values.into_iter().enumerate();
    let mut best_val = 0;
    let mut best_index = 0;
    for (index, value) in values_con_index {
        println!("{}. Angebot", index + 1);
        let val = qualitative_angebots_kalkulation(&critera, value);
        if val > best_val {
            best_val = val;
            best_index = index;
        }
        println!("Summe: {val} Punkte");
        println!();
    }
    println!(
        "Das {}. Angebot ist das Beste, mit einer Wertung von {best_val} Punkten",
        best_index + 1
    );
    best_val
}
