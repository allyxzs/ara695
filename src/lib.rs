//! ARA 695 · Automações de Saúde — lembretes locais de remédio, água e
//! movimento. Não prescreve, não diagnostica e não substitui profissional
//! de saúde: só lembra do que você mesmo configurou.

pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

pub const PORTA: u16 = 6950;
pub const AVISO: &str = "Aviso: este agente apenas lembra horários que você configurou. \
Ele não prescreve, não diagnostica e não substitui orientação de profissional de saúde.";
