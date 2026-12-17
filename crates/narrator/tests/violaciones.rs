//! Cien escenas sin violaciones de medida (DoD de F3).
//!
//! Cien narraciones seguidas en una misma sesión (el buffer y las aperturas
//! acumulan): ninguna puede incumplir los límites duros del §5.8 y los
//! Anexos C y H — beats por banda, 180–320 palabras, frases de 6 a 22
//! palabras, cero meta, a lo sumo una pregunta, aperturas sin repetir en 12
//! turnos, trigramas reciclados por debajo del 4 %, a lo sumo dos diálogos
//! seguidos y entorno cada cuatro beats.

mod comun;

use narrator::antirep;
use narrator::banks;
use narrator::escena::beats_por_banda;
use narrator::medidor;
use narrator::narrar;

use comun::{entrada, obra, tirada, BANDAS};

#[test]
fn cien_escenas_sin_violaciones() {
    let mut run = obra();
    let mut aperturas: Vec<String> = Vec::new();

    for i in 0..100u64 {
        let banda = BANDAS[(i % 5) as usize];
        run.turn = i;
        let n = narrar(&mut run, &entrada(i), tirada(banda, i));
        let esperados = beats_por_banda(banda);

        // Anexo C: beats por banda.
        assert_eq!(
            n.beats.len(),
            esperados,
            "escena {i} ({banda}): {} beats, esperados {esperados}",
            n.beats.len()
        );

        // §5.8: 180–320 palabras.
        assert!(
            (180..=320).contains(&n.medida.palabras),
            "escena {i}: {} palabras",
            n.medida.palabras
        );

        // §5.8: frases de 6 a 22 palabras.
        for frase in medidor::frases(&n.texto) {
            let n_palabras = banks::palabras(frase);
            assert!(
                (6..=22).contains(&n_palabras),
                "escena {i}: frase de {n_palabras} palabras: {frase}"
            );
        }

        // §5.8: cero meta y a lo sumo una pregunta.
        assert!(!antirep::tiene_meta(&n.texto), "escena {i}: meta");
        assert!(n.medida.preguntas <= 1, "escena {i}: preguntas");

        // Anexo H: aperturas sin repetir en 12 turnos.
        assert!(
            !antirep::apertura_repetida(&n.texto, &aperturas),
            "escena {i}: apertura repetida"
        );
        aperturas.push(antirep::firma_apertura(&n.texto));

        // Anexo H: trigramas reciclados por debajo del 4 % (el buffer lo
        // lleva la propia obra: el motor es el único dueño del estado).
        // La escena actual ya está registrada en el log: se mide contra lo
        // anterior, que es contra lo que compuso el narrador.
        let mut previas: Vec<&str> = run
            .log
            .iter()
            .filter(|e| e.kind == "narracion")
            .map(|e| e.text.as_str())
            .collect();
        previas.pop();
        let historial = previas.join(" ");
        let buffer = antirep::buffer_sesion(&historial);
        let reciclado = antirep::reciclado(&n.texto, &buffer);
        assert!(
            reciclado <= antirep::TECHO_TRIGRAMAS,
            "escena {i}: {} % de trigramas reciclados",
            reciclado * 100.0
        );

        // Anexo C: a lo sumo dos diálogos seguidos.
        let mut seguidos = 0usize;
        for beat in &n.beats {
            if beat.dialogo() {
                seguidos += 1;
                assert!(seguidos <= 2, "escena {i}: tres diálogos seguidos");
            } else {
                seguidos = 0;
            }
        }

        // Anexo C: entorno cada cuatro beats.
        if n.beats.len() >= 4 {
            for w in 0..(n.beats.len() - 3) {
                assert!(
                    n.beats[w..w + 4].iter().any(|b| b.entorno()),
                    "escena {i}: cuatro beats sin entorno (desde {w})"
                );
            }
        }

        // Anexo G: una sola recomposición como mucho.
        assert!(n.recomposiciones <= 1, "escena {i}: recomposiciones");
    }
}
