//! Página do ARA 695: piluleiro semanal de plástico, compartimentos
//! coloridos por dia. Sem CDN, tudo embutido.

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 695 · Automações de Saúde</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Verdana,Geneva,sans-serif;
background:#dcebe6;color:#23403a}
main{max-width:1080px;margin:0 auto;padding:28px 18px 44px}
h1{margin:0;font-size:29px}.sub{color:#4c6f66;margin:8px 0 20px}
.piluleiro{display:grid;grid-template-columns:repeat(7,1fr);gap:10px;
background:linear-gradient(#f4f8f7,#cfdfda);border-radius:22px;padding:18px;
box-shadow:0 16px 30px rgba(35,64,58,.25),inset 0 2px 0 #fff}
@media(max-width:820px){.piluleiro{grid-template-columns:repeat(2,1fr)}}
.compartimento{border-radius:14px;padding:10px 8px 14px;min-height:190px;cursor:pointer;
box-shadow:inset 0 -8px 14px rgba(0,0,0,.18),inset 0 3px 5px rgba(255,255,255,.7);
border:2px solid rgba(255,255,255,.65);text-align:center;transition:transform .15s}
.compartimento:hover{transform:translateY(-3px)}
.compartimento.hoje{outline:4px solid #23403a}
.compartimento h2{margin:2px 0 10px;font-size:17px;letter-spacing:1px;color:#17302a}
.pilula{display:inline-block;width:34px;height:16px;border-radius:9px;margin:3px;
background:linear-gradient(90deg,#fff 50%,#e8e8e8 50%);box-shadow:0 2px 3px rgba(0,0,0,.3);
vertical-align:middle}
.pilula.rosa{background:linear-gradient(90deg,#f6c3d0 50%,#c94f6d 50%)}
.pilula.azul{background:linear-gradient(90deg,#bcdcf2 50%,#2e7fb8 50%)}
.pilula.verde{background:linear-gradient(90deg,#bfe6cd 50%,#3e9c5f 50%)}
.copo{font-size:22px}.qtd{font-size:12px;color:#17302a;opacity:.75}
.painel{background:#fff;border-radius:16px;padding:20px 22px;margin-top:22px;
box-shadow:0 8px 18px rgba(35,64,58,.16)}
.painel h2{margin-top:0}
.item{display:flex;gap:12px;align-items:center;padding:10px 6px;border-bottom:1px solid #e3eeea}
.item .hora{font-weight:bold;min-width:56px}
.item button{margin-left:auto;font-family:inherit;cursor:pointer;border-radius:999px;
border:2px solid #3e9c5f;background:#eef8f1;color:#256b3f;padding:6px 14px;font-weight:bold}
.item.feito{opacity:.55}.item.feito .nome{text-decoration:line-through}
.aviso{background:#fff7e0;border:2px solid #d9a62b;border-radius:12px;padding:14px 18px;
margin-top:22px;font-size:15px}
.barra{height:18px;background:#d8e4e0;border-radius:9px;overflow:hidden;margin:4px 0 12px}
.barra i{display:block;height:100%}
</style></head><body><main>
<h1>💊 ARA 695 · Automações de Saúde</h1>
<p class="sub">Lembretes de remédio, água e movimento no seu ritmo — clique num
compartimento do piluleiro para ver o dia e marcar o que já fez.</p>
<section class="piluleiro" id="piluleiro"></section>
<section class="painel"><h2 id="titulo-dia">Hoje</h2><div id="agenda">Carregando…</div>
<h2 style="margin-top:24px">Adesão registrada</h2><div id="adesao"></div></section>
<p class="aviso">⚠️ <b>Aviso importante:</b> este agente apenas lembra horários que
<b>você</b> configurou. Ele <b>não prescreve, não diagnostica e não substitui</b>
orientação de profissional de saúde. Em dúvida sobre remédios ou sintomas, procure
seu médico ou farmacêutico.</p>
<p class="sub">100% local em 127.0.0.1:6950 · sem rede externa · seus registros ficam na sua máquina</p>
</main>
<script>
const DIAS=['SEG','TER','QUA','QUI','SEX','SÁB','DOM'];
const CORES=['#f2b8c6','#f6d3a7','#f9ec9e','#bfe6cd','#a8d8ea','#c3b8ea','#f2b8d8'];
const piluleiro=document.getElementById('piluleiro');
DIAS.forEach((d,i)=>{
 const c=document.createElement('div');c.className='compartimento'+(i===1?' hoje':'');
 c.style.background=CORES[i];
 c.innerHTML='<h2>'+d+'</h2>'+'<span class="pilula rosa"></span>'.repeat(2)+
  '<span class="pilula azul"></span><span class="pilula verde"></span>'+
  '<div class="qtd">'+(i===1?'hoje · toque para ver':'toque para ver')+'</div>';
 c.onclick=()=>{document.querySelectorAll('.compartimento').forEach(x=>x.classList.remove('hoje'));
  c.classList.add('hoje');
  document.getElementById('titulo-dia').textContent=
   i===1?'Hoje (terça, 2026-12-15)':'Compartimento de '+d+' — agenda de exemplo abaixo';};
 piluleiro.appendChild(c);});
const ICONE={remedio:'💊',agua:'💧',movimento:'🚶'};
const COR={remedio:'#c94f6d',agua:'#2e7fb8',movimento:'#3e9c5f'};
fetch('/api/demo').then(r=>r.json()).then(d=>{
 const ag=document.getElementById('agenda');ag.innerHTML='';
 d.agenda.forEach(item=>{
  const el=document.createElement('div');el.className='item'+(item.feito?' feito':'');
  el.innerHTML='<span class="hora"></span><span></span><span class="nome"></span>';
  el.children[0].textContent=item.horario;
  el.children[1].textContent=ICONE[item.tipo]||'•';
  el.children[2].textContent=item.nome+' — '+item.detalhe;
  const b=document.createElement('button');
  b.textContent=item.feito?'✓ feito':'Marcar feito';
  b.onclick=()=>{el.classList.toggle('feito');
   b.textContent=el.classList.contains('feito')?'✓ feito':'Marcar feito';};
  el.appendChild(b);ag.appendChild(el);});
 const ad=document.getElementById('adesao');
 d.adesao.forEach(a=>{
  const rot=document.createElement('div');
  rot.textContent=(ICONE[a.tipo]||'')+' '+a.tipo+': '+a.feitos+'/'+a.total+' ('+a.percentual+'%)';
  const barra=document.createElement('div');barra.className='barra';
  const i=document.createElement('i');i.style.width=a.percentual+'%';
  i.style.background=COR[a.tipo]||'#888';barra.appendChild(i);
  ad.append(rot,barra);});
});
</script></body></html>
"#;
