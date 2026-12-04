use crate::kalkulation::verkaufskalkulation;

pub struct Angebot {
    listenpreis: f64,
    rabatt: f64,
    skonto: f64,
    bezugskosten: f64,
}

pub struct Kalkulation {
    listenpreis: f64,
    zieleinkaufspreis: f64,
    bareinkaufspreis: f64,
    bezugspreis: f64,
}

pub fn quantitativer_angebotsvergleich(angebot_1: Angebot, angebot_2: Angebot) -> Angebot {}

fn angebots_kalkulation(angebot: Angebot) -> Kalkulaiton {}
