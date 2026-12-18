use crate::kalkulation::angebotsvergleich;
use crate::kalkulation::angebotsvergleich::Angebot;
use crate::kalkulation::lagerkennzahlen;
use crate::kalkulation::verkaufskalkulation;
use std::{collections::HashMap, io, io::Write};

// Enters REPL loop and handles commands
pub fn start_repl() {
    println!("Welcome to the Rust CLI Calculation Helper!");
    let mut input = String::new();
    let command_map = get_commands();
    loop {
        print!("Command > ");
        match io::stdout().flush() {
            Ok(_) => (),
            Err(e) => {
                println!("{e}");
            }
        };
        input.clear();
        match io::stdin().read_line(&mut input) {
            Ok(_) => (),
            Err(e) => {
                println!("{e}");
            }
        };
        let clean_input = clean_up_input(&input);
        let cmd = match command_map.get(&clean_input) {
            Some(c) => c,
            None => {
                println!("Unknown command type 'help' for a list of available commands");
                continue;
            }
        };
        match cmd.command {
            Command::Exit => {
                println!("Closing CLI Tool!");
                println!("Goodbye!");
                break;
            }
            Command::Help => call_help(),
            Command::Umschlagshäufigkeit => {
                let umsatz = get_value("Umsatz");
                let durchschnittlicher_lagerbestand = get_value("Durchschnittlicher Lagerbestand");
                let res =
                    lagerkennzahlen::umschlagshäufigkeit(umsatz, durchschnittlicher_lagerbestand);
                println!("\nDas Ergebnis ist: {res}\n");
                continue;
            }
            Command::AvarageStorage => {
                let bestände: Vec<f64> = get_bestände();
                let res = lagerkennzahlen::durchschnittlicher_lagerbestand(bestände);
                println!("\nDas Ergebnis ist: {res}\n");
                continue;
            }
            Command::AvarageStoreTime => {
                let umschlagshäufigkeit = get_value("Umschlagshäufigkeit");
                let res = lagerkennzahlen::durchschnittliche_lagerdauer(umschlagshäufigkeit);
                println!("\nDas Ergebnis ist: {res}\n");
                continue;
            }
            Command::BruttoVerkaufsPreis => {
                let listenpreis = get_value("Listenpreis");
                let rabatt = get_value("Rabatt in %");
                let skonto = get_value("Skonto in %");
                let bezugskosten = get_value("Bezugskosten");
                let handlungskosten = get_value("Handlunskosten in %");
                let gewinn = get_value("Gewinn in %");
                let umsatzsteuer = get_value("Umsatzsteuer in %");
                verkaufskalkulation::vollständigekalkulation(
                    listenpreis,
                    rabatt,
                    skonto,
                    bezugskosten,
                    handlungskosten,
                    gewinn,
                    umsatzsteuer,
                );
                continue;
            }
            Command::LagerZinsSatz => {
                let jahreszinssatz = get_value("Jahreszinssatz in %");
                let durchschnittliche_lagerdauer = get_value("Durchschnittliche Lagerdauer");
                lagerkennzahlen::lagerzinssatz(jahreszinssatz, durchschnittliche_lagerdauer);
                continue;
            }
            Command::LagerZins => {
                let lagerzinssatz = get_value("Lagerzinssatz");
                let durchschnittlicher_lagerbestand = get_value("Durchschnittlicher Lagerbestand");
                lagerkennzahlen::lagerzins(lagerzinssatz, durchschnittlicher_lagerbestand);
                continue;
            }
            Command::VerküztesVerfahren => {
                let kalkulationszuschlag = get_value("Kalkulationszuschlag in %");
                let bezugspreis = get_value("Bezugspreis");
                verkaufskalkulation::vereinfacht(kalkulationszuschlag, bezugspreis);
                continue;
            }
            Command::KalkulationsFaktor => {
                let bezugspreis = get_value("Bezugspreis");
                let bruttoverkaufspreis = get_value("Bruttoverkaufspreis");
                verkaufskalkulation::kalkulationsfaktor(bezugspreis, bruttoverkaufspreis);
                continue;
            }
            Command::DurchschnittlicherLagerbestandInEuro => {
                let bestände: Vec<f64> = get_bestände();
                let bezugspreis = get_value("Bezugspreis in €");
                lagerkennzahlen::durchschnittlicher_lagerbestand_in_euro(bestände, bezugspreis);
            }
            Command::KalkulationsZuschlag => {
                let bezugspreis = get_value("Bezugspreis");
                let bruttoverkaufspreis = get_value("Bruttoverkaufspreis");
                verkaufskalkulation::kalkulationszuschlag(bezugspreis, bruttoverkaufspreis);
            }
            Command::RückwärtsKalklation => {
                let bruttoverkaufspreis = get_value("Bruttoverkaufspreis");
                let umsatzsteuer = get_value("Umsatzsteuer in %");
                let gewinnzuschlag = get_value("Gewinn in %");
                let handlungskosten = get_value("Handlungskosten in %");
                let bezugskosten = get_value("Bezugskosten in €");
                let skonto = get_value("Skonto in %");
                let rabatt = get_value("Rabatt in %");
                verkaufskalkulation::rückwärtskalkulation(
                    bruttoverkaufspreis,
                    umsatzsteuer,
                    gewinnzuschlag,
                    handlungskosten,
                    bezugskosten,
                    skonto,
                    rabatt,
                );
            }
            Command::AngebotsVergleich => {
                let number = get_value("Anzahl der Angebote");
                let angebote = get_angebote(number as i32);
                angebotsvergleich::angebotsvergleich(angebote);
            }
            Command::KundenRabatt => {
                let listenpreis = get_value("Listenpreis");
                let rabatt = get_value("Rabatt in %");
                let skonto = get_value("Skonto in %");
                let bezugskosten = get_value("Bezugskosten");
                let handlungskosten = get_value("Handlungskosten in %");
                let gewinnzuschlag = get_value("Gewinnzuschlag in %");
                let kundenskonto = get_value("Kundenskonto in %");
                let kundenrabatt = get_value("Kundenrabatt in %");
                let umsatzsteuer = get_value("Umsatzsteuer in %");
                let einstandspreis =
                    verkaufskalkulation::einstandspreis(listenpreis, rabatt, skonto, bezugskosten);
                verkaufskalkulation::bruttoverkaufspreis_rabatt_skonto(
                    einstandspreis,
                    handlungskosten,
                    gewinnzuschlag,
                    kundenskonto,
                    kundenrabatt,
                    umsatzsteuer,
                );
            }
            Command::QualitativerAngebotsVergelich => {
                let number = get_value("Anzahl Kriterien") as i32;
                let criteria = get_critera(number);
                let number = get_value("Anzahl der Angebote") as i32;
                let werte = get_angebot_criterea(number, &criteria);
                angebotsvergleich::qualitativer_angebotsvergleich(criteria, werte);
            }
        }
    }
}

// Retrieves list of available commands and prints them StdOut
fn call_help() {
    let cmds = get_commands();
    for (_, val) in cmds {
        println!("{}: {}", val.name, val.description);
    }
}

// Converts user input to lowercase and returns the result as a String
pub fn clean_up_input(input: &str) -> String {
    input.to_ascii_lowercase().trim().to_string()
}

enum Command {
    Help,
    Exit,
    Umschlagshäufigkeit,
    AvarageStorage,
    AvarageStoreTime,
    BruttoVerkaufsPreis,
    LagerZinsSatz,
    LagerZins,
    VerküztesVerfahren,
    RückwärtsKalklation,
    KalkulationsFaktor,
    KalkulationsZuschlag,
    DurchschnittlicherLagerbestandInEuro,
    AngebotsVergleich,
    KundenRabatt,
    QualitativerAngebotsVergelich,
}

struct CliCommand {
    name: String,
    description: String,
    command: Command,
}

// Generates HashMap of available commands using the commands name as key
fn get_commands() -> HashMap<String, CliCommand> {
    let mut command_map = HashMap::new();

    command_map.insert(
        String::from("help"),
        CliCommand {
            name: String::from("help"),
            description: String::from("Displays available commands"),
            command: Command::Help,
        },
    );
    command_map.insert(
        String::from("exit"),
        CliCommand {
            name: String::from("exit"),
            description: String::from("Closes CLI Tool"),
            command: Command::Exit,
        },
    );
    command_map.insert(
        String::from("um"),
        CliCommand {
            name: String::from("um"),
            description: String::from("Brechne Umsatzhäufigkeit"),
            command: Command::Umschlagshäufigkeit,
        },
    );
    command_map.insert(
        String::from("dlb"),
        CliCommand {
            name: String::from("dlb"),
            description: String::from("Berechne durchschnittlichen Lagerbestand"),
            command: Command::AvarageStorage,
        },
    );
    command_map.insert(
        String::from("dld"),
        CliCommand {
            name: String::from("dld"),
            description: String::from("Berechne die durchschnittliche Lagerdauer"),
            command: Command::AvarageStoreTime,
        },
    );
    command_map.insert(
        String::from("bvp"),
        CliCommand {
            name: String::from("bvp"),
            description: String::from("Vollständige Bezugskalkulation"),
            command: Command::BruttoVerkaufsPreis,
        },
    );
    command_map.insert(
        String::from("lzs"),
        CliCommand {
            name: String::from("lzs"),
            description: String::from("Lagerzinssatz"),
            command: Command::LagerZinsSatz,
        },
    );
    command_map.insert(
        String::from("lz"),
        CliCommand {
            name: String::from("lz"),
            description: String::from("Lagerzinsen"),
            command: Command::LagerZins,
        },
    );
    command_map.insert(
        String::from("vv"),
        CliCommand {
            name: String::from("vv"),
            description: String::from("Verkürzte Vorwärtskalkulation"),
            command: Command::VerküztesVerfahren,
        },
    );
    command_map.insert(
        String::from("kf"),
        CliCommand {
            name: String::from("kf"),
            description: String::from("Kalkulationsfaktor"),
            command: Command::KalkulationsFaktor,
        },
    );
    command_map.insert(
        String::from("dlbe"),
        CliCommand {
            name: String::from("dlbe"),
            description: String::from("Durchschnittlicher Lagerbestand in €"),
            command: Command::DurchschnittlicherLagerbestandInEuro,
        },
    );
    command_map.insert(
        String::from("kz"),
        CliCommand {
            name: String::from("kz"),
            description: String::from("Kalkulationszuschlag"),
            command: Command::KalkulationsZuschlag,
        },
    );
    command_map.insert(
        String::from("rk"),
        CliCommand {
            name: String::from("rk"),
            description: String::from("Rückwärtskalkulation"),
            command: Command::RückwärtsKalklation,
        },
    );
    command_map.insert(
        String::from("av"),
        CliCommand {
            name: String::from("av"),
            description: String::from("Angebotsvergleich"),
            command: Command::AngebotsVergleich,
        },
    );
    command_map.insert(
        String::from("kr"),
        CliCommand {
            name: String::from("kr"),
            description: String::from("Berechnet BVP mit Kundenskonto und Kundenrabatt"),
            command: Command::KundenRabatt,
        },
    );
    command_map.insert(
        String::from("qav"),
        CliCommand {
            name: String::from("qav"),
            description: String::from("Qualitativer Angebotsvergleich"),
            command: Command::QualitativerAngebotsVergelich,
        },
    );
    command_map
}

fn get_name(parms: &str) -> String {
    let mut input = String::new();
    print!("{parms}: ");
    match io::stdout().flush() {
        Ok(_) => (),
        Err(_) => {
            println!("An error occured while reading user input");
        }
    };
    input.clear();
    match io::stdin().read_line(&mut input) {
        Ok(_) => (),
        Err(_) => {
            println!("An error occured while reading user input");
        }
    };

    input.trim().to_owned()
}

fn get_value(parms: &str) -> f64 {
    let val = get_name(parms);
    val.trim().parse().unwrap_or(0.0)
}

// Gets user input on the number of inputs and reads corresponding number of inputs.
// Parses inputs as f64 and collects them into a Vec<f64>
fn get_bestände() -> Vec<f64> {
    let mut input = String::new();
    let mut bestände: Vec<f64> = Vec::new();
    print!("Gib die Anzahl der Endbestände an: ");
    match io::stdout().flush() {
        Ok(_) => (),
        Err(e) => {
            println!("{e}");
        }
    };
    input.clear();
    match io::stdin().read_line(&mut input) {
        Ok(_) => (),
        Err(e) => {
            println!("{e}");
        }
    };
    let val: u8 = clean_up_input(&input).parse().unwrap_or(1);

    print!("Anfangsbestand: ");
    match io::stdout().flush() {
        Ok(_) => (),
        Err(e) => {
            println!("{e}");
        }
    };
    input.clear();
    match io::stdin().read_line(&mut input) {
        Ok(_) => (),
        Err(e) => {
            println!("{e}");
        }
    }
    let anfangsbestand: f64 = clean_up_input(&input).parse().unwrap_or(0.0);
    bestände.push(anfangsbestand);
    for i in 1..=val {
        print!("{i}. Bestand: ");
        match io::stdout().flush() {
            Ok(_) => (),
            Err(e) => {
                println!("{e}");
            }
        }
        input.clear();
        match io::stdin().read_line(&mut input) {
            Ok(_) => (),
            Err(e) => {
                println!("{e}")
            }
        }
        let bestand: f64 = clean_up_input(&input).parse().unwrap_or(0.0);
        bestände.push(bestand);
    }

    bestände
}

// Gets user input for all entries of of Angebot and returns a new Angebot
fn get_angebot() -> angebotsvergleich::Angebot {
    let menge = get_value("Menge");
    let listenpreis = get_value("Listenpreis");
    let rabatt = get_value("Rabatt");
    let skonto = get_value("Skonto");
    let bezugskosten = get_value("Bezugskosten");
    Angebot::new(menge, listenpreis, rabatt, skonto, bezugskosten)
}

// Gets user input on the number of Angebot and collects the corresponding number of get_angebot in
// a Vec<Angebot
fn get_angebote(number: i32) -> Vec<Angebot> {
    let mut angebote: Vec<Angebot> = Vec::new();
    for i in 0..number {
        println!("Angebot {}:", i + 1);
        let angebot = get_angebot();
        angebote.push(angebot);
        println!();
    }
    angebote
}

fn get_critera(number: i32) -> Vec<angebotsvergleich::Critera> {
    let mut critera_vec: Vec<angebotsvergleich::Critera> = Vec::new();
    for i in 0..number {
        println!("{} Kriterium:", i + 1);
        let name = get_name("Name");
        let weight = get_value("Gewichtung") as i32;
        critera_vec.push(angebotsvergleich::Critera { name, weight });
        println!();
    }
    critera_vec
}

fn get_angebot_criterea(number: i32, criteria: &Vec<angebotsvergleich::Critera>) -> Vec<Vec<i32>> {
    let mut res: Vec<Vec<i32>> = Vec::new();
    for i in 0..number {
        println!("Angebot {}:", i + 1);
        let mut angebot: Vec<i32> = Vec::new();
        for c in criteria {
            let val = get_value(&c.name) as i32;
            angebot.push(val);
        }
        res.push(angebot);
        println!();
    }
    res
}
