use crate::kalkulation::beschaffung;

pub fn zieleinkaufspreis(listenpreis: f64, rabatt: f64) -> f64 {
    if rabatt <= 0.0 {
        println!("Zieleinkaufspreis: {listenpreis}");
        listenpreis
    } else {
        let (res, reduzierung) = beschaffung::preis_reduzierung(listenpreis, rabatt);
        println!("Rabatt in €: {reduzierung}");
        println!("Zieleinkaufspreis: {res}");
        res
    }
}

pub fn bareinkaufspreis(zieleinkaufspreis: f64, skonto: f64) -> f64 {
    if skonto <= 0.0 {
        println!("Barkeinkaufspreis: {zieleinkaufspreis}");
        zieleinkaufspreis
    } else {
        let (result, val) = beschaffung::preis_reduzierung(zieleinkaufspreis, skonto);
        println!("Skonto in €: {val}");
        println!("Barkeinkaufspreis: {result}");
        result
    }
}

fn beschaffungspreis(bareinkaufspreis: f64, bezugskosten: f64) -> f64 {
    println!("Bezugskosten: {bezugskosten}");
    println!(
        "Bezugspreis: {}",
        beschaffung::bezugspreis(bareinkaufspreis, bezugskosten)
    );
    bareinkaufspreis + bezugskosten
}

pub fn einstandspreis(listenpreis: f64, rabatt: f64, skonto: f64, bezugskosten: f64) -> f64 {
    println!();
    println!("Listenpreis: {listenpreis}");
    let zieleinkaufspreis = zieleinkaufspreis(listenpreis, rabatt);
    let bareinkaufspreis = bareinkaufspreis(zieleinkaufspreis, skonto);
    let einstandspreis = beschaffungspreis(bareinkaufspreis, bezugskosten);
    einstandspreis
}

pub fn selbstokstenpreis(beschaffungspreis: f64, handlungskosten: f64) -> f64 {
    if handlungskosten == 0.0 {
        println!("Selbstkostenpreis: {beschaffungspreis}");
        beschaffungspreis
    } else {
        let handlungskosten_decimal = handlungskosten / 100.0;
        let handlungskosten_euro =
            ((beschaffungspreis * handlungskosten_decimal) * 100.0).round() / 100.0;
        println!("Handlungskoten in €: {handlungskosten_euro}");
        let output = beschaffungspreis + handlungskosten_euro;
        let res = (output * 100.0).round() / 100.0;
        println!("Selbstkostenpreis: {res}");
        res
    }
}

pub fn nettoverkaufspreis(selbstkotenpreis: f64, gewinnzuschlag: f64) -> f64 {
    if gewinnzuschlag == 0.0 {
        println!("Nettoverkaufspreis: {selbstkotenpreis}");
        selbstkotenpreis
    } else {
        let gewin_euro = ((selbstkotenpreis * (gewinnzuschlag / 100.0)) * 100.0).round() / 100.0;
        println!("Gewinn in €: {gewin_euro}");
        let output = selbstkotenpreis + gewin_euro;
        let res = (output * 100.0).round() / 100.0;
        println!("Nettoverkaufspreis: {res}");
        res
    }
}

pub fn barverkaufspreis(selbstkotenpreis: f64, gewinnzuschlag: f64) -> f64 {
    if gewinnzuschlag == 0.0 {
        println!("Barverkaufspreis: {selbstkotenpreis}");
        selbstkotenpreis
    } else {
        let gewin_euro = ((selbstkotenpreis * (gewinnzuschlag / 100.0)) * 100.0).round() / 100.0;
        println!("Gewinn in €: {gewin_euro}");
        let output = selbstkotenpreis + gewin_euro;
        let res = (output * 100.0).round() / 100.0;
        println!("Barverkaufspreis: {res}");
        res
    }
}

pub fn bruttoverkaufspreis(nettoverkaufspreis: f64, umsatzsteuer: f64) -> f64 {
    if umsatzsteuer == 0.0 {
        println!("Bruttoverkaufspreis: {nettoverkaufspreis}");
        nettoverkaufspreis
    } else {
        let steuer_euro = ((nettoverkaufspreis * (umsatzsteuer / 100.0)) * 100.0).round() / 100.0;
        println!("Umsatzsteuer in €: {steuer_euro}");
        let ouptut = nettoverkaufspreis + steuer_euro;
        let res = (ouptut * 100.0).round() / 100.0;
        println!("Bruttoverkaufspreis: {res}");
        res
    }
}

pub fn vollständigekalkulation(
    listenpreis: f64,
    rabatt: f64,
    skonto: f64,
    bezugskosten: f64,
    handlungskosten: f64,
    gewinnzuschlag: f64,
    umsatzsteuer: f64,
) {
    println!();
    let zieleinkaufspreis = zieleinkaufspreis(listenpreis, rabatt);
    let bareinkaufspreis = bareinkaufspreis(zieleinkaufspreis, skonto);
    let bezugspreis = beschaffungspreis(bareinkaufspreis, bezugskosten);
    let selbstkostenpreis = selbstokstenpreis(bezugspreis, handlungskosten);
    let nettopreis = nettoverkaufspreis(selbstkostenpreis, gewinnzuschlag);
    let bruttopreis = bruttoverkaufspreis(nettopreis, umsatzsteuer);

    println!("\nDas Ergebnis ist: {bruttopreis}€\n");
}

pub fn bruttoverkaufspreis_rabatt_skonto(
    einstandspreis: f64,
    handlungskosten: f64,
    gewinnzuschlag: f64,
    kundenskonto: f64,
    kundenrabatt: f64,
    umsatzsteuer: f64,
) {
    let selbstkostenpreis = selbstokstenpreis(einstandspreis, handlungskosten);
    let barverkaufspreis = barverkaufspreis(selbstkostenpreis, gewinnzuschlag);
    let (preis, nachlass) = preisaufschalg(barverkaufspreis, kundenskonto);
    println!("Kundenskonto: {nachlass}");
    println!("Zielverkaufspreis: {preis}");
    let (netto, rabatt_k) = preisaufschalg(preis, kundenrabatt);
    println!("Kundenrabatt: {rabatt_k}");
    println!("Nettoverkaufspreis: {netto}");
    let brutto = bruttoverkaufspreis(netto, umsatzsteuer);

    println!();
    println!("Das Ergebnis ist: {brutto}");
}

pub fn vereinfacht(kalkulationszuschlag: f64, bezugspreis: f64) -> f64 {
    let kalkulationsfaktor = 1.0 + ((kalkulationszuschlag * 100.0).round() / 10000.0);
    let res = (bezugspreis * kalkulationsfaktor * 100.0).round() / 100.0;
    println!("Bruttoverkaufspreis: {res}");
    res
}

pub fn kalkulationsfaktor(bezugspreis: f64, bruttoverkaufspreis: f64) -> f64 {
    let kf = ((bruttoverkaufspreis / bezugspreis) * 100.0).round() / 100.0;
    println!("Kalkulationsfaktor: {kf}");
    kf
}

pub fn kalkulationszuschlag(bezugspreis: f64, bruttoverkaufspreis: f64) -> f64 {
    let zuschlag: f64 = ((bruttoverkaufspreis - bezugspreis) / bezugspreis) * 100.0;
    let res: f64 = (zuschlag * 100.0).round() / 100.0;
    println!("kalkulationszuschlag: {res}");
    res
}

pub fn rückwärtskalkulation(
    bruttoverkaufspreis: f64,
    umsatzsteuer: f64,
    gewinnzuschlag: f64,
    handlungskosten: f64,
    bezugskosten: f64,
    skonto: f64,
    rabatt: f64,
) -> f64 {
    println!();
    println!("Bruttoverkaufspreis: {bruttoverkaufspreis}");
    let umsatzsteuer_in_euro =
        ((bruttoverkaufspreis / (100.0 + umsatzsteuer) * umsatzsteuer) * 100.0).round() / 100.0;
    println!("Umsatzsteuer in €: {umsatzsteuer_in_euro}");
    let netto = ((bruttoverkaufspreis - umsatzsteuer_in_euro) * 100.0).round() / 100.0;
    println!("Nettoverkaufspreis: {netto}");
    let gewinn_in_euro =
        ((netto / (100.0 + gewinnzuschlag) * gewinnzuschlag) * 100.0).round() / 100.0;
    println!("Gewinn in €: {gewinn_in_euro}");
    let selbstkosten = ((netto - gewinn_in_euro) * 100.0).round() / 100.0;
    println!("Selbstkostenpreis: {selbstkosten}");
    let handlungskosten_in_euro =
        ((selbstkosten / (100.0 + handlungskosten) * handlungskosten) * 100.0).round() / 100.0;
    println!("Handlungskosten in €: {handlungskosten_in_euro}");
    let bezugspreis = ((selbstkosten - handlungskosten_in_euro) * 100.0).round() / 100.0;
    println!("Bezugspreis: {bezugspreis}");
    println!("Bezugskosten in €: {bezugskosten}");
    let zieleinkaufspreis = ((bezugspreis - bezugskosten) * 100.0).round() / 100.0;
    println!("Zieleinkaufspreis: {zieleinkaufspreis}");
    let skonto_in_euro = ((zieleinkaufspreis / (100.0 - skonto) * skonto) * 100.0).round() / 100.0;
    println!("Skonto in €: {skonto_in_euro}");
    let bareinkaufspreis = ((zieleinkaufspreis + skonto_in_euro) * 100.0).round() / 100.0;
    println!("Barkeinkaufspreis: {bareinkaufspreis}");
    let rabatt_in_euro = ((bareinkaufspreis / (100.0 - rabatt) * rabatt) * 100.0).round() / 100.0;
    println!("Rabatt in €: {rabatt_in_euro}");
    let listenpreis = ((bareinkaufspreis + rabatt_in_euro) * 100.0).round() / 100.0;
    println!("Listenpreis: {listenpreis}");
    listenpreis
}

fn preisaufschalg(preis: f64, rabatt: f64) -> (f64, f64) {
    let aufschalg = ((preis / (100.0 - rabatt) * rabatt) * 100.0).round() / 100.0;
    let neuer_preis = ((preis + aufschalg) * 100.0).round() / 100.0;
    (neuer_preis, aufschalg)
}
