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
