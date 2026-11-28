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
}

pub fn angebotsvergleich(a: Angebot, b: Angebot) -> Angebot {
    println!("Angebot A:");
    let a = anbebotskalkulation(a);
    println!();
    println!("Angebot B:");
    let b = anbebotskalkulation(b);
    println!();
    if a.einstandspreis < b.einstandspreis {
        println!("Angebot A ist besser!");
        println!();
        a
    } else {
        println!("Angebot B ist besser!");
        println!();
        b
    }
}

fn anbebotskalkulation(mut angebot: Angebot) -> Angebot {
    println!("Listenpreis: {}", angebot.listenpreis);
    let zieleinkaufspreis =
        verkaufskalkulation::zieleinkaufspreis(angebot.listenpreis * angebot.menge, angebot.rabatt);
    let bareinkaufspreis = verkaufskalkulation::bareinkaufspreis(zieleinkaufspreis, angebot.skonto);
    let einstandspreis = bareinkaufspreis + angebot.bezugskosten;
    println!("Zieleinkaufspreis: {zieleinkaufspreis}");
    println!("Bareinkaufspreis: {bareinkaufspreis}");
    println!("Einstandspreis: {einstandspreis}");
    angebot.einstandspreis = einstandspreis;
    angebot.stückpreis = ((einstandspreis / angebot.menge) * 100.0).round() / 100.0;
    println!("Stückpreis: {}", angebot.stückpreis);
    angebot
}
