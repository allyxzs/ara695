//! Gráfico determinístico: adesão da demo por tipo de lembrete.

use crate::nucleo::{adesao_por_tipo, dados_demo, percentual};

pub fn grafico_svg() -> String {
    let (lembretes, registros) = dados_demo();
    let adesao = adesao_por_tipo(&lembretes, &registros);
    let cores = [("remedio", "#c94f6d"), ("agua", "#2e7fb8"), ("movimento", "#3e9c5f")];
    let rotulos = [("remedio", "Remédio"), ("agua", "Água"), ("movimento", "Movimento")];
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"320\" viewBox=\"0 0 640 320\">\n\
         <rect width=\"640\" height=\"320\" fill=\"#eef4f2\"/>\n\
         <text x=\"32\" y=\"44\" font-family=\"Verdana,sans-serif\" font-size=\"23\" fill=\"#23403a\">ARA 695 · adesão registrada (demo)</text>\n",
    );
    for (i, (tipo, rotulo)) in rotulos.iter().enumerate() {
        let (feitos, total) = adesao.get(*tipo).copied().unwrap_or((0, 0));
        let pct = percentual(feitos, total);
        let y = 84 + i * 62;
        let largura = 380 * pct as usize / 100;
        s.push_str(&format!(
            "<text x=\"32\" y=\"{}\" font-family=\"Verdana,sans-serif\" font-size=\"16\" fill=\"#23403a\">{rotulo}</text>\n\
             <rect x=\"170\" y=\"{y}\" width=\"380\" height=\"28\" rx=\"14\" fill=\"#d8e4e0\"/>\n\
             <rect x=\"170\" y=\"{y}\" width=\"{largura}\" height=\"28\" rx=\"14\" fill=\"{}\"/>\n\
             <text x=\"562\" y=\"{}\" font-family=\"Verdana,sans-serif\" font-size=\"16\" fill=\"#23403a\">{pct}% ({feitos}/{total})</text>\n",
            y + 20,
            cores[i].1,
            y + 20
        ));
    }
    s.push_str(
        "<text x=\"32\" y=\"300\" font-family=\"Verdana,sans-serif\" font-size=\"13\" fill=\"#5b7a72\">referência fixa: 2026-12-15 · não substitui profissional de saúde</text>\n</svg>\n",
    );
    s
}
