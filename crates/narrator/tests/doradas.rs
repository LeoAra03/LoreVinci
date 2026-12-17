//! Sesenta escenas doradas (12 por banda) con hash congelado (§13).
//!
//! La tabla `doradas.txt` congela el hash FNV-1a de cada escena. Si falta
//! una entrada, el test falla imprimiendo la línea completa de lo que hay
//! que congelar (`DORADAS-POR-CONGELAR ...`), para actualizar la tabla de
//! un solo golpe. Igual si el narrador cambia de salida: el hash nuevo se
//! congela tras revisar la diferencia.

mod comun;

use narrator::narrar;
use lv_engine::game::turn::TurnInput;

use comun::{entrada, hash_texto, obra, tirada, BANDAS};

const TABLA: &str = include_str!("doradas.txt");

fn escena(banda: &str, variante: u64) -> String {
    let mut run = obra();
    run.turn = variante;
    let input: TurnInput = entrada(variante);
    let roll = tirada(banda, variante);
    let n = narrar(&mut run, &input, roll);
    assert_eq!(
        n.beats.len(),
        narrator::escena::beats_por_banda(roll.band.label()),
        "beats de {banda} variante {variante}"
    );
    n.textos().join("\n\n")
}

#[test]
fn sesenta_escenas_doradas() {
    let esperado: Vec<(String, String)> = TABLA
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut partes = l.split_whitespace();
            Some((partes.next()?.to_string(), partes.next()?.to_string()))
        })
        .collect();

    let mut pendientes: Vec<String> = Vec::new();
    for banda in BANDAS {
        for variante in 0..12u64 {
            let id = format!("{banda}-{variante}");
            let h = format!("{:016x}", hash_texto(&escena(banda, variante)));
            match esperado.iter().find(|(i, _)| *i == id) {
                Some((_, e)) if *e == h => {}
                _ => pendientes.push(format!("{id} {h}")),
            }
        }
    }
    assert!(
        pendientes.is_empty(),
        "DORADAS-POR-CONGELAR {}",
        pendientes.join(" | ")
    );
}
